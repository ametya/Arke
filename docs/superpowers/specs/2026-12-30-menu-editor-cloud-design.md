# Menu Editor Refresh and Cloud Link APIs Design

## Intent and why

Arke+ still has the older inline Settings › Context menu editor: a flat list of Arke's own
entries with a preview beside it, followed by separate cards for pinned Windows commands and
"Open with" programs. Upstream 0.15 replaced that with a dedicated page that shows the menu a
kind of right click actually opens and lets the user arrange it directly. Arke+ should get the
same dedicated-page experience while keeping its existing ordering model and its fork-only menu
entries (archives, phones, plugins, tags, cloud places).

Arke+ also only detects locally mounted Dropbox and Google Drive folders and runs the providers'
Windows shell extension for **Copy cloud link**. On machines without that extension, or where
the extension has no link command, the action fails. The requested cloud API scope is narrow:
connect Dropbox and Google Drive accounts and create share links through their official APIs,
falling back to the existing shell-extension command when not connected or when the API cannot
resolve the item. Browsing/uploading through provider APIs is not part of this change.

## Goals

- Settings › Context menu gets a **Customize menu order** page of its own, matching the fork's
  existing menu ordering model.
- The page switches between menu kinds, shows a faithful sample of the selected menu, supports
  mouse drag reordering and keyboard reordering/hiding, provides a hidden-entries tray, and
  supports Undo and Reset.
- Pinned Windows commands and the extra "Open with" programs move onto the new page.
- Fork-only menu entries and the existing `Settings::menu_order` / `menu_hidden` format continue
  to work; no settings migration is required.
- Dropbox and Google Drive can be connected with OAuth 2.0 PKCE from a new Settings › Cloud
  accounts page. Tokens and client secrets are kept in the platform secret store, never in
  `settings.json`.
- **Copy cloud link** uses the provider API when an account is connected and the item can be
  resolved; otherwise it falls back to the existing shell-extension command.
- All user-facing strings and changesets cover the 10 fork languages: `en`, `zh-TW`, `zh-CN`,
  `ja`, `de`, `es`, `pt-BR`, `ru`, `fr`, `ko`.

## Non-goals

- Porting upstream's `menu_layout` token model, user-created submenus/groups, custom commands,
  or editing the icon row's buttons. Those are separate follow-up features.
- Ordering Windows shell menu items inside "Show more options"; only Arke's own entries and the
  pinned-command list are ordered.
- Browsing, downloading, uploading, deleting, syncing, or managing sharing permissions through
  Dropbox/Google Drive APIs.
- OneDrive API integration. OneDrive continues to use Windows Cloud Files state and the shell
  extension.
- Provider OAuth client registration/creation. Arke ships no provider secrets; users register
  their own Dropbox app / Google Cloud OAuth client and enter its key/client ID (and secret where
  required) in Settings.

## Anti-goals

- A menu editor that changes the order shown in its sample but not the real menus, or that offers
  to reorder rows the fork's ordering model cannot move.
- Storing OAuth tokens or client secrets in plain-text settings, logs, or crash reports.
- Breaking the existing shell-extension **Copy cloud link** fallback, or requiring an account
  connection to use it.
- Broad provider scopes or API calls beyond what share-link creation and path resolution need.

## Constraints

- Rust 1.100; `cargo fmt --all -- --check`, workspace clippy `-D warnings`, workspace nextest
  `--locked --profile ci`.
- Keep fork features and APIs intact (archives, phone writes, plugins, tags, Treemap, duplicates,
  cloud places, saved searches, remote shell).
- Keep existing settings compatibility: `menu_order`, `menu_hidden`, `menu_pinned`,
  `open_with_extra` keep their meaning and stored format.
- Platform-neutral application code; HTTP goes through the existing `Transport` abstraction
  (`webdav_transport()`: WinHTTP on Windows, existing Linux transport elsewhere); the loopback
  callback uses `std::net`; browser opening uses the existing `update_page::open_url` path.
- No new third-party crates if the existing workspace dependencies (`sha2`, `base64`,
  `serde_json`, `gpui`, etc.) suffice.

## Approaches

### Menu editor

1. **Refresh the fork's model into a dedicated page (chosen).** Keep `menu_order` /
   `menu_hidden` keys and `MENU_PREFS`, add a dedicated `menu_editor` page, sample-menu builders
   for each kind, drag/keyboard/hidden/Undo, and move pinned/Open-with cards there. Medium size,
   preserves all fork menu builders and old settings.
2. **Port upstream's `menu_layout` / `sample` / `menu_editor` wholesale.** Includes groups,
   custom commands and icon-row editing, but replaces the ordering model and touches every menu
   builder and fork-only entry. Large and high risk.
3. **Polish the inline editor only.** Add kind preview/keyboard/Undo to the existing page. Small,
   but does not deliver the dedicated-page refresh.

### Cloud link APIs

1. **OAuth 2.0 PKCE + loopback callback + Credential Manager, link sharing only (chosen).**
   Official Dropbox/Google Drive APIs for share links; app credentials configured in Settings;
   fallback to shell extension. Medium size, honest UX, no plain-text secrets.
2. **Manual access-token paste.** Smaller, but token expiry/refresh is poor UX and error-prone.
3. **Full remote filesystem through APIs.** Out of scope; deferred.

## Part 1: Menu editor page

### Data model and settings

- No change to the stored format:
  - `Settings::menu_order: Vec<String>` — keys from `menu_order::DEFAULT` (empty = built-in
    order).
  - `Settings::menu_hidden: Vec<String>` — hidden keys; `menu_order::CORE` (`open`, `new`)
    cannot be hidden.
  - `Settings::menu_pinned: Vec<String>` — pinned Windows commands, in order.
  - `Settings::open_with_extra: Vec<PathBuf>` — extra "Open with" programs.
- `menu_order` remains the single order for the menus it governs. `menu_order::resolve`,
  `stored`, `moved`, `ranks`, and `arrange` keep their existing semantics; add a separator-free
  ordering helper for the sidebar's row list (stable sort by resolved rank; rows without a key
  follow the preceding keyed row).
- Sidebar folder menu integration: `workspace/sidebar/menu.rs` maps its rows that share keys
  (`new_tab`, `pin`, `terminal`, `reveal`, `copy_path`, `properties`) to those keys; other rows
  stay `Follow`. Hidden keys are filtered out of the sidebar folder menu always, as from the
  explorer menus, even while `menu_order` is still the default. Ordering changes only when
  `menu_order` is customized; with the default empty order, sidebar order is unchanged.
- No migration and no reset of unknown/future keys: `resolve` already ignores unknown keys and
  inserts newly added built-in keys after their predecessor.

### Menu kinds and sample menus

- Add `explorer/menu/sample.rs` with `MenuKind`:
  `File`, `Folder`, `Background`, `Several`, `Archive`, `Remote` (server/phone), `Search`,
  `Sidebar`.
- Each kind builds a sample menu using the same `MenuEntry` types, locale labels, icons,
  submenu structure, and the same post-processing as the real menu:
  - `order_slot` mapping (`pref_key`, `more_options`, submenu keys, icon action row),
  - `menu_order::arrange` when `menu_order` is customized,
  - `hide_entries` for `menu_hidden`,
  - `archive_menu`, `remote_menu` / `phone_menu` restrictions, and `without_empty_more_options`
    equivalents where applicable.
- Samples include fork-only rows (plugins submenu, tags, cloud link, phone permission-gated
  commands, archive extract rows) as representative placeholders; dynamic values (undo/redo
  labels, real file names, open-with apps, pinned command lookups) use static placeholders.
- The sidebar kind is built from the same row table used by `Workspace::folder_menu`, not from a
  separate copy.
- The editor's row model groups rows by `menu_order` key:
  - A keyed row is one focusable, draggable/reorderable/hideable row (except `CORE`).
  - `Follow` rows are rendered as non-focusable sub-lines indented under the keyed row they
    follow and move/hide with it, matching the real menu's behavior; keyboard actions always act
    on the group's keyed row, and screen readers describe the group's contents. `Slot::Last`
    (icon action row) stays at the end and is not reorderable.
  - Separators are rendered as lines, not draggable rows.
  - Pinned Windows commands are shown above "More options" in pin order as non-draggable rows
    (their order is edited in the pinned card); they are not part of the hidden tray.
- Hidden tray: shows every key in `menu_hidden` (the setting is global), with its icon and label
  from `MENU_PREFS`, regardless of the selected menu kind. Keyboard restore (Space/Delete) removes
  the key from `menu_hidden` and leaves its position in `menu_order` untouched, so it returns to
  its saved/custom position (or its built-in position when `menu_order` is default). Dragging a
  hidden key out restores it and moves it to the drop position. Order edits while a key is hidden
  keep its place in the saved order.

### Page behavior and UI

- Settings › Context menu keeps `expand_more_options`, `copy_path_style`, and adds a card
  **Customize menu order** with an **Edit** button (matching upstream's entry point). The
  existing inline list, preview, pinned card, and Open-with card are removed from the Context
  menu page and moved to the new page.
- New module `workspace/menu_editor.rs`, opened as a sub-page over the Context menu category:
  - `SettingsPanel` gains `menu_editor: Option<Editor>`; `open_menu_editor` /
    `close_menu_editor`; Esc closes the page back to Context menu before closing Settings;
    switching categories clears it; the page title/header has a Back control and Reset.
  - Top bar: menu-kind dropdown (8 kinds), Reset button when order/hidden differ from default.
  - Main card: the sample menu raised as a menu panel, with a hidden-entries tray beside it.
  - Below: existing pinned-commands card (drag/keyboard reorder, Remove) and Open-with programs
    card (add path, Remove, keyboard rows).
- Mouse:
  - Whole-row drag with lifted preview, grip at the end, and an insertion line between rows.
    Dropping between two rows moves the key to that position in `menu_order` (before the lower
    row; after the upper row). `Follow` rows are not independently draggable.
  - Dragging a row onto the hidden tray hides it (unless `CORE`, which says it is always shown).
    Dragging a hidden key out restores it to the position it lands at.
  - Pinned-command rows drag within their card; Open-with programs keep their existing row
    management.
- Keyboard and accessibility:
  - Each list (menu rows, hidden tray, pinned commands, Open-with programs) is one Tab stop with
    Up/Down/Home/End/Page Up/Page Down navigation.
  - Alt+Up/Down, Alt+Home/End and Shift+Alt variants move the focused row (existing
    `key_reorder` patterns); Space/Delete hides/shows the focused key (or removes a pinned/Open
    with row as before); Ctrl+Z on the page undoes the last menu change.
  - Screen readers hear row name, position, hidden/shown changes, and Undo/Reset results.
- Undo and Reset:
  - Every order/hidden change stores the previous `(menu_order, menu_hidden)` snapshot; Ctrl+Z
    restores the previous snapshot (up to a reasonable bounded history, e.g. 50 changes), and
    Reset clears both lists to defaults as one undoable change.
  - Settings are saved immediately through `SettingsStore`, as other settings are.

### Files and tests

- Files: `workspace/menu_editor.rs` (new), `workspace/menuprefs.rs` (labels/icons + cards to
  reuse), `workspace/settings_panel.rs`, `workspace/settings_panel/context_menu.rs`,
  `workspace/settings_panel/registry.rs`, `workspace/sidebar/menu.rs`, `workspace.rs`
  (keybindings/module), `explorer/menu/sample.rs` (new), `explorer/menu/build.rs` (expose needed
  helpers/order helpers), `menu_order.rs` (separator-free helper), `tests/menu_customize.rs`,
  `tests/source_checks.rs`, `locales/settings.yml` (10 languages).
- Tests:
  - Unit: sample kinds include expected fork rows and respect hidden/order; sidebar ordering and
    hidden filtering; separator-free sort preserves follow groups; core keys cannot hide; Undo
    snapshot/reset.
  - GPUI: opening the page from Context menu and returning with Back/Esc; kind switching changes
    the sample; drag and keyboard reorder change `Settings::menu_order` and the real menu; hiding
    and restoring through tray/Space/Delete changes `menu_hidden`; Undo restores order/hidden;
    Reset; pinned commands and Open-with rows work on the new page; a11y names/states; settings
    persist and existing saved `menu_order` still resolves.
  - Source checks: new shared statics listed if any; no new UI text outside locales.

## Part 2: Cloud link APIs

### Scope and providers

- Providers: `CloudProvider::Dropbox` and `CloudProvider::GoogleDrive` (reuse the existing enum
  in `cloud_places.rs`; `OneDrive` is excluded from API calls).
- Operations: connect/disconnect account, show status, create share link for a local path under
  a detected provider root. No listing, upload, download, delete, or permission management.

### Secret storage

- Extend `arke_remote::creds::SecretStore` with named-secret methods:
  `load_named(name) -> Option<String>`, `save_named(name, secret)`, `forget_named(name)`, with
  no-op defaults (`NoSecrets`).
- Implement named secrets in Windows Credential Manager (generic credential target
  `Arke:<name>`) and Linux Secret Service (existing schema, with `host`/`user` attributes derived
  from the name); unported platforms remain no-op.
- Named entries used:
  - `cloud:dropbox:app_secret`, `cloud:google:app_secret` — optional/required OAuth client
    secrets.
  - `cloud:dropbox:tokens`, `cloud:google:tokens` — JSON token bundles containing
    `access_token`, `refresh_token`, `expires_at` (Unix seconds, optional), and provider account
    metadata if fetched.
- Client IDs / app keys are not secrets and live in Settings:
  `cloud_dropbox_app_key: String`, `cloud_google_client_id: String` (default empty, serde plain,
  included in settings backup/export like other plain settings). App secrets and tokens are
  never written to `settings.json` or logs.
- Named secret writes are verified by reading the value back (`load_named`); if the platform
  store cannot persist it (for example Linux without a keyring), Connect fails with a visible
  error instead of showing Connected. `save_named` may stay a best-effort trait method, with the
  cloud layer doing the read-back check.
- Linux is supported alongside Windows: `cloud_places` root detection gains `$HOME` fallbacks
  for Dropbox and Google Drive folders on Linux (no Windows drive-letter scan), and the existing
  Linux `Transport`/Secret Service implementations are used. The Windows shell-extension fallback
  only exists on Windows; on other platforms a failed/unconnected API call reports the existing
  "no cloud link" notice instead.

### OAuth 2.0 PKCE flow

- Background flow (UI stays responsive):
  1. Validate client ID (and secret where provider requires it); bind a loopback
     `TcpListener` on `127.0.0.1:0`; redirect URI is
     `http://127.0.0.1:<port>/callback`.
  2. Generate PKCE `code_verifier` (32 random bytes, base64url without padding) and
     `code_challenge = base64url(SHA-256(verifier))`, plus a random `state`.
  3. Build the provider authorization URL:
     - Dropbox: `https://www.dropbox.com/oauth2/authorize` with `client_id`,
       `response_type=code`, `code_challenge`, `code_challenge_method=S256`, `state`,
       `token_access_type=offline`, `redirect_uri`, and scope `sharing.read sharing.write`.
     - Google Drive: `https://accounts.google.com/o/oauth2/v2/auth` with `client_id`,
       `redirect_uri`, `response_type=code`, `scope=https://www.googleapis.com/auth/drive`,
       `code_challenge`, `code_challenge_method=S256`, `state`, `access_type=offline`,
       `prompt=consent` (to obtain a refresh token).
  4. Open the URL in the system browser through the app's existing URL opener; UI shows
     "Waiting for browser…" with Cancel.
  5. Wait up to 5 minutes for `GET /callback?code=...&state=...` (or `error=...`), validate
     `state`, respond with a small self-contained HTML page ("You can close this tab"), and
     close the listener.
  6. Exchange the code via HTTPS POST form:
     - Dropbox: `https://api.dropboxapi.com/oauth2/token`
     - Google: `https://oauth2.googleapis.com/token`
     Include `grant_type=authorization_code`, `code`, `code_verifier`, `client_id`,
     `redirect_uri`, and `client_secret` when configured.
  7. Parse `access_token`, `refresh_token`, `expires_in`; store the token bundle via the named
     secret store and verify it reads back; update status to Connected.
- Token refresh:
  - Before API calls, refresh when `expires_at` is within 60 seconds (or absent and a call
    returns 401): POST `grant_type=refresh_token` with `refresh_token`, `client_id`, and secret
    if configured; update stored access token/expiry and keep refresh token.
  - A transient failure (network, timeout, 5xx) keeps the stored tokens and the Connected state,
    returns the error for that call (the menu command falls back), and allows a later retry.
  - An explicit rejection of the refresh (`invalid_grant`, 400/401 from the token endpoint)
    forgets the token bundle and moves the account to a Reconnect/Not connected state; the menu
    command falls back.
- Flow ownership/lifecycle: an in-flight OAuth flow belongs to a small app-level Cloud accounts
  service (not to the settings page widget). Leaving the Cloud accounts page or closing Settings
  lets the listener finish in the background; returning to the page shows "Waiting for browser…"
  again, and a completed flow flips the status to Connected. Cancel cancels the flow and closes
  the listener; quitting the app ends the listener thread. Status is per provider
  (`NotConnected`, `Waiting`, `Connected`, `Reconnect`, `Error`).
- Cancellation/timeout/errors: close listener, show a localized notice on the Cloud accounts
  page, never log tokens/verifiers/codes.

### HTTP and provider calls

- Use the existing `Transport` trait (`webdav_transport()` in the app; tests inject a fake
  `Transport` recording requests and returning canned status/JSON). All endpoints are HTTPS.
- Account-to-root mapping (prevents creating a public link in the wrong account): there is one
  connected account per provider, and provider APIs identify paths relative to that account.
  Settings therefore store which detected local roots belong to the connected account:
  `cloud_dropbox_roots: Vec<PathBuf>`, `cloud_google_roots: Vec<PathBuf>`. The Cloud accounts
  page lists the detected provider roots with toggles/checkboxes; if exactly one root is
  detected for a provider it is selected by default, otherwise the user selects the matching
  root(s) before API links are used. API link creation only handles paths under a selected root;
  every other path (other accounts, unmapped roots, legacy folders) falls back to the shell
  extension. No extra account/email OAuth scopes are requested for this.
- Dropbox:
  - Create link: `POST https://api.dropboxapi.com/2/sharing/create_shared_link_with_settings`
    with JSON `{"path": "<root-relative /path>"}`; response `url`.
  - If already shared (409/`shared_link_already_exists`), call
    `POST https://api.dropboxapi.com/2/sharing/list_shared_links` with
    `{"path": "<path>", "direct_only": true}` and take the first link's `url`.
  - Path mapping: use only the selected Dropbox root(s) containing the local path; take the
    relative path with `/` separators, prefix `/`; reject the root itself or paths outside
    selected roots (fallback).
- Google Drive:
  - Scope `https://www.googleapis.com/auth/drive` (needed to locate existing files by
    name/parent and create permissions).
  - Path mapping:
    - Under a selected `My Drive` root: start at parent alias `root`; for each relative
      folder/file component, query
      `GET https://www.googleapis.com/drive/v3/files?q=<escaped name and parent query>&fields=files(id,name,mimeType)&supportsAllDrives=true&includeItemsFromAllDrives=true`
      and require exactly one match; ambiguity/zero matches -> fallback.
    - Under a selected `Shared drives` root: the next component is the drive name; resolve the
      drive id via `GET https://www.googleapis.com/drive/v3/drives?q=name='<escaped>'` (or list
      and match name), then traverse from that drive's id as parent with the same query flags.
      A selected `Shared drives` root covers all drives shown under it for the chosen account.
    - Legacy `Google Drive` backup folders, unselected roots, or ambiguous paths -> fallback.
  - Create link: create anyone/reader permission with
    `POST https://www.googleapis.com/drive/v3/files/<id>/permissions?supportsAllDrives=true`
    JSON `{"role":"reader","type":"anyone"}`; if the permission already exists, continue; then
    fetch `GET https://www.googleapis.com/drive/v3/files/<id>?fields=webViewLink&supportsAllDrives=true`
    and return `webViewLink`.
  - Escape query string values (single quotes/backslashes) and URL-encode path segments.
- API errors (non-2xx, JSON error, network, unresolved path) are logged without tokens and
  surface as `CloudError` to the caller; the copy-link command then falls back to the shell
  extension.

### Command integration and settings UI

- `CloudProvider`/`cloud_places` remains the source of provider detection and local root lookup.
- `C::CopyCloudLink` behavior:
  1. In the background, determine providers for selected paths.
  2. If all paths are Dropbox/Google Drive and the corresponding account is connected, try
     `cloud_accounts::share_links(&paths)`. On success, put the link(s) on the clipboard via
     `shell.set_clipboard_text` (one link per line for multiple items) and show
     `cloud.link_copied`.
  3. If not connected, path mapping fails, or an API call fails, log the reason and run the
     existing `shell::copy_cloud_link(shell, &paths)` fallback; keep existing
     `cloud.link_copied` / `cloud.no_link` / error notices.
- New Settings page **Cloud accounts**:
  - Add `PageId::Cloud` (title `settings.cloud_accounts`, cloud icon) before About, a bare
    `GroupId::Cloud` group, and a custom row drawn by
    `workspace/settings_panel/cloud_accounts.rs`.
  - One card per provider (Dropbox, Google Drive):
    - Provider name and description of share-link API + fallback behavior.
    - Status: Connected / Not connected / Waiting for browser… / Reconnect / error text.
    - Inputs for App key / Client ID and App secret / Client secret; the secret is loaded from
      and saved to the named secret store, never shown in settings.json. Inputs are plain text
      or masked; saving occurs on change/confirm, as other settings inputs do.
    - Local root selection: detected roots for the provider (Dropbox personal/business folders,
      Google `My Drive` / `Shared drives` roots) with checkboxes; only checked roots are used
      for API links. Exactly one detected root is checked by default.
    - Connect / Cancel / Disconnect buttons. Connect validates required credentials, starts the
      background OAuth flow, and refreshes status on completion; Disconnect forgets the token
      bundle and updates status.
  - The page notes the redirect URI pattern to register with the provider and that users supply
    their own provider app credentials; include a short docs page (`docs/cloud.md`) with setup
    steps.
- Status and state are not drawn globally; the settings page follows a small global/store or
  event notification pattern consistent with existing settings pages (list any shared state in
  `tests/source_checks.rs`).

### Files and tests

- Files: `crates/app/src/cloud_accounts.rs` (and submodules if needed),
  `crates/app/src/workspace/settings_panel/cloud_accounts.rs` (new),
  `settings_panel.rs`, `settings_panel/registry.rs`, `settings.rs`/`settings/read.rs`,
  `remote/src/creds.rs`, `platform/windows`/`platform/linux` secret implementations,
  `explorer/menu/commands.rs` (copy-link path), `tests/` (new cloud tests),
  `docs/cloud.md`, locale files, `source_checks.rs`.
- Tests:
  - PKCE vectors/URL encoding/state validation/callback parsing/timeout/cancel.
  - Token exchange/refresh expiry/401 retry/failed refresh; named secret store round-trip with
    fake store; tokens never in settings.
  - Dropbox create/existing-link/error; Google query escaping, My Drive/Shared drives traversal,
    ambiguity fallback, permission+webViewLink; provider path mapping edge cases.
  - Command: connected API success sets clipboard/notice; disconnected or API failure falls back
    to shell extension; no provider credentials/tokens in logs.
  - GPUI: Cloud accounts page shows providers/status, accepts credentials, connect flow with
    fake transport/opener/loopback callback, disconnect clears tokens, errors shown; settings
    search finds the new page; a11y labels.
  - Locale test for all new keys in 10 languages.

## Documentation and changesets

- Changesets (10 languages each):
  - Dedicated menu order page with kind picker, drag/keyboard, hidden tray, Undo, moved pinned
    and Open-with cards.
  - Dropbox/Google Drive API share links with OAuth connect and shell-extension fallback.
- Update `docs/features.md`, `docs/fork-status.md` (replace "no provider API calls" limitation
  with link-sharing API scope and remaining limits), READMEs in 10 languages, and add
  `docs/cloud.md` setup guide.
- Update `docs/keyboard.md` for the menu editor shortcuts if applicable.

## Left to the builder

- Exact GPUI component structure and helper names for drag/keyboard focus tracking, following
  existing settings/menu patterns.
- Exact wording/layout of the Cloud accounts cards and where the provider setup note lives.
- How much of the existing `menuprefs` drag code is reused vs. adapted for the new page.
- Whether to fetch a provider account display name/email for the Connected status (optional; not
  required for share links).
