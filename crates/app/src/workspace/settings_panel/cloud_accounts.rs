//! Settings › Cloud accounts: connect Dropbox and Google Drive for API share links.

use std::borrow::Cow;
use std::path::PathBuf;
use std::time::Duration;

use gpui::{
    AnyElement, App, ClickEvent, Context, Entity, Focusable as _, SharedString, Subscription,
    Window, div, prelude::*,
};
use rust_i18n::t;

use super::rows::{group_with, set};
use super::{Page, SettingsPanel};
use crate::a11y::A11yExt as _;
use crate::cloud_accounts::{CloudAccounts, CloudAppConfig, CloudStatus};
use crate::cloud_places::{CloudProvider, provider_roots};
use crate::components::{Button, Checkbox, field_frame};
use crate::settings::SettingsStore;
use crate::text_input::{InputEvent, TextInput};
use crate::theme;

/// How often the page redraws while an OAuth flow waits for the browser.
const CLOUD_POLL: Duration = Duration::from_millis(150);
const PROVIDERS: [CloudProvider; 2] = [CloudProvider::Dropbox, CloudProvider::GoogleDrive];

fn provider_index(provider: CloudProvider) -> usize {
    match provider {
        CloudProvider::Dropbox => 0,
        CloudProvider::GoogleDrive | CloudProvider::OneDrive => 1,
    }
}

fn provider_key(provider: CloudProvider) -> &'static str {
    match provider {
        CloudProvider::Dropbox => "dropbox",
        CloudProvider::GoogleDrive | CloudProvider::OneDrive => "google",
    }
}

fn provider_title(provider: CloudProvider) -> String {
    match provider {
        CloudProvider::Dropbox => t!("cloud_account.dropbox").into_owned(),
        CloudProvider::GoogleDrive | CloudProvider::OneDrive => {
            t!("cloud_account.google_drive").into_owned()
        }
    }
}

/// A notice from the last action on a provider card.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(super) enum Notice {
    Saved,
    SaveFailed,
    ConnectFailed(String),
    Disconnected,
}

/// The page's own state: the credential fields and the last notice per provider.
pub(in crate::workspace) struct Inputs {
    dropbox_key: Entity<TextInput>,
    dropbox_secret: Entity<TextInput>,
    google_id: Entity<TextInput>,
    google_secret: Entity<TextInput>,
    notice: [Option<Notice>; 2],
    _events: Vec<Subscription>,
}

impl Inputs {
    pub(super) fn new(window: &mut Window, cx: &mut Context<SettingsPanel>) -> Self {
        CloudAccounts::install(cx);
        let settings = SettingsStore::global(cx).read(cx).settings.clone();
        let accounts = cx.global::<CloudAccounts>().clone();
        let dropbox_key = cx.new(|cx| {
            let mut input = TextInput::new(t!("cloud_account.app_key").to_string(), cx).key_stop();
            input.set_text(settings.cloud_dropbox_app_key.clone(), cx);
            input
        });
        let dropbox_secret = cx.new(|cx| {
            let mut input =
                TextInput::new(t!("cloud_account.app_secret").to_string(), cx).key_stop();
            input.set_masked(true, cx);
            input.set_text(
                accounts
                    .app_secret(CloudProvider::Dropbox)
                    .unwrap_or_default(),
                cx,
            );
            input
        });
        let google_id = cx.new(|cx| {
            let mut input =
                TextInput::new(t!("cloud_account.client_id").to_string(), cx).key_stop();
            input.set_text(settings.cloud_google_client_id.clone(), cx);
            input
        });
        let google_secret = cx.new(|cx| {
            let mut input =
                TextInput::new(t!("cloud_account.client_secret").to_string(), cx).key_stop();
            input.set_masked(true, cx);
            input.set_text(
                accounts
                    .app_secret(CloudProvider::GoogleDrive)
                    .unwrap_or_default(),
                cx,
            );
            input
        });
        let mut events = Vec::new();
        events.push(
            cx.subscribe_in(&dropbox_key, window, |this, input, event, window, cx| {
                this.on_cloud_credential(input, CloudProvider::Dropbox, false, event, window, cx);
            }),
        );
        events.push(
            cx.subscribe_in(&dropbox_secret, window, |this, input, event, window, cx| {
                this.on_cloud_credential(input, CloudProvider::Dropbox, true, event, window, cx);
            }),
        );
        events.push(
            cx.subscribe_in(&google_id, window, |this, input, event, window, cx| {
                this.on_cloud_credential(
                    input,
                    CloudProvider::GoogleDrive,
                    false,
                    event,
                    window,
                    cx,
                );
            }),
        );
        events.push(
            cx.subscribe_in(&google_secret, window, |this, input, event, window, cx| {
                this.on_cloud_credential(
                    input,
                    CloudProvider::GoogleDrive,
                    true,
                    event,
                    window,
                    cx,
                );
            }),
        );
        Self {
            dropbox_key,
            dropbox_secret,
            google_id,
            google_secret,
            notice: [None, None],
            _events: events,
        }
    }
}

/// The whole page: a short description, a card per provider, and the setup note.
pub(super) fn draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement {
    let accounts = cx.global::<CloudAccounts>().clone();
    let mut page = div().flex().flex_col().gap(theme::s_16());
    page = page.child(
        div()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(t!("settings.cloud_accounts_desc")),
    );
    for provider in PROVIDERS {
        page = page.child(provider_section(p, cx, &accounts, provider));
    }
    page = page.child(
        div()
            .text_size(theme::fs_12())
            .text_color(theme::text_subtle())
            .child(t!("cloud_account.setup_note")),
    );
    page.into_any_element()
}

/// Picks the one detected root by default when the user has not chosen yet.
pub(super) fn ensure_default_roots(cx: &mut App) {
    for provider in PROVIDERS {
        let detected = provider_roots(provider);
        if detected.len() != 1 {
            continue;
        }
        let empty = match provider {
            CloudProvider::Dropbox => SettingsStore::global(cx)
                .read(cx)
                .settings
                .cloud_dropbox_roots
                .is_empty(),
            CloudProvider::GoogleDrive => SettingsStore::global(cx)
                .read(cx)
                .settings
                .cloud_google_roots
                .is_empty(),
            CloudProvider::OneDrive => false,
        };
        if !empty {
            continue;
        }
        let root = detected[0].clone();
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |st| {
                    let roots = match provider {
                        CloudProvider::Dropbox => &mut st.cloud_dropbox_roots,
                        CloudProvider::GoogleDrive => &mut st.cloud_google_roots,
                        CloudProvider::OneDrive => return,
                    };
                    if roots.is_empty() {
                        roots.push(root);
                    }
                },
                cx,
            );
        });
    }
}

fn cloud_waiting(cx: &App) -> bool {
    cx.try_global::<CloudAccounts>().is_some_and(|accounts| {
        PROVIDERS
            .iter()
            .any(|provider| accounts.status(*provider) == CloudStatus::Waiting)
    })
}

impl SettingsPanel {
    pub(super) fn on_cloud_credential(
        &mut self,
        input: &Entity<TextInput>,
        provider: CloudProvider,
        secret: bool,
        event: &InputEvent,
        window: &mut Window,
        cx: &mut Context<Self>,
    ) {
        let idx = provider_index(provider);
        if secret {
            let text = input.read(cx).committed_text();
            let saved = cx
                .global::<CloudAccounts>()
                .save_app_secret(provider, Some(&text));
            self.cloud.notice[idx] = match saved {
                Ok(()) if text.trim().is_empty() => None,
                Ok(()) => Some(Notice::Saved),
                Err(_) => Some(Notice::SaveFailed),
            };
            cx.notify();
        } else {
            let text = input.read(cx).committed_text().trim().to_owned();
            set(cx, move |st| {
                let field = match provider {
                    CloudProvider::Dropbox => &mut st.cloud_dropbox_app_key,
                    CloudProvider::GoogleDrive => &mut st.cloud_google_client_id,
                    CloudProvider::OneDrive => return,
                };
                if *field != text {
                    *field = text;
                }
            });
            self.cloud.notice[idx] = None;
            cx.notify();
        }
        if matches!(event, InputEvent::Confirm | InputEvent::Cancel) {
            window.focus(&self.focus, cx);
        }
    }

    /// Keeps the credential boxes in step with settings and the secret store changed elsewhere.
    pub(super) fn sync_cloud_inputs(&mut self, window: &Window, cx: &mut Context<Self>) {
        let (key, id) = {
            let s = &SettingsStore::global(cx).read(cx).settings;
            (
                s.cloud_dropbox_app_key.clone(),
                s.cloud_google_client_id.clone(),
            )
        };
        let accounts = cx.global::<CloudAccounts>().clone();
        let dropbox_secret = accounts
            .app_secret(CloudProvider::Dropbox)
            .unwrap_or_default();
        let google_secret = accounts
            .app_secret(CloudProvider::GoogleDrive)
            .unwrap_or_default();
        for (input, text) in [
            (self.cloud.dropbox_key.clone(), key),
            (self.cloud.dropbox_secret.clone(), dropbox_secret),
            (self.cloud.google_id.clone(), id),
            (self.cloud.google_secret.clone(), google_secret),
        ] {
            if input.focus_handle(cx).is_focused(window) {
                continue;
            }
            input.update(cx, |input, cx| {
                if input.text() != text {
                    input.set_text(text, cx);
                }
            });
        }
    }

    fn cloud_connect(&mut self, provider: CloudProvider, cx: &mut Context<Self>) {
        let idx = provider_index(provider);
        self.cloud.notice[idx] = None;
        let settings = SettingsStore::global(cx).read(cx).settings.clone();
        let accounts = cx.global::<CloudAccounts>().clone();
        let client_id = match provider {
            CloudProvider::Dropbox => settings.cloud_dropbox_app_key.trim().to_owned(),
            CloudProvider::GoogleDrive => settings.cloud_google_client_id.trim().to_owned(),
            CloudProvider::OneDrive => String::new(),
        };
        let app = CloudAppConfig {
            client_id,
            client_secret: accounts.app_secret(provider),
        };
        match accounts.begin_connect(provider, app) {
            Ok(url) => {
                crate::workspace::update_page::open_url(&url, cx);
                self.cloud_watch = None;
                self.watch_cloud(cx);
            }
            Err(err) => {
                self.cloud.notice[idx] = Some(Notice::ConnectFailed(err.to_string()));
            }
        }
        cx.notify();
    }

    fn cloud_cancel(&mut self, provider: CloudProvider, cx: &mut Context<Self>) {
        cx.global::<CloudAccounts>().cancel(provider);
        self.cloud_watch = None;
        cx.notify();
    }

    fn cloud_disconnect(&mut self, provider: CloudProvider, cx: &mut Context<Self>) {
        cx.global::<CloudAccounts>().disconnect(provider);
        self.cloud.notice[provider_index(provider)] = Some(Notice::Disconnected);
        self.cloud_watch = None;
        cx.notify();
    }

    /// Redraws the page while a flow waits for the browser, so Connected or an error shows.
    pub(super) fn watch_cloud(&mut self, cx: &mut Context<Self>) {
        if !cloud_waiting(cx) {
            self.cloud_watch = None;
            return;
        }
        if self.cloud_watch.is_some() {
            return;
        }
        self.cloud_watch = Some(cx.spawn(async move |this, cx| {
            loop {
                cx.background_executor().timer(CLOUD_POLL).await;
                let waiting = this.update(cx, |_, cx| {
                    cx.notify();
                    cloud_waiting(cx)
                });
                if !waiting.unwrap_or(false) {
                    return;
                }
            }
        }));
    }
}

fn provider_section(
    p: &Page<'_>,
    cx: &mut Context<SettingsPanel>,
    accounts: &CloudAccounts,
    provider: CloudProvider,
) -> AnyElement {
    let status = accounts.status(provider);
    let notice = p.panel.cloud.notice[provider_index(provider)].clone();
    let rows = vec![
        status_row(p, cx, provider, &status, notice.as_ref()),
        credential_row(p, cx, provider, false),
        credential_row(p, cx, provider, true),
        roots_row(p, provider),
    ];
    group_with(Some(Cow::Owned(provider_title(provider))), None, rows)
}

fn status_row(
    p: &Page<'_>,
    cx: &mut Context<SettingsPanel>,
    provider: CloudProvider,
    status: &CloudStatus,
    notice: Option<&Notice>,
) -> AnyElement {
    let (line, secondary, is_error) = status_text(status, notice);
    let selector = format!("cloud-{}-status", provider_key(provider));
    let spoken = SharedString::from(line);
    let mut status_col = div()
        .flex_1()
        .min_w_0()
        .flex()
        .flex_col()
        .gap(theme::s_2())
        .child(
            div()
                .id(SharedString::from(selector.clone()))
                .debug_selector(move || selector)
                .a11y(gpui::Role::Status, spoken.clone())
                .text_size(theme::fs_13())
                .text_color(if is_error {
                    theme::danger()
                } else {
                    theme::text()
                })
                .child(spoken),
        );
    if let Some(secondary) = secondary {
        status_col = status_col.child(
            div()
                .text_size(theme::fs_12())
                .text_color(theme::text_subtle())
                .child(SharedString::from(secondary)),
        );
    }
    let (action, label, kind) = match status {
        CloudStatus::Waiting => ("cancel", t!("cloud_account.cancel"), 1),
        CloudStatus::Connected => ("disconnect", t!("cloud_account.disconnect"), 2),
        _ => ("connect", t!("cloud_account.connect"), 0),
    };
    let id = format!("cloud-{}-{action}", provider_key(provider));
    let button = Button::new(SharedString::from(id.clone()), label.into_owned())
        .in_row()
        .key_stop()
        .selector(id)
        .on_click(
            cx.listener(move |this, _: &ClickEvent, _window, cx| match kind {
                1 => this.cloud_cancel(provider, cx),
                2 => this.cloud_disconnect(provider, cx),
                _ => this.cloud_connect(provider, cx),
            }),
        )
        .into_any_element();
    let _ = p;
    div()
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .child(status_col)
        .child(div().flex_none().child(button))
        .into_any_element()
}

/// The status line, an optional second notice line, and whether the first is an error.
fn status_text(status: &CloudStatus, notice: Option<&Notice>) -> (String, Option<String>, bool) {
    match notice {
        Some(Notice::SaveFailed) => {
            return (t!("cloud_account.save_failed").into_owned(), None, true);
        }
        Some(Notice::ConnectFailed(detail)) => {
            let text = if detail.is_empty() {
                t!("cloud_account.connect_failed").into_owned()
            } else {
                format!("{}: {detail}", t!("cloud_account.connect_failed"))
            };
            return (text, None, true);
        }
        _ => {}
    }
    let (line, is_error) = match status {
        CloudStatus::NotConnected => (t!("cloud_account.status_not_connected").into_owned(), false),
        CloudStatus::Waiting => (t!("cloud_account.status_waiting").into_owned(), false),
        CloudStatus::Connected => (t!("cloud_account.status_connected").into_owned(), false),
        CloudStatus::Reconnect => (t!("cloud_account.status_reconnect").into_owned(), true),
        CloudStatus::Error(detail) => {
            let text = if detail.is_empty() {
                t!("cloud_account.connect_failed").into_owned()
            } else {
                format!("{}: {detail}", t!("cloud_account.connect_failed"))
            };
            (text, true)
        }
    };
    let secondary = match notice {
        Some(Notice::Saved) => Some(t!("cloud_account.saved").into_owned()),
        Some(Notice::Disconnected) => Some(t!("cloud_account.disconnected").into_owned()),
        _ => None,
    };
    (line, secondary, is_error)
}

fn credential_row(
    p: &Page<'_>,
    cx: &mut Context<SettingsPanel>,
    provider: CloudProvider,
    secret: bool,
) -> AnyElement {
    let key = provider_key(provider);
    let (label, input, selector) = match (provider, secret) {
        (CloudProvider::Dropbox, false) => (
            t!("cloud_account.app_key"),
            p.panel.cloud.dropbox_key.clone(),
            format!("cloud-{key}-key"),
        ),
        (CloudProvider::Dropbox, true) => (
            t!("cloud_account.app_secret"),
            p.panel.cloud.dropbox_secret.clone(),
            format!("cloud-{key}-secret"),
        ),
        (CloudProvider::GoogleDrive | CloudProvider::OneDrive, false) => (
            t!("cloud_account.client_id"),
            p.panel.cloud.google_id.clone(),
            format!("cloud-{key}-id"),
        ),
        (CloudProvider::GoogleDrive | CloudProvider::OneDrive, true) => (
            t!("cloud_account.client_secret"),
            p.panel.cloud.google_secret.clone(),
            format!("cloud-{key}-secret"),
        ),
    };
    let focused = input.focus_handle(cx).is_focused(p.window);
    let field = div()
        .debug_selector(move || selector)
        .child(field_frame(focused).w(theme::scaled_px(300.)).child(input));
    div()
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_center()
        .gap(theme::s_16())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::fs_13())
                .child(label.into_owned()),
        )
        .child(field)
        .into_any_element()
}

fn roots_row(p: &Page<'_>, provider: CloudProvider) -> AnyElement {
    let key = provider_key(provider);
    let selected: &[PathBuf] = match provider {
        CloudProvider::Dropbox => &p.s.cloud_dropbox_roots,
        CloudProvider::GoogleDrive => &p.s.cloud_google_roots,
        CloudProvider::OneDrive => &[],
    };
    let mut list = div().flex().flex_col().gap(theme::s_6());
    for root in provider_roots(provider) {
        let checked = selected
            .iter()
            .any(|path| arke_core::path::same(path, &root));
        let id = format!("cloud-{key}-root {}", root.display());
        let label = root.display().to_string();
        let target = root;
        let checkbox = Checkbox::new(SharedString::from(id), SharedString::from(label), checked)
            .key_stop()
            .on_toggle(move |want, _, cx| {
                let target = target.clone();
                set(cx, move |st| {
                    let roots = match provider {
                        CloudProvider::Dropbox => &mut st.cloud_dropbox_roots,
                        CloudProvider::GoogleDrive => &mut st.cloud_google_roots,
                        CloudProvider::OneDrive => return,
                    };
                    if want {
                        if !roots
                            .iter()
                            .any(|path| arke_core::path::same(path, &target))
                        {
                            roots.push(target.clone());
                        }
                    } else {
                        roots.retain(|path| !arke_core::path::same(path, &target));
                    }
                });
            })
            .into_any_element();
        list = list.child(checkbox);
    }
    div()
        .px(theme::s_16())
        .py(theme::s_12())
        .flex()
        .items_start()
        .gap(theme::s_16())
        .child(
            div()
                .flex_1()
                .min_w_0()
                .text_size(theme::fs_13())
                .child(t!("cloud_account.roots").into_owned()),
        )
        .child(list)
        .into_any_element()
}
