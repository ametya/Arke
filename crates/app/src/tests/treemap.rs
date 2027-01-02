//! GPUI test for the Treemap window (`treemap.rs`): it walks a folder, draws proportional tiles
//! and drills into a folder, read the way a screen reader reads it.

use std::path::PathBuf;
use std::sync::Arc;

use arke_core::fs::Fs;
use gpui::{TestAppContext, VisualTestContext};

use super::screen::{self, Screen};
use super::*;
use crate::treemap::TreemapWindow;

fn status(cx: &mut VisualTestContext) -> String {
    Screen::read(cx)
        .with_role("Status")
        .map(|node| node.label().to_owned())
        .collect::<Vec<_>>()
        .join(" ")
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn a_screen_reader_reads_the_tiles(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::explorer::bind_keys);
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t\sub", vec![file("deep.bin", 3000)]);
    fs.insert_dir(r"C:\t", vec![file("a.bin", 1000), file("b.bin", 1000)]);
    let fs: Arc<dyn Fs> = Arc::clone(&fs) as Arc<dyn Fs>;
    let (_view, cx) = cx.add_window_view(move |window, cx| {
        TreemapWindow::new(fs, PathBuf::from(r"C:\t"), window, cx)
    });
    screen::connect(cx);
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        if cx.debug_bounds("treemap-tile:0").is_some() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the treemap did not draw: {}",
            status(cx)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let screen = Screen::read(cx);
    let folders = screen.labels("Button");
    assert!(
        folders.iter().any(|label| label.starts_with("sub, ")),
        "{folders:?}"
    );
    let files = screen.labels("Label");
    assert!(
        files.iter().any(|label| label.starts_with("a.bin, ")),
        "{files:?}"
    );
    assert!(
        files.iter().any(|label| label.starts_with("b.bin, ")),
        "{files:?}"
    );
    // The whole tree is drawn at once: the folder's contents are inside its tile.
    assert!(
        files.iter().any(|label| label.starts_with("deep.bin, ")),
        "{files:?}"
    );
    assert!(status(cx).contains("3 files"), "{}", status(cx));

    // The biggest tile is the folder; a click drills into it.
    let tile = cx.debug_bounds("treemap-tile:0").expect("a tile");
    cx.simulate_click(tile.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        let said = status(cx);
        if said.contains("1 files") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the treemap did not drill in: {said}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let files = Screen::read(cx).labels("Label");
    assert!(
        files.iter().any(|label| label.starts_with("deep.bin, ")),
        "{files:?}"
    );

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

/// Folders inside folders are drawn and clickable in place, at the root view.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn nested_folders_are_drawn_and_clickable(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::explorer::bind_keys);
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t\sub\inner", vec![file("leaf.bin", 4000)]);
    fs.insert_dir(r"C:\t\sub", vec![dir("inner")]);
    fs.insert_dir(r"C:\t", vec![dir("sub"), file("top.bin", 1000)]);
    let fs: Arc<dyn Fs> = Arc::clone(&fs) as Arc<dyn Fs>;
    let (_view, cx) = cx.add_window_view(move |window, cx| {
        TreemapWindow::new(fs, PathBuf::from(r"C:\t"), window, cx)
    });
    screen::connect(cx);
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
        if cx.debug_bounds("treemap-tile:0-0").is_some() {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the nested folder did not draw: {}",
            status(cx)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let screen = Screen::read(cx);
    let folders = screen.labels("Button");
    assert!(
        folders.iter().any(|label| label.starts_with("inner, ")),
        "{folders:?}"
    );
    let files = screen.labels("Label");
    assert!(
        files.iter().any(|label| label.starts_with("leaf.bin, ")),
        "{files:?}"
    );
    assert!(
        files.iter().any(|label| label.starts_with("top.bin, ")),
        "{files:?}"
    );

    let nested = cx.debug_bounds("treemap-tile:0-0").expect("nested tile");
    cx.simulate_click(nested.center(), gpui::Modifiers::none());
    cx.run_until_parked();
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        if status(cx).contains("1 files") {
            break;
        }
        assert!(
            Instant::now() < deadline,
            "the nested folder did not drill in: {}",
            status(cx)
        );
        std::thread::sleep(Duration::from_millis(5));
    }
    let files = Screen::read(cx).labels("Label");
    assert!(
        files.iter().any(|label| label.starts_with("leaf.bin, ")),
        "{files:?}"
    );

    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}
