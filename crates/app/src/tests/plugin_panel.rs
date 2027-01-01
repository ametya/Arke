//! GPUI tests for a plugin's panel window (`plugin_panel.rs`).

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{TestAppContext, VisualTestContext, px, size};

use super::screen::{self, Screen};
use super::*;
use crate::plugin_panel::PluginPanelWindow;
use crate::plugins::{Kind, Panel, Plugin};
use crate::settings::SettingsStore;

fn static_plugin(name: &str, panel: Panel) -> Plugin {
    Plugin {
        index: 0,
        path: PathBuf::from(name),
        label: "Notes".into(),
        description: None,
        kind: Kind::Lua,
        command: false,
        extensions: Vec::new(),
        folders: false,
        panel: Some(panel),
    }
}

/// Presses a key as the platform does: down and up, so key stops activate on release.
fn press(cx: &mut VisualTestContext, key: &'static str) {
    cx.simulate_keystrokes(key);
    let keystroke = gpui::Keystroke::parse(key).unwrap();
    cx.update(|window, cx| {
        window.dispatch_event(
            gpui::PlatformInput::KeyUp(gpui::KeyUpEvent { keystroke }),
            cx,
        );
    });
    cx.run_until_parked();
}

fn text_value(cx: &mut VisualTestContext, label: &str) -> String {
    let screen = Screen::read(cx);
    screen
        .named(label)
        .descendants()
        .into_iter()
        .find(|node| node.role() == "TextRun")
        .map_or_else(String::new, |node| node.value().to_owned())
}

#[gpui::test]
fn a_plugin_panel_shows_its_text(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.update(crate::explorer::bind_keys);
    let panel = Panel {
        title: "Notes".into(),
        body: "Hello from the plugin".into(),
        fields: Vec::new(),
        buttons: Vec::new(),
    };
    let plugin = static_plugin("notes.lua", panel);
    let shell = Arc::new(FakeShell::default());
    let (_, cx) =
        cx.add_window_view(|window, cx| PluginPanelWindow::new(plugin, shell, window, cx));
    screen::connect(cx);
    let screen = Screen::read(cx);
    assert!(screen.with_role("Dialog").next().is_some());
    let labels = screen.labels("Label");
    assert!(
        labels
            .iter()
            .any(|label| label.contains("Hello from the plugin")),
        "{labels:?}"
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

#[gpui::test]
#[expect(
    clippy::too_many_lines,
    reason = "one end-to-end panel session: open, edit, toggle, run and close"
)]
fn an_editable_plugin_panel_edits_and_runs_actions(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::text_input::bind_keys);
    cx.update(crate::explorer::bind_keys);
    let dir = tempfile::Builder::new()
        .prefix("arke-plugin-panel-")
        .tempdir()
        .unwrap();
    std::fs::write(
        dir.path().join("greeter.lua"),
        r#"
        return {
            panel = {
                title = "Greeter",
                body = "Ready",
                fields = {
                    { key = "name", label = "Name", kind = "text", value = "World" },
                    { key = "loud", label = "Loud", kind = "toggle", value = false },
                },
                buttons = { { label = "Greet", action = "greet" } },
            },
            panel_action = function(ctx)
                local name = ctx.values.name
                local loud = ctx.values.loud
                arke.toast("greeted " .. name)
                arke.copy("hello " .. name)
                if loud then
                    return {
                        body = "HELLO " .. name,
                        values = { name = name .. "!", loud = false },
                    }
                end
                return "Hello " .. name
            end,
        }
        "#,
    )
    .unwrap();
    let plugins = crate::plugins::load_from(dir.path());
    assert_eq!(plugins.len(), 1);
    let plugin = plugins[0].clone();
    cx.update(|cx| {
        let store = SettingsStore::global(cx);
        store.update(cx, |store, cx| {
            store.update(
                |settings| {
                    settings
                        .plugin_panel_values
                        .insert("greeter.lua|name".into(), "Saved".into());
                    settings
                        .plugin_panel_values
                        .insert("greeter.lua|old_field".into(), "Stale".into());
                    settings
                        .plugin_panel_values
                        .insert("other.lua|name".into(), "Keep".into());
                },
                cx,
            );
        });
    });
    let shell = Arc::new(FakeShell::default());
    let shell_for_window = Arc::clone(&shell);
    let (_, cx) = cx
        .add_window_view(|window, cx| PluginPanelWindow::new(plugin, shell_for_window, window, cx));
    cx.simulate_resize(size(px(900.), px(800.)));
    screen::connect(cx);
    cx.run_until_parked();
    let values = settings(cx).plugin_panel_values;
    assert!(!values.contains_key("greeter.lua|old_field"));
    assert_eq!(values.get("other.lua|name"), Some(&"Keep".to_owned()));

    for selector in [
        "plugin-panel-body",
        "plugin-field name",
        "plugin-toggle loud",
        "plugin-button greet",
        "plugin-panel-status",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "{selector} should be drawn"
        );
    }
    let screen = Screen::read(cx);
    assert!(screen.with_role("Dialog").next().is_some());
    let labels = screen.labels("Label");
    assert!(
        labels.iter().any(|label| label.contains("Ready")),
        "{labels:?}"
    );
    let name = screen.named("Name");
    assert_eq!(name.role(), "TextInput");
    let loud = screen.named("Loud");
    assert_eq!(loud.role(), "CheckBox");
    assert_eq!(loud.toggled(), Some("False"));
    assert_eq!(text_value(cx, "Name"), "Saved");

    click_drawn(cx, "plugin-field name");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Ada");
    cx.run_until_parked();
    assert_eq!(
        settings(cx).plugin_panel_values.get("greeter.lua|name"),
        Some(&"Ada".to_owned())
    );

    screen::click(cx, "Loud");
    cx.run_until_parked();
    assert_eq!(
        settings(cx).plugin_panel_values.get("greeter.lua|loud"),
        Some(&"true".to_owned())
    );
    let screen = Screen::read(cx);
    assert_eq!(screen.named("Loud").toggled(), Some("True"));

    click_drawn(cx, "plugin-button greet");
    wait_screen(cx, "plugin action result", |cx| {
        let screen = Screen::read(cx);
        screen
            .labels("Label")
            .iter()
            .any(|label| label.contains("HELLO Ada"))
            && screen
                .with_role("Status")
                .any(|status| status.label().contains("greeted Ada"))
    });
    let screen = Screen::read(cx);
    assert_eq!(text_value(cx, "Name"), "Ada!");
    assert_eq!(screen.named("Loud").toggled(), Some("False"));
    assert_eq!(
        settings(cx).plugin_panel_values.get("greeter.lua|name"),
        Some(&"Ada!".to_owned())
    );
    assert_eq!(
        settings(cx).plugin_panel_values.get("greeter.lua|loud"),
        Some(&"false".to_owned())
    );
    assert_eq!(shell.text_on_clipboard().as_deref(), Some("hello Ada"));
    assert!(cx.debug_bounds("plugin-panel-status").is_some());

    click_drawn(cx, "plugin-field name");
    cx.simulate_keystrokes("ctrl-w");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}

#[gpui::test]
fn tab_reaches_plugin_panel_fields_and_runs_its_action(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.executor().allow_parking();
    cx.update(crate::text_input::bind_keys);
    cx.update(crate::explorer::bind_keys);
    let dir = tempfile::Builder::new()
        .prefix("arke-plugin-panel-keys-")
        .tempdir()
        .unwrap();
    std::fs::write(
        dir.path().join("keyboard.lua"),
        r#"
        return {
            panel = {
                title = "Keyboard",
                body = "Start",
                fields = {
                    { key = "name", label = "Name", kind = "text", value = "World" },
                    { key = "loud", label = "Loud", kind = "toggle", value = false },
                },
                buttons = { { label = "Say", action = "say" } },
            },
            panel_action = function(ctx)
                return {
                    body = "Ran " .. ctx.values.name .. " " .. tostring(ctx.values.loud),
                    values = { loud = false },
                }
            end,
        }
        "#,
    )
    .unwrap();
    let plugins = crate::plugins::load_from(dir.path());
    assert_eq!(plugins.len(), 1);
    let plugin = plugins[0].clone();
    let shell = Arc::new(FakeShell::default());
    let (_, cx) =
        cx.add_window_view(|window, cx| PluginPanelWindow::new(plugin, shell, window, cx));
    cx.simulate_resize(size(px(900.), px(800.)));
    screen::connect(cx);
    cx.run_until_parked();

    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("ctrl-a");
    cx.simulate_input("Ada");
    cx.run_until_parked();
    assert_eq!(
        settings(cx).plugin_panel_values.get("keyboard.lua|name"),
        Some(&"Ada".to_owned())
    );

    cx.simulate_keystrokes("tab");
    Screen::read(cx);
    press(cx, "space");
    assert_eq!(
        settings(cx).plugin_panel_values.get("keyboard.lua|loud"),
        Some(&"true".to_owned())
    );

    cx.simulate_keystrokes("shift-tab");
    cx.simulate_keystrokes("tab");
    cx.simulate_keystrokes("tab");
    Screen::read(cx);
    press(cx, "enter");
    wait_screen(cx, "keyboard plugin action", |cx| {
        let screen = Screen::read(cx);
        screen
            .labels("Label")
            .iter()
            .any(|label| label.contains("Ran Ada true"))
    });
    assert_eq!(
        settings(cx).plugin_panel_values.get("keyboard.lua|loud"),
        Some(&"false".to_owned())
    );
    cx.simulate_keystrokes("escape");
    cx.run_until_parked();
    assert!(cx.windows().is_empty());
}
