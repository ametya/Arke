//! Tests of following the change journal, across restarts and gaps.

use super::*;
use crate::index_service::journal::gap_wait;

#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn journal_catches_up_on_changes_made_while_closed() {
    let (_, cache, _tmp) = temp_cache("catchup");
    let me = Path::new(r"C:\Users\me");
    let fs = FakeFs::new();
    fs.insert_dir(
        me,
        vec![Entry::new("report.docx", EntryKind::File, 1, None, 0)],
    );
    let journal = FakeJournal::new(7);
    {
        let svc = IndexService::start(
            Arc::clone(&fs) as Arc<dyn Fs>,
            journal_opts(&cache, &journal),
            || {},
        );
        wait("first build", || ready(&svc));
        wait("journal caught up", || svc.status().live);
        assert_eq!(fs.watcher_count(Path::new(r"C:\")), 0, "journal, no watch");
    }
    // While Arke is closed: add one, delete one, move a folder in.
    fs.add_file(me, "new-report.md", 1);
    journal.push(me.join("new-report.md"), false);
    fs.remove(me, "report.docx");
    journal.push(me.join("report.docx"), false);
    fs.insert_dir(
        me.join("moved"),
        vec![Entry::new("inner-report.txt", EntryKind::File, 1, None, 0)],
    );
    journal.push(me.join("moved"), true);

    let calls = fs.read_dir_calls();
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("offline changes replayed", || {
        let f = found(&svc, "report");
        f.iter().any(|p| p.ends_with("new-report.md"))
            && f.iter().any(|p| p.ends_with("inner-report.txt"))
            && !f.iter().any(|p| p.ends_with("report.docx"))
    });
    assert!(svc.status().live);
    assert_eq!(
        fs.read_dir_calls() - calls,
        1,
        "only the moved-in folder was listed, no rewalk"
    );

    // While running: the journal delivers live.
    fs.add_file(me, "live-report.txt", 1);
    journal.push(me.join("live-report.txt"), false);
    wait("live change", || found(&svc, "live-report").len() == 1);
    drop(svc);
}

#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn journal_gaps_trigger_a_rebuild() {
    let (_, cache, _tmp) = temp_cache("gap");
    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\a",
        vec![Entry::new("old-report.txt", EntryKind::File, 1, None, 0)],
    );
    let journal = FakeJournal::new(1);
    {
        let svc = IndexService::start(
            Arc::clone(&fs) as Arc<dyn Fs>,
            journal_opts(&cache, &journal),
            || {},
        );
        wait("first build", || ready(&svc));
    }
    // Journal recreated while closed (new ID): saved position doesn't connect, so rebuild.
    journal.recreate(2);
    fs.add_file(Path::new(r"C:\a"), "unlogged-report.txt", 1);
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("found after rebuild", || found(&svc, "unlogged").len() == 1);
    wait("following new journal", || svc.status().live);

    // Journal cleared while running: rebuild too.
    let calls = journal.follow_calls();
    fs.add_file(Path::new(r"C:\a"), "second-report.txt", 1);
    journal.recreate(3);
    wait("second rebuild", || found(&svc, "second-report").len() == 1);
    wait("journal refollowed", || journal.follow_calls() > calls);
    drop(svc);
}

/// #343: the index service going away (stopped, updated) isn't a journal gap. Following
/// starts again from the last position, which still gets the changes made meanwhile, and
/// nothing is walked again.
#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_service_going_away_is_followed_again_not_rebuilt() {
    let (_, cache, _tmp) = temp_cache("refollow");
    let fs = FakeFs::new();
    let a = Path::new(r"C:\a");
    fs.insert_dir(
        a,
        vec![Entry::new("old-report.txt", EntryKind::File, 1, None, 0)],
    );
    let journal = FakeJournal::new(1);
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("first build", || ready(&svc) && svc.status().live);
    let walked = fs.read_dir_calls();
    let calls = journal.follow_calls();
    let rebuilds = svc.rebuilds();

    journal.disconnect();
    // Changed while the service is away: still in the journal.
    fs.add_file(a, "meanwhile-report.txt", 1);
    journal.push(a.join("meanwhile-report.txt"), false);
    wait("followed again", || journal.follow_calls() > calls);
    wait("the change made meanwhile", || {
        found(&svc, "meanwhile-report").len() == 1
    });
    wait("live again", || svc.status().live);
    assert_eq!(fs.read_dir_calls(), walked, "nothing walked again");
    assert_eq!(svc.rebuilds(), rebuilds, "no rebuild");
    drop(svc);
}

/// Journal gaps that keep coming back wait longer each time, up to a limit.
#[test]
fn repeated_journal_gaps_wait_longer() {
    assert_eq!(gap_wait(0), GAP_FIRST_DELAY);
    assert_eq!(gap_wait(1), GAP_BACKOFF);
    assert_eq!(gap_wait(2), GAP_BACKOFF * 2);
    assert_eq!(gap_wait(3), GAP_BACKOFF * 4);
    assert_eq!(gap_wait(50), GAP_BACKOFF_MAX);
}

/// A folder made since the build lives only in the overlay: excluded then, what it holds is taken
/// out all the same, without a rebuild, and the folder itself is still found.
#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_folder_made_since_the_build_is_left_out_when_excluded() {
    let (_, cache, _tmp) = temp_cache("exclude-new");
    let fs = FakeFs::new();
    fs.insert_many(Path::new(r"C:\data\old"), 3);
    let journal = FakeJournal::new(4);
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("first build", || ready(&svc) && svc.status().live);
    let built = svc.rebuilds();

    let later = Path::new(r"C:\data\later");
    fs.insert_dir(
        later,
        vec![Entry::new("late-report.txt", EntryKind::File, 1, None, 0)],
    );
    journal.push(later, true);
    journal.push(later.join("late-report.txt"), false);
    wait("recorded", || found(&svc, "late-report").len() == 1);

    svc.set_excluded(vec![later.to_path_buf()]);
    wait("left out", || found(&svc, "late-report").is_empty());
    assert_eq!(
        found(&svc, "later"),
        [r"C:\data\later"],
        "the folder itself stays"
    );
    assert_eq!(svc.rebuilds(), built, "no rebuild");
    drop(svc);
}

/// A service slow to answer (one asked again in an older version) while the start resumes a
/// saved index and its log: an exclusion set meanwhile is brought in line once the start is
/// done, changes are followed, and the index doesn't stay "updating".
#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn an_exclusion_set_while_the_start_waits_for_the_service_is_aligned() {
    let (_, cache, _tmp) = temp_cache("slow-service");
    let fs = FakeFs::new();
    let hot = Path::new(r"C:\data\hot");
    let keep = Path::new(r"C:\keep");
    fs.insert_dir(
        hot,
        vec![Entry::new("hot-report.txt", EntryKind::File, 1, None, 0)],
    );
    fs.insert_dir(
        keep,
        vec![Entry::new("keep-report.txt", EntryKind::File, 1, None, 0)],
    );
    let journal = FakeJournal::new(6);
    {
        let svc = IndexService::start(
            Arc::clone(&fs) as Arc<dyn Fs>,
            journal_opts(&cache, &journal),
            || {},
        );
        wait("first build", || ready(&svc) && svc.status().live);
        // A change, so there is a log of changes to resume with.
        fs.add_file(keep, "logged-report.txt", 1);
        journal.push(keep.join("logged-report.txt"), false);
        wait("the change", || found(&svc, "logged-report").len() == 1);
        svc.save_changes();
    }
    journal.hold_cursor();
    let asked = journal.cursor_calls();
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("the start asks the service", || {
        journal.cursor_calls() > asked
    });
    assert!(svc.status().scanning.is_some(), "held while it waits");
    svc.set_excluded(vec![hot.to_path_buf()]);
    journal.release_cursor();
    wait("following", || svc.status().live);
    wait("the exclusion brought in line", || {
        found(&svc, "hot-report").is_empty()
    });
    wait("not updating", || svc.status().scanning.is_none());
    assert_eq!(found(&svc, "logged-report"), [r"C:\keep\logged-report.txt"]);
    assert_eq!(svc.rebuilds(), 0, "resumed, not rebuilt");
    fs.add_file(keep, "live-report.txt", 1);
    journal.push(keep.join("live-report.txt"), false);
    wait("a change now", || found(&svc, "live-report").len() == 1);
    drop(svc);
}

/// A folder the index doesn't go into (hidden and system) inside a folder that moves: the folders
/// left out are known by where they are now, so a folder of that name made again where the old
/// one was has its changes kept.
#[test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_folder_left_out_moves_along_with_its_folder() {
    let (_, cache, _tmp) = temp_cache("rename-pruned");
    let fs = FakeFs::new();
    let big = Path::new(r"C:\data\big");
    fs.insert_dir(
        big,
        vec![
            Entry::new("sys", EntryKind::Dir, 0, None, 0x2 | 0x4),
            Entry::new("big-report.txt", EntryKind::File, 1, None, 0),
        ],
    );
    fs.insert_dir(
        big.join("sys"),
        vec![Entry::new("inner.txt", EntryKind::File, 1, None, 0)],
    );
    let journal = FakeJournal::new(5);
    let svc = IndexService::start(
        Arc::clone(&fs) as Arc<dyn Fs>,
        journal_opts(&cache, &journal),
        || {},
    );
    wait("first build", || ready(&svc) && svc.status().live);
    let moved = Path::new(r"C:\data\moved");
    fs.remove_dir(big);
    fs.insert_dir(
        moved,
        vec![
            Entry::new("sys", EntryKind::Dir, 0, None, 0x2 | 0x4),
            Entry::new("big-report.txt", EntryKind::File, 1, None, 0),
        ],
    );
    fs.insert_dir(
        moved.join("sys"),
        vec![Entry::new("inner.txt", EntryKind::File, 1, None, 0)],
    );
    journal.push(big, false);
    journal.push(moved, true);
    wait("moved", || {
        found(&svc, "big-report") == [r"C:\data\moved\big-report.txt"]
    });
    // Inside the hidden system folder where it moved: still left out, not recorded.
    let recorded = svc.shared.delta.read().as_ref().map_or(0, |d| d.len());
    fs.add_file(&moved.join("sys"), "late-inside.txt", 1);
    journal.push(moved.join(r"sys\late-inside.txt"), false);
    fs.add_file(Path::new(r"C:\data"), "plain.txt", 1);
    journal.push(Path::new(r"C:\data\plain.txt"), false);
    wait("a change beside it", || found(&svc, "plain").len() == 1);
    assert_eq!(
        svc.shared.delta.read().as_ref().map_or(0, |d| d.len()),
        recorded + 1,
        "nothing of the hidden system folder recorded"
    );
    // A plain folder where the one left out was.
    fs.insert_dir(
        big.join("sys"),
        vec![Entry::new("later-report.txt", EntryKind::File, 1, None, 0)],
    );
    journal.push(big, false);
    journal.push(big.join("sys"), false);
    journal.push(big.join(r"sys\later-report.txt"), false);
    wait("kept where the old one was", || {
        found(&svc, "later-report") == [r"C:\data\big\sys\later-report.txt"]
    });
    drop(svc);
}
