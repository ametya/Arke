//! The last session: the tabs and place of every open window, kept as they change (in memory,
//! written at the moments `session_state.rs` names), so "New windows open to: Last tabs" brings
//! all of them back, like a browser.
//!
//! The session is what was open when Arke last quit. Closing one of several windows drops it from
//! the session; the last window closing keeps it, and Quit in the notification area or Windows
//! shutting down closes no window one by one, so every window open then stays.

use gpui::{AnyWindowHandle, App, Global, WindowId};

use crate::settings::{Session, SessionWindow, SettingsStore, WindowPlace};
use crate::workspace::{LastActiveWindow, Workspace};

/// The open windows' part of the session, the window used last first.
#[derive(Default)]
struct OpenWindows(Vec<(WindowId, SessionWindow)>);

impl Global for OpenWindows {}

/// Starts following windows closing, once per app, with the first window saved.
fn init(cx: &mut App) {
    if cx.has_global::<OpenWindows>() {
        return;
    }
    cx.set_global(OpenWindows::default());
    cx.on_window_closed(closed).detach();
}

/// A window's tabs changed, or are saved for the first time: a window new to the session is the
/// one used last. `place` is where a new one is.
pub(crate) fn save_tabs(
    window: WindowId,
    session: Session,
    place: Option<WindowPlace>,
    cx: &mut App,
) {
    change(cx, |open| {
        if let Some((_, saved)) = open.iter_mut().find(|(id, _)| *id == window) {
            saved.session = session;
        } else {
            open.insert(0, (window, SessionWindow { session, place }));
        }
    });
}

/// A window moved or was resized. Asked on every step of a move: one that leaves the place as it
/// was copies nothing.
pub(crate) fn save_place(window: WindowId, place: WindowPlace, cx: &mut App) {
    let same = cx.try_global::<OpenWindows>().is_some_and(|open| {
        open.0
            .iter()
            .any(|w| w.0 == window && w.1.place.as_ref() == Some(&place))
    });
    if same {
        return;
    }
    change(cx, |open| {
        if let Some((_, saved)) = open.iter_mut().find(|(id, _)| *id == window) {
            saved.place = Some(place);
        }
    });
}

/// A window became the active one: it is where folders from outside go
/// ([`LastActiveWindow`]), and it comes first in the session, so a restore puts it in front again.
pub(crate) fn activated(handle: AnyWindowHandle, cx: &mut App) {
    cx.set_global(LastActiveWindow(Some(handle)));
    let window = handle.window_id();
    change(cx, |open| {
        if let Some(ix) = open.iter().position(|(id, _)| *id == window)
            && ix > 0
        {
            let entry = open.remove(ix);
            open.insert(0, entry);
        }
    });
}

/// Every window is about to close for a quit (`finish_first.rs`): the saved session keeps them
/// all.
pub(crate) fn keep_all(cx: &mut App) {
    if cx.has_global::<OpenWindows>() {
        cx.global_mut::<OpenWindows>().0.clear();
    }
}

fn closed(cx: &mut App, window: WindowId) {
    let others = cx
        .windows()
        .iter()
        .any(|w| w.downcast::<Workspace>().is_some());
    if others {
        change(cx, |open| open.retain(|(id, _)| *id != window));
    } else {
        // The last window: the saved session keeps it. The next window to save starts the session
        // anew, so this one isn't saved beside it.
        cx.global_mut::<OpenWindows>().0.clear();
    }
    // A window closing is a moment the session is written at (`session_state.rs`).
    crate::session_state::save_soon(cx);
}

/// Applies `f` to the open windows and puts the session in the session state if that changed
/// anything. Nothing is written here, and no one is notified.
fn change(cx: &mut App, f: impl FnOnce(&mut Vec<(WindowId, SessionWindow)>)) {
    init(cx);
    let open = &mut cx.global_mut::<OpenWindows>().0;
    let before = open.clone();
    f(open);
    if *open == before || open.is_empty() {
        return;
    }
    let mut windows: Vec<SessionWindow> = open.iter().map(|(_, w)| w.clone()).collect();
    SettingsStore::global(cx).read(cx).state.change(|st| {
        // Built from what is on screen: keep the unknown keys the saved session had.
        SessionWindow::keep_unknown_keys_of(&mut windows, &st.session_windows);
        st.session_windows = windows;
    });
}
