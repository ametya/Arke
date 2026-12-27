//! GPUI tests: the sidebar and the Home page.

use super::*;

#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn pin_folders_favorites_and_expand_the_tree(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\p", vec![dir("a"), dir("b"), file("f.txt", 1)]);
    fs.insert_dir(
        r"C:\p\b",
        vec![dir("y"), dir("x"), dir("Z"), file("g.txt", 1)],
    );
    fs.insert_dir(r"C:\p\b\x", vec![dir("deep")]);
    fs.insert_many(r"C:\p\a", 1);
    let (ws, cx) = setup_workspace(cx, fs, r"C:\p");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "load", loaded(r"C:\p"));
    wait_until(cx, &view, "sidebar", |v| !v.places.is_empty());
    let b = PathBuf::from(r"C:\p\b");

    // Folder context menu: add to the sidebar's favorites.
    right_click(&view, cx, Some(1));
    let labels = menu_labels(&view, cx).expect("menu should be open");
    assert!(
        labels.contains(&t!("sidebar.add_favorite").into_owned()),
        "{labels:?}"
    );
    run_command(&view, cx, MenuCommand::TogglePin);
    // One entry: goes to a free tile (one after the default Desktop), not the list.
    assert_eq!(
        labels
            .iter()
            .filter(|l| l.to_lowercase().contains("favorite"))
            .count(),
        1,
        "a single \"Add to favorites\" item: {labels:?}"
    );
    assert_eq!(
        settings(cx).favorites,
        Some(vec![PathBuf::from(r"C:\home\Desktop"), b.clone()])
    );
    assert!(settings(cx).pinned.is_empty());
    // Already a favorite: the menu shows "Remove from favorites", which takes it off the tiles.
    right_click(&view, cx, Some(1));
    let labels = menu_labels(&view, cx).unwrap();
    assert!(
        labels.contains(&t!("sidebar.remove_favorite").into_owned()),
        "{labels:?}"
    );
    run_command(&view, cx, MenuCommand::TogglePin);
    assert_eq!(
        settings(cx).favorites,
        Some(vec![PathBuf::from(r"C:\home\Desktop")])
    );

    // Tree: expanding b lists subfolders (no files) in the background, in case-insensitive natural
    // order. Folders without subfolders are detected up front (no expand chevron).
    // Pinned to the list, b's row has a chevron to click.
    let pin = b.clone();
    cx.update(|_, cx| {
        crate::settings::SettingsStore::global(cx)
            .update(cx, |s, cx| s.update(move |st| st.pinned = vec![pin], cx));
    });
    let chevron: &'static str = format!("fchev-0-{}", b.display()).leak();
    let deadline = Instant::now() + Duration::from_secs(20);
    while cx.debug_bounds(chevron).is_none() {
        assert!(Instant::now() < deadline, "{chevron} never drawn");
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
    click_drawn(cx, chevron);
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if let Some(children) = ws.update(cx, |ws, cx| {
            ws.sidebar().read(cx).tree().children(&b).cloned().flatten()
        }) {
            assert_eq!(*children, [b.join("x"), b.join("y"), b.join("Z")]);
            ws.update(cx, |ws, cx| {
                assert!(
                    !ws.sidebar().read(cx).tree().is_leaf(&b.join("x")),
                    "x has subfolders"
                );
                assert!(ws.sidebar().read(cx).tree().is_leaf(&b.join("y")));
                assert!(ws.sidebar().read(cx).tree().is_leaf(&b.join("Z")));
            });
            break;
        }
        assert!(Instant::now() < deadline, "subfolders not listed");
        std::thread::sleep(Duration::from_millis(5));
    }

    // Entering a folder records it in Recent (for Ctrl+T).
    view.update(cx, |v, cx| {
        v.navigate(PathBuf::from(r"C:\p\a"), NavKind::New, cx);
    });
    wait_until(cx, &view, "load", loaded(r"C:\p\a"));
    assert_eq!(
        session_state(cx).recent.first(),
        Some(&PathBuf::from(r"C:\p\a"))
    );
}

/// Home lists only the ten most recent files, newest first, even if the shell returns more.
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn home_lists_the_ten_most_recent_files(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t", vec![file("a.txt", 1)]);
    let shell = Arc::new(FakeShell::default());
    let now = SystemTime::now();
    *shell.recent.lock() = (0..15)
        .map(|i| crate::home::RecentFile {
            path: PathBuf::from(format!(r"C:\docs\file{i}.txt")),
            used: now - Duration::from_secs(60 * i),
        })
        .collect();
    let (_ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\t");
    // Tall enough that every row is on the page.
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(1600.)));
    screen::connect(cx);
    open_home(cx, false);
    // The recent files as Home lists them, by name ("file0.txt, docs": name, folder).
    let rows = |cx: &mut VisualTestContext| -> Vec<String> {
        screen::Screen::read(cx)
            .in_order()
            .into_iter()
            .filter(|n| n.role() == "Button" && n.element().contains("\"home-recent\""))
            .map(|n| n.label().split(", ").next().unwrap_or_default().to_owned())
            .collect()
    };
    let deadline = Instant::now() + Duration::from_secs(20);
    let listed = loop {
        let listed = rows(cx);
        if !listed.is_empty() {
            break listed;
        }
        assert!(Instant::now() < deadline, "recent files never loaded");
        std::thread::sleep(Duration::from_millis(10));
    };
    assert_eq!(*shell.recent_limit.lock(), Some(crate::home::RECENT_MAX));
    assert_eq!(listed.len(), 10, "{listed:?}");
    assert_eq!(listed[0], "file0.txt");
    assert_eq!(listed[9], "file9.txt");
}

/// Waits until `done` holds, with the UI loop running.
fn wait_parked(
    cx: &mut VisualTestContext,
    what: &str,
    done: &dyn Fn(&mut VisualTestContext) -> bool,
) {
    let deadline = Instant::now() + Duration::from_secs(20);
    loop {
        cx.run_until_parked();
        if done(cx) {
            return;
        }
        assert!(Instant::now() < deadline, "{what}");
        std::thread::sleep(Duration::from_millis(5));
    }
}

/// Another program in front, then Arke again; what that started on threads is done.
fn come_back(cx: &mut VisualTestContext) {
    cx.deactivate_window();
    cx.update(|window, _| window.activate_window());
    cx.run_until_parked();
    std::thread::sleep(Duration::from_millis(100));
    cx.run_until_parked();
}

/// Coming back to Arke reads Windows' recent files again only when they changed (the Recent
/// folder is watched), not at every activation; Quick Access's pins likewise (0.14.2).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "written with Windows paths")]
fn activation_reads_the_recent_items_only_when_they_changed(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\t", vec![file("a.txt", 1)]);
    fs.insert_dir(r"C:\Recent", vec![dir("AutomaticDestinations")]);
    fs.insert_dir(r"C:\Recent\AutomaticDestinations", Vec::new());
    let recent = PathBuf::from(r"C:\Recent");
    let jump_lists = recent.join("AutomaticDestinations");
    let shell = Arc::new(FakeShell::default());
    *shell.recent_items.lock() = Some((
        recent.clone(),
        jump_lists.join("f01b4d95cf55d32a.automaticDestinations-ms"),
    ));
    let (_ws, cx) = setup_workspace_with(cx, Arc::clone(&fs), Arc::clone(&shell), r"C:\t");
    open_home(cx, false);
    let reads = || shell.recent_reads.load(Ordering::Relaxed);
    let pins_unread =
        |cx: &mut VisualTestContext| cx.update(|_, cx| crate::recent_watch::pins_unread(cx));
    // The first activation starts the watch, and reads as before until it is up.
    come_back(cx);
    wait_parked(cx, "watched", &|cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::recent_watch::files_seen(cx).is_some())
            && fs.watcher_count(&jump_lists) == 1
    });
    // The page read before the watch was up: once more.
    come_back(cx);
    let read = reads();

    // Nothing changed: coming back reads nothing.
    come_back(cx);
    come_back(cx);
    assert_eq!(reads(), read, "not read again");

    // Another program used a file: the recent files are read again at the next return.
    fs.emit_changed(&recent, &["report.docx.lnk"]);
    come_back(cx);
    wait_parked(cx, "read again", &|_: &mut VisualTestContext| {
        reads() == read + 1
    });

    // Quick Access's pins: unread only once File Explorer's own jump list changed, not another
    // program's.
    cx.update(|_, cx| crate::recent_watch::pins_reading(cx));
    assert!(!pins_unread(cx));
    fs.emit_changed(&jump_lists, &["9b9cdc69c1c24e2b.automaticDestinations-ms"]);
    cx.run_until_parked();
    assert!(!pins_unread(cx), "another program's jump list");
    fs.emit_changed(&jump_lists, &["f01b4d95cf55d32a.automaticDestinations-ms"]);
    wait_parked(cx, "pins changed", &|cx: &mut VisualTestContext| {
        cx.update(|_, cx| crate::recent_watch::pins_unread(cx))
    });
    assert_eq!(reads(), read + 1, "the recent files didn't change");
}

/// A share opened again moves to the front of Home's network cards (the one used last first),
/// and opening shares writes nothing: neither the settings file nor, until Arke is left, the
/// session's (0.14.2).
#[gpui::test]
#[cfg_attr(not(windows), ignore = "UNC paths")]
fn a_share_opened_again_comes_first_on_home_without_a_write(cx: &mut TestAppContext) {
    let dir = tempfile::tempdir().unwrap();
    let settings = dir.path().join("settings.json");
    let session = crate::session_state::path_beside(&settings);
    let store =
        cx.update(|cx| crate::settings::SettingsStore::reading_slowly(settings.clone(), cx));
    store.update(cx, |s, cx| s.finish_reading(&settings, cx));
    let fs = FakeFs::new();
    for folder in [r"C:\t", r"\\nas\one", r"\\nas\two"] {
        fs.insert_many(folder, 1);
    }
    let (ws, cx) = setup_workspace(cx, fs, r"C:\t");
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    wait_until(cx, &view, "t", loaded(r"C:\t"));
    let shares = |cx: &mut VisualTestContext| session_state(cx).net_places;
    for share in [r"\\nas\one", r"\\nas\two"] {
        view.update(cx, |v, cx| {
            v.navigate(PathBuf::from(share), NavKind::New, cx);
        });
        wait_until(cx, &view, share, loaded(share));
    }
    assert_eq!(
        shares(cx),
        [PathBuf::from(r"\\nas\two"), PathBuf::from(r"\\nas\one")]
    );
    view.update(cx, |v, cx| {
        v.navigate(PathBuf::from(r"\\nas\one"), NavKind::New, cx);
    });
    wait_until(cx, &view, "one again", loaded(r"\\nas\one"));
    assert_eq!(
        shares(cx),
        [PathBuf::from(r"\\nas\one"), PathBuf::from(r"\\nas\two")],
        "opened again: first"
    );

    // Home's cards follow the list.
    cx.simulate_resize(gpui::size(gpui::px(1200.), gpui::px(1600.)));
    screen::connect(cx);
    open_home(cx, false);
    let cards: Vec<String> = screen::Screen::read(cx)
        .in_order()
        .into_iter()
        .filter(|n| n.element().contains("\"home-net\""))
        .map(|n| n.label().to_owned())
        .collect();
    assert_eq!(cards.len(), 2, "{cards:?}");
    assert!(
        cards[0].contains("one") && cards[1].contains("two"),
        "{cards:?}"
    );
    std::thread::sleep(Duration::from_millis(50));
    assert!(!settings.exists(), "no setting changed");
    assert!(!session.exists(), "written when Arke is left, not before");
}

/// #330: a drive plugged in while Arke runs shows in the sidebar of every window right away,
/// not only after a restart, and goes away when pulled out.
#[gpui::test]
fn a_drive_plugged_in_shows_in_the_sidebar(cx: &mut TestAppContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\d", vec![file("a.txt", 1)]);
    let shell = Arc::new(FakeShell::default());
    let (ws, cx) = setup_workspace_with(cx, fs, Arc::clone(&shell), r"C:\d");
    cx.run_until_parked();
    let view = ws.update(cx, |ws, _| ws.active_view().clone());
    let has_usb = |v: &Explorer| v.places.iter().any(|p| p.path == Path::new(r"E:\"));
    assert!(!view.update(cx, |v, _| has_usb(v)));

    shell.extra_places.lock().push(Place {
        label: "USB Drive (E:)".into(),
        path: PathBuf::from(r"E:\"),
        kind: PlaceKind::Drive {
            remote: false,
            space: None,
        },
    });
    cx.cx.update(crate::workspace::reload_places_everywhere);
    wait_until(cx, &view, "the new drive", has_usb);

    shell.extra_places.lock().clear();
    cx.cx.update(crate::workspace::reload_places_everywhere);
    wait_until(cx, &view, "the drive gone", |v| !has_usb(v));
}
