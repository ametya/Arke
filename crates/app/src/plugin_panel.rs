//! A read-only panel a plugin declares: its title and text, in a window of its own.

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::chrome::ChromeExt as _;
use crate::explorer::caption_buttons;
use crate::plugins::Panel;
use crate::theme::{self, UiFont as _};
use gpui::{
    AnyElement, App, Bounds, Context, FocusHandle, Focusable, KeyBinding, Render, TitlebarOptions,
    Window, WindowBounds, WindowHandle, WindowOptions, actions, div, prelude::*, px, size, svg,
};

actions!(
    plugin_panel,
    [
        /// Escape or Ctrl+W: close the window.
        PluginPanelClose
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
    ]);
}

pub(crate) fn open(panel: Panel, cx: &mut App) -> Option<WindowHandle<PluginPanelWindow>> {
    let display = cx.active_window().and_then(|handle| {
        handle
            .update(cx, |_, window, cx| window.display(cx).map(|d| d.id()))
            .ok()
            .flatten()
    });
    let bounds = Bounds::centered(display, size(px(sc(WIDTH)), px(sc(HEIGHT))), cx);
    let opened = cx.open_window(
        WindowOptions {
            window_bounds: Some(WindowBounds::Windowed(bounds)),
            display_id: display,
            titlebar: Some(TitlebarOptions {
                title: Some(panel.title.clone().into()),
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
            cx.new(|cx| PluginPanelWindow::new(panel, window, cx))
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

pub(crate) struct PluginPanelWindow {
    panel: Panel,
    focus: FocusHandle,
}

impl PluginPanelWindow {
    pub(crate) fn new(panel: Panel, window: &mut Window, cx: &mut Context<Self>) -> Self {
        let this = Self {
            panel,
            focus: cx.focus_handle(),
        };
        window.focus(&this.focus, cx);
        this
    }

    #[expect(
        clippy::unused_self,
        reason = "an action handler takes the window's view, as the other windows' do"
    )]
    fn close(&mut self, _: &PluginPanelClose, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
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
                            .child(self.panel.title.clone()),
                    ),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }
}

impl Render for PluginPanelWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        div()
            .id("plugin-panel")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .a11y_lazy(gpui::Role::Dialog, {
                let title = self.panel.title.clone();
                move || title
            })
            .child(self.title_bar(window))
            .child(
                div()
                    .id("plugin-panel-body")
                    .flex_1()
                    .m(theme::s_8())
                    .p(theme::s_16())
                    .rounded(theme::r_12())
                    .bg(theme::paper())
                    .overflow_y_scroll()
                    .whitespace_normal()
                    .a11y(gpui::Role::Label, self.panel.body.clone())
                    .child(self.panel.body.clone()),
            )
            .children(crate::chrome::resize_frame(window))
    }
}

impl Focusable for PluginPanelWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
