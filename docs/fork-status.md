# This fork: implementation status

**Arke+** is an independent modified fork of [Koimsurai/Arke](https://github.com/Koimsurai/Arke), based on
upstream 0.12.3 (`3f40e8d7`), with selected fixes and features from upstream 0.13.1, 0.13.2, 0.14.0
and 0.14.1/0.14.2/0.15 development. Released as Arke+ 0.15.0. The rest of the README and
[features](features.md) describe upstream Arke; this page says what this fork added, what it only
made partial, and what is still missing.

## Added in this fork

| Request | What is here | Where |
| --- | --- | --- |
| Duplicate files by hash | A folder's or background menu's **Find duplicates…** compares by size, first 64 KiB and full SHA-256, and lists copies biggest waste first in a read-only window. | `crates/core/src/dupes.rs`, `crates/app/src/duplicate_finder.rs` |
| Folder size bars | The Details Size column draws a bar under each file's and folder's size, against the biggest item in view. | `crates/app/src/explorer/view/cells.rs` |
| Treemap | A folder's or background menu's **Treemap…** opens a window of proportional tiles for the whole folder tree, with folders nested inside their parents' tiles. Clicking a folder drills into it; Up goes back. Sizes come from the same read-only walk as Properties. | `crates/app/src/treemap.rs`, `crates/app/src/treemap/layout.rs` |
| Color tags | Seven colors from the item menu, kept by path in `settings.json`, shown as a dot beside the name, and followed through renames and moves. | `crates/app/src/tags.rs`, `crates/app/src/settings.rs` |
| Smart folders and saved searches | Tag colors make automatic smart folders. A nonempty query can be saved from the search options panel in this PC, one folder's subfolders, or several chosen folders; it appears in Favorites, reopens in that scope with its folder list, and can be renamed from its row (F2 or Rename). | `crates/app/src/tags_window.rs`, `crates/app/src/workspace/sidebar/favorites.rs`, `crates/app/src/explorer/scope.rs`, `crates/core/src/search.rs` |
| Lua plugins | Lua 5.4 is embedded. A `.lua` script returns a command table and gets `arke.toast`, `arke.copy`, `arke.read` and `arke.list`; it runs on a worker thread and is stopped after about 50 million instructions. A `panel` adds a window with text and optional editable fields and action buttons (`panel_action`). | `crates/app/src/plugins.rs`, [plugins](plugins.md) |
| Wasm plugins | `.wasm` commands run in a built-in [wasmi](https://wasmi-labs.github.io/wasmi/) interpreter with WASI; no `wasmtime` install is needed. Selected paths become arguments and `ARKE_FOLDER` names the folder. A sidecar JSON names the menu row and may declare a panel with editable fields and buttons; panel actions pass `ARKE_PANEL_ACTION` and `ARKE_PANEL_VALUES`. | `crates/app/src/plugins.rs`, [plugins](plugins.md) |
| Dropbox / Google Drive | Folders are found by path (and Dropbox's `info.json`), including a mounted Google Drive's `My Drive` and `Shared drives`, listed in the Windows sidebar, and marked with a provider badge. **Settings › Cloud accounts** connects Dropbox and Google Drive with OAuth 2.0 PKCE (your own app credentials; tokens in the platform secret store) so **Copy cloud link** creates share links through the official APIs for paths under the selected local roots; otherwise it runs the provider's Windows shell command. Link sharing only (no browse/upload/delete/sync/share management); OneDrive API is not used. Registered Windows Cloud Files roots also expose native state and Keep/Free actions; supported current Dropbox clients use this path. | `crates/app/src/cloud_places.rs`, `crates/app/src/cloud_accounts.rs`, `crates/app/src/cloud_accounts/share.rs`, `crates/platform/src/windows/cloud.rs` |
| Update signing for the fork | Releases are signed with a fork-specific minisign key; both upstream's public key and this fork's are built into `update_sig.rs`, so updates from either repository verify. The secret lives in this fork's Actions. | `crates/app/src/update_sig.rs`, `.github/workflows/release.yml` |
| Archives as folders | Zip, 7z, rar, tar and similar archives open as folders, with zip editing, extract-all, columns/properties, limited undo and administrator elevation. Fork-only features (plugins, tags, Treemap, duplicates, cloud places, search/index) ignore archive entries. | `crates/core/src/archive*.rs`, `crates/app/src/remote_shell/archive_ops.rs`, `crates/app/src/explorer/menu/archive/` |
| Writable phones and USB devices | Copy, move, rename, delete, and create folders and files on MTP devices as far as each device and storage allows, with permission and free-space checks, partial-write cleanup, whole-copy-before-delete moves, and menus/drops that reflect device permissions. | `crates/remote/src/hub/phone.rs`, `crates/remote/src/wpd/change.rs`, `crates/app/src/remote_shell/phone.rs` |
| Menu order editor page | Settings › Context menu › Customize menu order shows a sample of each menu kind (file, folder, background, several, archive, server/phone, search, sidebar), with drag/keyboard reordering, hidden tray, Undo/Reset, pinned commands and Open with programs on the page. Sidebar folders follow the same order and hidden entries. | `crates/app/src/workspace/menu_editor.rs`, `crates/app/src/explorer/menu/sample.rs`, `crates/app/src/menu_order.rs` |

## Upstream stability fixes in 0.14.1

These fixes from upstream 0.14.1 and the 0.14.2 development branch are included in Arke+ 0.14.1:

- Updates never leave `arke.exe` missing after a failed install, such as when a security program
  removes the new version (#2169).
- Clipboard formats left promised by Arke no longer keep other programs waiting after Arke goes to
  the background or its windows close (#1888).
- Closing a window releases its graphics, gesture and screen-reader resources while the window
  still exists, in the order Windows expects, with timing logged if it still stalls (#1409).
- Files pasted from clipboard-sharing tools are acknowledged when handled, and a waiting paste can
  be cancelled (#1705).
- Branches opened by the sidebar tree while following the current folder stay open until closed,
  including mapped network drives (#2192, #2193).
- Input method candidate windows stay next to the text in every text box, and the input method
  stays on while a text box has the keyboard (#2140, D#2075).

## Upstream features used here, not changed by this fork

These were already in Arke; they answer some of the original request without new work in this
fork.

- **The change journal and index.** `crates/indexd` reads the NTFS USN journal (and a journal of its
  own on Linux) and handles sleep/resume. The search service is optional: without it Arke still
  browses and searches the open folder.
- **Out-of-process shell extensions and pinning.** Windows' classic menu and third-party commands
  run in the separate menu host; rows can be pinned to the first-level menu.
- **Folder compare.** Dual-pane compare already marks unique, newer, older and differing items.
- **OneDrive / Cloud Files.** Sync roots, online-only state and keep-on-device/free-up-space already
  work.

## Not done, or deliberately limited

- **Linux package repository.** The fork publishes Linux tarballs and packages as release files,
  but no APT/RPM/pacman repository, so `install.sh --package` is unavailable; packages installed
  from release files are updated by installing the next release's file.
- **Authenticode signing and SmartScreen.** The release workflow now signs and verifies Windows
  executables when the fork's trusted PFX and password secrets are configured. No trusted
  certificate is configured yet, so current executables remain unsigned. SmartScreen warnings can
  persist until publisher or file reputation builds. Minisign for update verification is separate.
- **A resident-service-free index.** No new indexing model was written. Arke's index service remains
  the upstream optional service.
- **Treemap nests down to tiles too small to show their children**, and sums the smallest tiles at
  each level into **Other**; it is for visual comparison rather than listing every item.
- **Saved searches cover this PC, one folder's subfolders, or several chosen folders.** A saved
  search reopens in its stored scope and folder set, searching each chosen folder with its
  subfolders; its name is its query until renamed. There are no nested saved-search groups or
  per-folder exclusions beyond the query's filters and the chosen folder list.
- **Plugin panels are limited to text, fields and buttons.** Plugins add context-menu commands and
  a panel window with text, text/toggle fields (values saved in `settings.json`, not secret
  storage) and action buttons; they cannot add arbitrary layouts, settings pages, sidebar sections
  or startup work. Lua has an instruction limit; Wasm runs in the built-in interpreter with WASI
  and no filesystem preopens.
- **Dropbox / Google Drive link sharing.** **Settings › Cloud accounts** connects one Dropbox or
  Google Drive account per provider with OAuth 2.0 PKCE and your own app/client credentials to
  create share links for **Copy cloud link** on paths under the selected local roots. There is no
  listing, upload, download, delete, sync or permission management, and OneDrive stays on the
  provider's shell extension. Unselected roots, ambiguous Google Drive matches, legacy Google Drive
  backup folders, API errors and disconnected accounts fall back to the provider's Windows shell
  command (on Linux, which has no shell extension, Arke shows its "no link" notice). Secrets and
  tokens live in the platform secret store, never in `settings.json`. See [cloud.md](cloud.md).
  Dropbox paths registered with Windows Cloud Files can use the generic native sync-state and
  pinning support; other paths show a provider badge. Google Drive's mounted `My Drive` and
  `Shared drives` are detected by path; native sync state appears only where the installed client
  registers a Windows Cloud Files sync root.
- **Provisioned signing certificate, plugin marketplace and broad provider API/account features**
  (beyond link sharing) are therefore the main outstanding pieces from the original request.
