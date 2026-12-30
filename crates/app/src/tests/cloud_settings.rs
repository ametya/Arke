//! GPUI tests for Settings › Cloud accounts.

use std::collections::HashMap;
use std::io::{Read as _, Write as _};
use std::sync::Arc;
use std::time::{Duration, Instant};

use arke_remote::creds::SecretStore as _;
use gpui::{Bounds, Pixels, px, size};

use super::*;
use crate::cloud_accounts::test_support::{FakeStore, FakeTransport, Reply};
use crate::cloud_accounts::{CloudAccounts, CloudStatus, load_tokens, secret_key, token_key};
use crate::cloud_places::{CloudProvider, existing_roots};

fn workspace(cx: &mut TestAppContext) -> (Entity<Workspace>, &mut VisualTestContext) {
    let fs = FakeFs::new();
    fs.insert_dir(r"C:\o", vec![file("a.txt", 1)]);
    setup_workspace(cx, fs, r"C:\o")
}

fn fake_accounts(
    cx: &mut VisualTestContext,
    transport: Arc<FakeTransport>,
    store: Arc<FakeStore>,
) -> CloudAccounts {
    let accounts = CloudAccounts::new(
        Some(crate::cloud_accounts::test_support::transport(&transport)),
        crate::cloud_accounts::test_support::secrets(&store),
    );
    let global = accounts.clone();
    cx.update(|_, cx| cx.set_global(global));
    accounts
}

fn refresh(cx: &mut VisualTestContext) {
    for _ in 0..3 {
        cx.update(|window, _| window.refresh());
        cx.run_until_parked();
    }
}

fn drawn(cx: &mut VisualTestContext, selector: &str) -> Bounds<Pixels> {
    let selector: &'static str = selector.to_owned().leak();
    cx.debug_bounds(selector)
        .unwrap_or_else(|| panic!("{selector} drawn"))
}

fn test_roots() -> (tempfile::TempDir, PathBuf, PathBuf) {
    let tmp = tempfile::tempdir().unwrap();
    let dropbox = tmp.path().join("Dropbox");
    std::fs::create_dir_all(&dropbox).unwrap();
    let google = tmp.path().join("My Drive");
    std::fs::create_dir_all(&google).unwrap();
    crate::cloud_places::set_test_roots(Some(vec![
        (CloudProvider::Dropbox, vec![dropbox.clone()]),
        (CloudProvider::GoogleDrive, vec![google.clone()]),
    ]));
    (tmp, dropbox, google)
}

fn open_cloud(cx: &mut VisualTestContext) {
    cx.simulate_resize(size(px(1400.), px(3000.)));
    cx.dispatch_action(crate::workspace::OpenSettings);
    cx.run_until_parked();
    settings_category(cx, &t!("settings.cloud_accounts"));
    refresh(cx);
}

fn decode_form(text: &str) -> HashMap<String, String> {
    text.split('&')
        .filter(|pair| !pair.is_empty())
        .map(|pair| {
            let (key, value) = pair.split_once('=').unwrap_or((pair, ""));
            let decode = |value: &str| {
                percent_encoding::percent_decode_str(&value.replace('+', " "))
                    .decode_utf8_lossy()
                    .into_owned()
            };
            (decode(key), decode(value))
        })
        .collect()
}

fn query_param(url: &str, name: &str) -> String {
    let query = url.split_once('?').expect("query string").1;
    decode_form(query)
        .get(name)
        .cloned()
        .unwrap_or_else(|| panic!("no {name} in {url}"))
}

fn redirect_port(url: &str) -> u16 {
    let redirect = query_param(url, "redirect_uri");
    redirect
        .strip_prefix("http://127.0.0.1:")
        .expect("loopback redirect")
        .split('/')
        .next()
        .expect("port")
        .parse()
        .expect("port number")
}

fn http_get(port: u16, path: &str) -> String {
    let mut stream =
        std::net::TcpStream::connect(("127.0.0.1", port)).expect("connect to loopback");
    stream
        .set_read_timeout(Some(Duration::from_secs(3)))
        .unwrap();
    write!(
        stream,
        "GET {path} HTTP/1.1\r\nHost: 127.0.0.1\r\nConnection: close\r\n\r\n"
    )
    .unwrap();
    let mut response = String::new();
    stream.read_to_string(&mut response).unwrap();
    response
}

fn wait_for(mut condition: impl FnMut() -> bool) -> bool {
    let deadline = Instant::now() + Duration::from_secs(5);
    while Instant::now() < deadline {
        if condition() {
            return true;
        }
        std::thread::sleep(Duration::from_millis(5));
    }
    false
}

fn wait_status(
    accounts: &CloudAccounts,
    provider: CloudProvider,
    pred: impl Fn(&CloudStatus) -> bool,
) -> bool {
    wait_for(|| pred(&accounts.status(provider)))
}

fn status_labels(cx: &mut VisualTestContext) -> Vec<String> {
    screen::connect(cx);
    screen::Screen::read(cx)
        .nodes()
        .filter(|node| node.role() == "Status")
        .map(|node| node.label().to_owned())
        .collect()
}

#[gpui::test]
fn cloud_accounts_page_lists_providers_and_roots(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![]));
    let (_ws, cx) = workspace(cx);
    let _accounts = fake_accounts(cx, transport, store);
    open_cloud(cx);

    for selector in [
        "cloud-dropbox-key",
        "cloud-dropbox-secret",
        "cloud-google-id",
        "cloud-google-secret",
        "cloud-dropbox-status",
        "cloud-google-status",
        "cloud-dropbox-connect",
        "cloud-google-connect",
    ] {
        assert!(
            cx.debug_bounds(selector).is_some(),
            "{selector} should be drawn"
        );
    }
    let roots = existing_roots(CloudProvider::Dropbox);
    assert!(!roots.is_empty());
    for root in &roots {
        let selector: &'static str = format!("cloud-dropbox-root {}", root.display()).leak();
        assert!(
            cx.debug_bounds(selector).is_some(),
            "{selector} should be drawn"
        );
    }
    if roots.len() == 1 {
        assert_eq!(settings(cx).cloud_dropbox_roots, roots);
    }

    screen::connect(cx);
    let screen = screen::Screen::read(cx);
    let labels: Vec<String> = screen.nodes().map(|node| node.label().to_owned()).collect();
    assert!(labels.contains(&t!("cloud_account.dropbox").into_owned()));
    assert!(labels.contains(&t!("cloud_account.google_drive").into_owned()));
    let statuses = status_labels(cx);
    assert_eq!(
        statuses
            .iter()
            .filter(|label| *label == &t!("cloud_account.status_not_connected").into_owned())
            .count(),
        2,
        "{statuses:?}"
    );
    assert!(
        screen
            .with_role("Button")
            .any(|node| node.label() == t!("cloud_account.connect")),
        "Connect buttons are named for screen readers"
    );
}

#[gpui::test]
fn connecting_dropbox_opens_browser_and_connects(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        200,
        r#"{"access_token":"access-1","refresh_token":"refresh-1","expires_in":3600}"#,
    )]));
    let (_ws, cx) = workspace(cx);
    let accounts = fake_accounts(cx, Arc::clone(&transport), Arc::clone(&store));
    open_cloud(cx);

    click_drawn(cx, "cloud-dropbox-key");
    cx.simulate_input("db-key");
    cx.run_until_parked();
    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_input("db-secret");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(settings(cx).cloud_dropbox_app_key, "db-key");
    assert_eq!(
        store
            .load_named(secret_key(CloudProvider::Dropbox))
            .as_deref(),
        Some("db-secret")
    );

    click_drawn(cx, "cloud-dropbox-connect");
    cx.run_until_parked();
    let urls = cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx));
    let auth = urls.last().expect("browser opened").clone();
    assert!(auth.starts_with("https://www.dropbox.com/oauth2/authorize?"));
    let state = query_param(&auth, "state");
    let port = redirect_port(&auth);
    refresh(cx);
    assert!(cx.debug_bounds("cloud-dropbox-cancel").is_some());

    let response = http_get(port, &format!("/callback?code=code-123&state={state}"));
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(wait_status(&accounts, CloudProvider::Dropbox, |status| {
        status == &CloudStatus::Connected
    }));
    refresh(cx);
    assert!(cx.debug_bounds("cloud-dropbox-disconnect").is_some());
    let statuses = status_labels(cx);
    assert!(
        statuses.contains(&t!("cloud_account.status_connected").into_owned()),
        "{statuses:?}"
    );
    let stored = store.load_named(token_key(CloudProvider::Dropbox)).unwrap();
    assert!(stored.contains("access-1"), "{stored}");
    let requests = transport.take_requests();
    assert_eq!(requests.len(), 1);
    assert_eq!(requests[0].method, "POST");
    assert_eq!(requests[0].url, "https://api.dropboxapi.com/oauth2/token");
    assert!(requests[0].headers.iter().any(|(name, value)| {
        name.eq_ignore_ascii_case("Content-Type")
            && value.contains("application/x-www-form-urlencoded")
    }));
    let form = decode_form(&requests[0].body);
    assert_eq!(form["client_id"], "db-key");
    assert_eq!(form["client_secret"], "db-secret");
}

#[gpui::test]
fn exchange_failure_shows_connect_failed(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![Reply::Error]));
    let (_ws, cx) = workspace(cx);
    let accounts = fake_accounts(cx, Arc::clone(&transport), Arc::clone(&store));
    open_cloud(cx);
    click_drawn(cx, "cloud-dropbox-key");
    cx.simulate_input("db-key");
    cx.run_until_parked();
    refresh(cx);
    click_drawn(cx, "cloud-dropbox-connect");
    cx.run_until_parked();
    let urls = cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx));
    let auth = urls.last().expect("browser opened").clone();
    let state = query_param(&auth, "state");
    let port = redirect_port(&auth);
    let response = http_get(port, &format!("/callback?code=code&state={state}"));
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(wait_status(&accounts, CloudProvider::Dropbox, |status| {
        matches!(status, CloudStatus::Error(_))
    }));
    refresh(cx);
    let statuses = status_labels(cx);
    let prefix = t!("cloud_account.connect_failed").into_owned();
    assert!(
        statuses.iter().any(|label| label.starts_with(&prefix)),
        "{statuses:?}"
    );
    assert!(load_tokens(store.as_ref(), CloudProvider::Dropbox).is_none());
}

#[gpui::test]
fn cancel_and_disconnect_update_status(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        200,
        r#"{"access_token":"access-1","refresh_token":"refresh-1","expires_in":3600}"#,
    )]));
    let (_ws, cx) = workspace(cx);
    let accounts = fake_accounts(cx, Arc::clone(&transport), Arc::clone(&store));
    open_cloud(cx);
    click_drawn(cx, "cloud-dropbox-key");
    cx.simulate_input("db-key");
    cx.run_until_parked();
    refresh(cx);

    click_drawn(cx, "cloud-dropbox-connect");
    cx.run_until_parked();
    refresh(cx);
    let urls = cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx));
    let first_port = redirect_port(urls.last().expect("browser opened"));
    assert!(cx.debug_bounds("cloud-dropbox-cancel").is_some());
    click_drawn(cx, "cloud-dropbox-cancel");
    refresh(cx);
    assert_eq!(
        accounts.status(CloudProvider::Dropbox),
        CloudStatus::NotConnected
    );
    assert!(wait_for(|| {
        std::net::TcpStream::connect(("127.0.0.1", first_port)).is_err()
    }));
    assert!(cx.debug_bounds("cloud-dropbox-connect").is_some());
    assert!(load_tokens(store.as_ref(), CloudProvider::Dropbox).is_none());

    click_drawn(cx, "cloud-dropbox-connect");
    cx.run_until_parked();
    let urls = cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx));
    let second = urls.last().expect("browser opened").clone();
    let state = query_param(&second, "state");
    let port = redirect_port(&second);
    let response = http_get(port, &format!("/callback?code=code&state={state}"));
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(wait_status(&accounts, CloudProvider::Dropbox, |status| {
        status == &CloudStatus::Connected
    }));
    refresh(cx);
    assert!(cx.debug_bounds("cloud-dropbox-disconnect").is_some());
    click_drawn(cx, "cloud-dropbox-disconnect");
    refresh(cx);
    assert_eq!(
        accounts.status(CloudProvider::Dropbox),
        CloudStatus::NotConnected
    );
    assert!(load_tokens(store.as_ref(), CloudProvider::Dropbox).is_none());
    assert!(cx.debug_bounds("cloud-dropbox-connect").is_some());
    let statuses = status_labels(cx);
    assert!(
        statuses.contains(&t!("cloud_account.status_not_connected").into_owned()),
        "{statuses:?}"
    );
}

#[gpui::test]
fn root_selection_is_saved_and_used(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![]));
    let (_ws, cx) = workspace(cx);
    let _accounts = fake_accounts(cx, transport, store);
    open_cloud(cx);

    let roots = existing_roots(CloudProvider::Dropbox);
    assert!(!roots.is_empty());
    let first = roots[0].clone();
    let initially_checked = settings(cx)
        .cloud_dropbox_roots
        .iter()
        .any(|path| arke_core::path::same(path, &first));
    if roots.len() == 1 {
        assert!(
            initially_checked,
            "a single detected root is checked by default"
        );
    } else {
        assert!(!initially_checked, "several roots start unselected");
    }
    let selector: &'static str = format!("cloud-dropbox-root {}", first.display()).leak();
    drawn(cx, selector);
    click_drawn(cx, selector);
    refresh(cx);
    let after_toggle = settings(cx)
        .cloud_dropbox_roots
        .iter()
        .any(|path| arke_core::path::same(path, &first));
    assert_eq!(after_toggle, !initially_checked);
    click_drawn(cx, selector);
    refresh(cx);
    assert_eq!(
        settings(cx)
            .cloud_dropbox_roots
            .iter()
            .any(|path| arke_core::path::same(path, &first)),
        initially_checked
    );
    if initially_checked {
        click_drawn(cx, selector);
        refresh(cx);
        assert!(settings(cx).cloud_dropbox_roots.is_empty());
        settings_category(cx, &t!("settings.page_general"));
        refresh(cx);
        settings_category(cx, &t!("settings.cloud_accounts"));
        refresh(cx);
        assert!(
            settings(cx).cloud_dropbox_roots.is_empty(),
            "re-entering the page does not re-check the single root"
        );
        click_drawn(cx, selector);
        refresh(cx);
        assert!(
            settings(cx)
                .cloud_dropbox_roots
                .iter()
                .any(|path| arke_core::path::same(path, &first))
        );
    }

    let google = existing_roots(CloudProvider::GoogleDrive);
    assert!(!google.is_empty());
    let google_root = google[0].clone();
    let google_selector: &'static str =
        format!("cloud-google-root {}", google_root.display()).leak();
    drawn(cx, google_selector);
    let was_checked = settings(cx)
        .cloud_google_roots
        .iter()
        .any(|path| arke_core::path::same(path, &google_root));
    click_drawn(cx, google_selector);
    refresh(cx);
    assert_eq!(
        settings(cx)
            .cloud_google_roots
            .iter()
            .any(|path| arke_core::path::same(path, &google_root)),
        !was_checked
    );
}

#[gpui::test]
fn secret_store_failure_shows_error(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    store
        .fail_writes
        .store(true, std::sync::atomic::Ordering::SeqCst);
    let transport = Arc::new(FakeTransport::new(vec![]));
    let (_ws, cx) = workspace(cx);
    let _accounts = fake_accounts(cx, transport, Arc::clone(&store));
    open_cloud(cx);

    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_input("shh");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    refresh(cx);
    let statuses = status_labels(cx);
    assert!(
        statuses.contains(&t!("cloud_account.save_failed").into_owned()),
        "{statuses:?}"
    );
    assert!(
        !statuses.contains(&t!("cloud_account.status_connected").into_owned()),
        "{statuses:?}"
    );
    assert!(
        store
            .load_named(secret_key(CloudProvider::Dropbox))
            .is_none()
    );

    // A connect without an app key (and with no secret) shows a localized failure as well.
    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_keystrokes("ctrl-a backspace enter");
    cx.run_until_parked();
    refresh(cx);
    click_drawn(cx, "cloud-dropbox-connect");
    refresh(cx);
    let statuses = status_labels(cx);
    let prefix = t!("cloud_account.connect_failed").into_owned();
    assert!(
        statuses.iter().any(|label| label.starts_with(&prefix)),
        "{statuses:?}"
    );
}

#[gpui::test]
fn flow_survives_leaving_cloud_page(cx: &mut TestAppContext) {
    let (_tmp, _dropbox_root, _google_root) = test_roots();
    let store = Arc::new(FakeStore::default());
    let transport = Arc::new(FakeTransport::new(vec![Reply::Status(
        200,
        r#"{"access_token":"access-1","expires_in":3600}"#,
    )]));
    let (_ws, cx) = workspace(cx);
    let accounts = fake_accounts(cx, Arc::clone(&transport), Arc::clone(&store));
    open_cloud(cx);
    click_drawn(cx, "cloud-dropbox-key");
    cx.simulate_input("db-key");
    cx.run_until_parked();
    refresh(cx);
    click_drawn(cx, "cloud-dropbox-connect");
    cx.run_until_parked();
    let urls = cx.update(|_, cx| crate::workspace::update_page::opened_urls_for_test(cx));
    let auth = urls.last().expect("browser opened").clone();
    let state = query_param(&auth, "state");
    let port = redirect_port(&auth);

    settings_category(cx, &t!("settings.appearance"));
    refresh(cx);
    assert!(cx.debug_bounds("cloud-dropbox-status").is_none());
    let response = http_get(port, &format!("/callback?code=code&state={state}"));
    assert!(response.starts_with("HTTP/1.1 200"), "{response}");
    assert!(wait_status(&accounts, CloudProvider::Dropbox, |status| {
        status == &CloudStatus::Connected
    }));

    settings_category(cx, &t!("settings.cloud_accounts"));
    refresh(cx);
    assert!(cx.debug_bounds("cloud-dropbox-disconnect").is_some());
    assert!(load_tokens(store.as_ref(), CloudProvider::Dropbox).is_some());
}
