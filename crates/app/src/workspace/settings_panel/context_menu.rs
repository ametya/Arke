//! Settings › Context menu: which entries the folder's menu shows and in what order, and the
//! extra "Open with" programs (`menuprefs.rs` draws them). The page's own state is the box a
//! program's path is typed into.

use gpui::{AnyElement, Context, Entity, Window};

use rust_i18n::t;

use super::rows::{card, switch};
use super::{Page, SettingsPanel};
use crate::assets::Icon;
use crate::settings::SettingsStore;
use crate::text_input::{InputEvent, TextInput};

/// "Show More options in the menu itself": the switch that puts the Windows and other programs'
/// items in the main menu.
pub(super) fn expand_more(p: &Page<'_>, _: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::Menu,
        t!("settings.expand_more_options"),
        Some(t!("settings.expand_more_options_desc")),
        switch("expand-more-options", p.s.expand_more_options, |st| {
            st.expand_more_options = !st.expand_more_options;
        }),
    )
}

/// "Customize menu order": its page, where the menus are arranged by dragging.
pub(super) fn customize(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    card(
        Icon::ViewList,
        t!("menuorder.title"),
        None,
        super::rows::text_button(
            "menu-order-edit",
            t!("menuorder.edit"),
            cx.listener(|this, _: &gpui::ClickEvent, window, cx| {
                this.open_menu_editor(window, cx);
            }),
        ),
    )
}

/// The whole page: the way to the menu order's page.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    customize(p, cx)
}

impl SettingsPanel {
    /// New app path field. Enter adds it (quotes from Explorer's "Copy as path" are stripped), Esc cancels.
    pub(super) fn on_app_input(
        &mut self,
        input: &Entity<TextInput>,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        if *event == InputEvent::Changed {
            return;
        }
        if *event == InputEvent::Confirm {
            let text = input.read(cx).committed_text();
            let text = text.trim().trim_matches('"').trim().to_string();
            if !text.is_empty() {
                let exe = std::path::PathBuf::from(text);
                input.update(cx, |input, cx| input.set_text("", cx));
                SettingsStore::global(cx).update(cx, |store, cx| {
                    store.update(
                        |st| {
                            if !st.open_with_extra.contains(&exe) {
                                st.open_with_extra.push(exe);
                            }
                        },
                        cx,
                    );
                });
            }
        }
        window.focus(&self.focus, cx);
    }
}
