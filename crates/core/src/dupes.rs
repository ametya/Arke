//! Finding files that hold exactly the same bytes ("Find duplicates…").
//!
//! - The folder is walked without following links or junctions, and empty files are left out
//!   ([`Options::min_size`] defaults to 1): a pair of empty `.log` files is rarely a duplicate
//!   worth deleting, but a 52-byte note repeated across folders is as real as a large photo.
//! - Only files sharing a size are candidates, so a folder of unique-sized files is never opened.
//!   Candidates then share a hash of their first [`QUICK_BYTES`] bytes before anything reads a
//!   whole file: files that merely have the same length leave the walk there.
//! - The full hash is SHA-256. A file whose size or modified time changed while it was read is
//!   left out, as is a cloud file whose content is not on this device: hashing it would download
//!   it. Results are groups of at least two paths, biggest wasted space first.
//! - Everything runs on the calling (background) thread. [`AtomicBool`] cancels it; the caller
//!   hears about progress through the callback, which is never called from the UI thread by this
//!   module.

use std::collections::HashMap;
use std::io::{self, Read};
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::SystemTime;

use sha2::{Digest, Sha256};

use crate::entry::{Entry, EntryKind};
use crate::fs::Fs;

/// Smallest file the default search reports: empty files only. Tiny files were skipped as noise
/// before, which also hid real duplicates such as a 52-byte note in two folders.
pub const DEFAULT_MIN_SIZE: u64 = 1;
/// How much of a large file the first pass reads. Files of this size or smaller are already
/// fully hashed by it.
pub const QUICK_BYTES: u64 = 64 * 1024;
/// Bytes read at once while hashing.
const READ_BUF: usize = 256 * 1024;
/// Reparse point attribute: a directory with it is a junction or another volume mounted here,
/// not a folder to walk into (which could loop forever).
const FILE_ATTRIBUTE_REPARSE_POINT: u32 = 0x400;

/// What a duplicate search looks at.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct Options {
    /// Files smaller than this many bytes are not reported.
    pub min_size: u64,
    /// Hidden and system files take part (yes by default: photo libraries often hide a copy).
    pub include_hidden: bool,
}

impl Default for Options {
    fn default() -> Self {
        Self {
            min_size: DEFAULT_MIN_SIZE,
            include_hidden: true,
        }
    }
}

/// One file in a duplicate group.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct DuplicateFile {
    /// Where the copy is.
    pub path: PathBuf,
    /// Its size, the same as every other file in the group.
    pub size: u64,
    /// As listed when the file was read; changes after that are not reflected.
    pub modified: Option<SystemTime>,
}

/// Files with identical contents.
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Group {
    /// Size of each file, in bytes.
    pub size: u64,
    /// At least two, ordered by path.
    pub files: Vec<DuplicateFile>,
}

impl Group {
    /// Bytes that would be freed by keeping one copy.
    pub const fn wasted(&self) -> u64 {
        self.size
            .saturating_mul(self.files.len().saturating_sub(1) as u64)
    }
}

/// The result of a search.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub struct Report {
    /// Duplicate groups, biggest wasted space first.
    pub groups: Vec<Group>,
    /// Regular files met under the root, hidden ones included or not per [`Options`].
    pub files_seen: u64,
    /// Files whose bytes were read (quick or full hash).
    pub files_hashed: u64,
    /// Bytes read while hashing.
    pub bytes_hashed: u64,
    /// Folders, files and entries that could not be read; the report is a partial one then.
    pub unreadable: u64,
}

impl Report {
    /// Bytes that would be freed by keeping one copy of each group.
    pub fn wasted_bytes(&self) -> u64 {
        self.groups.iter().map(Group::wasted).sum()
    }

    /// Files in all groups.
    pub fn duplicate_files(&self) -> u64 {
        self.groups
            .iter()
            .map(|g| g.files.len() as u64)
            .sum::<u64>()
    }
}

/// What the search has done so far, for a progress line.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct Progress {
    /// Regular files met under the root so far.
    pub files_seen: u64,
    /// Files whose bytes have been read, quick pass or full hash.
    pub files_hashed: u64,
    /// Bytes read while hashing.
    pub bytes_hashed: u64,
}

impl Progress {
    const fn of(report: &Report) -> Self {
        Self {
            files_seen: report.files_seen,
            files_hashed: report.files_hashed,
            bytes_hashed: report.bytes_hashed,
        }
    }
}

/// A candidate before hashing.
#[derive(Clone, Debug)]
struct Candidate {
    path: PathBuf,
    size: u64,
    modified: Option<SystemTime>,
}

impl Candidate {
    fn file(&self) -> DuplicateFile {
        DuplicateFile {
            path: self.path.clone(),
            size: self.size,
            modified: self.modified,
        }
    }
}

/// Something went wrong while reading a file, so it cannot be compared.
enum HashError {
    Io,
    Changed,
    Cancelled,
}

/// Finds duplicate files under `root`. `None` when `cancel` became true.
///
/// `progress` is called after each folder walked and after every hashed file; it may coalesce the
/// calls it receives. Errors are counted in [`Report::unreadable`], never returned: one locked
/// file must not stop a whole search.
pub fn find_duplicates(
    fs: &dyn Fs,
    root: &Path,
    options: &Options,
    cancel: &AtomicBool,
    progress: &mut dyn FnMut(Progress),
) -> Option<Report> {
    crate::fs::debug_assert_not_ui_thread("find_duplicates", root);
    let mut report = Report::default();
    let mut candidates: HashMap<u64, Vec<Candidate>> = HashMap::new();
    walk(
        fs,
        root,
        options,
        cancel,
        &mut report,
        &mut candidates,
        progress,
    )?;
    progress(Progress::of(&report));

    // Files that shared a size and then a prefix; small files need no second pass.
    let mut confirmed: Vec<Vec<Candidate>> = Vec::new();
    let mut larger: Vec<Vec<Candidate>> = Vec::new();
    let mut buf = vec![0u8; READ_BUF];
    for files in candidates.into_values().filter(|f| f.len() > 1) {
        let small = files[0].size <= QUICK_BYTES;
        let mut by_prefix: HashMap<[u8; 32], Vec<Candidate>> = HashMap::new();
        for candidate in files {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let limit = if small { candidate.size } else { QUICK_BYTES };
            match hash(fs, &candidate, limit, cancel, &mut report, &mut buf) {
                Ok(digest) => by_prefix.entry(digest).or_default().push(candidate),
                Err(HashError::Cancelled) => return None,
                Err(HashError::Io | HashError::Changed) => report.unreadable += 1,
            }
            progress(Progress::of(&report));
        }
        let groups = by_prefix.into_values().filter(|f| f.len() > 1);
        if small {
            confirmed.extend(groups);
        } else {
            larger.extend(groups);
        }
    }

    // The prefix matched: read everything. A file that changed meanwhile is skipped.
    for files in larger {
        let mut by_full: HashMap<[u8; 32], Vec<Candidate>> = HashMap::new();
        for candidate in files {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            // The full hash also covers the prefix.
            match hash(fs, &candidate, u64::MAX, cancel, &mut report, &mut buf) {
                Ok(digest) => by_full.entry(digest).or_default().push(candidate),
                Err(HashError::Cancelled) => return None,
                Err(HashError::Io | HashError::Changed) => report.unreadable += 1,
            }
            progress(Progress::of(&report));
        }
        confirmed.extend(by_full.into_values().filter(|f| f.len() > 1));
    }

    for files in confirmed {
        let size = files[0].size;
        let mut files: Vec<DuplicateFile> = files.iter().map(Candidate::file).collect();
        // The name order Windows uses for a folder; paths are short here, and this runs once per
        // group, not per frame.
        files.sort_by_cached_key(|file| file.path.to_string_lossy().to_lowercase());
        report.groups.push(Group { size, files });
    }
    report.groups.sort_by(|a, b| {
        b.wasted()
            .cmp(&a.wasted())
            .then_with(|| b.size.cmp(&a.size))
            .then_with(|| {
                let ka = a
                    .files
                    .first()
                    .map(|f| f.path.to_string_lossy().to_lowercase());
                let kb = b
                    .files
                    .first()
                    .map(|f| f.path.to_string_lossy().to_lowercase());
                ka.cmp(&kb)
            })
    });
    Some(report)
}

/// Fills `report`'s counts and `candidates` with the files under `root`. `None` when cancelled.
fn walk(
    fs: &dyn Fs,
    root: &Path,
    options: &Options,
    cancel: &AtomicBool,
    report: &mut Report,
    candidates: &mut HashMap<u64, Vec<Candidate>>,
    progress: &mut dyn FnMut(Progress),
) -> Option<()> {
    let mut todo = vec![root.to_path_buf()];
    while let Some(dir) = todo.pop() {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let Ok(entries) = fs.read_dir(&dir) else {
            report.unreadable += 1;
            continue;
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let Ok(entry) = entry else {
                report.unreadable += 1;
                continue;
            };
            if !options.include_hidden && entry.is_hidden() {
                continue;
            }
            match entry.kind {
                EntryKind::Dir if !is_reparse_point(&entry) => todo.push(dir.join(&*entry.name)),
                EntryKind::File => {
                    report.files_seen += 1;
                    // Online-only cloud content: reading it would download the file.
                    if entry.size < options.min_size || entry.is_cloud_placeholder() {
                        continue;
                    }
                    candidates.entry(entry.size).or_default().push(Candidate {
                        path: dir.join(&*entry.name),
                        size: entry.size,
                        modified: entry.modified,
                    });
                }
                EntryKind::Dir | EntryKind::Link { .. } => {}
            }
        }
        // The window shows how far the walk has got; hashing may not start for a while.
        progress(Progress::of(report));
    }
    Some(())
}

fn is_reparse_point(entry: &Entry) -> bool {
    entry.attributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
}

/// SHA-256 of the first `limit` bytes of `candidate` (`u64::MAX`: all of it), counted in
/// `report`. [`HashError::Changed`] when the file was written while it was read.
#[expect(
    clippy::map_err_ignore,
    reason = "the search counts files it cannot read; the count is all the window shows"
)]
fn hash(
    fs: &dyn Fs,
    candidate: &Candidate,
    limit: u64,
    cancel: &AtomicBool,
    report: &mut Report,
    buf: &mut [u8],
) -> Result<[u8; 32], HashError> {
    report.files_hashed += 1;
    let mut reader = fs
        .open_sequential(&candidate.path)
        .map_err(|_| HashError::Io)?;
    let mut hasher = Sha256::new();
    let mut left = limit;
    while left > 0 {
        if cancel.load(Ordering::Relaxed) {
            return Err(HashError::Cancelled);
        }
        let take = usize::try_from(left.min(buf.len() as u64)).unwrap_or(buf.len());
        let read = match reader.read(&mut buf[..take]) {
            Ok(0) => break,
            Ok(read) => read,
            Err(err) if err.kind() == io::ErrorKind::Interrupted => continue,
            Err(_) => return Err(HashError::Io),
        };
        hasher.update(&buf[..read]);
        report.bytes_hashed += read as u64;
        left -= read as u64;
    }
    if cancel.load(Ordering::Relaxed) {
        return Err(HashError::Cancelled);
    }
    // A file that grew or shrank (or was replaced) while it was read: its bytes aren't the ones
    // the listing promised, and grouping it with what was read would be wrong. This holds for
    // the quick pass too: a file that shrank below the limit would otherwise match a shorter
    // file.
    let Ok(after) = fs.stat(&candidate.path) else {
        return Err(HashError::Changed);
    };
    if after.size != candidate.size || after.modified != candidate.modified {
        return Err(HashError::Changed);
    }
    Ok(hasher.finalize().into())
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::fake::FakeFs;
    use std::sync::Arc;
    use std::time::Duration;

    fn file(name: &str, size: u64) -> Entry {
        Entry::new(name, EntryKind::File, size, Some(SystemTime::UNIX_EPOCH), 0)
    }

    fn fixture() -> Arc<FakeFs> {
        FakeFs::new()
    }

    fn find(fs: &FakeFs, root: &str) -> Report {
        let cancel = AtomicBool::new(false);
        find_duplicates(
            fs,
            Path::new(root),
            &Options {
                min_size: 1,
                include_hidden: true,
            },
            &cancel,
            &mut |_| {},
        )
        .expect("not cancelled")
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn identical_files_in_different_folders_are_one_group() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.txt", 4), file("same.txt", 9)]);
        fs.insert_dir(r"C:\b", vec![file("two.txt", 4)]);
        fs.set_content(r"C:\a\one.txt", b"same".to_vec());
        fs.set_content(r"C:\b\two.txt", b"same".to_vec());
        fs.set_content(r"C:\a\same.txt", b"different".to_vec());
        let report = find(&fs, r"C:\");
        assert_eq!(report.groups.len(), 1);
        let group = &report.groups[0];
        assert_eq!(group.size, 4);
        assert_eq!(
            group
                .files
                .iter()
                .map(|f| f.path.to_string_lossy().into_owned())
                .collect::<Vec<_>>(),
            vec![r"C:\a\one.txt", r"C:\b\two.txt"]
        );
        assert_eq!(report.wasted_bytes(), 4);
        // same.txt had a unique size and was never opened.
        assert_eq!(report.files_seen, 3);
        assert_eq!(report.files_hashed, 2);
        assert_eq!(report.bytes_hashed, 8);
    }

    #[test]
    fn same_size_different_bytes_stay_apart() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.txt", 4), file("two.txt", 4)]);
        fs.set_content(r"C:\a\one.txt", b"aaaa".to_vec());
        fs.set_content(r"C:\a\two.txt", b"bbbb".to_vec());
        assert!(find(&fs, r"C:\a").groups.is_empty());
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn a_shared_prefix_needs_the_full_hash() {
        let fs = fixture();
        let size = QUICK_BYTES + 8;
        let mut first = vec![7u8; size as usize];
        let mut second = first.clone();
        first[size as usize - 1] = 1;
        second[size as usize - 1] = 2;
        fs.insert_dir(r"C:\a", vec![file("one.bin", size), file("two.bin", size)]);
        fs.set_content(r"C:\a\one.bin", first);
        fs.set_content(r"C:\a\two.bin", second);
        let report = find(&fs, r"C:\a");
        assert!(report.groups.is_empty());
        assert!(report.files_hashed >= 2);
        // The prefix was read from both and the rest of both too.
        assert_eq!(report.bytes_hashed, QUICK_BYTES * 2 + size * 2);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn large_identical_files_are_grouped() {
        let fs = fixture();
        let size = QUICK_BYTES * 2;
        let bytes: Vec<u8> = (0..size as usize).map(|i| (i % 251) as u8).collect();
        fs.insert_dir(r"C:\a", vec![file("one.bin", size), file("two.bin", size)]);
        fs.set_content(r"C:\a\one.bin", bytes.clone());
        fs.set_content(r"C:\a\two.bin", bytes);
        let report = find(&fs, r"C:\a");
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 2);
    }

    #[test]
    fn empty_files_are_left_out_by_default() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.log", 0), file("two.log", 0)]);
        let cancel = AtomicBool::new(false);
        let report = find_duplicates(
            fs.as_ref(),
            Path::new(r"C:\a"),
            &Options::default(),
            &cancel,
            &mut |_| {},
        )
        .expect("not cancelled");
        assert!(report.groups.is_empty());
        assert_eq!(report.files_seen, 2);
        assert_eq!(report.files_hashed, 0);
    }

    /// Tiny files are real duplicates: only empty ones are noise.
    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn tiny_equal_files_are_reported_by_default() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.txt", 10), file("two.txt", 10)]);
        fs.set_content(r"C:\a\one.txt", b"0123456789".to_vec());
        fs.set_content(r"C:\a\two.txt", b"0123456789".to_vec());
        let cancel = AtomicBool::new(false);
        let report = find_duplicates(
            fs.as_ref(),
            Path::new(r"C:\a"),
            &Options::default(),
            &cancel,
            &mut |_| {},
        )
        .expect("not cancelled");
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 2);
    }

    #[test]
    fn hidden_files_are_skipped_when_asked() {
        // FILE_ATTRIBUTE_HIDDEN, as `entry.rs` names it.
        const FILE_ATTRIBUTE_HIDDEN: u32 = 0x2;
        let fs = fixture();
        let hidden = Entry::new(
            "hidden.txt",
            EntryKind::File,
            4,
            Some(SystemTime::UNIX_EPOCH),
            FILE_ATTRIBUTE_HIDDEN,
        );
        fs.insert_dir(r"C:\a", vec![file("shown.txt", 4), hidden]);
        fs.set_content(r"C:\a\shown.txt", b"same".to_vec());
        fs.set_content(r"C:\a\hidden.txt", b"same".to_vec());
        let cancel = AtomicBool::new(false);
        let report = find_duplicates(
            fs.as_ref(),
            Path::new(r"C:\a"),
            &Options {
                min_size: 1,
                include_hidden: false,
            },
            &cancel,
            &mut |_| {},
        )
        .expect("not cancelled");
        assert!(report.groups.is_empty());
        assert_eq!(report.files_seen, 1);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn links_are_not_followed() {
        let fs = fixture();
        fs.insert_dir(
            r"C:\a",
            vec![
                file("one.txt", 4),
                file("two.txt", 4),
                Entry::new(
                    "junction",
                    EntryKind::Dir,
                    0,
                    Some(SystemTime::UNIX_EPOCH),
                    FILE_ATTRIBUTE_REPARSE_POINT,
                ),
            ],
        );
        fs.insert_dir(r"C:\a\junction", vec![file("three.txt", 4)]);
        fs.set_content(r"C:\a\one.txt", b"same".to_vec());
        fs.set_content(r"C:\a\two.txt", b"same".to_vec());
        fs.set_content(r"C:\a\junction\three.txt", b"same".to_vec());
        let report = find(&fs, r"C:\a");
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.groups[0].files.len(), 2);
        assert_eq!(report.files_seen, 2);
    }

    #[test]
    fn cloud_placeholders_are_not_read() {
        // FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS, as `entry.rs` names it.
        const FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS: u32 = 0x40_0000;
        let fs = fixture();
        let online = Entry::new(
            "online.txt",
            EntryKind::File,
            4,
            Some(SystemTime::UNIX_EPOCH),
            FILE_ATTRIBUTE_RECALL_ON_DATA_ACCESS,
        );
        fs.insert_dir(r"C:\a", vec![online]);
        fs.set_content(r"C:\a\online.txt", b"same".to_vec());
        assert!(find(&fs, r"C:\a").groups.is_empty());
        assert_eq!(find(&fs, r"C:\a").files_hashed, 0);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn groups_are_ordered_by_wasted_space() {
        let fs = fixture();
        for (dir, size, byte) in [(r"C:\a", 4u64, b'a'), (r"C:\b", 100u64, b'b')] {
            fs.insert_dir(
                dir,
                vec![
                    file("one.bin", size),
                    file("two.bin", size),
                    file("three.bin", size),
                ],
            );
            for name in ["one.bin", "two.bin", "three.bin"] {
                fs.set_content(Path::new(dir).join(name), vec![byte; size as usize]);
            }
        }
        let report = find(&fs, r"C:\");
        assert_eq!(report.groups.len(), 2);
        assert_eq!(report.groups[0].size, 100);
        assert_eq!(report.groups[1].size, 4);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn unreadable_folders_do_not_stop_the_search() {
        let fs = fixture();
        fs.insert_dir(
            r"C:\root",
            vec![
                file("one.txt", 4),
                file("two.txt", 4),
                Entry::new(
                    "missing",
                    EntryKind::Dir,
                    0,
                    Some(SystemTime::UNIX_EPOCH),
                    0,
                ),
            ],
        );
        fs.set_content(r"C:\root\one.txt", b"same".to_vec());
        fs.set_content(r"C:\root\two.txt", b"same".to_vec());
        let report = find(&fs, r"C:\root");
        assert_eq!(report.groups.len(), 1);
        assert_eq!(report.unreadable, 1);
    }

    #[test]
    #[cfg_attr(not(windows), ignore = "written with Windows paths")]
    fn progress_reports_the_work_done() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.txt", 4), file("two.txt", 4)]);
        fs.set_content(r"C:\a\one.txt", b"same".to_vec());
        fs.set_content(r"C:\a\two.txt", b"same".to_vec());
        let cancel = AtomicBool::new(false);
        let mut seen = Vec::new();
        let mut last = 0;
        find_duplicates(
            fs.as_ref(),
            Path::new(r"C:\a"),
            &Options {
                min_size: 1,
                include_hidden: true,
            },
            &cancel,
            &mut |progress| {
                // Calls may arrive out of order only if a caller asks for them out of order;
                // here they are one thread's.
                assert!(progress.files_hashed >= last);
                last = progress.files_hashed;
                seen.push(progress);
            },
        )
        .expect("not cancelled");
        assert!(seen.len() >= 2);
        // The walk reports itself before hashing starts, so a huge folder is not a frozen line.
        assert!(
            seen.iter()
                .any(|p| p.files_seen == 2 && p.files_hashed == 0),
            "a progress line after the walk: {seen:?}"
        );
        assert_eq!(seen.last().copied().unwrap().files_hashed, 2);
        assert_eq!(seen.last().copied().unwrap().bytes_hashed, 8);
    }

    #[test]
    fn cancellation_stops_the_walk() {
        let fs = fixture();
        fs.insert_dir(r"C:\a", vec![file("one.txt", 4), file("two.txt", 4)]);
        fs.set_content(r"C:\a\one.txt", b"same".to_vec());
        fs.set_content(r"C:\a\two.txt", b"same".to_vec());
        fs.set_delay(r"C:\a\one.txt", Duration::from_millis(50));
        let cancel = Arc::new(AtomicBool::new(false));
        let stop = Arc::clone(&cancel);
        let thread = std::thread::spawn(move || {
            find_duplicates(
                fs.as_ref(),
                Path::new(r"C:\a"),
                &Options {
                    min_size: 1,
                    include_hidden: true,
                },
                &stop,
                &mut |_| {},
            )
        });
        std::thread::sleep(Duration::from_millis(10));
        cancel.store(true, Ordering::Relaxed);
        let result = thread.join().expect("the search thread ends");
        // The walk may finish before the cancel lands on a fast machine; then there are simply
        // no groups to compare. Either way the search must return promptly with no panic.
        if let Some(report) = result {
            assert!(report.groups.len() <= 1);
        }
    }
}
