//! A treemap of a folder: the space each folder and file directly inside it takes, as tiles.
//!
//! Tiles are laid out with the squarified algorithm in `layout`. Clicking a folder drills into
//! it; Up goes back to the parent. The walk is the same one Properties uses (`dirsize::usage`):
//! it reads names and sizes only, never file contents, does not follow links, and gives cloud
//! placeholders their logical size without downloading them.

mod layout;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use arke_core::dirsize::{self, Usage};
use arke_core::entry::EntryKind;
use arke_core::format::{format_count, format_size};
use arke_core::fs::Fs;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, FocusHandle, Focusable, KeyBinding, Render,
    TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div, prelude::*,
    px, relative, size, svg,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::chrome::ChromeExt as _;
use crate::explorer::{caption_buttons, spawn_thread};
use crate::theme::{self, UiFont as _};

actions!(
    treemap,
    [
        /// Escape: stop the walk while it runs, else close the window.
        TreemapEscape,
        /// Ctrl+W: close the window (and stop the walk).
        TreemapClose,
        /// F5 or the button: walk the folder again.
        TreemapRescan,
        /// Backspace or Alt+Up: the folder above this one.
        TreemapUp
    ]
);

const CONTEXT: &str = "Treemap";
const WIDTH: f32 = 900.;
const HEIGHT: f32 = 640.;
const MIN_WIDTH: f32 = 480.;
const MIN_HEIGHT: f32 = 320.;
const PROGRESS_EVERY: Duration = Duration::from_millis(100);
/// At most this many tiles are drawn; the smallest are summed into "Other".
const MAX_TILES: usize = 72;
/// The logical aspect of the tile area, used to keep tiles roughly square at a normal window size.
const ASPECT: f64 = 1.6;

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", TreemapEscape, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", TreemapClose, Some(CONTEXT)),
        KeyBinding::new("f5", TreemapRescan, Some(CONTEXT)),
        KeyBinding::new("backspace", TreemapUp, Some(CONTEXT)),
    ]);
}

enum Msg {
    Progress(u64, Usage),
    Done(u64, Option<Data>),
}

enum Phase {
    Scanning,
    Done(Data),
    Cancelled,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum ItemKind {
    Folder,
    File,
    Other,
}

#[derive(Clone, Debug)]
struct Item {
    path: Option<PathBuf>,
    name: String,
    bytes: u64,
    kind: ItemKind,
}

impl Item {
    fn folder(path: PathBuf, bytes: u64) -> Self {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        Self {
            path: Some(path),
            name,
            bytes,
            kind: ItemKind::Folder,
        }
    }

    fn file(path: PathBuf, bytes: u64) -> Self {
        let name = path.file_name().map_or_else(
            || path.display().to_string(),
            |name| name.to_string_lossy().into_owned(),
        );
        Self {
            path: Some(path),
            name,
            bytes,
            kind: ItemKind::File,
        }
    }

    fn other(bytes: u64) -> Self {
        Self {
            path: None,
            name: String::new(),
            bytes,
            kind: ItemKind::Other,
        }
    }
}

#[derive(Clone, Debug)]
struct Data {
    usage: Usage,
    items: Vec<Item>,
}

impl Data {
    fn total(&self) -> u64 {
        self.usage
            .bytes
            .max(self.items.iter().map(|i| i.bytes).sum())
    }
}

/// Opens the treemap window for `root` (a folder).
pub(crate) fn open(
    fs: Arc<dyn Fs>,
    root: PathBuf,
    cx: &mut App,
) -> Option<WindowHandle<TreemapWindow>> {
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
                title: Some(t!("treemap.title").into_owned().into()),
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
            cx.new(|cx| TreemapWindow::new(fs, root, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle),
        Err(err) => {
            log::error!("cannot open the treemap window: {err:#}");
            None
        }
    }
}

/// One of the window's sizes at the interface scale.
fn sc(base: f32) -> f32 {
    f32::from(theme::scaled_px(base))
}

pub(crate) struct TreemapWindow {
    root: PathBuf,
    fs: Arc<dyn Fs>,
    focus: FocusHandle,
    phase: Phase,
    progress: Usage,
    cancel: Option<Arc<AtomicBool>>,
    generation: u64,
    tx: flume::Sender<Msg>,
}

impl TreemapWindow {
    pub(crate) fn new(
        fs: Arc<dyn Fs>,
        root: PathBuf,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) -> Self {
        let (tx, rx) = flume::unbounded();
        let mut this = Self {
            root,
            fs,
            focus: cx.focus_handle(),
            phase: Phase::Scanning,
            progress: Usage::default(),
            cancel: None,
            generation: 0,
            tx,
        };
        window.focus(&this.focus, cx);
        this.start(cx);
        cx.spawn(async move |this, cx| {
            while let Ok(msg) = rx.recv_async().await {
                if this.update(cx, |this, cx| this.handle(msg, cx)).is_err() {
                    return;
                }
            }
        })
        .detach();
        this
    }

    fn start(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        if let Some(old) = self.cancel.take() {
            old.store(true, Ordering::Relaxed);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(Arc::clone(&cancel));
        self.phase = Phase::Scanning;
        self.progress = Usage::default();
        let fs = Arc::clone(&self.fs);
        let root = self.root.clone();
        let tx = self.tx.clone();
        spawn_thread("treemap", move || {
            let mut last = Instant::now();
            let data = scan(&*fs, &root, &cancel, |usage| {
                if last.elapsed() >= PROGRESS_EVERY {
                    last = Instant::now();
                    let _ = tx.send(Msg::Progress(generation, usage));
                }
            });
            let _ = tx.send(Msg::Done(generation, data));
        });
        cx.notify();
    }

    fn handle(&mut self, msg: Msg, cx: &mut Context<Self>) {
        match msg {
            Msg::Progress(generation, usage) if generation == self.generation => {
                if matches!(self.phase, Phase::Scanning) {
                    self.progress = usage;
                    cx.notify();
                }
            }
            Msg::Done(generation, data) if generation == self.generation => {
                self.cancel = None;
                if !matches!(self.phase, Phase::Cancelled) {
                    self.phase = match data {
                        Some(data) => Phase::Done(data),
                        None => Phase::Cancelled,
                    };
                }
                cx.notify();
            }
            Msg::Progress(..) | Msg::Done(..) => {}
        }
    }

    fn stop(&mut self, cx: &mut Context<Self>) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
            self.phase = Phase::Cancelled;
            cx.notify();
        }
    }

    fn escape(&mut self, _: &TreemapEscape, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Scanning) {
            self.stop(cx);
        } else {
            window.remove_window();
        }
    }

    fn close(&mut self, _: &TreemapClose, window: &mut Window, _: &mut Context<Self>) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        window.remove_window();
    }

    fn rescan(&mut self, _: &TreemapRescan, _: &mut Window, cx: &mut Context<Self>) {
        self.start(cx);
    }

    fn up(&mut self, _: &TreemapUp, _: &mut Window, cx: &mut Context<Self>) {
        if let Some(parent) = self.root.parent() {
            self.root = parent.to_path_buf();
            self.start(cx);
        }
    }

    fn drill(&mut self, path: PathBuf, cx: &mut Context<Self>) {
        self.root = path;
        self.start(cx);
    }

    fn status(&self) -> String {
        match &self.phase {
            Phase::Scanning => {
                t!("treemap.scanning", size = format_size(self.progress.bytes)).into_owned()
            }
            Phase::Done(data) => {
                let mut said = t!(
                    "treemap.total",
                    size = format_size(data.total()),
                    files = format_count(usize::try_from(data.usage.files).unwrap_or(usize::MAX))
                )
                .into_owned();
                if data.usage.partial {
                    said.push_str(" · ");
                    said.push_str(&t!("treemap.partial"));
                }
                said
            }
            Phase::Cancelled => t!("dupes.cancelled").into_owned(),
        }
    }

    fn title_bar(window: &Window) -> AnyElement {
        div()
            .flex_none()
            .h(px(sc(44.)))
            .flex()
            .items_center()
            .child(
                div()
                    .id("treemap-titlebar")
                    .caption_area(gpui::WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(theme::s_16())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(
                        svg()
                            .path(Icon::ViewGrid.path())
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
                            .child(t!("treemap.title").to_string()),
                    ),
            )
            .child(div().pr(theme::s_8()).child(caption_buttons(window)))
            .into_any_element()
    }

    fn header(&self, cx: &mut Context<Self>) -> AnyElement {
        let scanning = matches!(self.phase, Phase::Scanning);
        let said = self.status();
        let mut status = div()
            .flex()
            .flex_col()
            .gap(theme::s_2())
            .min_w_0()
            .flex_1()
            .child(
                div()
                    .id("treemap-root")
                    .debug_selector(|| "treemap-root".to_owned())
                    .min_w_0()
                    .truncate()
                    .text_size(theme::fs_14())
                    .text_color(theme::text())
                    .child(self.root.display().to_string()),
            )
            .child(
                div()
                    .id("treemap-status")
                    .debug_selector(|| "treemap-status".to_owned())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .a11y_live(gpui::Role::Status, said.clone())
                    .child(said),
            );
        if self.root.parent().is_none() {
            status = status.child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_subtle())
                    .child(t!("treemap.notes").to_string()),
            );
        }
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
            .child(
                svg()
                    .path(Icon::ViewGrid.path())
                    .size(theme::icon_lg())
                    .flex_none()
                    .text_color(theme::text_muted()),
            )
            .child(status)
            .child(
                div()
                    .flex_none()
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .when(self.root.parent().is_some(), |d| {
                        d.child(
                            crate::components::Button::new(
                                "treemap-up",
                                t!("treemap.up").into_owned(),
                            )
                            .on_click(cx.listener(
                                |this, _: &ClickEvent, window, cx| {
                                    this.up(&TreemapUp, window, cx);
                                },
                            )),
                        )
                    })
                    .when(scanning, |d| {
                        d.child(
                            crate::components::Button::new(
                                "treemap-stop",
                                t!("props.stop").into_owned(),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stop(cx))),
                        )
                    })
                    .when(!scanning, |d| {
                        d.child(
                            crate::components::Button::new(
                                "treemap-rescan",
                                t!("dupes.rescan").into_owned(),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.start(cx))),
                        )
                    }),
            )
            .into_any_element()
    }

    #[expect(
        clippy::too_many_lines,
        reason = "the tiles' sizing, labels and click handling are laid out in one place"
    )]
    fn tiles(&self, cx: &mut Context<Self>) -> AnyElement {
        let data = match &self.phase {
            Phase::Done(data) if !data.items.is_empty() => data,
            Phase::Done(_) => {
                return div()
                    .flex_1()
                    .flex()
                    .items_center()
                    .justify_center()
                    .text_color(theme::text_muted())
                    .child(t!("treemap.empty").to_string())
                    .into_any_element();
            }
            Phase::Scanning | Phase::Cancelled => {
                return div().flex_1().into_any_element();
            }
        };
        let total = data.total();
        let weights: Vec<u64> = data.items.iter().map(|item| item.bytes).collect();
        let rects = layout::squarify(&weights, ASPECT, 1.);
        let gap = 0.003;
        let mut area = div()
            .id("treemap-area")
            .flex_1()
            .relative()
            .mx(theme::s_8())
            .mb(theme::s_8())
            .overflow_hidden()
            .rounded(theme::r_12())
            .bg(theme::wash());
        for (ix, (item, rect)) in data.items.iter().zip(rects).enumerate() {
            let x = (rect.x / ASPECT + gap).clamp(0., 1.);
            let y = (rect.y + gap).clamp(0., 1.);
            let w = (rect.w / ASPECT - gap * 2.).max(0.);
            let h = (rect.h - gap * 2.).max(0.);
            let percent = item
                .bytes
                .saturating_mul(100)
                .checked_div(total)
                .unwrap_or(0);
            let name = if item.kind == ItemKind::Other {
                t!("treemap.other").into_owned()
            } else {
                item.name.clone()
            };
            let label = format!("{name}, {}, {percent}%", format_size(item.bytes));
            let folder = item.kind == ItemKind::Folder;
            let path = item.path.clone();
            let mut tile = div()
                .id(("treemap-tile", ix))
                .debug_selector(move || format!("treemap-tile:{ix}"))
                .absolute()
                .left(relative(x as f32))
                .top(relative(y as f32))
                .w(relative(w as f32))
                .h(relative(h as f32))
                .overflow_hidden()
                .rounded(theme::r_4())
                .border_1()
                .border_color(theme::line())
                .p(theme::s_4())
                .text_size(theme::fs_11())
                .text_color(theme::text())
                .bg(match item.kind {
                    ItemKind::Folder => theme::signal_wash(),
                    ItemKind::File => theme::paper(),
                    ItemKind::Other => theme::wash(),
                })
                .a11y(
                    if folder {
                        gpui::Role::Button
                    } else {
                        gpui::Role::Label
                    },
                    label,
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .font_weight(theme::FW_STRONG)
                        .child(name),
                )
                .child(
                    div()
                        .min_w_0()
                        .truncate()
                        .text_color(theme::text_muted())
                        .child(format!("{} · {percent}%", format_size(item.bytes))),
                );
            if folder {
                tile = tile
                    .cursor_pointer()
                    .hover(|d| d.bg(theme::signal_tint()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if let Some(path) = path.clone() {
                            this.drill(path, cx);
                        }
                    }));
            }
            area = area.child(tile);
        }
        area.into_any_element()
    }
}

impl Render for TreemapWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        window.set_window_title(&format!(
            "{} — {}",
            t!("treemap.title"),
            self.root.display()
        ));
        div()
            .id("treemap")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::escape))
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(Self::rescan))
            .on_action(cx.listener(Self::up))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .a11y_lazy(gpui::Role::Dialog, || t!("treemap.title").into_owned())
            .child(Self::title_bar(window))
            .child(self.header(cx))
            .child(self.tiles(cx))
            .children(crate::chrome::resize_frame(window))
    }
}

impl Focusable for TreemapWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for TreemapWindow {
    fn drop(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// Walks `root`, collecting the folders and files directly inside it. `None` when cancelled.
fn scan(
    fs: &dyn Fs,
    root: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Usage),
) -> Option<Data> {
    let space = dirsize::usage(fs, root, 0, cancel, &mut |space| progress(space.usage))?;
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    let mut items: Vec<Item> = space
        .children
        .iter()
        .filter(|(_, bytes)| *bytes > 0)
        .map(|(path, bytes)| Item::folder(path.clone(), *bytes))
        .collect();
    if let Ok(entries) = fs.read_dir(root) {
        for entry in entries {
            match entry {
                Ok(entry) if matches!(entry.kind, EntryKind::File) && entry.size > 0 => {
                    items.push(Item::file(root.join(&*entry.name), entry.size));
                }
                Ok(_) | Err(_) => {}
            }
        }
    }
    // A listing that failed halfway, or a size that changed during the walk: show the rest as one
    // tile so the areas still add up to the total.
    let listed = items.iter().map(|item| item.bytes).sum::<u64>();
    if space.usage.bytes > listed {
        items.push(Item::other(space.usage.bytes - listed));
    }
    items.sort_by(|a, b| b.bytes.cmp(&a.bytes).then_with(|| a.name.cmp(&b.name)));
    if items.len() > MAX_TILES {
        let rest = items[MAX_TILES..]
            .iter()
            .map(|item| item.bytes)
            .sum::<u64>();
        items.truncate(MAX_TILES);
        if rest > 0 {
            items.push(Item::other(rest));
        }
    }
    Some(Data {
        usage: space.usage,
        items,
    })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_layout_uses_the_same_units_as_the_area() {
        let rects = layout::squarify(&[50, 50], 160., 100.);
        assert_eq!(rects.len(), 2);
        assert!((rects.iter().map(|r| r.w * r.h).sum::<f64>() - 16_000.).abs() < 0.001);
    }
}
