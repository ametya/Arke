# Archives as folders — design

Date: 2026-12-30
Fork: Arke+ (base upstream 0.12.3, selected 0.13/0.14/0.15 features)
Status: approved approach; implementation plan to follow

## Intent

Bring the upstream "archives as folders" feature to Arke+ as a complete feature set, so that zip,
7z, tar (plain, gz, xz, bz2, zst) and RAR files can be browsed like folders, their contents
opened/copied/dragged out, and zip files changed in place through Arke's normal file operations.

The user explicitly asked for the full feature ("アーカイブをフォルダーとして開く機能一式"), not a
read-only preview. Upstream has already built and shipped this feature; this project ports it to
the fork's older/partly different base rather than re-inventing its behaviour.

## Goals

- Open an archive as a folder from the file list, path bar, menus ("Open as a folder"), tabs/split
  panes, CLI paths and paths passed by other programs.
- List archive folders with the normal list/columns/icons views; navigate Up/Back/Forward; show
  the archive's own place in tabs, history, favorites, path bar and sidebar tree.
- Open files from an archive as copies on disk; copy/drag/compress out of an archive; keep the
  mark-of-the-web of a downloaded archive on files taken out.
- Preview files in an archive; preview archives themselves (first level) as before.
- Zip files can be changed like folders: paste/drop into, new folder, new file, rename, delete,
  copy/move within, cut/move out, replace/keep both/skip with the normal conflict rules, and
  "Extract all" from the toolbar and background menu. Writes go through a complete rewrite and put
  the new zip in place only after reading it back. As upstream, undo covers what can be restored
  from the staged rewrite (not deletions or replaced files), and is invalidated once anything else
  changes the zip.
- Administrator elevation matches upstream: compress/extract and copy/move out of an archive can
  ask to run as administrator; the archive itself is read/written without elevation and only the
  result is put in place elevated.
- Other archive formats are read-only; operations that cannot work there are omitted or say why.
- Fork-only consumers stay disk/server-focused: Lua/Wasm plugin file APIs, colour tags and smart
  folders, Treemap, duplicate finder and cloud-place detection do not act on items inside archives
  (they are left out or refused with a clear message where relevant).
- Password-protected archives ask for the password only when needed; passwords stay in memory,
  are never logged or saved; wrong passwords are asked again.
- Archives changed on disk (or renamed, or their containing folder renamed) are relisted/followed.
- Nested archives (an archive inside an archive) open as folders; archives on servers/phones are
  not opened as folders.
- Setting "Open archives as folders" (off by default) makes Enter/double-click go into every
  supported archive regardless of the system's default program; "Open as a folder" always does.
- Whole-computer search does not index inside archives. Archive paths never reach the Windows shell
  or other OS APIs as if they were disk paths.
- 10-language changesets, docs/features.md, READMEs, docs/fork-status.md and tests stay in sync.

## Non-goals / anti-goals

- Editing non-zip archives, split/signed zips, or archives inside archives.
- Opening archives on SFTP/WebDAV/FTP/phones as folders.
- Indexing archive contents in whole-computer search.
- A wholesale merge of upstream branches or unrelated 0.14/0.15 features (tags, reads, facts,
  newer menu editor, phone host, etc.) unless a small piece is strictly required by this feature.
- Releasing/tagging/pushing as part of this project.

## Constraints

- Fork is on Rust 1.100; workspace clippy `--all-targets -- -D warnings`, fmt and tests must pass.
- Fork lacks upstream prerequisites such as `site` module, `reads`/`facts` subsystems, newer menu
  layout, `RootDrive`/hard-disk lanes and some settings; adapt selectively and keep fork-specific
  APIs and features (streaming search, per-drive index, FTP, taskbar progress, columns view,
  rename conflict handling, etc.).
- Fork has 10 UI languages only; no `th`/`vi`/`it`/`pl`/`uk`.
- No push to `origin`; `fork` is `https://github.com/ametya/Arke.git`. Do not tag or release unless
  asked.
- Cargo runs sequentially via the fork's cargo wrapper; full nextest is the final verification.

## Approaches considered

1. **Full upstream port (chosen).** Port the upstream core archive path/tree/service and the app
   integration, adapting to fork APIs. Matches the requested full feature set and upstream's tested
   behaviour, at the cost of a large, multi-file change.
2. **Read-only archive folders first.** Only browse/preview/extract; defer zip editing and undo.
   Faster, but does not satisfy "機能一式" and would require a second pass over the same code.
3. **Delegate to OS shell virtual folders.** Not portable/consistent with Arke's own list,
   conflicts, undo and path model; rejected.

## Design

### Core model

- `archive_path`: canonical `archive://...!` path form travelling as `PathBuf`, with helpers
  `in_archive`, `holding_file`, `is_archive_root`, `ArchivePath::from_path/new/join/parent/name`,
  shown/typed spelling (`C:\docs\pack.zip\photos\a.jpg`), nested archives, and `find` from a
  disk-looking path. Add `site::{Site, site_of, off_disk, canonical}` so disk/server/phone/archive
  are distinguished everywhere and `off_disk` replaces the fork's current remote-only checks where
  archive paths must also be kept from OS APIs.
- `archive`: extend the existing zip/tar/7z/RAR code with an in-memory `ArchiveTree` (nodes with
  size, packed size, dates, encryption, CRC/method), format sniffing by head bytes then name,
  listing, extraction of single items and streams, password support, and zip rewrite/edit
  operations. Keep existing compress/extract APIs working for fork tests.
- `archive_fs`: `ArchiveFs` trait, `ItemFacts`/`FolderFacts`, `NoArchives`, and test `FakeArchives`;
  entry listing/stat/read/read_head/open/facts with password-aware `list_until`.
- `archive_service`: process-wide `Archives` keeping a bounded cache of open archive trees,
  passwords in memory, temporary unpacked copies in the existing download/cache area, single-thread
  reading per archive, zip change serialization, extraction jobs with cancel/progress/password
  questions, and stale handling.
- File system routing: archive paths are served by `Archives` (through `RemoteShell`/`RoutingFs` in
  the app); the OS shell is never given an archive path. Disk paths keep the existing `RealFs`.

### App integration

- Add `RemoteShell`/`RoutingFs` archive support and archive operations: list/stat/read, unpack for
  open/preview, extract/copy/move/delete/rename/new-folder/new-file/copy-within/move-out for zip via
  rewrite, administrator-elevated compress/extract/copy-out/move-out as upstream, password
  unlock/ask, staged undo/redo (upstream limited undo rules), and mark-of-the-web propagation.
- Navigation: canonicalize archive paths, recognize archive file opens as folder entry (double
  click/Enter/Open, new tab/split, CLI/other-app paths, "Open as a folder"), Up from archive root
  selects the archive file in its folder, tabs/titles/history/favorites/path bar show the archive
  path as users expect.
- Explorer: list/preview/properties/size/columns/status show archive entries and facts; lock marks
  and archive icons where the fork has equivalents; archive paths are handled in selection,
  drag/drop/drop policy, menus and command availability, conflicts (zip writes use normal conflict
  dialogs), and ops (guard unsupported operations with clear messages).
- Settings: add "Open archives as folders" pref + settings page/read/write/schema handling; default
  off; expose to `enter` logic and docs.
- Sidebar/tree: archive file nodes keep archive icon; archive root behaves as a folder in tree,
  path bar and favorites where supported; changes on disk relist/follow renames.
- Search/index/watch: do not index archive contents; exclude archive paths from OS watch/shell
  paths; preview/thumbnail paths for archive entries go through archive service copies.
- Fork-only features: plugin file APIs, tags/smart folders, Treemap, duplicate finder and cloud
  places treat archive entries as out of scope (omitted/refused clearly); they continue to work on
  disk/server paths unchanged.
- Locales: add all new UI strings in the fork's 10 languages.

### Testing

- Core unit tests for archive paths, site classification, format sniffing, tree listing, zip
  read/write/rewrite, extraction, service cache/password/cancel/change serialization, fake archives.
- App tests for opening/navigating archive folders, path bar/tabs/history, preview/open as copy,
  copy/drag out, zip edits (paste/drop/new folder/new file/rename/delete/cut-move out), extract all
  from toolbar/background, conflicts, limited undo/redo, elevated operations, read-only formats,
  password prompt, changed archive relist, renamed archive follow, setting toggle, menus and drop
  policy, fork-only features refusing/omitting archive entries, and shell-never-sees-archive-path
  invariant.
- Full workspace fmt/clippy/nextest before completion; 10-language changesets + docs/README updates.

## Parts left to the builder

- Exact commit-by-commit porting order and conflict resolutions against the fork base.
- Minimal adaptations for fork-only APIs (streaming search, per-drive index, FTP, columns view,
  rename conflict code, taskbar, existing archive menu/preview code).
- Whether to reuse upstream test fixtures/helpers verbatim where the fork lacks helper modules.
- Keeping changesets/docs in fork's 10-language format.
