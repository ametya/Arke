//! Operation queue: copies, moves and deletes that touch the same physical drive run one after
//! another instead of all at once (several jobs fighting over one disk are slower together than
//! in turn, especially on hard disks and USB sticks). Jobs on different drives still run side by
//! side. Turned off in settings, a job only waits while the queue is paused.
//!
//! A job's background thread calls [`enter`] before starting and holds the returned [`Turn`] until
//! it is done. While it waits, its progress says `queued` (the progress center shows "Queued"),
//! and Cancel takes it out of the line without doing anything.
//!
//! Pausing holds jobs that haven't started yet. Windows' copy engine can't pause a job halfway, so
//! a running job finishes first; the progress center says so.

use std::path::{Path, PathBuf};
use std::sync::LazyLock;
use std::sync::atomic::Ordering;
use std::time::{Duration, SystemTime};

use parking_lot::{Condvar, Mutex};

use crate::shell::{Landing, OpProgress, SettledOp, Shell};

/// How often a waiting job checks for Cancel even without a wake-up.
const POLL: Duration = Duration::from_millis(200);

/// How much earlier than the job a folder may say it was made and still be the job's: a server's
/// clock isn't this PC's.
const CLOCKS_APART: Duration = Duration::from_secs(300);

/// Where an item of a running copy or move lands ([`Turn::makes`]).
enum Lands {
    /// At this path ([`arke_core::path::key`]).
    At(String),
    /// Beside its source, under a name only the system knows ("a - Copy"): the source's key, and
    /// since when the copy may have been made.
    Beside(String, SystemTime),
}

impl Lands {
    /// Whether the folder `key`, made at `created`, is where this item lands, holds it or is
    /// inside it.
    fn touches(&self, key: &str, created: Option<SystemTime>) -> bool {
        use arke_core::path::key_within;
        match self {
            Self::At(target) => key_within(target, key) || key_within(key, target),
            Self::Beside(source, since) => {
                let holds_both = key != source && key_within(source, key);
                // The name of the copy starts with the source's; an older folder that happens to
                // be called so isn't it.
                let copy = key
                    .strip_prefix(source.as_str())
                    .is_some_and(|rest| !rest.is_empty() && !rest.starts_with(['\\', '/']));
                holds_both || (copy && created.is_none_or(|made| made >= *since))
            }
        }
    }
}

struct Waiter {
    ticket: u64,
    keys: Vec<String>,
    /// Wait for earlier jobs on the same drives (the setting, read when the job started).
    serialize: bool,
}

struct Running {
    ticket: u64,
    /// Drive keys the job holds.
    keys: Vec<String>,
    /// Where the items it copies or moves land, once that is settled ([`Turn::makes`]).
    lands: Vec<Lands>,
}

#[derive(Default)]
struct State {
    paused: bool,
    next_ticket: u64,
    /// Not started yet, in arrival order.
    waiting: Vec<Waiter>,
    /// Running jobs, their drive keys and where their items land.
    running: Vec<Running>,
}

impl State {
    /// Whether the job with this ticket may start now: not paused, and (when it serializes) no
    /// running job and no job that arrived earlier shares a drive with it. Waiting behind an
    /// earlier job keeps the order fair, so a job on two drives can't be starved.
    fn may_start(&self, ticket: u64) -> bool {
        if self.paused {
            return false;
        }
        let Some(pos) = self.waiting.iter().position(|w| w.ticket == ticket) else {
            return false;
        };
        let me = &self.waiting[pos];
        if !me.serialize {
            return true;
        }
        let clash = |keys: &[String]| keys.iter().any(|k| me.keys.contains(k));
        !self.running.iter().any(|r| clash(&r.keys))
            && !self.waiting[..pos].iter().any(|w| clash(&w.keys))
    }

    fn take_waiter(&mut self, ticket: u64) -> Option<Waiter> {
        let pos = self.waiting.iter().position(|w| w.ticket == ticket)?;
        Some(self.waiting.remove(pos))
    }
}

/// The queue. One per process ([`enter`] and friends); tests make their own.
#[derive(Default)]
pub(crate) struct Queue {
    state: Mutex<State>,
    changed: Condvar,
}

/// A job's turn; dropping it lets the next job on its drives start.
pub(crate) struct Turn<'a> {
    queue: &'a Queue,
    ticket: u64,
}

impl Turn<'_> {
    /// The job is about to put the items of `settled` where they land. Until its turn ends, the
    /// folders among them aren't renamed ([`Queue::fills`]), and jobs on an item that lands under
    /// a name of its own ("a (2)"), which the drive keys couldn't know, wait as for the others.
    pub(crate) fn makes(&self, settled: &SettledOp) {
        use arke_core::path::key;
        let now = SystemTime::now();
        let since = now.checked_sub(CLOCKS_APART).unwrap_or(now);
        let lands: Vec<Lands> = settled
            .items
            .iter()
            .map(|item| match item.target() {
                Some(target) => Lands::At(key(&target)),
                None => Lands::Beside(key(&item.source), since),
            })
            .collect();
        let renamed: Vec<String> = settled
            .items
            .iter()
            .filter(|item| matches!(item.landing, Landing::Renamed(_)))
            .filter_map(|item| Some(key(&item.target()?)))
            .collect();
        let mut state = self.queue.state.lock();
        if let Some(me) = state.running.iter_mut().find(|r| r.ticket == self.ticket) {
            me.lands = lands;
            me.keys.extend(renamed);
        }
        drop(state);
    }
}

impl Drop for Turn<'_> {
    fn drop(&mut self) {
        self.queue
            .state
            .lock()
            .running
            .retain(|r| r.ticket != self.ticket);
        self.queue.changed.notify_all();
    }
}

impl Queue {
    /// Waits until this job may start (see [`State::may_start`]). `None` if it was cancelled while
    /// waiting. Background thread.
    #[expect(
        clippy::significant_drop_tightening,
        reason = "the lock is held across the wait loop; every exit drops it before notifying"
    )]
    pub(crate) fn enter(
        &self,
        keys: Vec<String>,
        serialize: bool,
        progress: &OpProgress,
    ) -> Option<Turn<'_>> {
        let mut state = self.state.lock();
        state.next_ticket += 1;
        let ticket = state.next_ticket;
        state.waiting.push(Waiter {
            ticket,
            keys,
            serialize,
        });
        // The jobs already waiting have a new line length to show.
        self.changed.notify_all();
        loop {
            if progress.cancel.load(Ordering::Relaxed) {
                state.take_waiter(ticket);
                drop(state);
                progress.queued.store(false, Ordering::Relaxed);
                // Jobs behind this one may be free now.
                self.changed.notify_all();
                return None;
            }
            if state.may_start(ticket) {
                let me = state.take_waiter(ticket)?;
                state.running.push(Running {
                    ticket,
                    keys: me.keys,
                    lands: Vec::new(),
                });
                drop(state);
                progress.queued.store(false, Ordering::Relaxed);
                self.changed.notify_all();
                return Some(Turn {
                    queue: self,
                    ticket,
                });
            }
            let place = state
                .waiting
                .iter()
                .position(|w| w.ticket == ticket)
                .map_or(0, |ix| ix + 1);
            progress
                .queue_place
                .store(u32::try_from(place).unwrap_or(u32::MAX), Ordering::Relaxed);
            progress.queue_total.store(
                u32::try_from(state.waiting.len()).unwrap_or(u32::MAX),
                Ordering::Relaxed,
            );
            progress.queued.store(true, Ordering::Relaxed);
            self.changed.wait_for(&mut state, POLL);
        }
    }

    pub(crate) fn set_paused(&self, paused: bool) {
        self.state.lock().paused = paused;
        self.changed.notify_all();
    }

    pub(crate) fn paused(&self) -> bool {
        self.state.lock().paused
    }

    /// Something changed for a waiting job (Cancel pressed): check now instead of at the next poll.
    pub(crate) fn wake(&self) {
        self.changed.notify_all();
    }

    /// Whether the folder at `path`, made at `created` (`None`: not known, taken as just now), is
    /// one a running copy or move puts items into: what it makes, a folder around that, or a
    /// folder inside it.
    fn fills(&self, path: &Path, created: Option<SystemTime>) -> bool {
        let key = arke_core::path::key(path);
        self.state
            .lock()
            .running
            .iter()
            .flat_map(|r| &r.lands)
            .any(|lands| lands.touches(&key, created))
    }
}

fn queue() -> &'static Queue {
    static QUEUE: LazyLock<Queue> = LazyLock::new(Queue::default);
    &QUEUE
}

/// [`Queue::enter`] on the process queue.
pub(crate) fn enter(
    keys: Vec<String>,
    serialize: bool,
    progress: &OpProgress,
) -> Option<Turn<'static>> {
    queue().enter(keys, serialize, progress)
}

/// Whether `path` is a folder a copy or move running in any window is still putting items into.
/// Renamed now, the system would make the rest under its old name, which leaves two folders with
/// part of the items each. A file never is: the system keeps one it is writing from being
/// renamed, and one it is done with may be. Background thread: looks at the item, though only
/// when some job is at work there.
pub(crate) fn is_being_filled(fs: &dyn arke_core::Fs, path: &Path) -> bool {
    queue().fills(path, None)
        && fs
            .stat(path)
            .is_ok_and(|item| item.is_dir_like() && queue().fills(path, item.created))
}

/// Holds (or releases) jobs that haven't started.
pub(crate) fn set_paused(paused: bool) {
    queue().set_paused(paused);
}

pub(crate) fn paused() -> bool {
    queue().paused()
}

/// See [`Queue::wake`]; wakes the archive queue too.
pub(crate) fn wake() {
    queue().wake();
    archive_queue().wake();
}

/// Extractions and compressions (#407): one at a time per tab, the next waiting in line. Apart
/// from the file operation queue, so pausing that doesn't hold them, as before.
fn archive_queue() -> &'static Queue {
    static QUEUE: LazyLock<Queue> = LazyLock::new(Queue::default);
    &QUEUE
}

/// [`Queue::enter`] on the archive queue, behind the earlier jobs of the same tab (`tab`: its
/// `archives.line`). Background thread.
pub(crate) fn enter_archive(tab: u64, progress: &OpProgress) -> Option<Turn<'static>> {
    archive_queue().enter(vec![format!("archive:{tab}")], true, progress)
}

/// Physical drives the paths are on, one key each ([`Shell::drive_key`], asked once per volume).
/// Background thread: the real shell asks the drive for its disk number.
pub(crate) fn drive_keys<'a>(
    shell: &dyn Shell,
    paths: impl IntoIterator<Item = &'a Path>,
) -> Vec<String> {
    let mut volumes: Vec<String> = Vec::new();
    let mut keys: Vec<String> = Vec::new();
    for path in paths {
        // Server paths have no volume: their connection stands in for it. A place in an archive
        // has its archive file's.
        let volume = arke_core::watches::volume_key(path)
            .or_else(|| arke_core::remote::RemoteUrl::from_path(path).map(|url| url.origin()))
            .unwrap_or_default();
        if volumes.contains(&volume) {
            continue;
        }
        volumes.push(volume);
        let key = shell.drive_key(path);
        if !keys.contains(&key) {
            keys.push(key);
        }
    }
    keys
}

/// Drives an undo touches: where items are now and where they go back to.
pub(crate) fn undo_paths(undo: &crate::shell::Undo) -> Vec<PathBuf> {
    match undo {
        crate::shell::Undo::PutBack(items) => items
            .iter()
            .flat_map(|i| [PathBuf::from(&i.now), i.parent.clone()])
            .collect(),
        crate::shell::Undo::Remove(paths) => paths.clone(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::Arc;

    fn waiter(ticket: u64, keys: &[&str]) -> Waiter {
        Waiter {
            ticket,
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            serialize: true,
        }
    }

    fn running(ticket: u64, keys: &[&str]) -> Running {
        Running {
            ticket,
            keys: keys.iter().map(|k| (*k).to_owned()).collect(),
            lands: Vec::new(),
        }
    }

    #[test]
    fn same_drive_waits_other_drives_run() {
        let state = State {
            running: vec![running(1, &["disk1"])],
            waiting: vec![waiter(2, &["disk1"]), waiter(3, &["disk2"])],
            ..State::default()
        };
        assert!(!state.may_start(2), "disk1 is busy");
        assert!(state.may_start(3), "disk2 is free");
    }

    #[test]
    fn later_jobs_keep_their_place_in_line() {
        // Job 2 needs disk1 and disk2; job 3 only disk2. Job 3 must not jump ahead of 2.
        let state = State {
            running: vec![running(1, &["disk1"])],
            waiting: vec![waiter(2, &["disk1", "disk2"]), waiter(3, &["disk2"])],
            ..State::default()
        };
        assert!(!state.may_start(3));
    }

    /// The folders a running copy fills, and the ones around and inside them, are told from those
    /// it has nothing to do with: also one kept beside an item of its name, and a copy beside its
    /// source, which the system names.
    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn a_running_copy_fills_the_folders_it_makes() {
        use crate::shell::{FileOp, Placed};
        let placed = |source: &str, folder: &str, landing: Landing| Placed {
            source: PathBuf::from(source),
            folder: PathBuf::from(folder),
            landing,
        };
        let settled = SettledOp {
            items: vec![
                placed(r"C:\from\Photos", r"D:\all\to", Landing::Free),
                placed(
                    r"C:\from\Docs",
                    r"D:\all\to",
                    Landing::Renamed("Docs (2)".into()),
                ),
                placed(r"E:\x\Trip", r"E:\x", Landing::Duplicate),
            ],
            ..SettledOp::plain(FileOp::Copy {
                sources: Vec::new(),
                dest: PathBuf::from(r"D:\all\to"),
            })
        };
        let queue = Queue::default();
        let progress = OpProgress::default();
        let turn = queue.enter(vec!["disk1".into()], true, &progress);
        let turn = turn.expect("nothing to wait for");
        let now = SystemTime::now();
        let fills = |path: &str| queue.fills(Path::new(path), Some(now));
        assert!(!fills(r"D:\all\to\Photos"), "nothing lands anywhere yet");
        turn.makes(&settled);
        for path in [
            r"D:\all\to\Photos",
            r"d:\ALL\to\photos\2026",
            r"D:\all\to",
            r"D:\all",
            r"D:\all\to\Docs (2)",
            r"E:\x\Trip - Copy",
            r"E:\x\Trip - Copy\day 1",
            r"E:\x",
        ] {
            assert!(fills(path), "{path}");
        }
        for path in [
            r"C:\from\Photos",
            r"D:\all\to\Photos 2025",
            r"D:\all\to\Docs",
            r"D:\all\other",
            r"E:\x\Trip",
            r"E:\x\Trip\day 1",
        ] {
            assert!(!fills(path), "{path}");
        }
        let long_ago = SystemTime::UNIX_EPOCH;
        assert!(
            !queue.fills(Path::new(r"E:\x\Trip 2025"), Some(long_ago)),
            "there before the copy"
        );
        drop(turn);
        assert!(!fills(r"D:\all\to\Photos"), "done");
    }

    #[test]
    fn pause_holds_everything_and_the_setting_off_runs_side_by_side() {
        let mut state = State {
            running: vec![running(1, &["disk1"])],
            waiting: vec![Waiter {
                serialize: false,
                ..waiter(2, &["disk1"])
            }],
            ..State::default()
        };
        assert!(
            state.may_start(2),
            "queue off: no waiting for the same drive"
        );
        state.paused = true;
        assert!(!state.may_start(2), "paused: nothing new starts");
    }

    #[test]
    fn a_queued_job_starts_when_the_first_finishes_and_can_be_cancelled() {
        let queue = Arc::new(Queue::default());
        let first = OpProgress::default();
        let turn = queue.enter(vec!["disk1".into()], true, &first);
        assert!(turn.is_some());

        let second = Arc::new(OpProgress::default());
        let started = {
            let (queue, second) = (Arc::clone(&queue), Arc::clone(&second));
            std::thread::spawn(move || queue.enter(vec!["disk1".into()], true, &second).is_some())
        };
        while !second.queued.load(Ordering::Relaxed) {
            std::thread::yield_now();
        }
        drop(turn);
        assert!(started.join().unwrap(), "runs once the first is done");
        assert!(!second.queued.load(Ordering::Relaxed));

        // Cancelled while waiting: leaves the line without running.
        let holder = OpProgress::default();
        let _held = queue.enter(vec!["disk1".into()], true, &holder);
        let third = Arc::new(OpProgress::default());
        let cancelled = {
            let (queue, third) = (Arc::clone(&queue), Arc::clone(&third));
            std::thread::spawn(move || queue.enter(vec!["disk1".into()], true, &third).is_none())
        };
        while !third.queued.load(Ordering::Relaxed) {
            std::thread::yield_now();
        }
        third.cancel.store(true, Ordering::Relaxed);
        queue.wake();
        assert!(cancelled.join().unwrap());
    }

    #[test]
    fn waiting_jobs_know_their_place_in_line() {
        let queue = Arc::new(Queue::default());
        let first = OpProgress::default();
        let turn = queue.enter(vec!["disk2".into()], true, &first);
        let mut handles = Vec::new();
        let mut jobs = Vec::new();
        for _ in 0..3 {
            let job = Arc::new(OpProgress::default());
            let (shared, waiter) = (Arc::clone(&queue), Arc::clone(&job));
            handles.push(std::thread::spawn(move || {
                shared.enter(vec!["disk2".into()], true, &waiter).is_some()
            }));
            // One at a time, so the arrival order is the order they were made in.
            while !job.queued.load(Ordering::Relaxed) {
                std::thread::yield_now();
            }
            jobs.push(job);
        }
        let places = |jobs: &[Arc<OpProgress>]| -> Vec<u32> {
            jobs.iter()
                .map(|j| j.queue_place.load(Ordering::Relaxed))
                .collect()
        };
        // The ones that were waiting first learn of the later ones on the wake-up.
        while !jobs
            .iter()
            .all(|j| j.queue_total.load(Ordering::Relaxed) == 3)
        {
            std::thread::yield_now();
        }
        assert_eq!(places(&jobs), [1, 2, 3]);
        drop(turn);
        for handle in handles {
            assert!(handle.join().expect("job thread"));
        }
    }

    #[test]
    fn paused_jobs_wait_until_resumed() {
        let queue = Arc::new(Queue::default());
        queue.set_paused(true);
        let job = Arc::new(OpProgress::default());
        let started = {
            let (queue, job) = (Arc::clone(&queue), Arc::clone(&job));
            std::thread::spawn(move || queue.enter(vec!["disk9".into()], true, &job).is_some())
        };
        while !job.queued.load(Ordering::Relaxed) {
            std::thread::yield_now();
        }
        queue.set_paused(false);
        assert!(started.join().unwrap());
    }
}
