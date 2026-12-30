//! A smart folder of one color: every file and folder tagged `color`, wherever it is, in a
//! window of its own. The tags live in the settings (`tags.rs`); this window reads them again
//! whenever settings change, so a tag taken away elsewhere disappears here too.

use std::path::PathBuf;
use std::sync::Arc;

use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, FocusHandle, Focusable, KeyBinding, Render,
    Subscription, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div,
    prelude::*, px, size,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::chrome::ChromeExt as _;
use crate::explorer::{caption_buttons, spawn_thread};
use crate::settings::SettingsStore;
use crate::shell::Shell;
use crate::tags::{self, TagColor};
use crate::theme::{self, UiFont as _};

actions!(
    tags_window,
    [
        /// Escape or Ctrl+W: close the window.
        TagClose,
        /// F5: read the tagged paths again.
        TagReload
    ]
);

const CONTEXT: &str = "TaggedWindow";
const WIDTH: f32 = 760.;
const HEIGHT: f32 = 560.;
const MIN_WIDTH: f32 = 420.;
const MIN_HEIGHT: f32 = 260.;

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", TagClose, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", TagClose, Some(CONTEXT)),
        KeyBinding::new("f5", TagReload, Some(CONTEXT)),
    ]);
}

/// Opens the smart folder of `color`, on the window it was asked from.
pub(crate) fn open(
    color: TagColor,
    shell: Arc<dyn Shell>,
    cx: &mut App,
) -> Option<WindowHandle<TagWindow>> {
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
                title: Some(format!("{} - {}", color.label(), t!("tags.title")).into()),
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
            cx.new(|cx| TagWindow::new(color, shell, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle),
        Err(err) => {
            log::error!("cannot open the Tagged items window: {err:#}");
            None
        }
    }
}

/// One of the window's sizes at the interface scale.
fn sc(base: f32) -> f32 {
    f32::from(theme::scaled_px(base))
}

pub(crate) struct TagWindow {
    color: TagColor,
    shell: Arc<dyn Shell>,
    paths: Vec<PathBuf>,
    focus: FocusHandle,
    _settings: Subscription,
}

impl TagWindow {
    pub(crate) fn new(
        color: TagColor,
        shell: Arc<dyn Shell>,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let paths = tagged(cx, color);
        let this = Self {
            color,
            shell,
            paths,
            focus: cx.focus_handle(),
            _settings: {
                let store = SettingsStore::global(cx);
                cx.observe(&store, |this: &mut Self, store, cx| {
                    this.paths = store.read(cx).settings.tagged_paths(this.color);
                    cx.notify();
                })
            },
        };
        window.focus(&this.focus, cx);
        this
    }

    fn reload(&mut self, cx: &mut Context<Self>) {
        self.paths = tagged(cx, self.color);
        cx.notify();
    }

    #[expect(
        clippy::unused_self,
        reason = "an action handler takes the window's view, as the other windows' do"
    )]
    fn close(&mut self, _: &TagClose, window: &mut Window, _: &mut Context<Self>) {
        window.remove_window();
    }

    fn open_item(&mut self, path: PathBuf, _: &ClickEvent, _: &mut Window, _: &mut Context<Self>) {
        if arke_core::archive_path::in_archive(&path) {
            return;
        }
        let shell = Arc::clone(&self.shell);
        spawn_thread("tag-open", move || {
            if let Err(err) = shell.open(&path, None) {
                log::info!("cannot open {}: {err}", path.display());
            }
        });
    }

    fn title_bar(&self, window: &Window) -> AnyElement {
        let title = format!("{} - {}", self.color.label(), t!("tags.title"));
        div()
            .flex_none()
            .h(px(sc(44.)))
            .flex()
            .items_center()
            .child(
                div()
                    .id("tags-titlebar")
                    .caption_area(gpui::WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(theme::s_16())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(tags::dot(self.color, theme::icon()))
                    .child(
                        div()
                            .min_w_0()
                            .truncate()
                            .text_size(theme::fs_13())
                            .text_color(theme::text_muted())
                            .child(title),
                    ),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }

    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let count = self.paths.len();
        div()
            .flex_none()
            .mx(theme::s_8())
            .mt(theme::s_8())
            .px(theme::s_16())
            .py(theme::s_12())
            .rounded(theme::r_12())
            .bg(theme::paper())
            .flex()
            .items_center()
            .gap(theme::s_12())
            .child(tags::dot(self.color, theme::s_12()))
            .child(
                div()
                    .flex_1()
                    .min_w_0()
                    .flex()
                    .flex_col()
                    .gap(theme::s_2())
                    .child(
                        div()
                            .text_size(theme::fs_14())
                            .text_color(theme::text())
                            .child(tn!("tags.items", count).into_owned()),
                    )
                    .child(
                        div()
                            .text_size(theme::fs_12())
                            .text_color(theme::text_muted())
                            .child(t!("tags.open_hint").into_owned()),
                    ),
            )
            .when(count > 0, |d| {
                d.child(
                    crate::components::Button::new("tags-reload", t!("tags.reload").into_owned())
                        .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.reload(cx))),
                )
            })
            .into_any_element()
    }

    fn results(&self, cx: &mut Context<Self>) -> AnyElement {
        let mut list = div()
            .id("tags-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col();
        if self.paths.is_empty() {
            list = list.child(
                div()
                    .p(theme::s_24())
                    .text_size(theme::fs_13())
                    .text_color(theme::text_muted())
                    .child(t!("tags.none").into_owned()),
            );
        } else {
            for (ix, path) in self.paths.iter().cloned().enumerate() {
                let parent = path.parent().map_or_default(|p| p.display().to_string());
                let name = path.file_name().map_or_else(
                    || path.display().to_string(),
                    |n| n.to_string_lossy().into_owned(),
                );
                let spoken = format!("{name}, {parent}");
                list = list.child(
                    div()
                        .id(("tag-item", ix))
                        .debug_selector(move || format!("tag-item:{ix}"))
                        .a11y_text(move || spoken)
                        .px(theme::s_24())
                        .py(theme::s_6())
                        .flex()
                        .flex_col()
                        .gap(theme::s_2())
                        .rounded(theme::r_8())
                        .cursor_pointer()
                        .hover(|d| d.bg(theme::wash()))
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(theme::fs_13())
                                .text_color(theme::text())
                                .child(name),
                        )
                        .child(
                            div()
                                .min_w_0()
                                .truncate()
                                .text_size(theme::fs_12())
                                .text_color(theme::text_muted())
                                .child(parent),
                        )
                        .on_click(cx.listener(move |this, e: &ClickEvent, window, cx| {
                            if e.click_count() == 2 {
                                this.open_item(path.clone(), e, window, cx);
                            }
                        })),
                );
            }
        }
        div()
            .flex_1()
            .min_h_0()
            .mx(theme::s_8())
            .my(theme::s_8())
            .rounded(theme::r_12())
            .bg(theme::paper())
            .overflow_hidden()
            .child(list)
            .into_any_element()
    }
}

/// The paths tagged `color`, as settings has them now.
fn tagged(cx: &mut Context<TagWindow>, color: TagColor) -> Vec<PathBuf> {
    SettingsStore::global(cx)
        .read(cx)
        .settings
        .tagged_paths(color)
}

impl Render for TagWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        div()
            .id("tagged-window")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(|this, _: &TagReload, _, cx| this.reload(cx)))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(self.title_bar(window))
            .child(self.header(cx))
            .child(self.results(cx))
            .children(crate::chrome::resize_frame(window))
    }
}

impl Focusable for TagWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}
