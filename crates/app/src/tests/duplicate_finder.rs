//! GPUI test for the Find duplicates window (`duplicate_finder.rs`): it searches the folder in
//! the background, groups the copies and draws them, read the way a screen reader reads it.

use std::path::PathBuf;
use std::sync::Arc;

use arke_core::fs::Fs;
use gpui::{TestAppContext, VisualTestContext};
use rust_i18n::t;

use super::screen::{self, Screen};
use super::*;
use crate::duplicate_finder::DuplicatesWindow;

/// What the window's status line says, as a screen reader reads it.
fn status(cx: &mut VisualTestContext) -> String {
    Screen::read(cx)
        .with_role("Status")
        .map(|node| node.label().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn identical_files_are_grouped_and_listed(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::explorer::bind_keys);
    let fs = FakeFs::new();
    fs.insert_dir(
        r"C:\d",
        vec![
            file("a.bin", 4096),
            file("b.bin", 4096),
            file("c.bin", 4096),
        ],
    );
    fs.set_content(r"C:\d\a.bin", vec![7u8; 4096]);
    fs.set_content(r"C:\d\b.bin", vec![7u8; 4096]);
    fs.set_content(r"C:\d\c.bin", vec![8u8; 4096]);
    let fs: Arc<dyn Fs> = Arc::clone(&fs) as Arc<dyn Fs>;
    let (_view, cx) = cx.add_window_view(move |window, cx| {
        DuplicatesWindow::new(fs, PathBuf::from(r"C:\d"), window, cx)
    });
    screen::connect(cx);
    let deadline = Instant::now() + Duration::from_secs(20);
    let found = loop {
        let said = status(cx);
        if said.contains("1 duplicate group") {
            break said;
        }
        assert!(
            Instant::now() < deadline,
            "the search did not finish: {said}"
        );
        std::thread::sleep(Duration::from_millis(5));
    };
    assert!(found.contains("2 files"), "{found}");
    // The group's header and both copies are in the window, with their names and folders.
    let screen = Screen::read(cx);
    let labels = screen.labels("Label");
    assert!(
        labels.iter().any(|label| label.starts_with("2 copies")),
        "{labels:?}"
    );
    for text in [r"a.bin, C:\d", r"b.bin, C:\d"] {
        assert!(
            labels.iter().any(|label| label == text),
            "{text:?} in {labels:?}"
        );
    }
    assert!(
        !labels.iter().any(|label| label.starts_with("c.bin")),
        "the file with other bytes is not a copy: {labels:?}"
    );
    // The lines saying what the search does not do are read too, not just drawn.
    for note in [
        t!("dupes.empty_skipped").into_owned(),
        t!("dupes.read_only").into_owned(),
    ] {
        assert!(
            labels.iter().any(|label| label == &note),
            "the note {note:?} is read: {labels:?}"
        );
    }
    assert!(
        cx.debug_bounds("dupes-group:0").is_some(),
        "the group should be drawn"
    );
    assert!(
        cx.debug_bounds("dupes-file:0:0").is_some(),
        "its first copy should be drawn"
    );
    // Escape closes the window once the search is over.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty(), "Escape should close the window");
}

/// A 52-byte file repeated in two folders is a duplicate like any other: only empty files are
/// left out now (`dupes::DEFAULT_MIN_SIZE`).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn tiny_files_are_reported(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::explorer::bind_keys);
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\d", vec![file("one.txt", 52), file("two.txt", 52)]);
    fs.set_content(r"C:\d\one.txt", vec![b'x'; 52]);
    fs.set_content(r"C:\d\two.txt", vec![b'x'; 52]);
    let fs: Arc<dyn Fs> = Arc::clone(&fs) as Arc<dyn Fs>;
    let (_view, cx) = cx.add_window_view(move |window, cx| {
        DuplicatesWindow::new(fs, PathBuf::from(r"C:\d"), window, cx)
    });
    screen::connect(cx);
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let said = status(cx);
        if said.contains("1 duplicate group") {
            assert!(said.contains("2 files"), "{said}");
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the tiny duplicates were not found: {said}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let labels = Screen::read(cx).labels("Label");
    for text in [r"one.txt, C:\d", r"two.txt, C:\d"] {
        assert!(
            labels.iter().any(|label| label == text),
            "{text:?} in {labels:?}"
        );
    }
}
