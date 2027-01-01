//! A panel a plugin declares: its title, text, optional editable fields and action buttons in a
//! window of its own.

use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, Entity, FocusHandle, Focusable, KeyBinding,
    Render, ScrollHandle, SharedString, Subscription, TitlebarOptions, Window, WindowBounds,
    WindowHandle, WindowOptions, actions, div, prelude::*, px, size, svg,
};

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::chrome::ChromeExt as _;
use crate::components::{Button, Checkbox, field_frame};
use crate::explorer::caption_buttons;
use crate::plugins::{FieldKind, Panel, PanelActionOut, PanelButton, Plugin};
use crate::settings::SettingsStore;
use crate::shell::Shell;
use crate::text_input::{InputEvent, TextInput};
use crate::theme::{self, UiFont as _};

actions!(
    plugin_panel,
    [
        /// Escape or Ctrl+W: close the window.
        PluginPanelClose,
        /// Tab: the window's next control.
        NextControl,
        /// Shift+Tab: the window's previous control.
        PrevControl
    ]
);

const CONTEXT: &str = "PluginPanel";
const WIDTH: f32 = 680.;
const HEIGHT: f32 = 540.;
const MIN_WIDTH: f32 = 380.;
const MIN_HEIGHT: f32 = 240.;

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", PluginPanelClose, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", PluginPanelClose, Some(CONTEXT)),
        KeyBinding::new("tab", NextControl, Some(CONTEXT)),
        KeyBinding::new("shift-tab", PrevControl, Some(CONTEXT)),
    ]);
}

pub(crate) fn open(
    plugin: Plugin,
    shell: Arc<dyn Shell>,
    cx: &mut App,
) -> Option<WindowHandle<PluginPanelWindow>> {
    let display = cx.active_window().and_then(|handle| {
        handle
            .update(cx, |_, window, cx| window.display(cx).map(|d| d.id()))
            .ok()
            .flatten()
    });
    let bounds = Bounds::centered(display, size(px(sc(WIDTH)), px(sc(HEIGHT))), cx);
    let title = plugin
        .panel
        .as_ref()
        .map_or_else(|| plugin.label.clone(), |panel| panel.title.clone());
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: display,
            titlebar: Some(TitlebarOptions {
                title: Some(title.into()),
                appears_transparent: true,
                ..Default::default()
            }),
            window_decorations: Some(crate::chrome::DECORATIONS),
            focus: true,
            app_id: crate::app_windows::window_app_id(),
            window_min_size: Some(size(px(sc(MIN_WIDTH)), px(sc(MIN_HEIGHT)))),
            window_background: if theme::mica() {
                gpui::WindowBackgroundAppearance::MicaBackdrop
            } else {
                gpui::WindowBackgroundAppearance::Opaque
            },
            ..Default::default()
        },
        move |window, cx| {
            if let Some(hwnd) = crate::shell::window_ref(window) {
                crate::platform::sys::label_app_window(hwnd);
            }
            cx.new(|cx| PluginPanelWindow::new(plugin, shell, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle),
        Err(err) => {
            log::error!("cannot open the plugin panel: {err:#}");
            None
        }
    }
}

fn sc(base: f32) -> f32 {
    f32::from(theme::scaled_px(base))
}

/// The plugin's file name, as stored panel values name it.
fn panel_file_name(plugin: &Plugin) -> String {
    plugin
        .path
        .file_name()
        .map_or_else(String::new, |name| name.to_string_lossy().into_owned())
}

/// The Settings key for one field value: `"<plugin file name>|<field key>"`.
fn panel_value_key(plugin: &Plugin, field_key: &str) -> String {
    format!("{}|{field_key}", panel_file_name(plugin))
}

fn toggle_on(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case("true")
}

fn toggle_value(on: bool) -> String {
    if on {
        "true".to_owned()
    } else {
        "false".to_owned()
    }
}

enum FieldState {
    Text {
        key: String,
        label: String,
        input: Entity<TextInput>,
    },
    Toggle {
        key: String,
        label: String,
        on: bool,
    },
}

impl FieldState {
    fn key(&self) -> &str {
        match self {
            Self::Text { key, .. } | Self::Toggle { key, .. } => key,
        }
    }

    fn kind(&self) -> FieldKind {
        match self {
            Self::Text { .. } => FieldKind::Text,
            Self::Toggle { .. } => FieldKind::Toggle,
        }
    }
}

fn value_for<'a>(values: &'a [(String, String)], key: &str) -> Option<&'a str> {
    values
        .iter()
        .rev()
        .find(|(known, _)| known == key)
        .map(|(_, value)| value.as_str())
}

/// The returned values an action may apply: only known fields, normalized by kind, and none the
/// user changed while the action ran (the newer edit wins). A duplicate returned key keeps its
/// last value.
fn plan_action_values(
    fields: &[(String, FieldKind)],
    returned: Vec<(String, String)>,
    before: &[(String, String)],
    current: &[(String, String)],
) -> Vec<(String, String)> {
    let mut out: Vec<(String, String)> = Vec::new();
    for (key, value) in returned {
        let Some((_, kind)) = fields.iter().find(|(known, _)| known == &key) else {
            continue;
        };
        let value = match kind {
            FieldKind::Toggle => toggle_value(toggle_on(&value)),
            FieldKind::Text => value,
        };
        if value_for(before, &key) != value_for(current, &key) {
            continue;
        }
        if let Some((_, existing)) = out.iter_mut().find(|(known, _)| known == &key) {
            *existing = value;
        } else {
            out.push((key, value));
        }
    }
    out
}

struct StatusLine {
    text: String,
    error: bool,
}

pub(crate) struct PluginPanelWindow {
    plugin: Plugin,
    shell: Arc<dyn Shell>,
    title: String,
    body: String,
    fields: Vec<FieldState>,
    buttons: Vec<PanelButton>,
    status: Option<StatusLine>,
    busy: bool,
    /// Field values when the running action started, to keep edits made meanwhile.
    running_values: Option<Vec<(String, String)>>,
    focus: FocusHandle,
    scroll: ScrollHandle,
    cancel: Arc<AtomicBool>,
    tx: flume::Sender<Result<PanelActionOut, String>>,
    _subscriptions: Vec<Subscription>,
}

impl PluginPanelWindow {
    pub(crate) fn new(
        plugin: Plugin,
        shell: Arc<dyn Shell>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let panel = plugin.panel.clone().unwrap_or_else(|| Panel {
            title: plugin.label.clone(),
            body: String::new(),
            fields: Vec::new(),
            buttons: Vec::new(),
        });
        let saved = SettingsStore::global(cx)
            .read(cx)
            .settings
            .plugin_panel_values
            .clone();
        Self::prune_stale_values(&plugin, &panel, &saved, cx);
        let mut fields = Vec::new();
        let mut subscriptions = Vec::new();
        for field in panel.fields {
            let value = saved
                .get(&panel_value_key(&plugin, &field.key))
                .cloned()
                .unwrap_or(field.value);
            match field.kind {
                FieldKind::Text => {
                    let input = cx.new(|cx| {
                        let mut input = TextInput::new("", cx).key_stop();
                        input.set_text(value, cx);
                        input
                    });
                    let key = field.key.clone();
                    subscriptions.push(cx.subscribe_in(
                        &input,
                        window,
                        move |this, input, event: &InputEvent, window, cx| match event {
                            InputEvent::Changed | InputEvent::Confirm => {
                                let value = input.read(cx).committed_text();
                                this.save_value(&key, value, cx);
                            }
                            InputEvent::Cancel => window.remove_window(),
                        },
                    ));
                    fields.push(FieldState::Text {
                        key: field.key,
                        label: field.label,
                        input,
                    });
                }
                FieldKind::Toggle => fields.push(FieldState::Toggle {
                    key: field.key,
                    label: field.label,
                    on: toggle_on(&value),
                }),
            }
        }
        let (tx, rx) = flume::unbounded();
        let this = Self {
            plugin,
            shell,
            title: panel.title,
            body: panel.body,
            fields,
            buttons: panel.buttons,
            status: None,
            busy: false,
            running_values: None,
            focus: cx.focus_handle(),
            scroll: ScrollHandle::new(),
            cancel: Arc::new(AtomicBool::new(false)),
            tx,
            _subscriptions: subscriptions,
        };
        window.focus(&this.focus, cx);
        cx.spawn(async move |this, cx| {
            while let Ok(result) = rx.recv_async().await {
                if this
                    .update(cx, |this, cx| this.finish_action(result, cx))
                    .is_err()
                {
                    return;
                }
            }
        })
        .detach();
        this
    }

    /// Removes saved values for fields this version of the plugin no longer has.
    fn prune_stale_values(
        plugin: &Plugin,
        panel: &Panel,
        saved: &std::collections::BTreeMap<String, String>,
        cx: &mut Context<Self>,
    ) {
        let file = panel_file_name(plugin);
        if file.is_empty() {
            return;
        }
        let known_keys: Vec<String> = panel
            .fields
            .iter()
            .map(|field| panel_value_key(plugin, &field.key))
            .collect();
        let prefix = format!("{file}|");
        let stale: Vec<String> = saved
            .keys()
            .filter(|key| key.starts_with(&prefix) && !known_keys.contains(key))
            .cloned()
            .collect();
        if stale.is_empty() {
            return;
        }
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    for key in stale {
                        settings.plugin_panel_values.remove(&key);
                    }
                },
                cx,
            );
        });
    }

    fn save_value(&mut self, key: &str, value: String, cx: &mut Context<Self>) {
        self.save_values(&[(key.to_owned(), value)], cx);
    }

    /// Saves several field values with one settings update.
    fn save_values(&self, values: &[(String, String)], cx: &mut Context<Self>) {
        if values.is_empty() {
            return;
        }
        let entries: Vec<(String, String)> = values
            .iter()
            .map(|(key, value)| (panel_value_key(&self.plugin, key), value.clone()))
            .collect();
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |settings| {
                    for (key, value) in entries {
                        settings.plugin_panel_values.insert(key, value);
                    }
                },
                cx,
            );
        });
    }

    fn apply_value(&mut self, key: &str, value: &str, cx: &mut Context<Self>) {
        if let Some(field) = self.fields.iter_mut().find(|field| field.key() == key) {
            match field {
                FieldState::Text { input, .. } => {
                    input.update(cx, |input, cx| {
                        if input.text() != value {
                            input.set_text(value.to_owned(), cx);
                        }
                    });
                }
                FieldState::Toggle { on, .. } => *on = toggle_on(value),
            }
        }
    }

    fn set_toggle(&mut self, key: &str, want: bool, cx: &mut Context<Self>) {
        let Some(FieldState::Toggle { on, .. }) = self.fields.iter_mut().find(|f| f.key() == key)
        else {
            return;
        };
        *on = want;
        self.save_value(key, toggle_value(want), cx);
        cx.notify();
    }

    fn current_values(&self, cx: &App) -> Vec<(String, String)> {
        self.fields
            .iter()
            .map(|field| match field {
                FieldState::Text { key, input, .. } => {
                    (key.clone(), input.read(cx).committed_text())
                }
                FieldState::Toggle { key, on, .. } => (key.clone(), toggle_value(*on)),
            })
            .collect()
    }

    fn run_button(&mut self, action: &str, cx: &mut Context<Self>) {
        if self.busy {
            return;
        }
        self.busy = true;
        let values = self.current_values(cx);
        self.running_values = Some(values.clone());
        let plugin = self.plugin.clone();
        let shell = Arc::clone(&self.shell);
        let action = action.to_owned();
        let cancel = Arc::clone(&self.cancel);
        let tx = self.tx.clone();
        crate::explorer::spawn_thread("plugin-panel-action", move || {
            let result = crate::plugins::run_panel_action_until(
                &plugin,
                &action,
                &values,
                shell,
                Some(&cancel),
            );
            let _ = tx.send(result);
        });
        cx.notify();
    }

    fn finish_action(&mut self, result: Result<PanelActionOut, String>, cx: &mut Context<Self>) {
        self.busy = false;
        let before = self.running_values.take();
        match result {
            Ok(out) => {
                if let Some(body) = out.body {
                    self.body = body;
                }
                let current = self.current_values(cx);
                let before = before.unwrap_or_else(|| current.clone());
                let fields: Vec<(String, FieldKind)> = self
                    .fields
                    .iter()
                    .map(|field| (field.key().to_owned(), field.kind()))
                    .collect();
                let updates = plan_action_values(&fields, out.values, &before, &current);
                for (key, value) in &updates {
                    self.apply_value(key, value, cx);
                }
                self.save_values(&updates, cx);
                self.status = if out.status.is_empty() {
                    None
                } else {
                    Some(StatusLine {
                        text: out.status.join("\n"),
                        error: false,
                    })
                };
            }
            Err(err) => {
                self.status = Some(StatusLine {
                    text: err,
                    error: true,
                });
            }
        }
        cx.notify();
    }

    #[expect(
        clippy::unused_self,
        reason = "an action handler takes the window's view, as the other windows' do"
    )]
    fn close(&mut self, _: &PluginPanelClose, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }

    /// Tab: the panel's next control.
    #[expect(
        clippy::unused_self,
        reason = "an action handler takes the window's view, as the other windows' do"
    )]
    fn next_control(&mut self, _: &NextControl, window: &mut Window, cx: &mut Context<Self>) {
        crate::keynav::next(window, cx);
    }

    /// Shift+Tab: the panel's previous control.
    #[expect(
        clippy::unused_self,
        reason = "an action handler takes the window's view, as the other windows' do"
    )]
    fn prev_control(&mut self, _: &PrevControl, window: &mut Window, cx: &mut Context<Self>) {
        crate::keynav::prev(window, cx);
    }

    fn title_bar(&self, window: &Window) -> AnyElement {
        div()
            .flex_none()
            .h(px(sc(44.)))
            .flex()
            .items_center()
            .child(
                div()
                    .id("plugin-panel-titlebar")
                    .caption_area(gpui::WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(theme::s_16())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(
                        svg()
                            .path(Icon::Bolt.path())
                            .size(theme::icon())
                            .flex_none()
                            .text_color(theme::text_muted()),
                    )
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::fs_13())
                            .text_color(theme::text_muted())
                            .child(self.title.clone()),
                    ),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }

    fn render_field(field: &FieldState, window: &Window, cx: &mut Context<Self>) -> AnyElement {
        match field {
            FieldState::Text { key, label, input } => {
                let focused = input.focus_handle(cx).is_focused(window);
                let selector = format!("plugin-field {key}");
                let label = label.clone();
                div()
                    .flex()
                    .flex_col()
                    .gap(theme::s_4())
                    .when(crate::a11y::active(), |d| {
                        d.child(crate::a11y::label_scope(SharedString::from(label.clone())))
                    })
                    .child(
                        div()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_muted())
                            .child(label),
                    )
                    .child(
                        div()
                            .w(theme::scaled_px(320.))
                            .debug_selector(move || selector)
                            .child(
                                field_frame(focused)
                                    .w(theme::scaled_px(320.))
                                    .child(input.clone()),
                            ),
                    )
                    .when(crate::a11y::active(), |d| {
                        d.child(crate::a11y::end_label_scope())
                    })
                    .into_any_element()
            }
            FieldState::Toggle { key, label, on } => {
                let entity = cx.entity();
                let toggle_key = key.clone();
                Checkbox::new(
                    SharedString::from(format!("plugin-toggle {key}")),
                    SharedString::from(label.clone()),
                    *on,
                )
                .key_stop()
                .on_toggle(move |want, _, cx| {
                    let key = toggle_key.clone();
                    let _ = entity.update(cx, |this, cx| {
                        this.set_toggle(&key, want, cx);
                        true
                    });
                })
                .into_any_element()
            }
        }
    }

    fn render_buttons(&self, cx: &mut Context<Self>) -> AnyElement {
        let busy = self.busy;
        div()
            .flex()
            .items_center()
            .gap(theme::s_8())
            .children(self.buttons.iter().map(|button| {
                let action = button.action.clone();
                let selector = format!("plugin-button {}", button.action);
                Button::new(SharedString::from(selector), button.label.clone())
                    .key_stop()
                    .disabled(busy)
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        this.run_button(&action, cx);
                    }))
                    .into_any_element()
            }))
            .into_any_element()
    }

    fn render_status(&self) -> AnyElement {
        let (text, error) = self.status.as_ref().map_or_else(
            || (String::new(), false),
            |status| (status.text.clone(), status.error),
        );
        let spoken = SharedString::from(text);
        div()
            .id("plugin-panel-status")
            .debug_selector(|| "plugin-panel-status".to_owned())
            .a11y_live(gpui::Role::Status, spoken.clone())
            .text_size(theme::fs_12())
            .text_color(if error {
                theme::danger()
            } else {
                theme::text_muted()
            })
            .whitespace_normal()
            .child(spoken)
            .into_any_element()
    }
}

impl Render for PluginPanelWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        crate::keynav::set_view(Some(self.scroll.clone()));
        let body = div()
            .id("plugin-panel-body")
            .debug_selector(|| "plugin-panel-body".to_owned())
            .whitespace_normal()
            .a11y(gpui::Role::Label, SharedString::from(self.body.clone()))
            .child(self.body.clone());
        let fields: Vec<AnyElement> = self
            .fields
            .iter()
            .map(|field| Self::render_field(field, window, cx))
            .collect();
        div()
            .id("plugin-panel")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(Self::next_control))
            .on_action(cx.listener(Self::prev_control))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .a11y_lazy(gpui::Role::Dialog, {
                let title = self.title.clone();
                move || title
            })
            .child(self.title_bar(window))
            .child(
                div()
                    .id("plugin-panel-content")
                    .flex_1()
                    .min_h_0()
                    .m(theme::s_8())
                    .p(theme::s_16())
                    .rounded(theme::r_12())
                    .bg(theme::paper())
                    .overflow_y_scroll()
                    .track_scroll(&self.scroll)
                    .flex()
                    .flex_col()
                    .gap(theme::s_12())
                    .child(body)
                    .children(fields)
                    .child(self.render_buttons(cx))
                    .child(self.render_status()),
            )
            .children(crate::chrome::resize_frame(window))
    }
}

impl Focusable for PluginPanelWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for PluginPanelWindow {
    fn drop(&mut self) {
        // Closing the window stops an action still running from copying to the clipboard later.
        self.cancel.store(true, Ordering::Relaxed);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn values(pairs: &[(&str, &str)]) -> Vec<(String, String)> {
        pairs
            .iter()
            .map(|(key, value)| ((*key).to_owned(), (*value).to_owned()))
            .collect()
    }

    #[test]
    fn action_values_keep_known_fields_and_newer_edits() {
        let fields = vec![
            ("name".to_owned(), FieldKind::Text),
            ("loud".to_owned(), FieldKind::Toggle),
        ];
        let before = values(&[("name", "Ada"), ("loud", "false")]);
        // The user typed a new name while the action ran.
        let current = values(&[("name", "Grace"), ("loud", "false")]);
        let returned = values(&[("name", "Ada!"), ("loud", "yes"), ("typo", "ignored")]);
        assert_eq!(
            plan_action_values(&fields, returned, &before, &current),
            values(&[("loud", "false")])
        );

        let returned = values(&[("name", "Ada!"), ("name", "Ada?"), ("loud", "false")]);
        assert_eq!(
            plan_action_values(&fields, returned, &before, &before),
            values(&[("name", "Ada?"), ("loud", "false")])
        );
    }
}
