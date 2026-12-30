# Cloud Link APIs Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Connect Dropbox and Google Drive accounts with OAuth 2.0 PKCE and create share links through their APIs for **Copy cloud link**, falling back to the existing Windows shell-extension command when not connected or unable to map the item.

**Architecture:** Add named-secret support to `SecretStore`, store cloud app IDs/root selection in Settings and client secrets/tokens in the platform secret store, implement a testable `cloud_accounts` module (PKCE, loopback callback, token refresh, Dropbox/Google Drive link APIs), add a Settings › Cloud accounts page, and route `C::CopyCloudLink` through the API first with shell fallback.

**Tech Stack:** Rust, GPUI settings pages, existing `arke_remote::dav::Transport` (`webdav_transport()`), `serde_json`, `sha2`, `base64`, `getrandom` (already in workspace lock), `std::net` loopback listener, existing `update_page::open_url`.

**Spec:** `docs/superpowers/specs/2026-12-30-menu-editor-cloud-design.md` (Part 2)

## Global Constraints

- Rust 1.100; `cargo fmt --all -- --check`, workspace clippy `-D warnings`, workspace nextest `--locked --profile ci`.
- Cargo commands run sequentially via `cmd //c "C:\Users\roton\AppData\Local\Temp\opencode\cargo-ws.bat ..."`.
- User-facing strings and changesets in 10 languages: `en`, `zh-TW`, `zh-CN`, `ja`, `de`, `es`, `pt-BR`, `ru`, `fr`, `ko`.
- Do not push, tag, release or merge unless asked.
- Do not log tokens, client secrets, PKCE verifiers or auth codes. Tokens/secrets only in `SecretStore`, never `settings.json`.
- Scope is link sharing only; no listing/upload/download/delete/sync/permission management; OneDrive excluded.
- Keep existing shell-extension **Copy cloud link** fallback working.

## Review Focus

- Multiple roots/accounts: API links only for paths under the selected local root(s); unselected/ambiguous/legacy roots fall back rather than linking a same-named file in the wrong account.
- OAuth state mismatch, error callback, timeout and Cancel close the listener and never store tokens.
- Token refresh: transient network/5xx keeps tokens and allows retry; explicit `invalid_grant`/400/401 clears tokens and shows Reconnect; a 401 from a provider API refreshes once and retries once.
- Secret-store persistence failure (Linux without keyring) is reported as an error, not Connected.
- Path mapping escaping: names with `'`, `\`, spaces, Unicode; Google shared-drive traversal and ambiguity fallback; Dropbox already-shared link fallback.
- Leaving the Cloud accounts page/Settings while the browser is open keeps the flow alive; returning shows Waiting/Connected; Cancel closes it.
- Existing shell fallback still works when disconnected, unsupported provider, API error, or Linux without extension.

---

### Task 1: Named secrets in `SecretStore`

**Files:**
- Modify: `crates/remote/src/creds.rs`
- Modify: `crates/platform/src/linux/secrets.rs`
- Test: unit tests in both files

**Interfaces:**
- `SecretStore` gains:
  - `fn load_named(&self, name: &str) -> Option<String> { let _ = name; None }`
  - `fn save_named(&self, name: &str, secret: &str) { let _ = (name, secret); }`
  - `fn forget_named(&self, name: &str) { let _ = name; }`
- Windows `CredentialManager`: target name `Arke:<name>` (same `TARGET_PREFIX`), user `"Arke"`; reuse read/delete/write; `load_named` ignores user check. Add helper `pub fn named_target_name(name: &str) -> String`.
- Linux `SecretService`: use existing item attributes with `host = name`, `user = "arke"`, label `Arke: <name>`; reuse `load/save/forget` helpers.
- `NoSecrets` keeps default no-op.

- [ ] **Step 1: Write failing tests**
  - In `creds.rs`: `named_target_name("cloud:dropbox:tokens") == "Arke:cloud:dropbox:tokens"`; `is_arke_target` accepts it.
  - In Linux `secrets.rs`: attributes/label helpers for named secrets use host=name/user=`arke`.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-remote creds`
- [ ] **Step 3: Implement trait methods and platform implementations**
  - Factor Windows write into a private helper taking target/user/secret; implement named methods.
  - Linux: implement named methods via existing `load/save/forget` functions.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-remote creds`
  - `cargo clippy -p arke-remote -p arke-platform --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/remote/src/creds.rs crates/platform/src/linux/secrets.rs`
  - `git commit -m "feat(creds): store named secrets for cloud accounts"`

---

### Task 2: Settings fields and cloud root detection

**Files:**
- Modify: `crates/app/src/settings.rs`, `crates/app/src/settings/read.rs`
- Modify: `crates/app/src/cloud_places.rs`
- Test: unit tests in `settings.rs`/`cloud_places.rs`

**Interfaces:**
- `CloudProvider` derives `Hash` too (used as a map key by the cloud service).
- `Settings` plain fields (default empty):
  - `cloud_dropbox_app_key: String`
  - `cloud_google_client_id: String`
  - `cloud_dropbox_roots: Vec<PathBuf>`
  - `cloud_google_roots: Vec<PathBuf>`
  Add all four to the `plain` list in `settings/read.rs`.
- `cloud_places.rs`:
  - `pub(crate) fn provider_roots(provider: CloudProvider) -> Vec<PathBuf>` — Dropbox → `dropbox_roots()`, GoogleDrive → `google_roots()`, OneDrive → empty.
  - `home_dir() -> Option<PathBuf>` using `USERPROFILE` then `HOME`; on non-Windows add `$HOME/Dropbox` to Dropbox roots and `$HOME/Google Drive`, `$HOME/My Drive` to Google roots (existing Windows behavior unchanged).
  - `pub(crate) fn root_for_path(roots: &[PathBuf], path: &Path) -> Option<PathBuf>` — longest containing root using `key_within`, returns the matched root.
- Root selection helpers live in `cloud_accounts` (Task 3): selected roots are the intersection of Settings' `cloud_*_roots` with currently detected roots.

- [ ] **Step 1: Write failing tests**
  - Settings defaults contain empty cloud fields; serde round-trip preserves fields; unknown keys still tolerated.
  - `root_for_path` picks the deepest matching root and ignores non-containing roots; `provider_roots(OneDrive)` empty; `home_dir` prefers `USERPROFILE` then `HOME` (test via pure helper taking env values).
  - Linux root list includes `$HOME/Dropbox` and `$HOME/My Drive` (pure helper test with a temp home, cfg-gated if needed).
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app settings::tests cloud_places`
- [ ] **Step 3: Implement fields and helpers**
  - Update Settings struct/defaults/read list; add helper functions in cloud_places and use them in existing root functions.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app settings::tests cloud_places`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/settings.rs crates/app/src/settings/read.rs crates/app/src/cloud_places.rs`
  - `git commit -m "feat(cloud): add cloud account settings and root detection"`

---

### Task 3: Cloud OAuth core, token storage and refresh

**Files:**
- Create: `crates/app/src/cloud_accounts.rs`
- Modify: `Cargo.toml` (add `getrandom = "0.4"` under workspace dependencies), `crates/app/Cargo.toml` (`getrandom.workspace = true`)
- Modify: `crates/app/src/lib.rs` (`mod cloud_accounts;`)
- Test: unit tests in `cloud_accounts.rs`

**Interfaces:**
- Types:
  - `#[derive(Clone, Debug, PartialEq, Eq)] pub(crate) enum CloudStatus { NotConnected, Waiting, Connected, Reconnect, Error(String) }`
  - `#[derive(Clone, Debug, PartialEq, Eq)] pub(crate) struct CloudAppConfig { pub client_id: String, pub client_secret: Option<String> }`
  - `#[derive(Clone, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)] pub(crate) struct Tokens { pub access_token: String, pub refresh_token: Option<String>, pub expires_at: Option<u64> }`
  - `#[derive(Debug, thiserror::Error)] pub(crate) enum CloudError { NotConfigured, NotConnected, Reconnect, Cancelled, Mapping(String), Network(String), Provider(String), Storage(String) }`
- Functions:
  - `pub(crate) fn provider_supported(provider: CloudProvider) -> bool` (Dropbox/GoogleDrive true, OneDrive false)
  - `pub(crate) fn token_key(provider) -> &'static str` (`cloud:dropbox:tokens` / `cloud:google:tokens`)
  - `pub(crate) fn secret_key(provider) -> &'static str` (`cloud:dropbox:app_secret` / `cloud:google:app_secret`)
  - `pub(crate) fn load_tokens(secrets: &dyn SecretStore, provider) -> Option<Tokens>`
  - `pub(crate) fn save_tokens(secrets: &dyn SecretStore, provider, tokens: &Tokens) -> Result<(), CloudError>` (saves JSON, then `load_named` read-back must equal JSON; otherwise `Storage`)
  - `pub(crate) fn forget_tokens(secrets, provider)`
  - `pub(crate) fn pkce_pair() -> (String, String)` (32 random bytes, base64url no pad verifier; S256 challenge)
  - `pub(crate) fn auth_url(provider, app, redirect_uri, state, challenge) -> Result<String, CloudError>` (Dropbox/Google URLs/params per spec)
  - `pub(crate) struct Callback { pub code: String }` / `pub(crate) fn parse_callback(query: &str, expected_state: &str) -> Result<Callback, CloudError>`
  - `pub(crate) fn exchange_code(transport, provider, app, redirect_uri, code, verifier) -> Result<Tokens, CloudError>`
  - `pub(crate) fn refresh_tokens(transport, provider, app, tokens) -> Result<Tokens, CloudError>` — returns updated tokens; distinguishes transient network/5xx (tokens kept, error `Network`) vs explicit rejection (`Reconnect`).
  - `pub(crate) fn ensure_fresh(transport, secrets, provider, app) -> Result<Tokens, CloudError>` — refresh when within 60s; save updated tokens.
- Token endpoint form/JSON parsing via `serde_json`; all requests use `Transport::send` with `Body::Bytes`; parse `expires_in` into Unix `expires_at`.

- [ ] **Step 1: Write failing tests with a fake `Transport` and fake `SecretStore`**
  - `pkce_matches_rfc7636_vector`: verifier/challenge calculation for known RFC vector (split pure challenge function for test).
  - `auth_urls_carry_pkce_state_scope_and_redirect`: Dropbox params include `token_access_type=offline`, scopes `sharing.read sharing.write`; Google includes `access_type=offline`, `prompt=consent`, scope `https://www.googleapis.com/auth/drive`.
  - `callback_requires_matching_state`: valid code accepted; wrong state / `error=access_denied` returns error.
  - `exchange_saves_tokens_with_readback`: fake token response parsed; saved JSON reads back; fake store failing readback yields `Storage`.
  - `refresh_keeps_tokens_on_network_and_rejects_invalid_grant`: transient fake failure returns Network and does not clear store; `invalid_grant` returns Reconnect and clears tokens; `ensure_fresh` refreshes only near expiry and saves new access token.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts`
- [ ] **Step 3: Implement core**
  - Add `getrandom = "0.4"` to workspace dependencies and `getrandom.workspace = true` to app; generate random bytes with `getrandom::fill(&mut buf).map_err(|e| CloudError::Network(e.to_string()))?`.
  - Implement types/functions; use base64 URL_SAFE_NO_PAD and sha2.
  - Fake test helpers can live in `#[cfg(test)] mod tests`.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/cloud_accounts.rs crates/app/Cargo.toml crates/app/src/lib.rs`
  - `git commit -m "feat(cloud): add OAuth PKCE core and token storage"`

---

### Task 4: Dropbox and Google Drive share-link APIs

**Files:**
- Create: `crates/app/src/cloud_accounts/share.rs` (submodule `mod share;` in `cloud_accounts.rs`)
- Test: unit tests in `share.rs`

**Interfaces:**
- `pub(super) fn links_for_paths(transport: &dyn Transport, tokens: &Tokens, settings: &Settings, provider: CloudProvider, paths: &[PathBuf]) -> Result<Vec<String>, CloudError>`:
  - requires `provider_supported(provider)`;
  - each path must be under a selected root (`settings.cloud_dropbox_roots` or `cloud_google_roots` intersected with detected roots via `root_for_path`); otherwise `Mapping`;
  - Dropbox: `create_shared_link_with_settings` with root-relative `/` path; on 409 / `shared_link_already_exists` call `list_shared_links` with `direct_only: true` and take first `url`; reject root itself.
  - Google Drive: classify selected root by folder name (`My Drive`/`My Drive (…)` → parent `root`; `Shared drives` → resolve drive by name via `drives.list`); traverse relative components with escaped `q` (`name = '...' and '...' in parents and trashed = false`, folder MIME for intermediate folders, exactly one match required); create anyone/reader permission (ignore already-exists), then GET `files/<id>?fields=webViewLink&supportsAllDrives=true` and return `webViewLink`; legacy `Google Drive` roots or ambiguity -> `Mapping`.
- URL/query helpers: `pub(super) fn dropbox_api_path(root, path) -> Option<String>`, `pub(super) fn google_query_literal(name) -> String` escaping `\` and `'`.
- API calls include `Authorization: Bearer <access_token>`; never log token.

- [ ] **Step 1: Write failing tests with fake `Transport`**
  - `dropbox_maps_selected_root_and_creates_link`: path under selected root sends `/Photos/a.jpg`; response URL returned; unselected root / root itself / outside path -> `Mapping`.
  - `dropbox_returns_existing_shared_link`: 409 `shared_link_already_exists` triggers list call and returns first URL.
  - `google_maps_my_drive_path_with_escaped_query`: names with `'`/`\` escaped; traversal requests folder MIME then file; permission POST body `{"role":"reader","type":"anyone"}`; `webViewLink` returned.
  - `google_maps_shared_drive_path`: resolves drive id by name then traverses from drive id with `supportsAllDrives=true`.
  - `google_ambiguity_and_legacy_roots_fail_mapping`: zero/two matches, `Google Drive` backup root, unselected root -> `Mapping`.
  - `api_http_errors_are_provider_errors`: non-2xx JSON error -> `Provider`.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts::share`
- [ ] **Step 3: Implement mapping and API calls**
  - Use `Transport::send` with `Body::Bytes`; percent-encode Drive file IDs in URL path; parse JSON with `serde_json`.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts::share`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/cloud_accounts/share.rs crates/app/src/cloud_accounts.rs`
  - `git commit -m "feat(cloud): create Dropbox and Google Drive share links"`

---

### Task 5: Cloud accounts service, loopback OAuth flow and lifecycle

**Files:**
- Modify: `crates/app/src/cloud_accounts.rs` (service/global, listener, status)
- Modify: `crates/app/src/commands.rs` or app init (`install`)
- Test: unit tests in `cloud_accounts.rs`

**Interfaces:**
- `#[derive(Clone)] pub(crate) struct CloudAccounts(Arc<Inner>)`; `impl gpui::Global for CloudAccounts`.
- `CloudAccounts` methods:
  - `pub(crate) fn new(transport: Option<Arc<dyn Transport>>, secrets: Arc<dyn SecretStore>) -> Self`
  - `pub(crate) fn install(cx: &mut App)` — idempotent; uses `webdav_transport()` and `SystemSecrets`; called from `commands::init`.
  - `pub(crate) fn status(&self, provider) -> CloudStatus`
  - `pub(crate) fn app_secret(&self, provider) -> Option<String>` / `pub(crate) fn save_app_secret(&self, provider, secret: Option<&str>) -> Result<(), CloudError>` (named secret + readback)
  - `pub(crate) fn begin_connect(&self, provider, app: CloudAppConfig) -> Result<String, CloudError>` — validates supported/provider credentials; binds `TcpListener` on `127.0.0.1:0`; generates PKCE/state; sets `Waiting`; spawns thread waiting for callback (poll accept + cancel flag, 5-minute timeout); returns auth URL. On callback: validate state, respond HTML, exchange code, save tokens, set `Connected`; on error/timeout/cancel set `Error`/`NotConnected`.
  - `pub(crate) fn cancel(&self, provider)` — sets cancel flag; listener closes; status `NotConnected`.
  - `pub(crate) fn disconnect(&self, provider)` — forget tokens; status `NotConnected`.
  - `pub(crate) fn share_links(&self, settings: &Settings, paths: &[PathBuf]) -> Result<Vec<String>, CloudError>` — requires transport and connected tokens; if expired/401 refresh once and retry; calls `share::links_for_paths`; on Reconnect sets status `Reconnect`; returns links.
- Leaving the settings page does not cancel; service owns status/flows. Quitting app ends listener threads (threads exit when process ends; cancel flag on drop optional).

- [ ] **Step 1: Write failing tests with fake Transport/SecretStore**
  - `begin_connect_opens_listener_and_completes`: `begin_connect` returns auth URL containing redirect URI; test sends `GET /callback?code=...&state=...` to the port; fake token response stored; status becomes Connected; token JSON in fake store.
  - `state_mismatch_and_cancel_store_nothing`: wrong state returns error page, status Error; Cancel closes listener and status NotConnected.
  - `app_secret_readback_failure_is_storage_error`: fake store drops secret -> `Storage`.
  - `disconnect_forgets_tokens_and_status`.
  - `share_links_refreshes_expired_token_once`: expired tokens trigger refresh, then share API called with new bearer; 401 triggers refresh+retry once; invalid_grant sets Reconnect.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts`
- [ ] **Step 3: Implement service**
  - Use `std::net::TcpListener` with nonblocking accept + 50ms sleep; read request until `\r\n\r\n`; parse first line path/query; respond minimal HTTP 200/400 HTML; store status under `parking_lot::Mutex<HashMap<CloudProvider, CloudStatus>>`.
  - `begin_connect` returns URL synchronously; caller opens it via `update_page::open_url`.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app cloud_accounts`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/cloud_accounts.rs crates/app/src/commands.rs`
  - `git commit -m "feat(cloud): run OAuth account connections in the background"`

---

### Task 6: Settings › Cloud accounts page

**Files:**
- Create: `crates/app/src/workspace/settings_panel/cloud_accounts.rs`
- Modify: `crates/app/src/workspace/settings_panel.rs`, `workspace/settings_panel/registry.rs`
- Modify: `crates/app/locales/settings.yml` (10 languages)
- Modify: `crates/app/src/tests.rs` (`mod cloud_settings;`)
- Test: `crates/app/src/tests/cloud_settings.rs`

**Interfaces:**
- `PageId::Cloud` added before `About` in `PAGES` (title `settings.cloud_accounts`, icon `Icon::Cloud`); `GroupId::Cloud` bare group; registry `Row::new((P::Cloud, G::Cloud, 10), "cloud-accounts", "settings.cloud_accounts", cloud_accounts::draw).holds(Holds::UserData).words(&["dropbox", "google drive", "oauth", "link"])`.
- `SettingsPanel` gets `cloud: cloud_accounts::Inputs` holding `TextInput` entities for Dropbox app key/secret and Google client id/secret; created in `new`, subscribed to save key/id to `Settings` and secret to `CloudAccounts::save_app_secret`.
- `cloud_accounts::draw(p: &Page<'_>, cx: &mut Context<SettingsPanel>) -> AnyElement`:
  - Two cards (Dropbox, Google Drive): status line (localized), credential inputs, detected root checkboxes (updates `settings.cloud_*_roots`; exactly one detected root checked by default), Connect/Cancel/Disconnect buttons.
  - Connect: read credentials from inputs/global secret; call `cx.global::<CloudAccounts>().begin_connect(provider, app)`; on Ok call `crate::workspace::update_page::open_url(&url, cx)` and start a timer/poll (e.g. 150ms while status Waiting) that calls `cx.notify()` until finished; on Err show localized error/status.
  - Disconnect: `disconnect(provider)`; Cancel: `cancel(provider)`; refresh UI state.
  - Element ids for tests: `cloud-dropbox-key`, `cloud-dropbox-secret`, `cloud-google-id`, `cloud-google-secret`, `cloud-dropbox-root <path>`, `cloud-google-root <path>`, `cloud-dropbox-connect`, `cloud-dropbox-cancel`, `cloud-dropbox-disconnect`, `cloud-google-connect`, `cloud-google-cancel`, `cloud-google-disconnect`, `cloud-dropbox-status`, `cloud-google-status`.
- Locale keys in `settings.yml` 10 languages: `settings.cloud_accounts`, `settings.cloud_accounts_desc`, `cloud_account.dropbox`, `cloud_account.google_drive`, `cloud_account.status_connected`, `status_not_connected`, `status_waiting`, `status_reconnect`, `cloud_account.app_key`, `client_id`, `app_secret`, `client_secret`, `roots`, `connect`, `cancel`, `disconnect`, `setup_note`, `saved`, `save_failed`, `connect_failed`, `disconnected`.

- [ ] **Step 1: Write failing GPUI tests in `tests/cloud_settings.rs`**
  - `cloud_accounts_page_lists_providers_and_roots`: open Settings › Cloud accounts (new category label); cards and detected roots drawn; status Not connected.
  - `connecting_dropbox_opens_browser_and_connects`: install fake CloudAccounts (fake Transport/SecretStore) in test; type app key/secret; click connect; assert auth URL recorded by `OpenedUrls`; simulate browser callback by HTTP GET to redirect port; wait status Connected drawn; token saved in fake store.
  - `cancel_and_disconnect_update_status`: click connect then cancel -> Not connected, listener closed; connect+complete then disconnect -> tokens removed, Not connected.
  - `root_selection_is_saved_and_used`: toggle roots updates settings and persists; default one-root auto-checked.
  - `secret_store_failure_shows_error`: fake store failing readback -> error status, not Connected.
  - `flow_survives_leaving_cloud_page`: start connect, switch Settings category or close Settings, simulate callback; returning to Cloud accounts shows Connected (flow owned by CloudAccounts service, not the page).
  - A11y: screen reader reads provider/status/button names.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app cloud_settings`
- [ ] **Step 3: Implement page and settings integration**
  - Add PageId/Group/Row; inputs/subscriptions; draw cards; root checkboxes; timer polling; locale strings; source_checks shared state if new statics/globals; registry tests update page count/order.
- [ ] **Step 4: Run tests, source checks and clippy**
  - `cargo nextest run --profile ci -p arke-app cloud_settings source_checks`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add` all changed files
  - `git commit -m "feat(settings): add Cloud accounts page"`

---

### Task 7: Copy cloud link command integration and fallback

**Files:**
- Modify: `crates/app/src/explorer/menu/commands.rs`
- Test: `crates/app/src/tests/cloud_links.rs` (add `mod cloud_links;` to `tests.rs`)

**Interfaces:**
- In `C::CopyCloudLink` handler, capture `let accounts = cx.global::<CloudAccounts>().clone();` and `let settings = SettingsStore::global(cx).read(cx).settings.clone();` before `spawn_thread`; background thread:
  1. `match accounts.share_links(&settings, &paths)`:
     - `Ok(links)` if non-empty: `shell.set_clipboard_text(&links.join("\n"))` -> `AppEvent::Notice(Ok(t!("cloud.link_copied")))`; if clipboard fails show error notice.
     - `Err(err)`: log at info/debug without secrets; fall back to `crate::shell::copy_cloud_link(shell.as_ref(), &paths)` with existing notices (`cloud.link_copied` / `cloud.no_link` / error).
- Existing menu visibility condition unchanged (`provider_of(path).is_some()`).
- Fallback on Linux/no extension yields existing `cloud.no_link`.

- [ ] **Step 1: Write failing tests in `tests/cloud_links.rs`**
  - `connected_dropbox_copies_api_link`: setup workspace with fake cloud root/account? Use FakeShell + CloudAccounts fake transport installed globally; simulate click/command `MenuCommand::CopyCloudLink` on a path under a selected temp Dropbox root; assert clipboard text is API URL and notice `cloud.link_copied`; fake transport saw Dropbox create request.
  - `disconnected_or_failed_api_falls_back_to_shell`: no tokens -> FakeShell `extra_menu` contains `ShellMenuEntry::Item { verb: Some("copy_link"), label: "Copy link", ... }`; invoke command; assert shell menu invoked (`shell_invoked` non-empty) and notice; also API error case falls back.
  - `no_provider_command_shows_no_link`: fallback shell has no copy-link item -> `cloud.no_link` notice; clipboard unchanged.
  - `selected_root_only`: path outside selected root does not call API (falls back).
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app cloud_links`
- [ ] **Step 3: Implement command flow**
  - Modify `commands.rs`; ensure `CloudAccounts` global is installed in tests setup (`commands::init` calls `install`); for tests install fake global after setup.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app cloud_links cloud_settings`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/explorer/menu/commands.rs crates/app/src/tests/cloud_links.rs crates/app/src/tests.rs`
  - `git commit -m "feat(menu): use cloud APIs for Copy cloud link with shell fallback"`

---

### Task 8: Documentation, 10-language changeset and full verification

**Files:**
- Create: `.changeset/1797400022-cloud-link-apis.md` (10 languages)
- Create: `docs/cloud.md` (OAuth app setup, redirect URI, scopes, root selection, fallback, limitations)
- Modify: `docs/features.md`, `docs/fork-status.md`, `README*.md` (10)
- Update: `.superpowers/sdd/` ledger if used

- [ ] **Step 1: Docs and changeset**
  - Document Dropbox/Google Drive link-sharing API support, OAuth setup, root selection, fallback, Linux behavior, remaining limitations (no browse/upload/sync/share management; OneDrive not API).
  - Update READMEs 10 languages; add changeset 10 languages.
- [ ] **Step 2: Run `cargo xtask status`**
  - Expected: all changesets translated, no missing strings.
- [ ] **Step 3: Full verification**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo nextest run --locked --workspace --profile ci`
- [ ] **Step 4: Commit**
  - `git commit -m "docs(cloud): document cloud account links and setup"`
