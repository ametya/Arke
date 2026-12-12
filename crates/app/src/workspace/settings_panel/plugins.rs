//! Settings › Plugins: what is loaded, what failed, and each plugin's read-only panel.

use std::borrow::Cow;

use gpui::{AnyElement, Context, div, prelude::*};
use rust_i18n::t;

use super::rows::card;
use super::{Page, SettingsEvent, SettingsPanel};
use crate::assets::Icon;
use crate::components::Button;
use crate::theme;

pub(super) fn draw(_: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let plugins = crate::plugins::all();
    let errors = crate::plugins::errors();
    let mut list = div().flex().flex_col().gap(theme::s_8());
    let dir = crate::plugins::dir();
    let mut top = div().flex().items_center().gap(theme::s_8());
    if let Some(dir) = &dir {
        top = top.child(
            div()
                .min_w_0()
                .truncate()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(dir.display().to_string()),
        );
    }
    top = top
        .child(
            Button::new("plugins-folder", t!("settings.plugin_folder").into_owned())
                .in_row()
                .key_stop()
                .on_click(cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
                    cx.emit(SettingsEvent::OpenPluginsFolder);
                })),
        )
        .child(
            Button::new("plugins-reload", t!("settings.plugin_reload").into_owned())
                .in_row()
                .key_stop()
                .on_click(cx.listener(|_, _: &gpui::ClickEvent, _, cx| {
                    crate::plugins::refresh();
                    let _ = crate::plugins::all();
                    cx.notify();
                })),
        );
    list = list.child(card(
        Icon::Bolt,
        t!("settings.plugins").to_string(),
        Some(t!("settings.plugins_desc")),
        top.into_any_element(),
    ));

    if plugins.is_empty() && errors.is_empty() {
        list = list.child(
            div()
                .p(theme::s_16())
                .text_color(theme::text_subtle())
                .child(t!("settings.plugins_empty").to_string()),
        );
    }
    for plugin in plugins.iter() {
        let panel = plugin.panel.clone();
        let mut actions = div().flex().items_center().gap(theme::s_8());
        if let Some(panel) = panel {
            actions = actions.child(
                Button::new(
                    ("plugin-panel", plugin.index),
                    t!("settings.plugin_open").into_owned(),
                )
                .in_row()
                .key_stop()
                .on_click(cx.listener(move |_, _: &gpui::ClickEvent, _, cx| {
                    cx.emit(SettingsEvent::OpenPluginPanel(panel.clone()));
                })),
            );
        }
        let path = plugin.path.display().to_string();
        let mut desc = plugin.description.clone().unwrap_or_else(|| path.clone());
        if plugin.description.is_some() {
            desc.push_str(" · ");
            desc.push_str(&path);
        }
        list = list.child(card(
            if plugin.command {
                Icon::Bolt
            } else {
                Icon::Tag
            },
            plugin.label.clone(),
            Some(Cow::Owned(desc)),
            actions.into_any_element(),
        ));
    }
    for error in errors.iter() {
        list = list.child(card(
            Icon::Bolt,
            error.path.file_name().map_or_else(
                || error.path.display().to_string(),
                |n| n.to_string_lossy().into_owned(),
            ),
            Some(Cow::Owned(format!(
                "{}: {}",
                t!("settings.plugin_errors"),
                error.message
            ))),
            div().into_any_element(),
        ));
    }
    list.into_any_element()
}
