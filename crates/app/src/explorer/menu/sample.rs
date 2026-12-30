//! Sample menus for Settings › Context menu › Customize menu order: each kind of right click,
//! built with the same entries, labels and order/hidden rules as the real menu, without touching
//! the file system.

use std::borrow::Cow;

use gpui::SharedString;
use rust_i18n::t;

use super::build::{archive_menu, hide_entries, order_slot, remote_menu};
use super::{MenuCommand as C, MenuEntry, action, decorate, item, lab, placeholder};
use crate::assets::Icon;
use crate::menu_order::{self, Slot};
use crate::settings::Settings;

/// The kinds of menu Settings shows the order for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum MenuKind {
    File,
    Folder,
    Background,
    Several,
    Archive,
    Remote,
    Search,
    Sidebar,
}

impl MenuKind {
    pub(crate) const ALL: [Self; 8] = [
        Self::File,
        Self::Folder,
        Self::Background,
        Self::Several,
        Self::Archive,
        Self::Remote,
        Self::Search,
        Self::Sidebar,
    ];

    /// The kind's name in the menu kind picker.
    pub(crate) fn label(self) -> Cow<'static, str> {
        match self {
            Self::File => t!("menuorder.kind_file"),
            Self::Folder => t!("menuorder.kind_folder"),
            Self::Background => t!("menuorder.kind_background"),
            Self::Several => t!("menuorder.kind_several"),
            Self::Archive => t!("menuorder.kind_archive"),
            Self::Remote => t!("menuorder.kind_remote"),
            Self::Search => t!("menuorder.kind_search"),
            Self::Sidebar => t!("menuorder.kind_sidebar"),
        }
    }
}

/// What a row of a sample menu is to the menu order editor.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum RowKind {
    /// One of the order's keys; it can be dragged, moved by keyboard, and hidden.
    Key(&'static str),
    /// No key of its own: stays with the row before it.
    Follow,
    /// A separator line.
    Line,
    /// A pinned Windows command, shown above "More options"; not part of the order or tray.
    Pinned,
}

/// One row of a sample menu.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct SampleRow {
    pub(crate) kind: RowKind,
    pub(crate) label: SharedString,
    pub(crate) icon: Option<Icon>,
    pub(crate) shortcut: Option<&'static str>,
}

/// The rows of menu `kind` as it opens with `settings` (order and hidden entries applied), with
/// pinned Windows commands shown above "More options".
pub(crate) fn rows(kind: MenuKind, settings: &Settings) -> Vec<SampleRow> {
    let mut entries = match kind {
        MenuKind::File => file(),
        MenuKind::Folder => folder(),
        MenuKind::Background => background(),
        MenuKind::Several => several(),
        MenuKind::Archive => {
            let mut entries = vec![
                item(t!("menu.extract_here"), None, C::ExtractHere),
                MenuEntry::Separator,
            ];
            entries.extend(archive_menu(file(), false));
            entries
        }
        MenuKind::Remote => remote_menu(file()),
        MenuKind::Search => search(),
        MenuKind::Sidebar => sidebar(),
    };
    decorate(&mut entries);
    if let Some(ranks) = menu_order::ranks(&settings.menu_order) {
        entries = menu_order::arrange(entries, ranks, order_slot, || MenuEntry::Separator);
    }
    let entries = hide_entries(entries, &settings.menu_hidden);
    let mut out = Vec::new();
    for entry in entries {
        match entry {
            MenuEntry::Separator => out.push(SampleRow {
                kind: RowKind::Line,
                label: SharedString::default(),
                icon: None,
                shortcut: None,
            }),
            MenuEntry::Actions(items) => {
                let label = items
                    .iter()
                    .map(|item| item.label.to_string())
                    .collect::<Vec<_>>()
                    .join(" / ");
                out.push(SampleRow {
                    kind: RowKind::Follow,
                    label: label.into(),
                    icon: None,
                    shortcut: None,
                });
            }
            MenuEntry::Item(item) => {
                let slot = order_slot(&MenuEntry::Item(item.clone()));
                out.push(SampleRow {
                    kind: row_kind(slot),
                    label: item.label,
                    icon: item.glyph,
                    shortcut: item.shortcut,
                });
            }
            MenuEntry::Submenu {
                label,
                glyph,
                shell,
                key,
                ..
            } => {
                let slot = if shell {
                    Slot::Key("more_options")
                } else if let Some(key) = key {
                    Slot::Key(key)
                } else {
                    Slot::Follow
                };
                out.push(SampleRow {
                    kind: row_kind(slot),
                    label,
                    icon: glyph,
                    shortcut: None,
                });
            }
        }
    }
    if !settings.menu_pinned.is_empty()
        && let Some(at) = out
            .iter()
            .position(|row| row.kind == RowKind::Key("more_options"))
    {
        let pinned = settings.menu_pinned.iter().map(|key| SampleRow {
            kind: RowKind::Pinned,
            label: key.clone().into(),
            icon: Some(Icon::Pin),
            shortcut: None,
        });
        out.splice(at..at, pinned);
    }
    out
}

fn row_kind(slot: Slot) -> RowKind {
    match slot {
        Slot::Key(key) => RowKind::Key(key),
        Slot::Follow | Slot::Last => RowKind::Follow,
        Slot::Separator => RowKind::Line,
    }
}

fn submenu(
    label: impl Into<SharedString>,
    glyph: Option<Icon>,
    key: Option<&'static str>,
    children: Vec<MenuEntry>,
) -> MenuEntry {
    MenuEntry::Submenu {
        label: label.into(),
        access: None,
        enabled: true,
        icon: None,
        glyph,
        children,
        shell: false,
        lazy: None,
        key,
        pin: None,
    }
}

fn more_options() -> MenuEntry {
    MenuEntry::Submenu {
        label: t!("menu.more_options").into_owned().into(),
        access: None,
        enabled: true,
        icon: None,
        glyph: None,
        children: vec![placeholder(t!("menu.loading"))],
        shell: true,
        lazy: None,
        key: None,
        pin: None,
    }
}

fn new_submenu() -> MenuEntry {
    submenu(
        t!("menu.new"),
        Some(Icon::Plus),
        Some("new"),
        vec![
            item(lab("new_file", t!("menu.new_file_in")), None, C::NewFileIn),
            item(
                lab("new_folder_in", t!("menu.new_folder_in")),
                None,
                C::NewFolderIn,
            ),
        ],
    )
}

fn view_submenu() -> MenuEntry {
    submenu(
        t!("menu.view"),
        Some(Icon::ViewList),
        Some("view"),
        vec![
            item(
                lab("view_details", t!("menu.view_details")),
                None,
                C::ViewDetails,
            ),
            item(lab("view_icons", t!("view.icons")), None, C::ViewIcons),
            item(
                lab("view_columns", t!("settings.view_columns")),
                None,
                C::ViewColumns,
            ),
            item(lab("view_photos", t!("view.photos")), None, C::ViewPhotos),
        ],
    )
}

fn plugins_submenu() -> MenuEntry {
    submenu(
        t!("menu.plugins"),
        Some(Icon::Bolt),
        None,
        vec![
            item(t!("menu.plugins_folder"), None, C::OpenPluginsFolder),
            item(t!("menu.plugins_reload"), None, C::RefreshPlugins),
        ],
    )
}

fn tag_submenu() -> MenuEntry {
    let mut children: Vec<MenuEntry> = crate::tags::TagColor::ALL
        .into_iter()
        .map(|color| item(color.label(), None, C::SetTag(Some(color))))
        .collect();
    children.push(MenuEntry::Separator);
    children.push(item(t!("menu.tag_none"), None, C::SetTag(None)));
    submenu(t!("menu.tag"), Some(Icon::Tag), None, children)
}

fn actions(include_new_folder: bool) -> MenuEntry {
    let mut items = Vec::new();
    if include_new_folder {
        items.push(action(
            lab("new_folder", t!("menu.new_folder")),
            C::NewFolderIn,
            true,
        ));
    }
    items.extend([
        action(lab("cut", t!("menu.cut")), C::Cut, true),
        action(lab("copy", t!("menu.copy")), C::Copy, true),
        action(lab("rename", t!("menu.rename")), C::Rename, true),
        action(lab("delete", t!("menu.delete")), C::Delete, true),
    ]);
    MenuEntry::Actions(items)
}

fn reveal_label() -> Cow<'static, str> {
    super::reveal_in_file_manager_label()
}

fn common_tail(include_relative: bool) -> Vec<MenuEntry> {
    let mut entries = vec![
        item(
            lab("shelf", t!("menu.add_to_shelf")),
            Some("Ctrl+Shift+A"),
            C::AddToShelf,
        ),
        item(t!("menu.keep_on_device"), None, C::KeepOnDevice),
        item(lab("copy_path", t!("menu.copy_path")), None, C::CopyPath),
    ];
    if include_relative {
        entries.push(item(
            lab("copy_rel", t!("menu.copy_relative_path")),
            None,
            C::CopyRelativePath,
        ));
    }
    entries.extend([
        tag_submenu(),
        plugins_submenu(),
        item(t!("cloud.copy_link"), None, C::CopyCloudLink),
        item(lab("reveal", reveal_label()), None, C::RevealInExplorer),
        item(
            lab("props", t!("menu.properties")),
            Some("Alt+Enter"),
            C::Properties,
        ),
        MenuEntry::Separator,
        more_options(),
    ]);
    entries
}

fn file() -> Vec<MenuEntry> {
    let mut entries = vec![
        item(lab("open", t!("menu.open")), Some("Enter"), C::Open),
        item(lab("cut", t!("menu.cut")), None, C::Cut),
        item(lab("copy", t!("menu.copy")), None, C::Copy),
        item(lab("rename", t!("menu.rename")), None, C::Rename),
        item(lab("delete", t!("menu.delete")), None, C::Delete),
        MenuEntry::Separator,
        item(
            lab("compress", t!("menu.compress", name = "….zip")),
            None,
            C::Compress,
        ),
        item(
            lab("move_new", t!("menu.move_to_new_folder")),
            None,
            C::MoveToNewFolder,
        ),
        MenuEntry::Separator,
    ];
    entries.extend(common_tail(true));
    entries.push(item(t!("menu.open_with_menu"), None, C::OpenWith(0)));
    entries.push(MenuEntry::Separator);
    entries.push(actions(false));
    entries
}

fn folder() -> Vec<MenuEntry> {
    let mut entries = vec![
        item(lab("open", t!("menu.open")), Some("Enter"), C::Open),
        item(
            lab("open_tab", t!("menu.open_in_new_tab")),
            Some("Ctrl+Enter"),
            C::OpenInNewTab,
        ),
        MenuEntry::Separator,
        new_submenu(),
        item(
            lab("search_folder", t!("menu.search_in_folder")),
            None,
            C::SearchInFolder,
        ),
        item(t!("menu.find_duplicates"), None, C::FindDuplicates),
        item(t!("menu.treemap"), None, C::Treemap),
        MenuEntry::Separator,
        item(lab("pin", t!("sidebar.add_favorite")), None, C::TogglePin),
        item(
            lab("terminal", t!("menu.open_terminal")),
            None,
            C::OpenTerminal,
        ),
        MenuEntry::Separator,
        item(
            lab("compress", t!("menu.compress", name = "….zip")),
            None,
            C::Compress,
        ),
        item(
            lab("move_new", t!("menu.move_to_new_folder")),
            None,
            C::MoveToNewFolder,
        ),
        MenuEntry::Separator,
        item(
            lab("new_window", t!("menu.open_new_window")),
            None,
            C::OpenInNewWindow,
        ),
        item(t!("menu.open_with_menu"), None, C::OpenWith(0)),
    ];
    entries.extend(common_tail(true));
    entries.push(MenuEntry::Separator);
    entries.push(actions(true));
    entries
}

fn background() -> Vec<MenuEntry> {
    let entries = vec![
        new_submenu(),
        item(lab("paste", t!("menu.paste")), Some("Ctrl+V"), C::Paste),
        item(lab("undo", t!("menu.undo")), Some("Ctrl+Z"), C::Undo),
        MenuEntry::Separator,
        view_submenu(),
        item(lab("refresh", t!("menu.refresh")), Some("F5"), C::Refresh),
        MenuEntry::Separator,
        item(lab("copy_path", t!("menu.copy_path")), None, C::CopyPath),
        item(lab("reveal", reveal_label()), None, C::RevealInExplorer),
        item(
            lab("terminal", t!("menu.open_terminal")),
            None,
            C::OpenTerminal,
        ),
        item(t!("menu.find_duplicates"), None, C::FindDuplicates),
        item(t!("menu.treemap"), None, C::Treemap),
        plugins_submenu(),
        MenuEntry::Separator,
        item(t!("menu.set_background"), None, C::SetBackground),
        item(t!("menu.import_settings"), None, C::ImportSettings),
        item(lab("pin", t!("sidebar.add_favorite")), None, C::TogglePin),
        item(
            lab("props", t!("menu.properties")),
            Some("Alt+Enter"),
            C::Properties,
        ),
        MenuEntry::Separator,
        more_options(),
    ];
    entries
}

fn several() -> Vec<MenuEntry> {
    let mut entries = vec![
        item(lab("open", t!("menu.open")), Some("Enter"), C::Open),
        item(lab("cut", t!("menu.cut")), None, C::Cut),
        item(lab("copy", t!("menu.copy")), None, C::Copy),
        item(lab("rename", t!("menu.rename")), None, C::Rename),
        item(lab("delete", t!("menu.delete")), None, C::Delete),
        MenuEntry::Separator,
        item(
            lab("compress", t!("menu.compress", name = "….zip")),
            None,
            C::Compress,
        ),
        item(
            lab("move_new", t!("menu.move_to_new_folder")),
            None,
            C::MoveToNewFolder,
        ),
        MenuEntry::Separator,
    ];
    entries.extend(common_tail(true));
    entries.push(MenuEntry::Separator);
    entries.push(actions(false));
    entries
}

fn search() -> Vec<MenuEntry> {
    let mut entries = vec![
        item(lab("open", t!("menu.open")), Some("Enter"), C::Open),
        item(t!("menu.open_file_location"), None, C::OpenHitLocation),
        item(
            t!("menu.open_file_location_new_tab"),
            None,
            C::OpenHitLocationInNewTab,
        ),
        MenuEntry::Separator,
        item(lab("cut", t!("menu.cut")), None, C::Cut),
        item(lab("copy", t!("menu.copy")), None, C::Copy),
        item(lab("delete", t!("menu.delete")), None, C::Delete),
        MenuEntry::Separator,
    ];
    entries.extend(common_tail(false));
    entries.push(MenuEntry::Separator);
    entries.push(actions(false));
    entries
}

fn sidebar() -> Vec<MenuEntry> {
    vec![
        item(
            lab("side_open_tab", t!("sidebar.open_in_new_tab")),
            None,
            C::OpenInNewTab,
        ),
        item(
            lab("side_pin", t!("sidebar.add_favorite")),
            None,
            C::TogglePin,
        ),
        item(lab("side_rename", t!("menu.rename")), None, C::Rename),
        item(
            lab("side_terminal", t!("menu.open_terminal")),
            None,
            C::OpenTerminal,
        ),
        item(
            lab("side_reveal", reveal_label()),
            None,
            C::RevealInExplorer,
        ),
        item(
            lab("side_copy_path", t!("menu.copy_path")),
            None,
            C::CopyPath,
        ),
        item(
            lab("side_props", t!("menu.properties")),
            None,
            C::Properties,
        ),
    ]
}

#[cfg(test)]
mod tests {
    use super::*;

    fn labels(rows: &[SampleRow]) -> Vec<String> {
        rows.iter().map(|row| row.label.to_string()).collect()
    }

    fn first(key: &str) -> Vec<String> {
        let at = menu_order::DEFAULT.iter().position(|k| *k == key).unwrap();
        menu_order::moved(&menu_order::DEFAULT, at, 0)
            .into_iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn every_kind_has_its_fork_rows() {
        let s = Settings::default();
        let file = rows(MenuKind::File, &s);
        let names = labels(&file);
        assert!(names.iter().any(|l| l == &*t!("menu.open")));
        assert!(names.iter().any(|l| l == &*t!("menu.plugins")));
        assert!(names.iter().any(|l| l == &*t!("menu.tag")));
        assert!(names.iter().any(|l| l == &*t!("cloud.copy_link")));

        let folder = labels(&rows(MenuKind::Folder, &s));
        assert!(folder.iter().any(|l| l == &*t!("menu.new")));
        assert!(folder.iter().any(|l| l == &*t!("menu.search_in_folder")));
        assert!(folder.iter().any(|l| l == &*t!("menu.find_duplicates")));
        assert!(folder.iter().any(|l| l == &*t!("menu.treemap")));

        let bg = labels(&rows(MenuKind::Background, &s));
        assert!(bg.iter().any(|l| l == &*t!("menu.paste")));
        assert!(bg.iter().any(|l| l == &*t!("menu.view")));
        assert!(bg.iter().any(|l| l == &*t!("menu.refresh")));

        let remote = labels(&rows(MenuKind::Remote, &s));
        assert!(!remote.iter().any(|l| l == &*t!("menu.open_terminal")));
        assert!(!remote.iter().any(|l| l == &*t!("menu.properties")));

        let archive = labels(&rows(MenuKind::Archive, &s));
        assert!(
            archive
                .iter()
                .any(|l| l == &*t!("menu.compress", name = "….zip"))
        );

        let side = labels(&rows(MenuKind::Sidebar, &s));
        assert!(side.iter().any(|l| l == &*t!("sidebar.open_in_new_tab")));
        assert!(side.iter().any(|l| l == &*t!("menu.open_terminal")));
        assert!(side.iter().any(|l| l == &*t!("menu.copy_path")));
        assert!(side.iter().any(|l| l == &*t!("menu.properties")));
    }

    #[test]
    fn hidden_and_custom_order_apply_to_samples() {
        let hidden = Settings {
            menu_hidden: vec!["properties".into()],
            ..Settings::default()
        };
        let names = labels(&rows(MenuKind::Folder, &hidden));
        assert!(!names.iter().any(|l| l == &*t!("menu.properties")));

        let ordered = Settings {
            menu_order: first("properties"),
            ..Settings::default()
        };
        let rows = rows(MenuKind::Folder, &ordered);
        let first_row = rows.iter().find(|row| row.kind != RowKind::Line).unwrap();
        assert_eq!(first_row.kind, RowKind::Key("properties"));

        // Follow rows stay right after their keyed row.
        let find_row = rows
            .iter()
            .position(|row| row.kind == RowKind::Key("find_duplicates"))
            .unwrap();
        assert_eq!(rows[find_row + 1].kind, RowKind::Follow);
        assert_eq!(
            rows[find_row + 1].label.to_string(),
            t!("menu.treemap").to_string()
        );
    }

    #[test]
    fn pinned_commands_show_above_more_options() {
        let s = Settings {
            menu_pinned: vec!["Alpha".into(), "Beta".into()],
            ..Settings::default()
        };
        let rows = rows(MenuKind::File, &s);
        let alpha = rows
            .iter()
            .position(|row| row.kind == RowKind::Pinned && row.label == "Alpha")
            .unwrap();
        let beta = rows
            .iter()
            .position(|row| row.kind == RowKind::Pinned && row.label == "Beta")
            .unwrap();
        let more = rows
            .iter()
            .position(|row| row.kind == RowKind::Key("more_options"))
            .unwrap();
        assert!(alpha < beta && beta < more);
    }

    #[test]
    fn sidebar_sample_keys_match_the_sidebar_menu_mapping() {
        let s = Settings::default();
        let keys: Vec<&'static str> = rows(MenuKind::Sidebar, &s)
            .into_iter()
            .filter_map(|row| match row.kind {
                RowKind::Key(key) => Some(key),
                _ => None,
            })
            .collect();
        assert_eq!(
            keys,
            [
                "new_tab",
                "pin",
                "terminal",
                "reveal",
                "copy_path",
                "properties"
            ]
        );
    }
}
