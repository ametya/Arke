//! GPUI tests for color tags and their smart folders: the menu marks a row, the row shows its
//! dot, the sidebar grows a smart folder, and its window lists the tagged items.

use std::path::{Path, PathBuf};
use std::sync::Arc;

use gpui::{Modifiers, TestAppContext};
use rust_i18n::t;

use super::screen::{self, Screen};
use super::*;
use crate::settings::SettingsStore;
use crate::tags::TagColor;
use crate::tags_window::TagWindow;

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_tag_menu_marks_the_row_and_adds_a_smart_folder(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t", vec![file("a.txt", 1), file("b.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\t");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\t"));

    right_click(&view, cx, Some(0));
    let labels = menu_labels(&view, cx).expect("the menu opens");
    assert!(
        labels.contains(&format!("{} ›", t!("menu.tag"))),
        "{labels:?}"
    );
    assert!(
        labels.contains(&format!("{} ›", t!("menu.plugins"))),
        "{labels:?}"
    );
    run_command(&view, cx, MenuCommand::SetTag(Some(TagColor::Red)));

    let red = cx.update(|_, cx| {
        SettingsStore::global(cx)
            .read(cx)
            .settings
            .tag_of(Path::new(r"C:\t\a.txt"))
    });
    assert_eq!(red, Some(TagColor::Red));
    // The row carries its dot, and the sidebar its smart folder.
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    assert!(
        cx.debug_bounds(r"tag:C:\t\a.txt").is_some(),
        "the tagged row's dot is drawn"
    );
    let folder = cx
        .debug_bounds("open-tag:red")
        .expect("the smart folder row is drawn");
    // It opens a window of its own for the tagged items.
    cx.simulate_click(folder.center(), Modifiers::none());
    cx.run_until_parked();
    assert_eq!(cx.windows().len(), 2, "the tag window opens");
}

/// The tag and plugins submenus are popup windows that are never activated, so their own UIA
/// tree stays empty. Their rows are told from the window that keeps the menu's keys instead: a
/// screen reader opening the tag submenu hears its colors, and the plugins one its rows.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_tag_and_plugins_submenu_rows_are_told(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t", vec![file("a.txt", 1)]);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\t");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\t"));
    screen::connect(cx);

    right_click(&view, cx, Some(0));
    super::popup_menus::highlight_row(cx, &t!("menu.tag"));
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    let labels = Screen::read(cx).labels("MenuItem");
    for color in TagColor::ALL {
        assert!(
            labels.contains(&color.label()),
            "the tag submenu tells {:?}: {labels:?}",
            color.label()
        );
    }
    assert!(
        labels.contains(&t!("menu.tag_none").to_string()),
        "{labels:?}"
    );
    cx.simulate_keystrokes("escape");

    right_click(&view, cx, Some(0));
    super::popup_menus::highlight_row(cx, &t!("menu.plugins"));
    cx.simulate_keystrokes("right");
    cx.run_until_parked();
    let labels = Screen::read(cx).labels("MenuItem");
    for row in [t!("menu.plugins_folder"), t!("menu.plugins_reload")] {
        assert!(
            labels.contains(&row.to_string()),
            "the plugins submenu tells {row:?}: {labels:?}"
        );
    }
    cx.simulate_keystrokes("escape");
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn google_drive_files_offer_copy_cloud_link(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"G:\My Drive", vec![file("a.txt", 1)]);
    let (view, cx) = setup(cx, fs, Arc::default(), r"G:\My Drive");
    wait_until(cx, &view, "load", loaded(r"G:\My Drive"));
    right_click(&view, cx, Some(0));
    let labels = menu_labels(&view, cx).expect("the menu opens");
    assert!(
        labels.contains(&t!("cloud.copy_link").into_owned()),
        "{labels:?}"
    );
    cx.simulate_keystrokes("escape");
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn plain_files_have_no_copy_cloud_link(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\Work", vec![file("c.txt", 1)]);
    let (view, cx) = setup(cx, fs, Arc::default(), r"C:\Work");
    wait_until(cx, &view, "load", loaded(r"C:\Work"));
    right_click(&view, cx, Some(0));
    let labels = menu_labels(&view, cx).expect("the menu opens");
    assert!(
        !labels.contains(&t!("cloud.copy_link").into_owned()),
        "{labels:?}"
    );
    cx.simulate_keystrokes("escape");
}

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn the_tag_window_lists_the_items_of_its_color(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t", vec![file("a.txt", 1), file("b.txt", 1)]);
    let _ = fs;
    let paths = [PathBuf::from(r"C:\t\a.txt"), PathBuf::from(r"C:\t\b.txt")];
    cx.update(|cx| {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    settings.set_tag(&paths, Some(TagColor::Red));
                },
                cx,
            );
        });
    });
    cx.update(crate::tags_window::bind_keys);
    let shell: Arc<dyn crate::shell::Shell> = Arc::new(FakeShell::default());
    let (_, cx) =
        cx.add_window_view(move |window, cx| TagWindow::new(TagColor::Red, shell, window, cx));
    screen::connect(cx);
    let screen = Screen::read(cx);
    let labels = screen.labels("Label");
    assert!(
        labels.iter().any(|label| label == r"a.txt, C:\t"),
        "{labels:?}"
    );
    assert!(
        labels.iter().any(|label| label == r"b.txt, C:\t"),
        "{labels:?}"
    );
    assert!(cx.debug_bounds("tag-item:0").is_some());
    assert!(cx.debug_bounds("tag-item:1").is_some());
    // Escape closes it.
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}
