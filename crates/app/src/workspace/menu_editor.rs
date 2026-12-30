//! Settings › Context menu › Customize menu order: editor state and the changes it makes to
//! `Settings::menu_order` / `menu_hidden` (#263, #1431).

use std::cell::RefCell;
use std::collections::HashMap;

use gpui::{
    AnyElement, App, ClickEvent, Context, FocusHandle, KeyBinding, SharedString, WeakEntity,
    Window, actions, div, prelude::*, px, svg,
};
use rust_i18n::t;

use super::settings_panel::{SettingsPanel, Ui, choice_with};
use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::components::Button;
use crate::explorer::{MenuKind, RowKind, SampleRow, menu_sample};
use crate::key_reorder::{self, KeyMove, MoveEarlier, MoveFirst, MoveLast, MoveLater};
use crate::keynav::KeyStop as _;
use crate::menu_order;
use crate::settings::{Settings, SettingsStore};
use crate::theme::{self, UiFont as _};

/// The menu order editor's state: which kind of menu is shown, and the previous settings for
/// Undo.
pub(in crate::workspace) struct Editor {
    pub kind: MenuKind,
    undo: Vec<(Vec<String>, Vec<String>)>,
    focus: RefCell<HashMap<&'static str, FocusHandle>>,
    said: RefCell<Option<String>>,
}

impl Editor {
    /// A new editor showing a file's menu.
    pub(crate) fn new(cx: &mut App) -> Self {
        let _ = cx;
        Self {
            kind: MenuKind::File,
            undo: Vec::new(),
            focus: RefCell::default(),
            said: RefCell::default(),
        }
    }

    pub(crate) fn set_kind(&mut self, kind: MenuKind) {
        self.kind = kind;
    }

    fn snapshot(&mut self, s: &Settings) {
        self.undo
            .push((s.menu_order.clone(), s.menu_hidden.clone()));
        if self.undo.len() > 50 {
            self.undo.remove(0);
        }
    }

    /// Moves `key` before `before` (or to the end of the keys when `None`), storing the order.
    pub(crate) fn move_key_before(&mut self, s: &mut Settings, key: &str, before: Option<&str>) {
        let Some(key) = menu_order::DEFAULT.iter().copied().find(|k| *k == key) else {
            return;
        };
        if before == Some(key) {
            return;
        }
        let old = menu_order::resolve(&s.menu_order);
        if !old.contains(&key) {
            return;
        }
        let mut order: Vec<&'static str> = old.iter().copied().filter(|k| *k != key).collect();
        let at = match before {
            Some(target) if target != key => order
                .iter()
                .position(|k| *k == target)
                .unwrap_or(order.len()),
            _ => order.len(),
        };
        order.insert(at.min(order.len()), key);
        if order == old {
            return;
        }
        self.snapshot(s);
        s.menu_order = menu_order::stored(&order);
    }

    /// Moves `key` as `to` says, as Shift+Alt with the arrows does.
    pub(crate) fn move_key_by(&mut self, s: &mut Settings, key: &str, to: KeyMove) {
        let old = menu_order::resolve(&s.menu_order);
        let Some(from) = old.iter().position(|k| *k == key) else {
            return;
        };
        let Some(at) = crate::key_reorder::target(from, old.len(), to) else {
            return;
        };
        let order = menu_order::moved(&old, from, at);
        if order == old {
            return;
        }
        self.snapshot(s);
        s.menu_order = menu_order::stored(&order);
    }

    /// Hides `key`; `false` for a core entry or an unknown one.
    pub(crate) fn hide_key(&mut self, s: &mut Settings, key: &str) -> bool {
        if !menu_order::DEFAULT.contains(&key) || menu_order::CORE.contains(&key) {
            return false;
        }
        if s.menu_hidden.iter().any(|hidden| hidden == key) {
            return false;
        }
        self.snapshot(s);
        s.menu_hidden.push(key.to_owned());
        true
    }

    /// Shows `key` again where the saved order has it.
    pub(crate) fn show_key(&mut self, s: &mut Settings, key: &str) {
        let Some(at) = s.menu_hidden.iter().position(|hidden| hidden == key) else {
            return;
        };
        self.snapshot(s);
        s.menu_hidden.remove(at);
    }

    /// Shows `key` again and moves it before `before` (or to the end of the keys when `None`).
    pub(crate) fn show_key_before(&mut self, s: &mut Settings, key: &str, before: Option<&str>) {
        let Some(key) = menu_order::DEFAULT.iter().copied().find(|k| *k == key) else {
            return;
        };
        let old = menu_order::resolve(&s.menu_order);
        let Some(from) = old.iter().position(|k| *k == key) else {
            return;
        };
        let mut order = old.clone();
        order.remove(from);
        let at = match before {
            Some(target) if target != key => order
                .iter()
                .position(|k| *k == target)
                .unwrap_or(order.len()),
            _ => order.len(),
        };
        order.insert(at.min(order.len()), key);
        let order_changed = order != old;
        let hidden = s.menu_hidden.iter().any(|k| k == key);
        if !order_changed && !hidden {
            return;
        }
        self.snapshot(s);
        s.menu_hidden.retain(|k| k != key);
        if order_changed {
            s.menu_order = menu_order::stored(&order);
        }
    }

    /// Puts the order and hidden entries back to their defaults, as one undoable change.
    pub(crate) fn reset(&mut self, s: &mut Settings) {
        if s.menu_order.is_empty() && s.menu_hidden.is_empty() {
            return;
        }
        self.snapshot(s);
        s.menu_order.clear();
        s.menu_hidden.clear();
    }

    /// Takes the last change back; `false` when there was none.
    pub(crate) fn undo(&mut self, s: &mut Settings) -> bool {
        let Some((order, hidden)) = self.undo.pop() else {
            return false;
        };
        s.menu_order = order;
        s.menu_hidden = hidden;
        true
    }
}

/// The key context of a row of the menu or hidden tray while it has the keyboard.
pub(crate) const ROW_CONTEXT: &str = "MenuEditorRow";
/// The key context of the menu order page.
const PAGE_CONTEXT: &str = "MenuEditor";

actions!(
    menu_editor,
    [
        /// Space or Delete on a row: hide it, or show it again from the tray.
        HideOrShow,
        /// Ctrl+Z on the page: take the last change back.
        UndoMenuChange
    ]
);

pub(crate) fn bind_keys(cx: &mut App) {
    let row = Some(ROW_CONTEXT);
    cx.bind_keys([
        KeyBinding::new("space", HideOrShow, row),
        KeyBinding::new("delete", HideOrShow, row),
        KeyBinding::new("ctrl-z", UndoMenuChange, row),
        KeyBinding::new("ctrl-z", UndoMenuChange, Some(PAGE_CONTEXT)),
        KeyBinding::new("alt-up", MoveEarlier, row),
        KeyBinding::new("alt-down", MoveLater, row),
        KeyBinding::new("alt-home", MoveFirst, row),
        KeyBinding::new("alt-end", MoveLast, row),
    ]);
    key_reorder::bind_keys(cx, ROW_CONTEXT, key_reorder::Layout::Column);
}

#[derive(Clone)]
struct DraggedKey {
    key: SharedString,
}

struct KeyPreview {
    label: SharedString,
}

impl Render for KeyPreview {
    fn render(&mut self, _: &mut Window, _: &mut Context<Self>) -> impl IntoElement {
        div()
            .px(theme::s_12())
            .py(theme::s_8())
            .rounded(theme::r_8())
            .bg(theme::overlay())
            .shadow(theme::elev_float())
            .ui_font()
            .text_size(theme::fs_14())
            .text_color(theme::text())
            .child(self.label.clone())
    }
}

struct Group {
    key: Option<&'static str>,
    pinned: bool,
    line: bool,
    rows: Vec<SampleRow>,
}

fn groups(rows: Vec<SampleRow>) -> Vec<Group> {
    let mut out: Vec<Group> = Vec::new();
    let mut line = false;
    for row in rows {
        match row.kind {
            RowKind::Line => line = true,
            RowKind::Key(key) => {
                if !line
                    && let Some(last) = out.last_mut()
                    && last.key == Some(key)
                    && !last.pinned
                {
                    last.rows.push(row);
                } else {
                    out.push(Group {
                        key: Some(key),
                        pinned: false,
                        line,
                        rows: vec![row],
                    });
                    line = false;
                }
            }
            RowKind::Pinned => {
                out.push(Group {
                    key: None,
                    pinned: true,
                    line,
                    rows: vec![row],
                });
                line = false;
            }
            RowKind::Follow => {
                if let Some(last) = out.last_mut() {
                    last.rows.push(row);
                } else {
                    out.push(Group {
                        key: None,
                        pinned: false,
                        line,
                        rows: vec![row],
                    });
                    line = false;
                }
            }
        }
    }
    out
}

/// The keyed rows of the current sample that are not hidden, in menu order.
fn visible_keys(editor: &Editor, s: &Settings) -> Vec<&'static str> {
    let mut keys = Vec::new();
    for row in menu_sample(editor.kind, s) {
        if let RowKind::Key(key) = row.kind
            && !s.menu_hidden.iter().any(|hidden| hidden == key)
            && !keys.contains(&key)
        {
            keys.push(key);
        }
    }
    keys
}

fn hide_and_focus(
    weak: &WeakEntity<SettingsPanel>,
    key: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let target = weak
        .update(cx, |panel, cx| {
            let store = SettingsStore::global(cx);
            let before = store.read(cx).settings.clone();
            let editor = panel.menu_editor.as_mut()?;
            let visible = visible_keys(editor, &before);
            let at = visible.iter().position(|k| *k == key).unwrap_or(0);
            let neighbor = visible
                .get(at + 1)
                .or_else(|| at.checked_sub(1).and_then(|prev| visible.get(prev)))
                .copied();
            let mut hidden = false;
            store.update(cx, |store, cx| {
                store.update(
                    |s| {
                        hidden = editor.hide_key(s, key);
                        if !hidden && menu_order::CORE.contains(&key) {
                            editor
                                .said
                                .replace(Some(t!("menuorder.always_shown").into_owned()));
                        }
                    },
                    cx,
                );
            });
            if hidden {
                editor
                    .said
                    .replace(Some(t!("menuorder.hidden_done").into_owned()));
            }
            let after = &store.read(cx).settings;
            let still = |k: &&'static str| !after.menu_hidden.iter().any(|h| h == *k);
            let next = neighbor.filter(|k| still(k)).or_else(|| {
                visible_keys(editor, after)
                    .into_iter()
                    .find(|k| !menu_order::CORE.contains(k))
            });
            Some(next.map_or_else(|| panel.focus.clone(), |k| focus_for(editor, k, cx)))
        })
        .ok()
        .flatten();
    if let Some(handle) = target {
        window.defer(cx, move |window, cx| window.focus(&handle, cx));
    }
}

fn show_and_focus(
    weak: &WeakEntity<SettingsPanel>,
    key: &'static str,
    window: &mut Window,
    cx: &mut App,
) {
    let target = weak
        .update(cx, |panel, cx| {
            let store = SettingsStore::global(cx);
            let editor = panel.menu_editor.as_mut()?;
            store.update(cx, |store, cx| {
                store.update(|s| editor.show_key(s, key), cx);
            });
            editor
                .said
                .replace(Some(t!("menuorder.shown_done").into_owned()));
            let s = &store.read(cx).settings;
            let in_kind = menu_sample(editor.kind, s).iter().any(|row| {
                matches!(row.kind, RowKind::Key(k) if k == key)
                    && !s.menu_hidden.iter().any(|h| h == key)
            });
            let next = if in_kind {
                Some(key)
            } else {
                visible_keys(editor, s).first().copied()
            };
            Some(next.map_or_else(|| panel.focus.clone(), |k| focus_for(editor, k, cx)))
        })
        .ok()
        .flatten();
    if let Some(handle) = target {
        window.defer(cx, move |window, cx| window.focus(&handle, cx));
    }
}

fn with_editor(
    weak: &WeakEntity<SettingsPanel>,
    cx: &mut App,
    f: impl FnOnce(&mut Editor, &mut Settings) + 'static,
) {
    let weak = weak.clone();
    let _ = weak.update(cx, move |panel, cx| {
        let store = SettingsStore::global(cx);
        let Some(editor) = panel.menu_editor.as_mut() else {
            return;
        };
        store.update(cx, |store, cx| {
            store.update(|s| f(editor, s), cx);
        });
    });
}

fn focus_for(editor: &Editor, key: &'static str, cx: &mut App) -> FocusHandle {
    editor
        .focus
        .borrow_mut()
        .entry(key)
        .or_insert_with(|| cx.focus_handle().tab_index(0).tab_stop(true))
        .clone()
}

fn row_icon(icon: Option<Icon>) -> AnyElement {
    let icon = icon.unwrap_or(Icon::Menu);
    super::settings_panel::row_icon(icon, theme::text_muted()).into_any_element()
}

fn menu_row_content(row: &SampleRow, children: &[SampleRow], dragging: bool) -> AnyElement {
    let mut content = div()
        .flex()
        .items_center()
        .gap(theme::s_8())
        .child(row_icon(row.icon))
        .child(div().flex_1().min_w_0().truncate().child(row.label.clone()))
        .when_some(row.shortcut, |d, shortcut| {
            d.child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_subtle())
                    .child(shortcut),
            )
        })
        .when(dragging, |d| {
            d.child(
                svg()
                    .path(Icon::Grip.path())
                    .size(theme::icon_sm())
                    .text_color(theme::text_subtle()),
            )
        });
    if !children.is_empty() {
        let mut lines = div().flex().flex_col().gap(theme::s_2());
        for child in children {
            lines = lines.child(
                div()
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .pl(theme::s_12())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(child.label.clone()),
            );
        }
        content = div()
            .flex()
            .flex_col()
            .gap(theme::s_4())
            .child(content)
            .child(lines);
    }
    content.into_any_element()
}

fn drop_on_row(
    weak: WeakEntity<SettingsPanel>,
    target: Option<&'static str>,
) -> impl Fn(&DraggedKey, &mut Window, &mut App) + 'static {
    move |drag, _, cx| {
        let key = drag.key.clone();
        with_editor(&weak, cx, move |editor, s| {
            let key = key.to_string();
            let hidden = s.menu_hidden.iter().any(|h| h == &key);
            if hidden {
                editor.show_key_before(s, &key, target);
                editor
                    .said
                    .replace(Some(t!("menuorder.shown_done").into_owned()));
            } else {
                editor.move_key_before(s, &key, target);
                editor
                    .said
                    .replace(Some(t!("menuorder.moved_done").into_owned()));
            }
        });
    }
}

fn drop_hidden(
    weak: WeakEntity<SettingsPanel>,
) -> impl Fn(&DraggedKey, &mut Window, &mut App) + 'static {
    move |drag, _, cx| {
        let key = drag.key.clone();
        with_editor(&weak, cx, move |editor, s| {
            if editor.hide_key(s, &key) {
                editor
                    .said
                    .replace(Some(t!("menuorder.hidden_done").into_owned()));
            } else if menu_order::CORE.contains(&key.as_ref()) {
                editor
                    .said
                    .replace(Some(t!("menuorder.always_shown").into_owned()));
            }
        });
    }
}

/// The Customize menu order page: header (back, kind picker, reset), the sample menu with the
/// hidden tray, then the pinned commands and "Open with" cards.
#[expect(
    clippy::too_many_lines,
    reason = "the page, its menu rows, hidden tray and cards are built together"
)]
pub(super) fn draw(
    editor: &Editor,
    s: &Settings,
    panel: &SettingsPanel,
    window: &Window,
    ui: &Ui,
    cx: &mut Context<SettingsPanel>,
) -> AnyElement {
    let weak = cx.entity().downgrade();
    super::menuprefs::frame_drag(cx);
    let options: Vec<(MenuKind, std::borrow::Cow<'static, str>)> = MenuKind::ALL
        .into_iter()
        .map(|kind| (kind, kind.label()))
        .collect();
    let view = cx.entity().downgrade();
    let pick = move |kind: MenuKind, cx: &mut App| {
        let _ = view.update(cx, |panel, cx| {
            if let Some(editor) = &mut panel.menu_editor {
                editor.set_kind(kind);
            }
            cx.notify();
        });
    };
    let kind = choice_with("menuorder-kind", &options, editor.kind, pick, None, ui);

    let back = Button::new("menuorder-back", t!("menuorder.back").into_owned())
        .in_row()
        .key_stop()
        .on_click(cx.listener(|this, _: &ClickEvent, window, cx| {
            this.close_menu_editor(window, cx);
        }))
        .into_any_element();
    let reset_weak = weak.clone();
    let reset = Button::new("menuorder-reset", t!("menuorder.reset").into_owned())
        .in_row()
        .key_stop()
        .on_click(move |_: &ClickEvent, _, cx| {
            with_editor(&reset_weak, cx, |editor, s| {
                let changed = !s.menu_order.is_empty() || !s.menu_hidden.is_empty();
                editor.reset(s);
                editor
                    .said
                    .replace(changed.then(|| t!("menuorder.reset_done").into_owned()));
            });
        })
        .into_any_element();
    let undo_weak = weak.clone();
    let undo = Button::new("menuorder-undo", t!("menuorder.undo").into_owned())
        .in_row()
        .key_stop()
        .on_click(move |_: &ClickEvent, _, cx| {
            with_editor(&undo_weak, cx, |editor, s| {
                let undone = editor.undo(s);
                editor
                    .said
                    .replace(undone.then(|| t!("menuorder.undone_done").into_owned()));
            });
        })
        .into_any_element();

    let rows = menu_sample(editor.kind, s);
    let mut menu_rows: Vec<AnyElement> = Vec::new();
    for group in groups(rows) {
        if group.line {
            menu_rows.push(
                div()
                    .h(px(1.))
                    .mx(theme::s_8())
                    .bg(theme::line())
                    .into_any_element(),
            );
        }
        if group.pinned {
            for row in &group.rows {
                menu_rows.push(
                    div()
                        .px(theme::s_12())
                        .py(theme::s_8())
                        .flex()
                        .items_center()
                        .gap(theme::s_8())
                        .child(row_icon(Some(Icon::Pin)))
                        .child(div().flex_1().min_w_0().truncate().child(row.label.clone()))
                        .into_any_element(),
                );
            }
            continue;
        }
        let Some(key) = group.key else {
            for row in &group.rows {
                menu_rows.push(
                    div()
                        .px(theme::s_12())
                        .py(theme::s_6())
                        .pl(theme::s_24())
                        .text_size(theme::fs_12())
                        .text_color(theme::text_muted())
                        .child(row.label.clone())
                        .into_any_element(),
                );
            }
            continue;
        };
        let first = &group.rows[0];
        let children = &group.rows[1..];
        let drag_label = first.label.clone();
        let focus = focus_for(editor, key, cx);
        let focus_click = focus.clone();
        let row_name = if children.is_empty() {
            first.label.clone()
        } else {
            let labels: Vec<String> = children
                .iter()
                .map(|child| child.label.to_string())
                .collect();
            SharedString::from(format!("{}: {}", first.label, labels.join(", ")))
        };
        let content = menu_row_content(first, children, true);
        let weak_hide = weak.clone();
        let weak_earlier = weak.clone();
        let weak_later = weak.clone();
        let weak_first = weak.clone();
        let weak_last = weak.clone();
        let weak_undo = weak.clone();
        let drop = drop_on_row(weak.clone(), Some(key));
        let row = div()
            .id(SharedString::from(format!("menu-row-{key}")))
            .debug_selector(move || format!("menu-row {key}"))
            .a11y(gpui::Role::ListItem, row_name)
            .px(theme::s_12())
            .py(theme::s_8())
            .rounded(theme::r_4())
            .hover(|d| d.bg(theme::wash()))
            .track_focus(&focus)
            .key_stop()
            .key_context(ROW_CONTEXT)
            .on_click(move |_: &ClickEvent, window, cx| {
                window.focus(&focus_click, cx);
            })
            .on_action(move |_: &HideOrShow, window, cx| {
                hide_and_focus(&weak_hide, key, window, cx);
            })
            .on_action(move |_: &MoveEarlier, _, cx| {
                let weak = weak_earlier.clone();
                with_editor(&weak, cx, move |editor, s| {
                    editor.move_key_by(s, key, KeyMove::Earlier);
                    editor
                        .said
                        .replace(Some(t!("menuorder.moved_done").into_owned()));
                });
            })
            .on_action(move |_: &MoveLater, _, cx| {
                let weak = weak_later.clone();
                with_editor(&weak, cx, move |editor, s| {
                    editor.move_key_by(s, key, KeyMove::Later);
                    editor
                        .said
                        .replace(Some(t!("menuorder.moved_done").into_owned()));
                });
            })
            .on_action(move |_: &MoveFirst, _, cx| {
                let weak = weak_first.clone();
                with_editor(&weak, cx, move |editor, s| {
                    editor.move_key_by(s, key, KeyMove::First);
                    editor
                        .said
                        .replace(Some(t!("menuorder.moved_done").into_owned()));
                });
            })
            .on_action(move |_: &MoveLast, _, cx| {
                let weak = weak_last.clone();
                with_editor(&weak, cx, move |editor, s| {
                    editor.move_key_by(s, key, KeyMove::Last);
                    editor
                        .said
                        .replace(Some(t!("menuorder.moved_done").into_owned()));
                });
            })
            .on_action(move |_: &UndoMenuChange, _, cx| {
                let weak = weak_undo.clone();
                with_editor(&weak, cx, |editor, s| {
                    let undone = editor.undo(s);
                    editor
                        .said
                        .replace(undone.then(|| t!("menuorder.undone_done").into_owned()));
                });
            })
            .on_drag(DraggedKey { key: key.into() }, move |_drag, _, _, cx| {
                cx.new(|_| KeyPreview {
                    label: drag_label.clone(),
                })
            })
            .on_drop(drop)
            .child(content);
        menu_rows.push(row.into_any_element());
    }
    let menu_panel = div()
        .id("menuorder-menu")
        .debug_selector(|| "menuorder-menu".to_owned())
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .py(theme::s_4())
        .on_drop(drop_on_row(weak.clone(), None))
        .children(menu_rows)
        .child(
            div()
                .id("menuorder-drop-end")
                .debug_selector(|| "menuorder-drop-end".to_owned())
                .h(px(12.))
                .on_drop(drop_on_row(weak.clone(), None)),
        );

    let mut hidden_rows: Vec<AnyElement> = Vec::new();
    for key in &s.menu_hidden {
        let Some(pref) = super::menuprefs::pref(key) else {
            continue;
        };
        let pref_key = pref.key;
        let focus = focus_for(editor, pref_key, cx);
        let focus_click = focus.clone();
        let weak_show = weak.clone();
        let weak_undo_hidden = weak.clone();
        let weak_drag = weak.clone();
        let label = pref.label();
        let icon = pref.icon();
        let row_name = label.clone();
        let row = div()
            .id(SharedString::from(format!("menu-hidden-{pref_key}")))
            .debug_selector(move || format!("menu-hidden {pref_key}"))
            .a11y(gpui::Role::ListItem, row_name)
            .px(theme::s_12())
            .py(theme::s_8())
            .rounded(theme::r_4())
            .flex()
            .items_center()
            .gap(theme::s_8())
            .hover(|d| d.bg(theme::wash()))
            .track_focus(&focus)
            .key_stop()
            .key_context(ROW_CONTEXT)
            .on_click(move |_: &ClickEvent, window, cx| {
                window.focus(&focus_click, cx);
            })
            .on_action(move |_: &HideOrShow, window, cx| {
                show_and_focus(&weak_show, pref_key, window, cx);
            })
            .on_action(move |_: &UndoMenuChange, _, cx| {
                let weak = weak_undo_hidden.clone();
                with_editor(&weak, cx, |editor, s| {
                    let undone = editor.undo(s);
                    editor
                        .said
                        .replace(undone.then(|| t!("menuorder.undone_done").into_owned()));
                });
            })
            .on_drag(
                DraggedKey {
                    key: pref_key.into(),
                },
                move |drag, _, _, cx| {
                    cx.new(|_| KeyPreview {
                        label: drag.key.clone(),
                    })
                },
            )
            .child(row_icon(Some(icon)))
            .child(div().flex_1().min_w_0().truncate().child(label));
        let _ = weak_drag;
        hidden_rows.push(row.into_any_element());
    }
    let hidden_empty = hidden_rows.is_empty().then(|| {
        div()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(t!("menuorder.hidden_empty").into_owned())
            .into_any_element()
    });
    let tray = div()
        .id("menuorder-hidden")
        .debug_selector(|| "menuorder-hidden".to_owned())
        .w(crate::theme::scaled_px(220.))
        .flex_none()
        .flex()
        .flex_col()
        .gap(theme::s_4())
        .p(theme::s_8())
        .rounded(theme::r_8())
        .bg(theme::card())
        .border_1()
        .border_color(theme::line())
        .on_drop(drop_hidden(weak.clone()))
        .child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .px(theme::s_4())
                .pb(theme::s_4())
                .child(t!("menuorder.hidden_title").into_owned()),
        )
        .children(hidden_rows)
        .children(hidden_empty);

    let said = editor
        .said
        .borrow()
        .clone()
        .map(|text| {
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(text)
                .into_any_element()
        })
        .into_iter();

    let pinned = super::menuprefs::pinned_card(s, (&panel.menu_rows, &panel.focus), cx);
    let open_with = super::menuprefs::open_with_card(
        s,
        &panel.app_input,
        (&panel.menu_rows, &panel.focus),
        window,
        cx,
    );

    let weak_page_undo = weak;
    div()
        .id("menuorder-page")
        .key_context(PAGE_CONTEXT)
        .on_action(move |_: &UndoMenuChange, _, cx| {
            let weak = weak_page_undo.clone();
            with_editor(&weak, cx, |editor, s| {
                let undone = editor.undo(s);
                editor
                    .said
                    .replace(undone.then(|| t!("menuorder.undone_done").into_owned()));
            });
        })
        .a11y_announce(|| editor.said.borrow().clone())
        .flex()
        .flex_col()
        .gap(theme::s_8())
        .child(
            div()
                .flex()
                .items_center()
                .gap(theme::s_8())
                .child(back)
                .child(kind)
                .child(reset)
                .child(undo),
        )
        .children(said)
        .child(
            div()
                .flex()
                .items_start()
                .gap(theme::s_12())
                .child(menu_panel)
                .child(tray),
        )
        .child(pinned)
        .child(open_with)
        .into_any_element()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu_order::DEFAULT;

    fn editor() -> Editor {
        Editor {
            kind: MenuKind::File,
            undo: Vec::new(),
            focus: RefCell::default(),
            said: RefCell::default(),
        }
    }

    fn first(key: &str) -> Vec<String> {
        let at = DEFAULT.iter().position(|k| *k == key).unwrap();
        menu_order::moved(&DEFAULT, at, 0)
            .into_iter()
            .map(ToString::to_string)
            .collect()
    }

    #[test]
    fn moving_keys_stores_only_a_changed_order() {
        let mut s = Settings::default();
        let mut e = editor();
        e.move_key_before(&mut s, "properties", Some("open"));
        assert_eq!(s.menu_order, first("properties"));
        e.move_key_before(&mut s, "properties", Some("more_options"));
        assert!(s.menu_order.is_empty(), "moved back to built order");
    }

    #[test]
    fn core_keys_cannot_be_hidden() {
        let mut s = Settings::default();
        let mut e = editor();
        assert!(!e.hide_key(&mut s, "open"));
        assert!(!e.hide_key(&mut s, "new"));
        assert!(s.menu_hidden.is_empty());
        assert!(e.hide_key(&mut s, "shelf"));
        assert_eq!(s.menu_hidden, ["shelf"]);
        assert!(!e.hide_key(&mut s, "shelf"), "already hidden");
        assert_eq!(s.menu_hidden, ["shelf"]);
    }

    #[test]
    fn showing_hidden_key_keeps_order_or_moves_where_dropped() {
        let mut s = Settings {
            menu_order: first("properties"),
            menu_hidden: vec!["shelf".into()],
            ..Settings::default()
        };
        let mut e = editor();
        e.show_key(&mut s, "shelf");
        assert!(s.menu_hidden.is_empty());
        assert_eq!(s.menu_order, first("properties"));

        let mut s = Settings {
            menu_hidden: vec!["shelf".into()],
            ..Settings::default()
        };
        e.show_key_before(&mut s, "shelf", Some("open"));
        assert!(s.menu_hidden.is_empty());
        assert_eq!(s.menu_order[0], "shelf");
        assert_eq!(s.menu_order[1], "open");
    }

    #[test]
    fn undo_and_reset_restore_both_lists() {
        let mut s = Settings::default();
        let mut e = editor();
        e.hide_key(&mut s, "shelf");
        e.move_key_before(&mut s, "properties", Some("open"));
        assert!(e.undo(&mut s));
        assert_eq!(s.menu_hidden, ["shelf"]);
        assert!(s.menu_order.is_empty());
        assert!(e.undo(&mut s));
        assert!(s.menu_hidden.is_empty());
        assert!(!e.undo(&mut s), "nothing left to undo");

        e.hide_key(&mut s, "shelf");
        e.reset(&mut s);
        assert!(s.menu_order.is_empty() && s.menu_hidden.is_empty());
        assert!(e.undo(&mut s));
        assert_eq!(s.menu_hidden, ["shelf"]);

        // A move that changes nothing adds no undo step.
        let mut s = Settings::default();
        let mut e = editor();
        e.move_key_before(&mut s, "open", Some("open"));
        assert!(!e.undo(&mut s));
    }

    #[test]
    fn unknown_keys_are_ignored() {
        let mut s = Settings {
            menu_order: vec!["from a later version".into(), "properties".into()],
            ..Settings::default()
        };
        let mut e = editor();
        e.move_key_before(&mut s, "properties", Some("open"));
        assert_eq!(s.menu_order[0], "properties");
        assert!(!e.hide_key(&mut s, "bogus"));
        assert!(s.menu_hidden.is_empty());
    }

    #[test]
    fn move_by_key_uses_key_reorder_semantics() {
        let mut s = Settings::default();
        let mut e = editor();
        e.move_key_by(&mut s, "properties", KeyMove::First);
        assert_eq!(s.menu_order, first("properties"));
        e.move_key_by(&mut s, "properties", KeyMove::Earlier);
        assert_eq!(s.menu_order, first("properties"), "already first");
        e.move_key_by(&mut s, "properties", KeyMove::Last);
        assert_eq!(s.menu_order.last().map(String::as_str), Some("properties"));
    }
}
