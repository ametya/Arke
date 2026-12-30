from pathlib import Path
p=Path('crates/app/src/tests/cloud_settings.rs'); s=p.read_text(encoding='utf-8')
s=s.replace('use crate::cloud_places::{CloudProvider, provider_roots};','use crate::cloud_places::{CloudProvider, existing_roots};')
s=s.replace('provider_roots(CloudProvider::Dropbox)','existing_roots(CloudProvider::Dropbox)')
s=s.replace('provider_roots(CloudProvider::GoogleDrive)','existing_roots(CloudProvider::GoogleDrive)')

helper='''fn test_roots() -> (tempfile::TempDir, PathBuf, PathBuf) {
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

fn open_cloud(cx: &mut VisualTestContext) {'''
assert 'fn open_cloud(cx: &mut VisualTestContext) {' in s
s=s.replace('fn open_cloud(cx: &mut VisualTestContext) {',helper,1)

# Insert test_roots call in each test after workspace setup
for name in [
    'cloud_accounts_page_lists_providers_and_roots',
    'connecting_dropbox_opens_browser_and_connects',
    'cancel_and_disconnect_update_status',
    'root_selection_is_saved_and_used',
    'secret_store_failure_shows_error',
    'flow_survives_leaving_cloud_page',
    'exchange_failure_shows_connect_failed',
]:
    marker=f'fn {name}(cx: &mut TestAppContext) {{\n'
    assert marker in s, name
    s=s.replace(marker, marker+'    let (_tmp, _dropbox_root, _google_root) = test_roots();\n',1)

# connecting test: confirm secret before asserting store
old='''    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_input("db-secret");
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(settings(cx).cloud_dropbox_app_key, "db-key");'''
new='''    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_input("db-secret");
    cx.simulate_keystrokes("enter");
    cx.run_until_parked();
    refresh(cx);
    assert_eq!(settings(cx).cloud_dropbox_app_key, "db-key");'''
assert old in s; s=s.replace(old,new,1)

# root_selection sticky re-entry
old='''    click_drawn(cx, selector);
    refresh(cx);
    assert_eq!(
        settings(cx)
            .cloud_dropbox_roots
            .iter()
            .any(|path| arke_core::path::same(path, &first)),
        initially_checked
    );

    let google = existing_roots(CloudProvider::GoogleDrive);'''
new='''    click_drawn(cx, selector);
    refresh(cx);
    assert_eq!(
        settings(cx)
            .cloud_dropbox_roots
            .iter()
            .any(|path| arke_core::path::same(path, &first)),
        initially_checked
    );
    // An explicit empty selection stays empty when the page is shown again.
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

    let google = existing_roots(CloudProvider::GoogleDrive);'''
assert old in s; s=s.replace(old,new,1)

# secret_store_failure: confirm secret, then clear before connect_failed test
old='''    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_input("shh");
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
    assert!(store.load_named(secret_key(CloudProvider::Dropbox)).is_none());

    // A connect without an app key shows a localized failure as well.
    click_drawn(cx, "cloud-dropbox-connect");
    refresh(cx);'''
new='''    click_drawn(cx, "cloud-dropbox-secret");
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
    assert!(store.load_named(secret_key(CloudProvider::Dropbox)).is_none());

    // A connect without an app key (and with no secret) shows a localized failure as well.
    click_drawn(cx, "cloud-dropbox-secret");
    cx.simulate_keystrokes("ctrl-a backspace enter");
    cx.run_until_parked();
    refresh(cx);
    click_drawn(cx, "cloud-dropbox-connect");
    refresh(cx);'''
assert old in s; s=s.replace(old,new,1)
p.write_text(s,encoding='utf-8')

# cloud_accounts unit tests add cancel/Google-secret test
p=Path('crates/app/src/cloud_accounts.rs'); s=p.read_text(encoding='utf-8')
old='''    #[test]
    fn disconnect_forgets_tokens_and_status() {'''
new='''    #[test]
    fn cancel_keeps_a_connected_account_and_google_needs_its_secret() {
        let store = Arc::new(FakeStore::default());
        let tokens = Tokens {
            access_token: "a".into(),
            refresh_token: Some("r".into()),
            expires_at: None,
        };
        save_tokens(store.as_ref(), CloudProvider::Dropbox, &tokens).unwrap();
        let accounts = CloudAccounts::new(None, as_secrets(&store));
        assert_eq!(
            accounts.status(CloudProvider::Dropbox),
            CloudStatus::Connected
        );
        accounts.cancel(CloudProvider::Dropbox);
        assert_eq!(
            accounts.status(CloudProvider::Dropbox),
            CloudStatus::Connected
        );
        assert!(load_tokens(store.as_ref(), CloudProvider::Dropbox).is_some());

        let google = CloudAccounts::new(None, Arc::new(FakeStore::default()));
        assert!(matches!(
            google.begin_connect(
                CloudProvider::GoogleDrive,
                CloudAppConfig {
                    client_id: "gid".into(),
                    client_secret: None,
                },
            ),
            Err(CloudError::NotConfigured)
        ));
    }

    #[test]
    fn disconnect_forgets_tokens_and_status() {'''
assert old in s; s=s.replace(old,new,1)
p.write_text(s,encoding='utf-8')
