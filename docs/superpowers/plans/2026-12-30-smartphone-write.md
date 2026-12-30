# Smartphone and Portable-Device Writes Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Make phones and other portable devices writable as far as each device and storage allows, with preflight permission/space checks, safe partial-write cleanup, whole-copy-before-delete moves, and menus/drops that reflect the device's permissions.

**Architecture:** Port the upstream 0.15 phone-write stack selectively: the `arke-remote` MTP/WPD write model and fake-device tests, then the app's `remote_shell/phone.rs` checks and transfer/delete/rename integration, then fork-specific menu/button/drop gating. Fork's existing phone places, archive routing, FTP/SFTP/WebDAV and UI layout stay intact.

**Tech Stack:** Rust, Windows Portable Devices (WPD) COM via `windows`, `arke-remote`, `gpui`, existing fake device/`FakeShell` test infrastructure.

**Spec:** `docs/superpowers/specs/2026-12-30-smartphone-write-design.md`

## Global Constraints

- Reference implementation: phone-write stack in `origin/integ/0.15` through `8c04050e` (commits `cf57342f`, `efec5348`, and follow-up fixes `7a798fdc`, `fe2f9ad5`, `8a2e0dd3`, `c784beae`, etc.). Port selectively; do not merge unrelated upstream features.
- MTP/WPD only on Windows; fake device tests must run on every platform.
- Never start a change the device/storage disallows; refuse the whole operation before prompting/writing if any touched storage refuses.
- A moved original leaves only after its item's copy is whole; a short copy is removed and the original kept.
- Replacing an existing file only after explicit Replace agreement and matching `Seen`; undated files match by size. Use rename+swap where the device can rename; otherwise delete-then-write (documented limitation).
- Free-space preflight only when the device reports a number; unknown free space proceeds and reports device-full later.
- User-facing text in all 10 fork languages: `en`, `zh-TW`, `zh-CN`, `ja`, `de`, `es`, `pt-BR`, `ru`, `fr`, `ko`; no Thai/Vietnamese/etc.
- Rust 1.100, `cargo fmt --all -- --check`, workspace clippy `-D warnings`, workspace nextest `--locked --profile ci`.
- Do not push, tag, release or merge unless the user asks. Cargo commands run sequentially via `cmd //c "C:\Users\roton\AppData\Local\Temp\opencode\cargo-ws.bat ..."`.

## Review Focus

- Read-only storage / device top: copy, delete, rename, new folder, move-out are refused before any write; UI menus/buttons/drop refuse with a clear line. Test in Task 4 (`what_a_phone_does_not_allow_is_refused_at_once`) and Task 5 (drop/menu tests).
- Partial write / short read / unplug / locked phone: partial file removed, original kept; if removal fails error names the file (`LeftBehind`). Test in Task 2 (fake device trips) and Task 4 (short read/move tests).
- Insufficient reported space: refused before writing; unknown space proceeds and device-full surfaces. Test in Task 4 (`what_does_not_fit_on_a_phone_is_refused_before_anything_is_written` and unknown-free variant).
- Undated replace and replace rollback: replace works with and without device rename; old file survives when rename/swap fails. Test in Task 4 (`replacing_a_file_on_a_phone_that_dates_nothing_works`).
- Multi-item/mixed-selection move: completed items commit independently, failed item's original stays; mixed read-only/writable selection is refused whole. Test in Task 4 (short-read move) and Task 5 (mixed/read-only drop).

---

### Task 1: Remote errors, MTP access model and helpers

**Files:**
- Modify: `crates/remote/src/error.rs`
- Modify: `crates/remote/src/mtp.rs`
- Modify: `crates/remote/locales/remote.yml`
- Test: unit tests in `crates/remote/src/mtp.rs`

**Interfaces:**
- Produces: `RemoteError::{Unsupported, NoSpace, Incomplete, LeftBehind(String)}` with `into_io` mappings (`Unsupported`→`Unsupported`, `NoSpace`→`StorageFull`, others `Other`/`InvalidData` as upstream); `mtp::{StorageAccess, Commands, Access, NewFile, WriteFailure, AccessBook}`, `mtp::{parent_and_name, child_path, storage_of}`, `Portable` default write methods (`access`, `create_folder`, `write`, `delete`, `rename`, `move_into`).
- Produces exact signatures matching upstream `crates/remote/src/mtp.rs`: `Access::of(storage, commands, free)`, `Access::ALL`, `Access::changes_anything`, `WriteFailure::before/after`, `NewFile { len, modified }`, `AccessBook::{get,set,forget}`, `Portable::write(&self, device: &str, path: &str, reader: &mut dyn Read, file: NewFile, sink: &dyn TransferSink) -> Result<u64, WriteFailure>`.

- [ ] **Step 1: Write failing tests** in `crates/remote/src/mtp.rs` for `Access::of` (read-write/read-only/read-only-deletable × command flags), `AccessBook` per-device/storage get/set/forget and device-top default, `parent_and_name`/`child_path`/`storage_of`, and `WriteFailure::before/after` begun flags.
- [ ] **Step 2: Run tests to verify failure** (`cargo test -p arke-remote --lib mtp`).
- [ ] **Step 3: Implement** the new `RemoteError` variants and the MTP types/helpers/trait defaults; add the 10-language `remote.*` strings (`unsupported`, `no_space`, `incomplete`, `left_behind`, plus updated `read_only`) in `crates/remote/locales/remote.yml`.
- [ ] **Step 4: Run tests and clippy** (`cargo test -p arke-remote --lib mtp`, `cargo clippy -p arke-remote --all-targets -- -D warnings`).
- [ ] **Step 5: Commit** `feat(remote): model portable-device write access and errors`.

---

### Task 2: WPD write backend and fake-device write support

**Files:**
- Modify: `crates/remote/src/wpd.rs` (and add `crates/remote/src/wpd/change.rs` if needed for write streaming)
- Modify: `crates/remote/src/testing_mtp.rs`
- Test: unit tests in `crates/remote/src/wpd.rs` / `testing_mtp.rs`

**Interfaces:**
- Consumes: Task 1 `Portable` write methods, `Access`, `NewFile`, `WriteFailure`.
- Produces: `Wpd` implementing `access`, `create_folder`, `write`, `delete`, `rename`, `move_into`; fake `FakeDevices` with writable nodes, `set_access`, `set_undated`, `trip(key, bytes, Trip)`, `node`, `free`, `journal`, `written_dates`, and `Trip::{Short, Unplug, Lock}`.

- [ ] **Step 1: Write failing tests** in `testing_mtp.rs`/`wpd.rs`: create folder/file, write exact bytes and date, delete file/empty folder (refuse non-empty), rename, move between folders, access capabilities from fake storage, short write removes partial and reports `Incomplete`/`LeftBehind`, unplug/lock trips fail with `DeviceGone`/`Locked` and journal reflects operations.
- [ ] **Step 2: Run tests to verify failure** (`cargo test -p arke-remote --lib testing_mtp`, and `wpd` unit tests).
- [ ] **Step 3: Implement** WPD COM calls for storage capabilities, folder creation, content writing (chunked, size checked, date set), delete, rename, move, error mapping; extend the fake device to match upstream behavior and journal lines.
- [ ] **Step 4: Run tests and clippy** (`cargo test -p arke-remote --lib mtp testing_mtp`, `cargo clippy -p arke-remote --all-targets -- -D warnings`).
- [ ] **Step 5: Commit** `feat(remote): write to phones and portable devices over WPD`.

---

### Task 3: Hub phone write layer

**Files:**
- Create: `crates/remote/src/hub/phone.rs`
- Modify: `crates/remote/src/hub.rs`, `crates/remote/src/lib.rs` (module declaration if needed)
- Test: tests in `crates/remote/src/hub.rs` or `crates/remote/src/hub/phone.rs`

**Interfaces:**
- Consumes: Task 1/2 `Portable` methods and `AccessBook`.
- Produces on `Remotes`: `phone_access_book() -> Arc<AccessBook>`, `phone_access(&RemoteUrl) -> Option<Access>`, `ask_phone_access(&RemoteUrl) -> RemoteResult<Access>`, `free_space(&RemoteUrl) -> RemoteResult<Option<u64>>`, `moves_on_device(&RemoteUrl) -> RemoteResult<bool>`, `copy_on_device(&RemoteUrl, &RemoteUrl) -> RemoteResult<bool>`; internal `phone_mkdir`, `phone_may_delete`, `phone_upload`, `phone_rename`, `learn_access`; `mkdir/create_empty/rename/delete/upload_file/upload_tree` dispatch MTP through these instead of returning `ReadOnly`.

- [ ] **Step 1: Write failing tests** with `FakeDevices` through `Remotes`: list learns storage access; mkdir/create_empty/upload/delete/rename/move on device; read-only access refuses with `ReadOnly`; move with `moves: false` returns `Unsupported`/goes through staging; `phone_upload` partial write calls delete and returns `Incomplete`/`LeftBehind`; space and undated-replace behavior via hub.
- [ ] **Step 2: Run tests to verify failure** (`cargo test -p arke-remote --lib hub`).
- [ ] **Step 3: Implement** `hub/phone.rs` and hub dispatch, including `learn_access` after listings and access forgetting when a device is gone.
- [ ] **Step 4: Run tests and clippy** (`cargo test -p arke-remote --lib hub mtp`, `cargo clippy -p arke-remote --all-targets -- -D warnings`).
- [ ] **Step 5: Commit** `feat(remote): handle device writes and checks in the remote hub`.

---

### Task 4: App remote shell phone routing and preflight checks

**Files:**
- Create: `crates/app/src/remote_shell/phone.rs`
- Modify: `crates/app/src/remote_shell.rs`, `crates/app/src/shell.rs`
- Create: `crates/app/src/tests/phone_writes.rs`; modify `crates/app/src/tests.rs`
- Test: `crates/app/src/tests/phone_writes.rs`

**Interfaces:**
- Consumes: Task 3 `Remotes` phone APIs; existing fork `RemoteShell`, `Shell`, `SettledOp`, `FileOp`.
- Produces: `remote_shell::phone::{keep_book, phone_access, device_allows, moves_within, refused, check_space}` (with `pub(crate)` re-exports `device_allows`, `phone_access`); `Shell::refuses(&FileOp) -> Option<ShellError>` default `None`; `RemoteShell::refuses`/`refuses_new` phone checks; transfer paths with space check, whole-copy checks (`download_whole`, `same_size`, `fetch_tree/copy_between checked`), device-native move/copy where allowed, staging through PC otherwise, delete source only after whole copy, `put_remote` replace semantics (rename+swap where possible, delete-first when no rename), and `keep_book` called from `remote_shell::start`.

- [ ] **Step 1: Write failing tests** in `tests/phone_writes.rs` ported/adapted from upstream `efec5348`: `files_and_folders_are_copied_into_a_phone_whole`, `a_move_into_a_phone_lets_the_original_go_only_once_its_copy_is_whole`, `what_does_not_fit_on_a_phone_is_refused_before_anything_is_written`, `what_a_phone_does_not_allow_is_refused_at_once`, `replacing_a_file_on_a_phone_that_dates_nothing_works`, `a_move_off_a_phone_lets_the_original_go_only_once_its_copy_is_whole`, `moves_on_a_phone_are_its_own_where_it_has_them`, `moves_on_a_phone_without_them_go_by_way_of_the_pc`; add unknown-free-space case and mixed-selection refusal case.
- [ ] **Step 2: Run tests to verify failure** (`cargo nextest run --profile ci -p arke-app phone_writes`).
- [ ] **Step 3: Implement** `remote_shell/phone.rs`, `Shell::refuses`, and `RemoteShell` integration; adapt to fork's `RemoteShell::new`, archive `outside_archives`, `refuses_new`, and existing `transfer`/`put_remote` structure.
- [ ] **Step 4: Run tests and clippy** (`cargo nextest run --profile ci -p arke-app phone_writes`, `cargo clippy -p arke-app --all-targets -- -D warnings`).
- [ ] **Step 5: Commit** `feat(app): write to phones and portable devices through the remote shell`.

---

### Task 5: Menus, buttons and drop policy by device access

**Files:**
- Modify: `crates/app/src/explorer/dnd.rs`, `explorer/drop_policy.rs`, `explorer/menu/build.rs`, `explorer/view/context_bar.rs`, `workspace/sidebar/menu.rs`, `explorer/ops.rs` (refusal hook wiring)
- Modify: `crates/app/locales/menus.yml`, `crates/app/locales/operations.yml` (10 languages)
- Test: existing drop/menu tests plus new tests in `explorer/dnd.rs`/`drop_policy.rs`/`tests/`

**Interfaces:**
- Consumes: `remote_shell::phone_access`/`device_allows` and `arke_remote::mtp::Access`.
- Produces: `DestKind::FixedPhone`, `Label::FixedPhone` (`dnd.phone_fixed`); `dnd::kind_of`; `context_bar` folder buttons/selection acts filtering by `Access` (`create`, `delete`, `rename`, `moves`); menu entries omitted for device-disallowed commands (cut/paste/rename/delete/new folder/move) and for fixed phone drop target; sidebar folder menu `takes_files`/`is_plain_folder` device-aware; `ops.rs` calls `shell.refuses` before asking/starting operations.

- [ ] **Step 1: Write failing tests**: `a_device_folder_takes_what_the_device_said` in `dnd.rs`; drop policy cases for `FixedPhone` (read-only storage/top, external/alt/recycled, here) in `drop_policy.rs`; menu/context-bar tests proving commands are omitted on read-only/rename-less/delete-less devices and present on writable ones; source-check allowlist updates if needed.
- [ ] **Step 2: Run tests to verify failure** (`cargo nextest run --profile ci -p arke-app dnd drop_policy` and targeted menu tests).
- [ ] **Step 3: Implement** fork-specific gating and add 10-language `dnd.phone_fixed` and any phone menu/error strings; ensure `ops.rs` refuses before conflict prompts (phone + archive precedence preserved).
- [ ] **Step 4: Run tests, source checks and clippy** (`cargo nextest run --profile ci -p arke-app phone_writes dnd drop_policy source_checks`, `cargo clippy --workspace --all-targets -- -D warnings`).
- [ ] **Step 5: Commit** `feat(explorer): offer only what a phone allows`.

---

### Task 6: Docs, 10-language changesets and full verification

**Files:**
- Create: `.changeset/1797400011-phone-copy-in.md`, `1797400012-phone-change-items.md`, `1797400013-phone-read-only-refused.md`, `1797400014-phone-space-and-parts.md` (10 languages each)
- Modify: `docs/features.md`, `docs/fork-status.md`, `README*.md` (10)
- Update: `.superpowers/sdd/` ledger if used for execution

- [ ] **Step 1: Update docs and READMEs** with writable phone behavior, permissions, permanent delete confirmation, partial-write cleanup and whole-copy moves; add changesets in all 10 languages.
- [ ] **Step 2: Run `cargo xtask status`** to confirm all changesets are translated and complete.
- [ ] **Step 3: Run full verification**: `cargo fmt --all -- --check`, `cargo clippy --workspace --all-targets -- -D warnings`, `cargo nextest run --locked --workspace --profile ci`.
- [ ] **Step 4: Commit** `docs(phone): document writing to phones and portable devices`.
