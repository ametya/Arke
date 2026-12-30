//! A treemap of a folder: the space every folder and file below it takes, as nested tiles.
//!
//! Tiles are laid out with the squarified algorithm in `layout`; a folder's children are drawn
//! inside its tile, down to the tiles too small to show them. Clicking a folder drills into it;
//! Up goes back to the parent. The walk reads names and sizes only, never file contents, does not
//! follow links, and gives cloud placeholders their logical size without downloading them.

mod layout;

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use arke_core::dirsize::Usage;
use arke_core::entry::EntryKind;
use arke_core::format::{format_count, format_size};
use arke_core::fs::Fs;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, FocusHandle, Focusable, KeyBinding, Render,
    SharedString, TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div,
    prelude::*, px, relative, size, svg,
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
/// At most this many tiles are drawn at one level; the smallest are summed into "Other".
const MAX_TILES: usize = 72;
/// Deepest level drawn nested inside its folders' tiles.
const MAX_DEPTH: usize = 8;
/// Smallest share of the area a folder's tile must cover to draw its children inside it.
const MIN_NEST_AREA: f64 = 0.015;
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
struct Node {
    path: Option<PathBuf>,
    name: String,
    bytes: u64,
    kind: ItemKind,
    /// Indices of the items directly inside this one, biggest first.
    children: Vec<usize>,
    parent: Option<usize>,
}

#[derive(Clone, Debug)]
struct Data {
    usage: Usage,
    /// The root is index 0; every other node names its parent and its children.
    nodes: Vec<Node>,
}

impl Data {
    fn total(&self) -> u64 {
        self.usage
            .bytes
            .max(self.nodes.first().map_or(0, |node| node.bytes))
    }

    fn has_tiles(&self) -> bool {
        self.nodes
            .first()
            .is_some_and(|root| root.children.iter().any(|&ix| self.nodes[ix].bytes > 0))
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

    fn tiles(&self, cx: &mut Context<Self>) -> AnyElement {
        let data = match &self.phase {
            Phase::Done(data) if data.has_tiles() => data,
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
        let place = layout::Rect {
            x: 0.,
            y: 0.,
            w: 1.,
            h: 1.,
        };
        let tiles = Self::level_tiles(data, 0, "", place, 0, total, cx);
        div()
            .id("treemap-area")
            .flex_1()
            .relative()
            .mx(theme::s_8())
            .mb(theme::s_8())
            .overflow_hidden()
            .rounded(theme::r_12())
            .bg(theme::wash())
            .children(tiles)
            .into_any_element()
    }

    /// Tiles for the children of `parent`, placed inside `place` (fractions of the area), with
    /// `prefix` keeping their ids apart from other levels'. `depth` is how deep inside the tree.
    #[expect(
        clippy::too_many_lines,
        reason = "one tile's look, nested children and click handling, read top to bottom"
    )]
    fn level_tiles(
        data: &Data,
        parent: usize,
        prefix: &str,
        place: layout::Rect,
        depth: usize,
        total: u64,
        cx: &mut Context<Self>,
    ) -> Vec<AnyElement> {
        let node = &data.nodes[parent];
        let mut ids: Vec<usize> = node
            .children
            .iter()
            .copied()
            .filter(|&ix| data.nodes[ix].bytes > 0)
            .collect();
        let mut rest = 0u64;
        if ids.len() > MAX_TILES {
            rest = ids[MAX_TILES..]
                .iter()
                .map(|&ix| data.nodes[ix].bytes)
                .sum();
            ids.truncate(MAX_TILES);
        }
        let mut weights: Vec<u64> = ids.iter().map(|&ix| data.nodes[ix].bytes).collect();
        if rest > 0 {
            weights.push(rest);
        }
        if weights.is_empty() {
            return Vec::new();
        }
        let (lw, lh) = (place.w * ASPECT, place.h);
        let rects = layout::squarify(&weights, lw, lh);
        let gap = 0.003;
        let mut out = Vec::with_capacity(weights.len());
        for (ix, rect) in rects.into_iter().enumerate() {
            let tile_place = layout::Rect {
                x: place.x + (rect.x / lw) * place.w,
                y: place.y + (rect.y / lh) * place.h,
                w: (rect.w / lw) * place.w,
                h: (rect.h / lh) * place.h,
            };
            let x = (tile_place.x + gap).clamp(0., 1.);
            let y = (tile_place.y + gap).clamp(0., 1.);
            let w = (tile_place.w - gap * 2.).max(0.);
            let h = (tile_place.h - gap * 2.).max(0.);
            let child = ids.get(ix).copied();
            let (bytes, kind, name, path) = match child {
                Some(child) => {
                    let node = &data.nodes[child];
                    (node.bytes, node.kind, node.name.clone(), node.path.clone())
                }
                None => (
                    rest,
                    ItemKind::Other,
                    t!("treemap.other").into_owned(),
                    None,
                ),
            };
            let percent = bytes.saturating_mul(100).checked_div(total).unwrap_or(0);
            let label = format!("{name}, {}, {percent}%", format_size(bytes));
            let folder = kind == ItemKind::Folder && path.is_some();
            let nested = folder
                && depth < MAX_DEPTH
                && tile_place.w * tile_place.h >= MIN_NEST_AREA
                && child.is_some_and(|child| {
                    data.nodes[child]
                        .children
                        .iter()
                        .any(|&ix| data.nodes[ix].bytes > 0)
                });
            let key = format!("{prefix}{ix}");
            let mut tile = div()
                .id(SharedString::from(format!("treemap-tile-{key}")))
                .debug_selector({
                    let key = key.clone();
                    move || format!("treemap-tile:{key}")
                })
                .absolute()
                .left(relative(x as f32))
                .top(relative(y as f32))
                .w(relative(w as f32))
                .h(relative(h as f32))
                .overflow_hidden()
                .rounded(theme::r_4())
                .border_1()
                .border_color(theme::line())
                .p(if depth == 0 {
                    theme::s_4()
                } else {
                    theme::s_2()
                })
                .text_size(theme::fs_11())
                .text_color(theme::text())
                .bg(match kind {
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
                );
            if nested && let Some(child) = child {
                tile = tile
                    .flex()
                    .flex_col()
                    .gap(theme::s_2())
                    .child(
                        div()
                            .flex()
                            .items_center()
                            .gap(theme::s_4())
                            .min_w_0()
                            .child(
                                div()
                                    .min_w_0()
                                    .truncate()
                                    .font_weight(theme::FW_STRONG)
                                    .child(name),
                            )
                            .child(
                                div()
                                    .flex_none()
                                    .text_color(theme::text_muted())
                                    .child(format!("{percent}%")),
                            ),
                    )
                    .child(
                        div()
                            .relative()
                            .flex_1()
                            .min_w_0()
                            .min_h_0()
                            .overflow_hidden()
                            .children(Self::level_tiles(
                                data,
                                child,
                                &format!("{key}-"),
                                layout::Rect {
                                    x: 0.,
                                    y: 0.,
                                    w: 1.,
                                    h: 1.,
                                },
                                depth + 1,
                                total,
                                cx,
                            )),
                    );
            } else {
                tile = tile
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
                            .child(format!("{} · {percent}%", format_size(bytes))),
                    );
            }
            if folder {
                let nested_click = depth > 0;
                tile = tile
                    .cursor_pointer()
                    .hover(|d| d.bg(theme::signal_tint()))
                    .on_click(cx.listener(move |this, _: &ClickEvent, _, cx| {
                        if nested_click {
                            cx.stop_propagation();
                        }
                        if let Some(path) = path.clone() {
                            this.drill(path, cx);
                        }
                    }));
            }
            out.push(tile.into_any_element());
        }
        out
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

/// Walks `root` and everything below it, collecting the tree of folders and files. `None` when
/// cancelled.
fn scan(
    fs: &dyn Fs,
    root: &Path,
    cancel: &AtomicBool,
    mut progress: impl FnMut(Usage),
) -> Option<Data> {
    if arke_core::archive_path::in_archive(root) {
        return None;
    }
    let root_name = root.file_name().map_or_else(
        || root.display().to_string(),
        |name| name.to_string_lossy().into_owned(),
    );
    let mut nodes = vec![Node {
        path: Some(root.to_path_buf()),
        name: root_name,
        bytes: 0,
        kind: ItemKind::Folder,
        children: Vec::new(),
        parent: None,
    }];
    let mut order = vec![0usize];
    let mut stack = vec![(0usize, root.to_path_buf())];
    let mut usage = Usage::default();
    let mut last = Instant::now();
    while let Some((parent, dir)) = stack.pop() {
        if cancel.load(Ordering::Relaxed) {
            return None;
        }
        let mut children = Vec::new();
        match fs.read_dir(&dir) {
            Ok(entries) => {
                for entry in entries {
                    let Ok(entry) = entry else {
                        usage.partial = true;
                        continue;
                    };
                    match entry.kind {
                        EntryKind::File => {
                            usage.files += 1;
                            usage.bytes += entry.size;
                            if entry.size == 0 {
                                continue;
                            }
                            let ix = nodes.len();
                            nodes.push(Node {
                                path: Some(dir.join(&*entry.name)),
                                name: entry.name.to_string(),
                                bytes: entry.size,
                                kind: ItemKind::File,
                                children: Vec::new(),
                                parent: Some(parent),
                            });
                            order.push(ix);
                            children.push(ix);
                        }
                        EntryKind::Dir => {
                            usage.folders += 1;
                            let path = dir.join(&*entry.name);
                            let ix = nodes.len();
                            nodes.push(Node {
                                path: Some(path.clone()),
                                name: entry.name.to_string(),
                                bytes: 0,
                                kind: ItemKind::Folder,
                                children: Vec::new(),
                                parent: Some(parent),
                            });
                            order.push(ix);
                            children.push(ix);
                            stack.push((ix, path));
                        }
                        EntryKind::Link { .. } => {}
                    }
                }
            }
            Err(_) => usage.partial = true,
        }
        nodes[parent].children = children;
        if last.elapsed() >= PROGRESS_EVERY {
            last = Instant::now();
            progress(usage);
        }
    }
    if cancel.load(Ordering::Relaxed) {
        return None;
    }
    // The children were created after their parents: adding up from the end gives every folder
    // its total.
    for &ix in order.iter().rev() {
        if let Some(parent) = nodes[ix].parent {
            let bytes = nodes[ix].bytes;
            nodes[parent].bytes += bytes;
        }
    }
    for ix in 0..nodes.len() {
        let mut children = std::mem::take(&mut nodes[ix].children);
        children.sort_by(|&a, &b| {
            nodes[b]
                .bytes
                .cmp(&nodes[a].bytes)
                .then_with(|| nodes[a].name.cmp(&nodes[b].name))
        });
        nodes[ix].children = children;
    }
    progress(usage);
    Some(Data { usage, nodes })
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
