//! Settings › Context menu › Customize menu order: editor state and the changes it makes to
//! `Settings::menu_order` / `menu_hidden` (#263, #1431).

use gpui::App;

use crate::explorer::MenuKind;
use crate::key_reorder::KeyMove;
use crate::menu_order;
use crate::settings::Settings;

/// The menu order editor's state: which kind of menu is shown, and the previous settings for
/// Undo.
pub(in crate::workspace) struct Editor {
    pub kind: MenuKind,
    undo: Vec<(Vec<String>, Vec<String>)>,
}

impl Editor {
    /// A new editor showing a file's menu.
    pub(crate) fn new(cx: &mut App) -> Self {
        let _ = cx;
        Self {
            kind: MenuKind::File,
            undo: Vec::new(),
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

#[cfg(test)]
mod tests {
    use super::*;
    use crate::menu_order::DEFAULT;

    fn editor() -> Editor {
        Editor {
            kind: MenuKind::File,
            undo: Vec::new(),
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
