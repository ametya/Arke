//! "Find duplicates": a window of its own listing files that hold exactly the same bytes.
//!
//! Opened from a folder's or the folder background's context menu. The search runs in the
//! background (`arke_core::dupes`): only files of the same size are compared, first by their
//! first 64 KiB and then, when those match, by a full SHA-256. Cloud files whose content is not
//! on this device are never opened, links and junctions are not followed, and a file that is
//! written while it is read is left out rather than grouped wrongly. Stop cancels the walk and
//! leaves the window open, ready to search again.
//!
//! The list is grouped by contents, biggest waste first: for each group every copy, with its full
//! path. Nothing is deleted here: the window only says what is repeated, so a file is never
//! removed by a click in a list of hashes.

use std::path::PathBuf;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};
use std::time::{Duration, Instant};

use arke_core::dupes::{self, Group, Options, Progress, Report};
use arke_core::format::{format_count, format_size};
use arke_core::fs::Fs;
use gpui::{
    AnyElement, App, Bounds, ClickEvent, Context, FocusHandle, Focusable, KeyBinding, Render,
    TitlebarOptions, Window, WindowBounds, WindowHandle, WindowOptions, actions, div, prelude::*,
    px, size, svg,
};
use rust_i18n::t;

use crate::a11y::A11yExt as _;
use crate::assets::Icon;
use crate::chrome::ChromeExt as _;
use crate::explorer::{caption_buttons, spawn_thread};
use crate::theme::{self, UiFont as _};

actions!(
    duplicate_finder,
    [
        /// Escape: stop the search while it runs, else close the window.
        DupesEscape,
        /// Ctrl+W: close the window (and stop the search).
        DupesClose,
        /// F5 or the button: search the folder again.
        DupesRescan
    ]
);

const CONTEXT: &str = "DuplicateFinder";
/// Window size at 100%, and the smallest it can be.
const WIDTH: f32 = 880.;
const HEIGHT: f32 = 620.;
const MIN_WIDTH: f32 = 480.;
const MIN_HEIGHT: f32 = 320.;
/// At most one progress update every 100 ms reaches the window; the search may hash thousands of
/// files a second.
const PROGRESS_EVERY: Duration = Duration::from_millis(100);

pub(crate) fn bind_keys(cx: &mut App) {
    cx.bind_keys([
        KeyBinding::new("escape", DupesEscape, Some(CONTEXT)),
        KeyBinding::new("ctrl-w", DupesClose, Some(CONTEXT)),
        KeyBinding::new("f5", DupesRescan, Some(CONTEXT)),
    ]);
}

/// One of the search's calls to the window.
enum Msg {
    Progress(u64, Progress),
    /// The search is over; `None` when it was cancelled.
    Done(u64, Option<Report>),
}

enum Phase {
    Scanning,
    Done(Report),
    Cancelled,
}

/// Opens the window for `root` (a folder).
pub(crate) fn open(
    fs: Arc<dyn Fs>,
    root: PathBuf,
    cx: &mut App,
) -> Option<WindowHandle<DuplicatesWindow>> {
    if arke_core::archive_path::in_archive(&root) {
        return None;
    }
    // The monitor of the window this was asked for in, like Properties.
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
            // Like the main window and Properties: the title bar is drawn by Arke.
            titlebar: Some(TitlebarOptions {
                title: Some(t!("dupes.title").into_owned().into()),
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
            // Pinned from its taskbar button, it starts Arke too (#589).
            if let Some(hwnd) = crate::shell::window_ref(window) {
                crate::platform::sys::label_app_window(hwnd);
            }
            cx.new(|cx| DuplicatesWindow::new(fs, root, window, cx))
        },
    );
    match opened {
        Ok(handle) => Some(handle),
        Err(err) => {
            log::error!("cannot open the Find duplicates window: {err:#}");
            None
        }
    }
}

/// One of the window's sizes at the interface scale.
fn sc(base: f32) -> f32 {
    f32::from(theme::scaled_px(base))
}

pub(crate) struct DuplicatesWindow {
    root: PathBuf,
    fs: Arc<dyn Fs>,
    focus: FocusHandle,
    phase: Phase,
    progress: Progress,
    /// Stops the running search; `None` once it has answered.
    cancel: Option<Arc<AtomicBool>>,
    /// Incremented for each search: messages of an older one are dropped, so Stop and Scan again
    /// can't be confused by a report that arrives late.
    generation: u64,
    tx: flume::Sender<Msg>,
}

impl DuplicatesWindow {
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
            progress: Progress::default(),
            cancel: None,
            generation: 0,
            tx,
        };
        // Escape and Ctrl+W work as soon as it opens, without a click first.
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

    /// Starts a search, or searches again after one ended.
    fn start(&mut self, cx: &mut Context<Self>) {
        self.generation = self.generation.wrapping_add(1);
        let generation = self.generation;
        if let Some(old) = self.cancel.take() {
            old.store(true, Ordering::Relaxed);
        }
        let cancel = Arc::new(AtomicBool::new(false));
        self.cancel = Some(Arc::clone(&cancel));
        self.phase = Phase::Scanning;
        self.progress = Progress::default();
        let fs = Arc::clone(&self.fs);
        let root = self.root.clone();
        let tx = self.tx.clone();
        spawn_thread("find-duplicates", move || {
            let mut last = Instant::now();
            let options = Options::default();
            let report =
                dupes::find_duplicates(fs.as_ref(), &root, &options, &cancel, &mut |progress| {
                    if last.elapsed() >= PROGRESS_EVERY {
                        last = Instant::now();
                        let _ = tx.send(Msg::Progress(generation, progress));
                    }
                });
            let _ = tx.send(Msg::Done(generation, report));
        });
        cx.notify();
    }

    fn handle(&mut self, msg: Msg, cx: &mut Context<Self>) {
        match msg {
            Msg::Progress(generation, progress) if generation == self.generation => {
                if matches!(self.phase, Phase::Scanning) {
                    self.progress = progress;
                    cx.notify();
                }
            }
            Msg::Done(generation, report) if generation == self.generation => {
                self.cancel = None;
                // Stop was pressed after the search had finished: what it found is still true,
                // but the window says it was stopped.
                if !matches!(self.phase, Phase::Cancelled) {
                    self.phase = match report {
                        Some(report) => Phase::Done(report),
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

    fn escape(&mut self, _: &DupesEscape, window: &mut Window, cx: &mut Context<Self>) {
        if matches!(self.phase, Phase::Scanning) {
            self.stop(cx);
        } else {
            window.remove_window();
        }
    }

    fn close(&mut self, _: &DupesClose, window: &mut Window, _: &mut Context<Self>) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
        window.remove_window();
    }

    fn rescan(&mut self, _: &DupesRescan, _: &mut Window, cx: &mut Context<Self>) {
        self.start(cx);
    }

    fn status(&self) -> String {
        match &self.phase {
            Phase::Scanning => t!(
                "dupes.progress",
                files =
                    format_count(usize::try_from(self.progress.files_seen).unwrap_or(usize::MAX)),
                bytes = format_size(self.progress.bytes_hashed)
            )
            .into_owned(),
            Phase::Done(report) if report.groups.is_empty() => t!("dupes.none").into_owned(),
            Phase::Done(report) => tn!(
                "dupes.found",
                report.groups.len(),
                files =
                    format_count(usize::try_from(report.duplicate_files()).unwrap_or(usize::MAX)),
                wasted = format_size(report.wasted_bytes())
            )
            .into_owned(),
            Phase::Cancelled => t!("dupes.cancelled").into_owned(),
        }
    }

    fn unreadable(&self) -> Option<String> {
        let Phase::Done(report) = &self.phase else {
            return None;
        };
        let count = usize::try_from(report.unreadable).unwrap_or(usize::MAX);
        (count > 0).then(|| tn!("dupes.unreadable", count).into_owned())
    }

    fn title_bar(window: &Window) -> AnyElement {
        let title = t!("dupes.title").into_owned();
        div()
            .flex_none()
            .h(px(sc(44.)))
            .flex()
            .items_center()
            .child(
                div()
                    .id("dupes-titlebar")
                    .caption_area(gpui::WindowControlArea::Drag)
                    .flex_1()
                    .h_full()
                    .px(theme::s_16())
                    .flex()
                    .items_center()
                    .gap(theme::s_8())
                    .child(
                        svg()
                            .path(Icon::Search.path())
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
                            .child(title),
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
                    .id("dupes-root")
                    .debug_selector(|| "dupes-root".to_owned())
                    .min_w_0()
                    .truncate()
                    .text_size(theme::fs_14())
                    .text_color(theme::text())
                    .child(self.root.display().to_string()),
            )
            .child(
                div()
                    .id("dupes-status")
                    .debug_selector(|| "dupes-status".to_owned())
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .a11y_live(gpui::Role::Status, said.clone())
                    .child(said),
            );
        if let Some(unreadable) = self.unreadable() {
            status = status.child(
                div()
                    .text_size(theme::fs_12())
                    .text_color(theme::text_muted())
                    .child(unreadable),
            );
        }
        // What the search does not do, said where it starts: skip empty files, and never delete.
        // Both lines are labels too, so a screen reader hears them with the status.
        let notes = [
            t!("dupes.empty_skipped").into_owned(),
            t!("dupes.read_only").into_owned(),
        ];
        for (ix, note) in notes.into_iter().enumerate() {
            let spoken = note.clone();
            status = status.child(
                div()
                    .id(("dupes-note", ix))
                    .text_size(theme::fs_12())
                    .text_color(theme::text_subtle())
                    .a11y_text(move || spoken)
                    .child(note),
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
                    .path(Icon::Search.path())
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
                    .when(scanning, |d| {
                        d.child(
                            crate::components::Button::new(
                                "dupes-stop",
                                t!("props.stop").into_owned(),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.stop(cx))),
                        )
                    })
                    .when(!scanning, |d| {
                        d.child(
                            crate::components::Button::new(
                                "dupes-rescan",
                                t!("dupes.rescan").into_owned(),
                            )
                            .on_click(cx.listener(|this, _: &ClickEvent, _, cx| this.start(cx))),
                        )
                    }),
            )
            .into_any_element()
    }

    fn results(&self) -> AnyElement {
        let groups: &[Group] = match &self.phase {
            Phase::Done(report) => &report.groups,
            Phase::Scanning | Phase::Cancelled => &[],
        };
        let mut list = div()
            .id("dupes-scroll")
            .size_full()
            .overflow_y_scroll()
            .flex()
            .flex_col();
        if groups.is_empty() {
            // The header already says what is happening while it runs or after Stop; only "no
            // duplicates" needs a line of its own here.
            if matches!(self.phase, Phase::Done(_)) {
                list = list.child(
                    div()
                        .p(theme::s_24())
                        .text_size(theme::fs_13())
                        .text_color(theme::text_muted())
                        .child(self.status()),
                );
            }
        } else {
            for (ix, group) in groups.iter().enumerate() {
                list = list.child(group_rows(ix, group));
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

impl Render for DuplicatesWindow {
    fn render(&mut self, window: &mut Window, cx: &mut Context<Self>) -> impl IntoElement {
        crate::a11y::sync(window);
        crate::redraw::drawing(cx.entity_id());
        div()
            .id("duplicates")
            .key_context(CONTEXT)
            .track_focus(&self.focus)
            .on_action(cx.listener(Self::escape))
            .on_action(cx.listener(Self::close))
            .on_action(cx.listener(Self::rescan))
            .size_full()
            .flex()
            .flex_col()
            .bg(theme::frame())
            .ui_font()
            .text_size(theme::fs_13())
            .text_color(theme::text())
            .child(Self::title_bar(window))
            .child(self.header(cx))
            .child(self.results())
            .children(crate::chrome::resize_frame(window))
    }
}

impl Focusable for DuplicatesWindow {
    fn focus_handle(&self, _: &App) -> FocusHandle {
        self.focus.clone()
    }
}

impl Drop for DuplicatesWindow {
    fn drop(&mut self) {
        if let Some(cancel) = self.cancel.take() {
            cancel.store(true, Ordering::Relaxed);
        }
    }
}

/// One group: what it is, then a row per copy.
fn group_rows(ix: usize, group: &Group) -> AnyElement {
    let copies = tn!("dupes.copies", group.files.len()).into_owned();
    let each = t!("dupes.each", size = format_size(group.size)).into_owned();
    let header_spoken = format!("{copies}, {each}");
    let header = div()
        .id(("dupes-group-header", ix))
        .a11y_text(move || header_spoken)
        .flex()
        .items_center()
        .gap(theme::s_8())
        .px(theme::s_16())
        .pt(theme::s_12())
        .pb(theme::s_6())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .truncate()
                .text_size(theme::fs_13())
                .text_color(theme::text())
                .child(copies),
        )
        .child(
            div()
                .flex_none()
                .text_size(theme::fs_12())
                .text_color(theme::text_muted())
                .child(each),
        );
    let files = group.files.iter().enumerate().map(|(file_ix, file)| {
        let parent = file
            .path
            .parent()
            .map_or_default(|p| p.display().to_string());
        let name = file
            .path
            .file_name()
            .map_or_else(String::new, |n| n.to_string_lossy().into_owned());
        let spoken = format!("{name}, {parent}");
        div()
            .id(("dupes-file", ix * 1_000_000 + file_ix))
            .debug_selector(move || format!("dupes-file:{ix}:{file_ix}"))
            .a11y_text(move || spoken)
            .px(theme::s_24())
            .py(theme::s_4())
            .flex()
            .flex_col()
            .gap(theme::s_2())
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
    });
    div()
        .debug_selector(move || format!("dupes-group:{ix}"))
        .flex()
        .flex_col()
        .pb(theme::s_8())
        .when(ix > 0, |d| d.border_t_1().border_color(theme::line()))
        .child(header)
        .children(files)
        .into_any_element()
}
