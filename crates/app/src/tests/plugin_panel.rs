//! GPUI test for a plugin's read-only panel window (`plugin_panel.rs`).

use gpui::TestAppContext;

use super::screen::{self, Screen};
use crate::plugin_panel::PluginPanelWindow;
use crate::plugins::Panel;

#[gpui::test]
fn a_plugin_panel_shows_its_text(cx: &mut TestAppContext) {
    arke_core::fs::mark_ui_thread();
    rust_i18n::set_locale("en");
    cx.update(crate::explorer::bind_keys);
    let panel = Panel {
        title: "Notes".into(),
        body: "Hello from the plugin".into(),
    };
    let (_, cx) = cx.add_window_view(|window, cx| PluginPanelWindow::new(panel, window, cx));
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
