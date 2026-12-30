//! GPUI tests for Copy cloud link: API first, the provider's shell command as fallback.

use std::path::{Path, PathBuf};
use std::sync::Arc;
use std::time::{Duration, Instant};

use arke_remote::creds::SecretStore as _;

use super::*;
use crate::cloud_accounts::test_support::{FakeStore, FakeTransport, Reply};
use crate::cloud_accounts::{CloudAccounts, Tokens, save_tokens};
use crate::cloud_places::{CloudProvider, provider_roots};
use crate::settings::SettingsStore;
use crate::shell::ShellMenuEntry;

fn dropbox_fixture() -> (PathBuf, PathBuf) {
    let root = provider_roots(CloudProvider::Dropbox)
        .into_iter()
        .next()
        .expect("a detected Dropbox root");
    let folder = root.join("Photos");
    let path = folder.join("a.jpg");
    (root, path)
}

fn start_fixture<'a>(
    cx: &'a mut TestAppContext,
    root: &Path,
    shell: Arc<FakeShell>,
) -> (Entity<Explorer>, &'a mut VisualTestContext) {
    let folder = root.join("Photos");
    let fs = FakeFs::new();
    fs.insert_dir(folder.clone(), vec![file("a.jpg", 1)]);
    let start: &'static str = folder.display().to_string().leak();
    let (view, cx) = setup(cx, fs, shell, start);
    wait_until(cx, &view, "load", loaded(start));
    (view, cx)
}

fn install_accounts(
    cx: &mut VisualTestContext,
    transport: &Arc<FakeTransport>,
    store: &Arc<FakeStore>,
) -> CloudAccounts {
    let accounts = CloudAccounts::new(
        Some(crate::cloud_accounts::test_support::transport(transport)),
        crate::cloud_accounts::test_support::secrets(store),
    );
    let global = accounts.clone();
    cx.update(|_, cx| cx.set_global(global));
    accounts
}

fn select_dropbox_root(cx: &mut VisualTestContext, root: &Path, app_key: &str) {
    let root = root.to_path_buf();
    let app_key = app_key.to_owned();
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |st| {
                    st.cloud_dropbox_app_key = app_key;
                    st.cloud_dropbox_roots = vec![root];
                },
                cx,
            );
        });
    });
    cx.run_until_parked();
}

fn tokens() -> Tokens {
    Tokens {
        access_token: "access-token".into(),
        refresh_token: Some("refresh-token".into()),
        expires_at: None,
    }
}

fn copy_link_item(shell: &FakeShell) {
    *shell.extra_menu.lock() = vec![ShellMenuEntry::Item {
        access: None,
        id: 77,
        verb: Some("copy_link".into()),
        label: "Copy link".into(),
        enabled: true,
        checked: false,
        default: false,
        icon: None,
    }];
}

fn wait_notice(cx: &mut VisualTestContext, view: &Entity<Explorer>, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if view.read_with(cx, |v, _| v.notice.text.as_deref() == Some(expected)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for notice {expected:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn wait_error(cx: &mut VisualTestContext, view: &Entity<Explorer>, expected: &str) {
    let deadline = Instant::now() + Duration::from_secs(10);
    loop {
        cx.run_until_parked();
        if view.read_with(cx, |v, _| v.error.as_deref() == Some(expected)) {
            return;
        }
        assert!(
            Instant::now() < deadline,
            "timed out waiting for error {expected:?}"
        );
        std::thread::sleep(Duration::from_millis(5));
    }
}

fn header<'a>(
    request: &'a crate::cloud_accounts::test_support::Recorded,
    name: &str,
) -> Option<&'a str> {
    request
        .headers
        .iter()
        .find(|(key, _)| key.eq_ignore_ascii_case(name))
        .map(|(_, value)| value.as_str())
}

#[gpui::test]
fn connected_dropbox_copies_api_link(cx: &mut TestAppContext) {
    let (root, path) = dropbox_fixture();
    let shell = Arc::new(FakeShell::default());
    let store = Arc::new(FakeStore::default());
    save_tokens(store.as_ref(), CloudProvider::Dropbox, &tokens()).unwrap();
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        200,
        r#"{"url":"https://www.dropbox.com/s/api/a.jpg"}"#,
    )]));
    let (view, cx) = start_fixture(cx, &root, Arc::clone(&shell));
    let _accounts = install_accounts(cx, &transport, &store);
    select_dropbox_root(cx, &root, "db-key");

    right_click(&view, cx, Some(0));
    assert!(
        menu_labels(&view, cx)
            .is_some_and(|labels| labels.contains(&t!("cloud.copy_link").into_owned())),
        "a file under the Dropbox root offers Copy cloud link"
    );
    run_command(&view, cx, MenuCommand::CopyCloudLink);
    wait_shell_in(cx, "cloud link on clipboard", || {
        shell.clipboard_text.lock().is_some()
    });
    wait_notice(cx, &view, &t!("cloud.link_copied"));
    assert_eq!(
        shell.clipboard_text.lock().as_deref(),
        Some("https://www.dropbox.com/s/api/a.jpg")
    );
    assert!(shell.shell_invoked.lock().is_empty(), "no shell fallback");

    let requests = transport.take_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(
        requests[0].url,
        "https://api.dropboxapi.com/2/sharing/create_shared_link_with_settings"
    );
    assert_eq!(
        header(&requests[0], "Authorization"),
        Some("Bearer access-token")
    );
    let body: serde_json::Value = serde_json::from_str(&requests[0].body).unwrap();
    let relative = path
        .strip_prefix(&root)
        .unwrap()
        .to_string_lossy()
        .replace('\\', "/");
    assert_eq!(body["path"], format!("/{relative}"));
}

#[gpui::test]
fn disconnected_falls_back_to_shell(cx: &mut TestAppContext) {
    let (root, _) = dropbox_fixture();
    let shell = Arc::new(FakeShell::default());
    copy_link_item(&shell);
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![]));
    let (view, cx) = start_fixture(cx, &root, Arc::clone(&shell));
    let _accounts = install_accounts(cx, &transport, &store);
    select_dropbox_root(cx, &root, "db-key");

    right_click(&view, cx, Some(0));
    run_command(&view, cx, MenuCommand::CopyCloudLink);
    wait_shell_in(cx, "shell copy link", || {
        !shell.shell_invoked.lock().is_empty()
    });
    wait_notice(cx, &view, &t!("cloud.link_copied"));
    assert_eq!(shell.shell_invoked.lock()[0].1, 77);
    assert!(transport.take_requests().is_empty());
    assert!(shell.clipboard_text.lock().is_none());
}

#[gpui::test]
fn api_error_falls_back_to_shell(cx: &mut TestAppContext) {
    let (root, _) = dropbox_fixture();
    let shell = Arc::new(FakeShell::default());
    copy_link_item(&shell);
    let store = Arc::new(FakeStore::default());
    save_tokens(store.as_ref(), CloudProvider::Dropbox, &tokens()).unwrap();
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        400,
        r#"{"error_summary":"path/not_found/","error":{".tag":"path/not_found"}}"#,
    )]));
    let (view, cx) = start_fixture(cx, &root, Arc::clone(&shell));
    let _accounts = install_accounts(cx, &transport, &store);
    select_dropbox_root(cx, &root, "db-key");

    right_click(&view, cx, Some(0));
    run_command(&view, cx, MenuCommand::CopyCloudLink);
    wait_shell_in(cx, "shell copy link", || {
        !shell.shell_invoked.lock().is_empty()
    });
    wait_notice(cx, &view, &t!("cloud.link_copied"));
    assert_eq!(shell.shell_invoked.lock()[0].1, 77);
    assert_eq!(transport.take_requests().len(), 1);
    assert!(shell.clipboard_text.lock().is_none());
}

#[gpui::test]
fn no_provider_command_shows_no_link(cx: &mut TestAppContext) {
    let (root, _) = dropbox_fixture();
    let shell = Arc::new(FakeShell::default());
    *shell.clipboard_text.lock() = Some("keep".into());
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![]));
    let (view, cx) = start_fixture(cx, &root, Arc::clone(&shell));
    let _accounts = install_accounts(cx, &transport, &store);
    select_dropbox_root(cx, &root, "db-key");

    right_click(&view, cx, Some(0));
    run_command(&view, cx, MenuCommand::CopyCloudLink);
    wait_error(cx, &view, &t!("cloud.no_link"));
    assert!(shell.shell_invoked.lock().is_empty());
    assert_eq!(shell.clipboard_text.lock().as_deref(), Some("keep"));
    assert!(transport.take_requests().is_empty());
}

#[gpui::test]
fn selected_root_only(cx: &mut TestAppContext) {
    let (root, _) = dropbox_fixture();
    let shell = Arc::new(FakeShell::default());
    copy_link_item(&shell);
    let store = Arc::new(FakeStore::default());
    save_tokens(store.as_ref(), CloudProvider::Dropbox, &tokens()).unwrap();
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        200,
        r#"{"url":"https://www.dropbox.com/s/api/a.jpg"}"#,
    )]));
    let (view, cx) = start_fixture(cx, &root, Arc::clone(&shell));
    let _accounts = install_accounts(cx, &transport, &store);
    // The root is detected but not selected: the API is not called, the shell is.
    cx.update(|_, cx| {
        SettingsStore::global(cx).update(cx, |store, cx| {
            store.update(
                |st| {
                    st.cloud_dropbox_app_key = "db-key".into();
                    st.cloud_dropbox_roots.clear();
                },
                cx,
            );
        });
    });
    cx.run_until_parked();

    right_click(&view, cx, Some(0));
    run_command(&view, cx, MenuCommand::CopyCloudLink);
    wait_shell_in(cx, "shell copy link", || {
        !shell.shell_invoked.lock().is_empty()
    });
    wait_notice(cx, &view, &t!("cloud.link_copied"));
    assert!(transport.take_requests().is_empty());
    assert!(
        store
            .load_named(crate::cloud_accounts::token_key(CloudProvider::Dropbox))
            .is_some()
    );
}
