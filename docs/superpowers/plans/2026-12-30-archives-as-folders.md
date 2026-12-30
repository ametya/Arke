# Archives as Folders Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Port upstream's full "archives as folders" feature to Arke+: browse zip/7z/tar/RAR as folders, take files out, edit zips like folders, with passwords, nested archives, elevation, and fork-appropriate boundaries.

**Architecture:** Port upstream's core `archive_path`/`site`/`archive` tree/service/`ArchiveFs` layers first, then wire them through the app's remote shell, explorer, preview, menus, conflicts, elevation and settings. Adapt to fork APIs rather than merging unrelated upstream branches; keep fork-only features working on disk/server paths and excluding archive entries.

**Tech Stack:** Rust 1.100, existing `arke-core` archive code (zip/7z/tar/libarchive), `arke-remote` routing, GPUI app, `cargo nextest`, fork 10-language locales/changesets.

**Spec:** `docs/superpowers/specs/2026-12-30-archives-as-folders-design.md`

## Global Constraints

- Rust 1.100; workspace clippy `--all-targets -- -D warnings`, `cargo fmt --all -- --check`, and `nextest run --locked --workspace --profile ci` must pass.
- 10 UI languages only: `en`, `zh-TW`, `zh-CN`, `ja`, `de`, `es`, `pt-BR`, `ru`, `fr`, `ko`; every changeset needs all 10.
- Never give an archive path to the Windows shell or other OS APIs as a disk path.
- Preserve fork-only APIs/features: streaming search, per-drive index, FTP, columns view, rename conflict handling, taskbar progress, existing archive extract/compress menus.
- Do not push to `origin`, tag, or release as part of this plan; `fork` is `https://github.com/ametya/Arke.git`.
- Run cargo sequentially via the fork's cargo wrapper; keep `target/` growth controlled.
- Follow TDD: write/observe failing tests before production adaptation; commit each task separately.

## Review Focus

- Archive paths containing `!`, spaces, non-ASCII names, UNC/drive-root bases, and trailing separators must round-trip and navigate correctly.
- A failed/cancelled/locked/disk-full zip rewrite must leave the original zip untouched and the temp result cleaned up.
- Passwords must never be written to settings, logs, history or crash reports; wrong passwords re-prompt, and archives on servers/phones never open as folders.
- `FileOp`/clipboard/DnD/drop/menu paths involving an archive must never reach the shell; read-only formats must omit/refuse writes with a clear reason.
- Fork-only features (plugins, tags/smart folders, Treemap, dupes, cloud places, search/index) must omit/refuse archive entries without breaking disk/server behavior.

---

### Task 1: Core archive paths and `site`

**Files:**
- Create: `crates/core/src/archive_path.rs`, `crates/core/src/archive_path/tests.rs`, `crates/core/src/site.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/src/path.rs`, `crates/core/src/remote.rs` (only what `site` needs)
- Reference: upstream `21c3b28e`, `5bd9d6ac`

**Interfaces:**
- Consumes: existing `path::{key, key_within, leaf_name}`, `remote::RemoteUrl`.
- Produces: `ArchivePath::{new, from_path, to_path, join, parent, name, shown, find, is_root}`; `in_archive`, `holding_file`, `is_archive_root`; `site::{Site, off_disk, site_of, canonical}`.

- [ ] **Step 1:** Port/adapt `archive_path` tests (canonical `archive://...!`, escaping trailing `!`, nested archives, shown/typed spelling, UNC/Linux/drive roots, trailing separator) and `site` classification tests into fork test modules; run and observe failure.
- [ ] **Step 2:** Implement `archive_path.rs` and `site.rs`; add modules in `lib.rs`; update `path.rs` helpers (`parent`, breadcrumbs, keys, typed input) as upstream does.
- [ ] **Step 3:** Run `cargo nextest run --profile ci -p arke-core archive_path site`; ensure fork `path` tests still pass.
- [ ] **Step 4:** Commit `feat(core): add archive paths and site classification`.

### Task 2: Archive tree listing and format sniffing

**Files:**
- Modify: `crates/core/src/archive.rs`, `crates/core/src/archive/*` (port new `contents.rs`, `edit.rs`, `take.rs`, `records.rs`, `dates.rs`, `mark.rs`, `rar_sums.rs`, `tests/*` as needed)
- Reference: upstream `d9bf39a9`, `d27df8a7`, `5e98ac28`, `5ce7dbdc`, `0d9e521f`, `50a3d7d3`, `2e691df8`, `1c497d33`, `257c0397`, `56ad7889`

**Interfaces:**
- Consumes: `ArchivePath`, existing compress/extract APIs.
- Produces: `ArchiveKind`, `archive_kind(name)`, `kind_by_head(&[u8])`, `ArchiveTree`/`NodeId` with children, sizes, packed sizes, dates, encryption, CRC/method, `LeftOut`, `Unchangeable`, `ArchiveError` variants; listing/take-out primitives used by service.

- [ ] **Step 1:** Add failing tests for head-byte sniffing (zip/7z/rar/gzip/xz/bz2/zstd/tar), tree listing for zip/7z/tar/RAR fixtures, dates, encryption flags, unsupported/split/signed reasons, and RAR/tar edge cases.
- [ ] **Step 2:** Port/adapt archive tree listing and sniffing; keep fork's existing compress/extract tests passing.
- [ ] **Step 3:** Run `cargo nextest run --profile ci -p arke-core archive`; fix clippy/fmt.
- [ ] **Step 4:** Commit `feat(archive): list archive trees and sniff formats`.

### Task 3: Archive FS and archive service

**Files:**
- Create: `crates/core/src/archive_fs.rs`, `crates/core/src/archive_service.rs`, `crates/core/src/archive_service/tests.rs`
- Modify: `crates/core/src/lib.rs`, `crates/core/Cargo.toml` (features/test-support if needed)
- Reference: upstream `af8028c1`, `d27df8a7`, `485a1f0e`, `ae57f61e`

**Interfaces:**
- Consumes: `ArchiveTree`, `ArchivePath`, `Fs::{DirIter, Listed, ReadSeek}`.
- Produces: `ArchiveFs` trait, `ItemFacts`/`FolderFacts`, `NoArchives`, test `FakeArchives`; `archive_service::{Archives, ArchiveConfig, Job, Question, TakeError, Archives::new/stat/list/read/read_head/open/facts/take/change/unlock/needs_password}`.

- [ ] **Step 1:** Write failing tests for `FakeArchives`, listing/stat/read/read_head/open, facts, cache stamp/eviction, password retention/ask/re-prompt, cancel/progress, stale archive reload, single-reader serialization.
- [ ] **Step 2:** Implement `archive_fs` and `archive_service` adapted to fork's cache/download temp conventions; never log/persist passwords.
- [ ] **Step 3:** Run `cargo nextest run --profile ci -p arke-core archive_fs archive_service archive`; clippy/fmt.
- [ ] **Step 4:** Commit `feat(core): add archive filesystem and service`.

### Task 4: Taking items out and mark-of-the-web

**Files:**
- Modify: `crates/core/src/archive.rs`, `crates/core/src/archive_service.rs`, `crates/core/src/archive/*`
- Reference: upstream `e02eef1d`, `5a497113`, `7bb1f103`, `c80e6c96`, `adbfede1`, `43431cee`, `497719aa`

**Interfaces:**
- Produces: `take`/stream extraction of selected items into destination paths, single-pass archive unpacking, mark-of-the-web propagation from downloaded archive to extracted files, cancellation/progress and password handling.

- [ ] **Step 1:** Write failing core tests for single-file/selected extraction, stream/copy-out, cancelled extraction cleanup, taken files untouched, mark propagation, nested/encrypted archives.
- [ ] **Step 2:** Implement extraction/take-out primitives and wire into `Archives`.
- [ ] **Step 3:** Run targeted core tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(archive): take items out with mark-of-the-web`.

### Task 5: Zip rewrite and in-archive editing primitives

**Files:**
- Modify: `crates/core/src/archive.rs`, `crates/core/src/archive/edit.rs` (new), `crates/core/src/archive_service.rs`, archive tests
- Reference: upstream `d0bd40e7`, `7ba46f51`, `485a1f0e`, `7fa5988d`, `167e671a`, `c423ca65`, `78d3f41b`

**Interfaces:**
- Produces: `ZipChange`/`ChangeOptions`/`ChangeSummary`, `Archives::change` serialized per zip, temp rewrite + read-back verification + atomic replace, no-op unchanged files, undo staging record for added/moved items, read-only reasons for non-zip/split/signed/nested/encrypted mismatches.

- [ ] **Step 1:** Write failing tests: add file/folder, rename, delete, move/copy within, replace, keep-both name, unchanged no-op, failure/cancel leaves original untouched, wrong password/encrypted archive, read-only format refusal, concurrent changes serialized.
- [ ] **Step 2:** Implement rewrite/edit and `Archives::change`; adapt to fork `FileOp` types.
- [ ] **Step 3:** Run core archive/service tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(archive): change zips in one verified rewrite`.

### Task 6: Remote shell archive routing and OS-shell guard

**Files:**
- Modify: `crates/app/src/remote_shell.rs`, `crates/app/src/remote_shell/` (new `archive_ops.rs` / unpack helpers), `crates/app/src/shell.rs`, `crates/app/src/tests/source_checks.rs`
- Reference: upstream `remote_shell.rs`, `remote_shell/archive_ops.rs`, `unpack.rs`, `c80e6c96`, `e1c75eed`, `f993532d`

**Interfaces:**
- Consumes: `Archives`, `ArchivePath`, `site::{Site, off_disk, site_of}`.
- Produces: `RoutingFs`/`RemoteShell` routing archive paths to `Archives`; `FileOp`/undo/redo/clipboard/delete/copy/move/rename/new-folder/new-file handling for archive paths; `Shell` methods for archive list/stat/read/take/password; `barred`/`start_archives` unpack staging.

- [ ] **Step 1:** Add failing tests proving shell/FakeShell never receives archive paths, archive list/stat/read works through routing Fs, read/unpack/preview copies work, zip ops route to service, unsupported ops refuse clearly.
- [ ] **Step 2:** Implement routing, archive ops, and unpack staging; keep disk/server behavior unchanged.
- [ ] **Step 3:** Run targeted `arke-app` remote/archive tests + source checks; clippy/fmt.
- [ ] **Step 4:** Commit `feat(app): route archive paths through the remote shell`.

### Task 7: Explorer navigation, tabs, path bar, sidebar tree

**Files:**
- Modify: `crates/app/src/explorer/navigation.rs`, `enter.rs`, `events.rs`, `explorer.rs`, `path_bar.rs`, `path_edit.rs`, `folder_view.rs`, `workspace/sidebar/tree.rs`, `workspace/events.rs`, `workspace/sidebar/*`, `crates/app/src/tests/archives.rs` (new/adapted)
- Reference: upstream `b52ad7d8`, `a877a496`, `5bd9d6ac`, `f398b191`, `navigation.rs`, `enter.rs`

**Interfaces:**
- Produces: opening archive as folder (double-click/Enter/Open/new tab/split/CLI/other-app path/"Open as a folder"), canonical archive paths in navigation/history/favorites/tabs, Up from archive root selects archive file, archive changed/renamed relists/follows, archive icons in sidebar/tree, path bar typed/levels/suggestions/address copy.

- [ ] **Step 1:** Write failing app tests for archive open/navigate/up/back/forward, tabs/splits, path bar typed/levels/address, sidebar/tree/favorites, renamed/changed archive follow.
- [ ] **Step 2:** Implement navigation/enter/tree/path-bar changes; adapt fork's existing tabs/sidebar/tree APIs.
- [ ] **Step 3:** Run archive tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(explorer): open and navigate archives as folders`.

### Task 8: Preview, properties, columns, icons and archive facts

**Files:**
- Modify: `crates/app/src/explorer/preview/*`, `preview.rs`, `explorer.rs`, `details.rs`, `columns.rs`, `sizes.rs`, `view/list.rs`, `properties.rs`, `properties/archived.rs` (new/adapted), `assets.rs`, `folder_icon.rs`
- Reference: upstream `f683227d`, `2d8da2af`, `3c46f3a2`, `50335cab`, `facts.rs`, `packed.rs`, `properties/archived.rs`

**Interfaces:**
- Produces: archive entry preview/open-as-copy, archive preview, properties for archive/folder/items, compressed size/ratio/lock columns, archive icons/empty/loading states, facts hooks where fork columns/sizes need them; no archive content in thumbnail/indexing OS paths.

- [ ] **Step 1:** Write failing tests for archive preview/open copy, properties facts, columns/sizes/status, lock marks/icons, empty/loading archive folder, nested archive preview.
- [ ] **Step 2:** Implement/adapt preview/facts/columns/properties/icons for fork's existing UI APIs.
- [ ] **Step 3:** Run targeted tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(explorer): preview and describe archive contents`.

### Task 9: Operations, menus, DnD, conflicts, extract-all and limited undo

**Files:**
- Modify: `crates/app/src/explorer/ops.rs`, `ops/*`, `dnd.rs`, `drop_policy.rs`, `conflicts.rs`, `menu/archive.rs`, `menu/build.rs`, `menu/commands.rs`, `menu/side.rs`, `workspace/sidebar/menu.rs`, `tests/archives.rs`, `tests/conflicts.rs`
- Reference: upstream `f993532d`, `c80e6c96`, `3d970d30`, `485a1f0e`, `7a798fdc`-style conflict rules where applicable, `archive_ops.rs`

**Interfaces:**
- Produces: zip paste/drop/new folder/new file/rename/delete/copy-within/move-out, replace/keep-both/skip conflict choices, "Extract all" toolbar/background/menu, extraction to other pane, compress inside archive beside it, read-only refusals/omissions, limited undo/redo matching upstream (no delete/replaced undo, invalidated on other changes).

- [ ] **Step 1:** Write failing tests for each operation, conflict choice, extract-all, read-only format refusal, drop/menu availability, limited undo invalidation.
- [ ] **Step 2:** Implement ops/menus/DnD/conflicts/undo integration; keep fork rename-conflict and queue behavior intact.
- [ ] **Step 3:** Run targeted tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(explorer): edit zips and extract archives like folders`.

### Task 10: Elevation for archive operations

**Files:**
- Modify: `crates/app/src/explorer/elevate.rs`, `remote_shell/archive_ops.rs`, `menu/archive/admin.rs` (new/adapted), `tests/archive_admin.rs` (new/adapted), platform shell methods as needed
- Reference: upstream `9f08a2f7`, `0b014bc3`, `e1c75eed`

**Interfaces:**
- Produces: elevation detection/ask for compress/extract/copy-out/move-out when only admin can write; archive read/write stays unelevated and only result placed elevated; move-out removes from archive only what arrived.

- [ ] **Step 1:** Write failing tests for elevated compress/extract/copy-out/move-out, refusal/cancel, partial move-out.
- [ ] **Step 2:** Implement/adapt elevation paths to fork's `elevate.rs`.
- [ ] **Step 3:** Run targeted tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(archive): run archive writes that need it as administrator`.

### Task 11: "Open archives as folders" setting

**Files:**
- Modify: `crates/app/src/prefs.rs`, `settings.rs`, `settings/read.rs`, `workspace/settings_panel/*`, `explorer/enter.rs`, `locales/settings.yml`, tests
- Reference: upstream `2e0ceb0d`

**Interfaces:**
- Produces: persistent `archives_as_folders` setting (default off), settings UI row, Enter/double-click behavior toggle, docs string in 10 languages.

- [ ] **Step 1:** Write failing settings/setting-toggle/enter tests.
- [ ] **Step 2:** Implement pref/settings/UI/enter wiring in fork's settings panel.
- [ ] **Step 3:** Run targeted tests; clippy/fmt.
- [ ] **Step 4:** Commit `feat(settings): open every archive as a folder`.

### Task 12: Fork-only boundaries and source checks

**Files:**
- Modify: `crates/app/src/plugins.rs`, `tags.rs`, `tags_window.rs`, `explorer/scope.rs`, `treemap.rs`, `duplicate_finder.rs`, `cloud_places.rs`, `global_search.rs`, `explorer/search.rs`, `index/*`, `op_queue.rs`, `tests/source_checks.rs`, `tests/keyboard_reach.rs`, relevant tests
- Reference: spec fork-only boundary decision

**Interfaces:**
- Produces: plugin file APIs/tags/smart folders/Treemap/dupes/cloud places omit or refuse archive entries clearly; search/index/watch never index archive contents; `off_disk` audit/source-check allowlist updated; disk/server behavior unchanged.

- [ ] **Step 1:** Add failing tests for each fork-only consumer on archive paths (omit/refuse/no shell/index calls) and regression tests on disk paths.
- [ ] **Step 2:** Implement guards/exclusions and update source checks.
- [ ] **Step 3:** Run targeted tests + source checks; clippy/fmt.
- [ ] **Step 4:** Commit `fix(fork): keep archive entries out of disk-only features`.

### Task 13: Docs, 10-language changesets, full verification

**Files:**
- Create: `.changeset/*.md` for archive features/fixes (10 languages each)
- Modify: `docs/features.md`, `docs/fork-status.md`, `README*.md` (10), `docs/keyboard.md` if shortcuts change, `crates/app/locales/*.yml`, tests
- Reference: upstream changesets `1797900069`, `1797900026`, `1797900031`, plus fork-style wording

**Interfaces:**
- Produces: complete user-facing documentation and changesets; final verification evidence.

- [ ] **Step 1:** Update docs/README/fork-status and add 10-language changesets; run `cargo xtask status` to confirm translations.
- [ ] **Step 2:** Run `cargo fmt --all -- --check`, workspace clippy `--all-targets -- -D warnings`, and `cargo nextest run --locked --workspace --profile ci`.
- [ ] **Step 3:** Commit `docs(archive): document archives as folders`.
