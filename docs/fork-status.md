# This fork: implementation status

**Arke+** is an independent modified fork of [Koimsurai/Arke](https://github.com/Koimsurai/Arke) at 0.12.3
(`3f40e8d7`). The rest of the README and [features](features.md) describe upstream Arke; this page
says what this fork added, what it only made partial, and what is still missing.

## Added in this fork

| Request | What is here | Where |
| --- | --- | --- |
| Duplicate files by hash | A folder's or background menu's **Find duplicates…** compares by size, first 64 KiB and full SHA-256, and lists copies biggest waste first in a read-only window. | `crates/core/src/dupes.rs`, `crates/app/src/duplicate_finder.rs` |
| Folder size bars | The Details Size column draws a bar under each file's and folder's size, against the biggest item in view. This is the bar part of the treemap request, not a full treemap window. | `crates/app/src/explorer/view/cells.rs` |
| Color tags | Seven colors from the item menu, kept by path in `settings.json`, shown as a dot beside the name, and followed through renames and moves. | `crates/app/src/tags.rs`, `crates/app/src/settings.rs` |
| Smart folders and saved searches | Tag colors make automatic smart folders. A nonempty **This PC** query can also be saved from the search options panel; it appears in Favorites and runs in the active pane. Its query is the initial name. Folder-scoped searches and custom names are not supported yet. | `crates/app/src/tags_window.rs`, `crates/app/src/workspace/sidebar/favorites.rs`, `crates/app/src/explorer/scope.rs` |
| Lua plugins | Lua 5.4 is embedded. A `.lua` script returns a command table and gets `arke.toast`, `arke.copy`, `arke.read` and `arke.list`; it runs on a worker thread and is stopped after about 50 million instructions. | `crates/app/src/plugins.rs`, [plugins](plugins.md) |
| Wasm plugins | `.wasm` commands run through `wasmtime` (on `PATH` or `ARKE_WASMTIME`), with the selected paths as arguments and a sidecar JSON for the menu label. | `crates/app/src/plugins.rs`, [plugins](plugins.md) |
| Dropbox / Google Drive | Folders are found by path (and Dropbox's `info.json`), listed in the Windows sidebar, and marked with a provider badge. **Copy cloud link** runs the provider's own Windows context-menu command. Registered Windows Cloud Files roots also expose native state and Keep/Free actions; supported current Dropbox clients use this path. Google Drive API and native status integration are not implemented. | `crates/app/src/cloud_places.rs`, `crates/platform/src/windows/cloud.rs` |
| Update signing for the fork | Releases are signed with a fork-specific minisign key; both upstream's public key and this fork's are built into `update_sig.rs`, so updates from either repository verify. The secret lives in this fork's Actions. | `crates/app/src/update_sig.rs`, `.github/workflows/release.yml` |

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

- **Authenticode signing and SmartScreen.** The release workflow now signs and verifies Windows
  executables when the fork's trusted PFX and password secrets are configured. No trusted
  certificate is configured yet, so current executables remain unsigned. SmartScreen warnings can
  persist until publisher or file reputation builds. Minisign for update verification is separate.
- **A resident-service-free index.** No new indexing model was written. Arke's index service remains
  the upstream optional service.
- **Full treemap.** Only the Size column bars were added; there is no treemap window.
- **Saved-search smart folders are partial.** Whole-PC queries can be saved and reopened from the
  sidebar; their query is their name. Folder-scoped searches and custom names are not supported.
- **Zed-like plugin surface.** Plugins add context-menu commands only. They cannot add panels,
  settings pages or sidebar sections. Lua has an instruction limit; Wasm needs `wasmtime` installed.
- **Dropbox / Google Drive APIs.** There are no credentials, provider API calls, account features,
  or share management. Dropbox paths registered with Windows Cloud Files can use the generic native
  sync-state and pinning support; other paths show a provider badge. The link command is the
  provider's own Windows shell extension and may be missing in some versions. Google's mounted
  `X:\My Drive` is detected by path, not by a Drive API, and has no native sync-state integration.
- **Provisioned signing certificate, plugin marketplace and provider API/account features** are
  therefore the main outstanding pieces from the original request.
