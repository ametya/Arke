//! Video thumbnails and audio files' cover art come from Windows (`IShellItemImageFactory`, the
//! thumbnails File Explorer shows) and are asked for in a separate process, `arke.exe
//! --thumb-host`, as are their details (frame size, length, bitrate) from the property system.
//!
//! Video decoders and media parsers crash and hang on damaged or unusual files, whoever made
//! them, so they stay out of Arke's process twice over: Windows already runs thumbnail providers
//! in its own surrogate process, and the call that waits on it runs in this host.
//!
//! - A new host says it is ready before requests go to it, so its start-up time isn't taken for a
//!   stuck file.
//! - A request past [`TIMEOUT`] means the host is stuck on that file: it is killed and the file
//!   counts as having no thumbnail. The next request starts a new host.
//! - A host that exits mid-request (a crash, or its idle exit racing the request) gets the request
//!   once more in a new host; failing again, the file counts as having none.
//! - A host that can't start (blocked by policy or antivirus) isn't tried again for
//!   [`SPAWN_COOLDOWN`], and the files asked for meanwhile aren't marked as having none.
//! - Hosts belong to a job object that ends them when Arke ends, even one stuck in a decoder.
//! - After it has answered, a host with nothing to do for [`IDLE`] exits; the next request starts
//!   another.
//!
//! Transport is one JSON message per line over stdin/stdout; the picture comes back compressed
//! ([`arke_core::thumb_cache::encode`]) as hex. Only Arke's background loader thread talks to it.

use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Child, ChildStdin, Command, Stdio};
use std::sync::OnceLock;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use arke_core::media_info::MediaDetails;
use arke_core::thumbs::Thumbnail;
use parking_lot::Mutex;
use serde::{Deserialize, Serialize};

/// Starts arke.exe as a thumbnail host only: no window, no tray, no settings.
pub(crate) const HOST_ARG: &str = "--thumb-host";
/// First line a host writes when it is ready to take requests.
const READY: &str = "arke-thumb-host-ready";
/// How long a newly started host has to say it is ready.
const START_TIMEOUT: Duration = Duration::from_secs(10);
/// Longest a thumbnail may take; a cold one of a large 8K video takes a few seconds.
#[cfg(not(test))]
const TIMEOUT: Duration = Duration::from_secs(8);
#[cfg(test)]
const TIMEOUT: Duration = Duration::from_millis(1500);
/// After its first request, the host exits after this long without another.
#[cfg(not(test))]
const IDLE: Duration = Duration::from_secs(60);
#[cfg(test)]
const IDLE: Duration = Duration::from_millis(400);
/// After the host failed to start, how long before trying again.
#[cfg(not(test))]
const SPAWN_COOLDOWN: Duration = Duration::from_secs(60);
#[cfg(test)]
const SPAWN_COOLDOWN: Duration = Duration::from_millis(300);

/// What a request asks the host to make.
#[derive(Clone, Copy, Debug, Default, Serialize, Deserialize)]
enum Kind {
    /// Windows' thumbnail of a video (or an audio file's cover art).
    #[default]
    Video,
    /// First page of a PDF, from the Windows PDF renderer.
    Pdf,
    /// A video's or audio file's details, from the property system; no picture.
    Details,
}

#[derive(Debug, Serialize, Deserialize)]
struct Request {
    id: u64,
    #[serde(default)]
    kind: Kind,
    path: PathBuf,
    max_side: u32,
}

#[derive(Debug, Serialize, Deserialize)]
struct Reply {
    id: u64,
    /// The compressed picture as hex, `None` when Windows has no thumbnail for the file.
    picture: Option<String>,
    /// What a [`Kind::Details`] request asked for (`None`: nothing known).
    #[serde(default)]
    details: Option<MediaDetails>,
    /// [`Kind::Pdf`]: no picture because Windows has no PDF component, not because of the file.
    #[serde(default)]
    pdf_missing: bool,
}

/// Why no answer came about the file itself.
#[derive(Debug, thiserror::Error)]
pub(crate) enum HostError {
    /// The host process couldn't be started (or recently couldn't).
    #[error("thumbnail host can't start: {0}")]
    Unavailable(String),
}

// ───────────────────────── Host side ─────────────────────────

/// Entry point of `arke.exe --thumb-host`: answers requests until Arke closes its input or none
/// comes for [`IDLE`].
pub(crate) fn run() {
    let (tx, rx) = flume::unbounded::<Request>();
    let _ = std::thread::Builder::new()
        .name("thumb-host-in".into())
        .spawn(move || {
            for line in std::io::stdin().lock().lines() {
                let Ok(line) = line else { break };
                if let Ok(request) = serde_json::from_str(&line)
                    && tx.send(request).is_err()
                {
                    break;
                }
            }
        });
    let mut out = std::io::stdout().lock();
    if writeln!(out, "{READY}").and_then(|()| out.flush()).is_err() {
        return;
    }
    // Started for a request: wait for it without an idle deadline.
    let Ok(mut request) = rx.recv() else {
        return;
    };
    loop {
        let (picture, details, pdf_missing) = match request.kind {
            Kind::Details => (None, details_of(&request.path), false),
            kind => {
                let (thumbnail, pdf_missing) = make(kind, &request.path, request.max_side);
                (
                    thumbnail
                        .and_then(|t| arke_core::thumb_cache::encode(&t))
                        .map(|bytes| arke_core::format::hex(&bytes)),
                    None,
                    pdf_missing,
                )
            }
        };
        let reply = Reply {
            id: request.id,
            picture,
            details,
            pdf_missing,
        };
        if let Ok(line) = serde_json::to_string(&reply)
            && writeln!(out, "{line}").and_then(|()| out.flush()).is_err()
        {
            break;
        }
        match rx.recv_timeout(IDLE) {
            Ok(next) => request = next,
            Err(_) => break,
        }
    }
}

#[cfg(not(test))]
fn make(kind: Kind, path: &Path, max_side: u32) -> (Option<Thumbnail>, bool) {
    match kind {
        Kind::Video => (
            crate::platform::sys::make_video_thumbnail(path, max_side),
            false,
        ),
        Kind::Pdf => match crate::platform::sys::render_pdf_page(path, 0, (max_side, max_side)) {
            Ok(render) => (Some(render.image), false),
            Err(crate::shell::PlatformError::Os(os)) if os.is_class_not_registered() => {
                (None, true)
            }
            Err(_) => (None, false),
        },
        Kind::Details => (None, false),
    }
}

#[cfg(not(test))]
fn details_of(path: &Path) -> Option<MediaDetails> {
    crate::platform::sys::read_media_details(path)
}

/// In tests: `none*` has no details, `hang*` never answers, anything else is a 1080p clip.
#[cfg(test)]
fn details_of(path: &Path) -> Option<MediaDetails> {
    let name = path
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    if name.starts_with("hang") {
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
    (!name.starts_with("none")).then(|| MediaDetails::from_raw(1920, 1080, 600_000_000, 5_000_000))
}

/// In tests the host is the test binary itself, and file names choose what happens: `hang*` never
/// answers, `crash*` ends the process, `none*` has no thumbnail, `slow*` takes a moment.
#[cfg(test)]
fn make(_kind: Kind, path: &Path, max_side: u32) -> (Option<Thumbnail>, bool) {
    let name = path
        .file_name()
        .map_or_default(|n| n.to_string_lossy().into_owned());
    if name.starts_with("hang") {
        loop {
            std::thread::sleep(Duration::from_secs(60));
        }
    }
    if name.starts_with("crash") {
        std::process::exit(3);
    }
    if name.starts_with("none") {
        return (None, false);
    }
    // A Windows with no PDF component, as the real renderer fails there.
    if name.starts_with("nopdf") {
        return (None, true);
    }
    if name.starts_with("slow") {
        std::thread::sleep(Duration::from_millis(300));
    }
    let side = max_side.clamp(1, 32);
    (
        Some(Thumbnail {
            width: side,
            height: side,
            rgba: vec![200; (side * side * 4) as usize],
        }),
        false,
    )
}

// ───────────────────────── Arke side ─────────────────────────

struct Host {
    child: Child,
    stdin: ChildStdin,
    replies: flume::Receiver<Reply>,
}

impl Drop for Host {
    fn drop(&mut self) {
        let _ = self.child.kill();
        let _ = self.child.wait();
    }
}

#[derive(Default)]
struct State {
    host: Option<Host>,
    next_id: u64,
    /// Until when not to try starting a host again.
    blocked_until: Option<Instant>,
}

/// The running video host and its bookkeeping.
static STATE: OnceLock<Mutex<State>> = OnceLock::new();
/// The PDF hosts, one per PDF loader thread so PDFs render two at a time as they did in-process;
/// separate from the video host, so a slow video never holds up PDFs and a stuck PDF never holds
/// up videos.
static PDF_STATES: [OnceLock<Mutex<State>>; 2] = [const { OnceLock::new() }; 2];
/// Which PDF host to wait for when both are busy.
static PDF_NEXT: std::sync::atomic::AtomicUsize = std::sync::atomic::AtomicUsize::new(0);

/// Windows' thumbnail for a video, fitted within `max_side`, from the host process. `Ok(None)`
/// when the file has none (unsupported format, no codec, or decoding it hung or crashed twice).
pub(crate) fn video_thumbnail(path: &Path, max_side: u32) -> Result<Option<Thumbnail>, HostError> {
    // One request at a time: the lock is held until the answer is in.
    ask(
        &mut STATE.get_or_init(Mutex::default).lock(),
        Kind::Video,
        path,
        max_side,
    )
}

/// First page of a PDF fitted within `max_side`, rendered in a host process: a malformed file
/// that stalls or crashes the renderer costs only that file. `Ok(None)` when it has none.
pub(crate) fn pdf_thumbnail(path: &Path, max_side: u32) -> Result<Option<Thumbnail>, HostError> {
    // Windows has no PDF component: nothing to ask the host, for this file or the next.
    if PDF_MISSING.load(Ordering::Relaxed) {
        return Ok(None);
    }
    // A free host if there is one, else wait for one of them in turn.
    for state in &PDF_STATES {
        if let Some(mut state) = state.get_or_init(Mutex::default).try_lock() {
            return ask(&mut state, Kind::Pdf, path, max_side);
        }
    }
    let n = PDF_NEXT.fetch_add(1, std::sync::atomic::Ordering::Relaxed) % PDF_STATES.len();
    ask(
        &mut PDF_STATES[n].get_or_init(Mutex::default).lock(),
        Kind::Pdf,
        path,
        max_side,
    )
}

/// A video's or audio file's details (frame size, length, bitrate) from the property system, read
/// in the video host: a parser that hangs or crashes on the file costs only that file. `Ok(None)`
/// when nothing is known.
pub(crate) fn media_details(path: &Path) -> Result<Option<MediaDetails>, HostError> {
    let reply = exchange(
        &mut STATE.get_or_init(Mutex::default).lock(),
        Kind::Details,
        path,
        0,
    )?;
    Ok(reply.and_then(|r| r.details))
}

/// The picture the host made for one request.
fn ask(
    state: &mut State,
    kind: Kind,
    path: &Path,
    max_side: u32,
) -> Result<Option<Thumbnail>, HostError> {
    let reply = exchange(state, kind, path, max_side)?;
    if reply.as_ref().is_some_and(|r| r.pdf_missing) {
        note_pdf_missing();
        return Ok(None);
    }
    Ok(reply
        .and_then(|reply| reply.picture)
        .and_then(|hex| arke_core::format::from_hex(&hex))
        .and_then(|bytes| arke_core::thumb_cache::decode(&bytes)))
}

/// Whether Windows is known to have no PDF component in this run: it is asked for no more PDFs.
static PDF_MISSING: AtomicBool = AtomicBool::new(false);

/// Windows has no PDF component (a slimmed-down one): from now on no PDF is asked of a host, and
/// the one line about it is logged here, not once per file (#1729).
pub(crate) fn note_pdf_missing() {
    if !PDF_MISSING.swap(true, Ordering::Relaxed) {
        log::info!("Windows has no PDF component: PDFs get no thumbnail and no preview");
    }
}

/// Tests: Windows has the PDF component again.
#[cfg(test)]
fn forget_pdf_missing() {
    PDF_MISSING.store(false, Ordering::Relaxed);
}

/// Sends one request and waits for its reply; `Ok(None)` when the host stalled on it (and was
/// ended) or crashed on it twice.
fn exchange(
    state: &mut State,
    kind: Kind,
    path: &Path,
    max_side: u32,
) -> Result<Option<Reply>, HostError> {
    for attempt in 0..2 {
        state.next_id += 1;
        let id = state.next_id;
        let line = serde_json::to_string(&Request {
            id,
            kind,
            path: path.to_path_buf(),
            max_side,
        })
        .map_err(|e| HostError::Unavailable(e.to_string()))?;
        if state.host.is_none() {
            if state.blocked_until.is_some_and(|t| Instant::now() < t) {
                return Err(HostError::Unavailable("started recently and failed".into()));
            }
            match spawn() {
                Ok(host) => {
                    state.blocked_until = None;
                    state.host = Some(host);
                }
                Err(err) => {
                    log::warn!("thumbnail host can't start: {err}");
                    state.blocked_until = Some(Instant::now() + SPAWN_COOLDOWN);
                    return Err(HostError::Unavailable(err.to_string()));
                }
            }
        }
        let Some(host) = state.host.as_mut() else {
            continue;
        };
        // A host that exited while idle fails the write: start a new one and send once more.
        if writeln!(host.stdin, "{line}")
            .and_then(|()| host.stdin.flush())
            .is_err()
        {
            state.host = None;
            continue;
        }
        loop {
            match host.replies.recv_timeout(TIMEOUT) {
                Ok(reply) if reply.id == id => return Ok(Some(reply)),
                // A late answer to a request given up on before.
                Ok(_) => {}
                Err(flume::RecvTimeoutError::Timeout) => {
                    log::warn!(
                        "thumbnail host: no thumbnail of {} after {} ms, ending it",
                        path.display(),
                        TIMEOUT.as_millis()
                    );
                    state.host = None;
                    return Ok(None);
                }
                Err(flume::RecvTimeoutError::Disconnected) => {
                    // Crashed on this file, or its idle exit raced the request: once more.
                    log::info!(
                        "thumbnail host exited reading {} (try {})",
                        path.display(),
                        attempt + 1
                    );
                    state.host = None;
                    break;
                }
            }
        }
    }
    Ok(None)
}

/// The command that starts a host: this exe with [`HOST_ARG`]; in tests the test binary running
/// only `tests::host_child`.
fn host_command() -> std::io::Result<Command> {
    let exe = std::env::current_exe()?;
    let mut command = Command::new(exe);
    if cfg!(test) {
        command
            .args([
                "thumb_host::tests::host_child",
                "--exact",
                "--ignored",
                "--nocapture",
                "--test-threads",
                "1",
            ])
            .env("ARKE_THUMB_HOST_CHILD", "1");
        #[cfg(test)]
        {
            let delay = START_DELAY.load(Ordering::Relaxed);
            if delay > 0 {
                command.env("ARKE_THUMB_HOST_START_DELAY_MS", delay.to_string());
            }
        }
    } else {
        command.arg(HOST_ARG);
    }
    Ok(command)
}

/// Tests: makes starting a host fail, as on a machine that blocks child processes.
#[cfg(test)]
static BLOCK_SPAWN: std::sync::atomic::AtomicBool = std::sync::atomic::AtomicBool::new(false);
/// Tests: how long a host waits before it is ready, as on a busy machine.
#[cfg(test)]
static START_DELAY: std::sync::atomic::AtomicU64 = std::sync::atomic::AtomicU64::new(0);

fn spawn() -> std::io::Result<Host> {
    // ARKE_TEST_HOST_BLOCKED simulates a machine that blocks child processes.
    if std::env::var_os("ARKE_TEST_HOST_BLOCKED").is_some() {
        return Err(std::io::Error::other("blocked (test)"));
    }
    #[cfg(test)]
    if BLOCK_SPAWN.load(std::sync::atomic::Ordering::Relaxed) {
        return Err(std::io::Error::other("blocked (test)"));
    }
    let mut command = host_command()?;
    command
        .stdin(Stdio::piped())
        .stdout(Stdio::piped())
        .stderr(Stdio::null());
    let mut child = crate::platform::sys::as_background_helper(&mut command).spawn()?;
    crate::platform::sys::end_with_arke(&child);
    let (Some(stdin), Some(stdout)) = (child.stdin.take(), child.stdout.take()) else {
        let _ = child.kill();
        return Err(std::io::Error::other("no pipes to the thumbnail host"));
    };
    let (tx, replies) = flume::unbounded::<Reply>();
    let (ready_tx, ready) = flume::unbounded::<()>();
    std::thread::Builder::new()
        .name("thumb-host-read".into())
        .spawn(move || {
            for line in BufReader::new(stdout).lines() {
                let Ok(line) = line else { break };
                if line == READY {
                    let _ = ready_tx.send(());
                    continue;
                }
                // Anything else on the line (the test harness's own output) is skipped.
                if let Ok(reply) = serde_json::from_str::<Reply>(&line)
                    && tx.send(reply).is_err()
                {
                    break;
                }
            }
        })?;
    if let Err(err) = ready.recv_timeout(START_TIMEOUT) {
        let _ = child.kill();
        let _ = child.wait();
        return Err(match err {
            flume::RecvTimeoutError::Timeout => std::io::Error::new(
                std::io::ErrorKind::TimedOut,
                "thumbnail host didn't get ready",
            ),
            flume::RecvTimeoutError::Disconnected => {
                std::io::Error::other("thumbnail host exited before it was ready")
            }
        });
    }
    Ok(Host {
        child,
        stdin,
        replies,
    })
}

#[cfg(test)]
pub(crate) mod tests {
    use super::*;

    /// The host process in tests: the test binary started by [`host_command`] runs only this.
    #[test]
    #[ignore = "started by the thumbnail host tests as their host process"]
    #[expect(
        clippy::print_stdout,
        reason = "ends the harness's line so replies start on their own"
    )]
    fn host_child() {
        if std::env::var_os("ARKE_THUMB_HOST_CHILD").is_some() {
            // The harness has printed "test ... " without a line break: replies start on a line of
            // their own.
            println!();
            if let Ok(ms) = std::env::var("ARKE_THUMB_HOST_START_DELAY_MS")
                && let Ok(ms) = ms.parse::<u64>()
            {
                std::thread::sleep(Duration::from_millis(ms));
            }
            run();
            std::process::exit(0);
        }
    }

    /// The tests share one host (as Arke does); they run one after another.
    static SERIAL: Mutex<()> = Mutex::new(());

    fn ask_for(name: &str) -> Result<Option<Thumbnail>, HostError> {
        video_thumbnail(&PathBuf::from(format!(r"C:\clips\{name}")), 16)
    }

    fn host_pid() -> Option<u32> {
        STATE
            .get()
            .and_then(|s| s.lock().host.as_ref().map(|h| h.child.id()))
    }

    /// A real host process answers; a file without a thumbnail is `Ok(None)`.
    #[test]
    fn a_host_process_answers() {
        let _serial = SERIAL.lock();
        let thumb = ask_for("trip.mp4").unwrap().expect("a thumbnail");
        assert_eq!((thumb.width, thumb.height), (16, 16));
        assert!(ask_for("none.mp4").unwrap().is_none());
        assert!(ask_for("slow.mp4").unwrap().is_some());
    }

    /// A file the decoder hangs on: given up after the timeout, its host ended, and the next file
    /// gets a new host.
    #[test]
    fn a_hung_decoder_is_ended_and_the_next_file_still_works() {
        let _serial = SERIAL.lock();
        assert!(ask_for("trip.mp4").unwrap().is_some());
        let first = host_pid().expect("a host");
        let started = Instant::now();
        assert!(ask_for("hang.mp4").unwrap().is_none());
        assert!(started.elapsed() >= TIMEOUT, "waited for the timeout");
        assert!(started.elapsed() < TIMEOUT * 3, "no second try of a hang");
        assert!(host_pid().is_none(), "the stuck host was ended");
        assert!(!crate::platform::sys::process_alive(first), "and is gone");
        assert!(ask_for("holiday.mkv").unwrap().is_some());
        assert_ne!(host_pid(), Some(first));
    }

    /// A host that takes longer to start than a request may take is not mistaken for a hung file:
    /// its startup is not part of the timeout a request gets.
    #[test]
    fn a_slow_starting_host_is_not_taken_for_a_hung_file() {
        let _serial = SERIAL.lock();
        if let Some(state) = STATE.get() {
            state.lock().host = None;
        }
        START_DELAY.store((TIMEOUT.as_millis() + 300) as u64, Ordering::Relaxed);
        let started = Instant::now();
        let thumb = ask_for("trip.mp4");
        START_DELAY.store(0, Ordering::Relaxed);
        assert!(
            started.elapsed() >= TIMEOUT,
            "the host really started slowly"
        );
        assert!(
            thumb.unwrap().is_some(),
            "the slow start isn't taken for a hang"
        );
    }

    /// PDFs have their own host: a hung PDF is ended after the timeout and videos are unaffected.
    #[test]
    fn a_hung_pdf_does_not_block_videos() {
        let _serial = SERIAL.lock();
        let pdf = |name: &str| pdf_thumbnail(&PathBuf::from(format!(r"C:\docs\{name}")), 16);
        assert!(pdf("a.pdf").unwrap().is_some());
        assert!(ask_for("trip.mp4").unwrap().is_some());
        assert!(pdf("hang.pdf").unwrap().is_none());
        assert!(ask_for("holiday.mkv").unwrap().is_some());
        assert!(pdf("b.pdf").unwrap().is_some(), "a new PDF host starts");
    }

    /// A Windows without its PDF component is asked once: the first PDF finds out, the rest get no
    /// request and no log line (#1729).
    #[test]
    fn a_windows_without_the_pdf_component_is_asked_once() {
        let _serial = SERIAL.lock();
        forget_pdf_missing();
        let requests = || -> u64 {
            PDF_STATES
                .iter()
                .filter_map(OnceLock::get)
                .map(|state| state.lock().next_id)
                .sum()
        };
        let pdf = |name: &str| pdf_thumbnail(&PathBuf::from(format!(r"C:\docs\{name}")), 16);
        let before = requests();
        for name in ["nopdf1.pdf", "nopdf2.pdf", "nopdf3.pdf"] {
            assert!(pdf(name).unwrap().is_none());
        }
        assert_eq!(requests() - before, 1, "only the first PDF was asked");
        forget_pdf_missing();
        assert!(
            pdf("a.pdf").unwrap().is_some(),
            "and a Windows with it works"
        );
    }

    /// Details come from the video host, a request of their own between thumbnails; a file with
    /// none is `Ok(None)`, and one the parser hangs on is given up after the timeout.
    #[test]
    fn details_come_from_the_host() {
        let _serial = SERIAL.lock();
        let clip = |name: &str| media_details(&PathBuf::from(format!(r"C:\clips\{name}")));
        let details = clip("trip.mp4").unwrap().expect("details");
        assert_eq!(details.resolution(), Some((1920, 1080)));
        assert_eq!(details.duration_ms, Some(60_000));
        assert!(
            ask_for("trip.mp4").unwrap().is_some(),
            "thumbnails still work"
        );
        assert!(clip("none.mp3").unwrap().is_none());
        assert!(clip("hang.mkv").unwrap().is_none());
        assert!(clip("holiday.mkv").unwrap().is_some(), "a new host answers");
    }

    /// A file the decoder crashes on: tried once more in a new host, then it has none; other files
    /// still work.
    #[test]
    fn a_crashing_decoder_costs_only_that_file() {
        let _serial = SERIAL.lock();
        assert!(ask_for("crash.mp4").unwrap().is_none());
        assert!(ask_for("trip.mp4").unwrap().is_some());
    }

    /// The host exits when idle; the next request starts another without losing the answer.
    #[test]
    fn an_idle_host_exits_and_comes_back() {
        let _serial = SERIAL.lock();
        assert!(ask_for("trip.mp4").unwrap().is_some());
        let first = host_pid().expect("a host");
        let deadline = Instant::now() + Duration::from_secs(10);
        while crate::platform::sys::process_alive(first) {
            assert!(Instant::now() < deadline, "the idle host didn't exit");
            std::thread::sleep(Duration::from_millis(50));
        }
        assert!(ask_for("holiday.mkv").unwrap().is_some());
    }

    /// A host that can't start: the files asked for aren't counted as having no thumbnail (it's
    /// not their fault), starting isn't retried for a while, and works again after that.
    #[test]
    fn a_host_that_cant_start_is_not_retried_at_once() {
        use std::sync::atomic::Ordering;
        let _serial = SERIAL.lock();
        if let Some(state) = STATE.get() {
            state.lock().host = None;
        }
        BLOCK_SPAWN.store(true, Ordering::Relaxed);
        assert!(matches!(
            ask_for("trip.mp4"),
            Err(HostError::Unavailable(_))
        ));
        BLOCK_SPAWN.store(false, Ordering::Relaxed);
        assert!(
            matches!(ask_for("trip.mp4"), Err(HostError::Unavailable(_))),
            "not retried right away"
        );
        std::thread::sleep(SPAWN_COOLDOWN + Duration::from_millis(50));
        assert!(
            ask_for("trip.mp4").unwrap().is_some(),
            "retried after the cooldown"
        );
    }

    /// The host is in Arke's job, so it ends with Arke even when stuck in a decoder.
    #[test]
    fn the_host_ends_with_arke() {
        let _serial = SERIAL.lock();
        assert!(ask_for("trip.mp4").unwrap().is_some());
        // The host stays alive (these tests run one at a time), so its handle stays valid.
        let inside = STATE
            .get()
            .expect("a host was started")
            .lock()
            .host
            .as_ref()
            .map(|h| crate::platform::sys::in_helper_job(&h.child))
            .expect("a host");
        assert!(inside);
    }
}
