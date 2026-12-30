# Smartphone and portable-device writes for Arke+

## Intent

Phones, cameras, e-book readers and other portable devices already appear under This PC in Arke+
and can be browsed, read and copied to the PC. They are read-only today: the MTP/WPD layer refuses
every change (`RemoteError::ReadOnly`). Users asked to copy files to a phone, make folders,
rename, delete, and move items between folders on the device as far as the device itself allows.

The goal is to make portable devices writable **only as far as each device and storage permits**,
with the same safety the fork gives disk and server operations: nothing is started that the
device would refuse, capacity and lock/cable problems are reported before writing, partial files
are removed, and a moved original leaves only after the copy is whole.

## Goals

- Copy files and folders into a device, out of a device, and between folders on one device.
- Move, rename, delete and create folders/files on devices that allow each operation.
- Ask the device what each storage allows (read-only, read-only-deletable, read-write) and which
  commands it has (create files/folders, delete, set properties, move); cache answers per storage.
- Refuse unsupported operations and insufficient space before any prompt or write.
- Roll back a failed write: remove the incomplete file, or name it when removal is impossible.
- Keep read-only devices/storages read-only; a device with no Recycle Bin confirms permanent delete.
- Reflect device permissions in menus, pane buttons and drag/drop policy (omit/refuse what the
  device cannot do, with a clear line for a refused drop).
- Keep fork-only features and existing FTP/SFTP/WebDAV/archive behaviour unchanged.

## Non-goals

- Recycle Bin or undo for deletes on a device (devices have none; deletes are permanent).
- Cloud provider APIs, media sync, or managing photos outside the file operations above.
- Writing to archives that are on a phone (archives on servers/phones still do not open as folders).
- A new WPD protocol implementation; this reuses Windows' documented WPD interfaces and upstream's
  verified MTP/WPD layer.
- Unrelated upstream features (menu editor, cloud APIs, plugin UI, saved searches).

## Constraints

- Fork is based on upstream 0.13 with selected 0.14/0.15 ports; its UI (`view/context_bar.rs`,
  `sidebar/menu.rs`, custom menu/drop code, archives routing) differs from current upstream.
  Port selectively, not a wholesale merge.
- MTP is serial and slow; a locked phone refuses access and a pulled cable ends a write. Windows
  WPD is the only backend; tests use the existing fake-device implementation (cross-platform).
- Rust 1.100, workspace clippy `-D warnings`, rustfmt, no new unsafe unless required by WPD COM.
- User-facing strings must cover all 10 fork languages (`en`, `zh-TW`, `zh-CN`, `ja`, `de`, `es`,
  `pt-BR`, `ru`, `fr`, `ko`) in locale files and changesets. Do not add Thai/other languages
  unsupported by the fork.
- Do not push, tag, release or merge for this work unless the user asks.

## Approaches

1. **Selective port of upstream phone-write stack (chosen).** Bring the remote-crate write layer
   (`mtp.rs` access model, `wpd.rs` write/delete/move commands, `hub/phone.rs`, fake device tests)
   and the app layer (`remote_shell/phone.rs` preflight checks, shell/remote-shell write paths,
   menu/button/drop gating, phone-write tests), adapting paths and UI to the fork. Reuses verified
   behaviour and test coverage.
2. **Minimal copy-in + new folder only.** Smaller, but leaves capacity/read-only checks, partial
   write cleanup, move/rename/delete and UI gating for later; unsafe and inconsistent with the
   request.
3. **Write an independent WPD write layer.** Not sensible: upstream's layer already exists and is
   tested against real-device failure modes.

## Design

### Remote layer (`crates/remote`)

- `mtp.rs`: add `StorageAccess` (`ReadWrite`, `ReadOnly`, `ReadOnlyDeletable`), `Commands`,
  `Access` (create/delete/rename/moves/free), `AccessBook` keyed by device and storage,
  `NewFile`, `WriteFailure`, and `Portable` methods with read-only defaults: `access`,
  `create_folder`, `write`, `delete`, `rename`, `move_into`. Keep existing `devices`, `list`,
  `stat`, `thumbnail`, `read`.
- `wpd.rs`: implement those methods with WPD content/property interfaces and storage capabilities;
  translate device errors (locked, gone, read-only, full) to `RemoteError`; treat a cut-off write
  as begun and expose cleanup.
- `hub.rs` + new `hub/phone.rs`: cache access per storage, learn it after listing storages/folders,
  provide `phone_access`, `ask_phone_access`, `phone_access_book`, `moves_on_device`,
  `free_space`, and guarded `mkdir`/`create_empty`/`rename`/`delete`/`upload`/copy paths for MTP.
- `error.rs`: add `Unsupported`, `NoSpace`, `Incomplete`, `LeftBehind(String)` (and map to IO
  kinds) plus remote locale strings in the fork's 10 languages.
- `testing_mtp.rs`: extend the fake device with writable nodes, per-storage access/commands,
  free space, cable/lock/space trips and write failure modes so tests cover refusals, rollback and
  whole-copy-before-delete.

### App layer (`crates/app`)

- `remote_shell/phone.rs`: `device_allows`/`phone_access` (global access book for drop policy),
  `refused` preflight for every `FileOp` (create/delete/rename/moves, including move-out needing
  delete), `moves_within`, `check_space` aggregated per storage.
- `remote_shell.rs`: route MTP operations through the hub with the same conflict/settled flow as
  servers; check space before writing; verify downloads for moves off a device (`download_whole`);
  use device move/copy where supported and stage through the PC otherwise; delete originals only
  after a whole copy; expose `refuses`/`refuses_new` hooks to the shell layer. Keep fork's phone
  places (`PHONES`, `refresh_phones`) and archive routing intact.
- `shell.rs`: add `refuses(&FileOp)` and `refuses_new(folder, files, folders)` default hooks used by
  archive elevation and phone preflight.
- Menus/buttons/drop policy: fork's `explorer/menu/build.rs`, `view/context_bar.rs`,
  `drop_policy.rs`, `dnd.rs`, `workspace/sidebar/menu.rs` use device access to omit or refuse
  operations the storage doesn't allow; a refused drop shows `dnd.phone_read_only`-style text.
- Locale strings: add phone-write error/menu/drop strings to the fork's 10 languages (no extra
  languages).

### Tests and documentation

- Remote tests: port/extend fake-device tests for access/commands, create/delete/rename/move,
  capacity, locked/cable trips and partial-write cleanup; WPD capability parsing unit tests.
- App tests: port `tests/phone_writes.rs` (copies/moves in/out/within, read-only refusals, space
  refusal, whole-copy-before-delete, moved originals kept on failure), adapted to fork `FakeShell`
  and fork UI; add source-check allowlist entries as needed.
- Docs: `docs/features.md`, `docs/fork-status.md`, READMEs (10 languages), and 10-language
  changesets for phone copy-in, changing items, read-only refusals and space/partial files.

## Settled by the design check

- **Source of truth:** the phone-write stack in `origin/integ/0.15` (the reference tree already
  used for the archives port, through `8c04050e`), including its follow-up fixes (undated replace,
  whole-copy moves, device access caching, fake-device trips). No other upstream revision is used.
- **Replacing an existing phone file:** only after the user chose Replace and the file still
  matches what they saw (`Seen`, including undated size match). If the device can rename, the new
  file is written beside the old one and swapped in; if it cannot rename, the old file is deleted
  first and then the new one written (the upstream documented limitation). Replacement needs the
  destination storage's create permission and the delete permission needed by the swap/delete.
- **Multi-item move halfway:** each item commits on its own: an original leaves only once that
  item's copy is whole; for moves off a device each file's size is checked and a short copy is
  removed, keeping the original. Items already completed stay completed; the failed item is
  reported and its original stays. A folder with links left out keeps its original (`kept_for_links`).
- **Free space unknown:** if the device reports no free space (or a server), no preflight refusal
  is made; the write proceeds and a device "full" error is reported then. When it reports a value,
  the sum going to each storage is checked against it first.
- **Moving off a device:** no extra delete confirmation beyond the user's Move action (same as
  moving off a server); an explicit Delete action still confirms permanent deletion.
- **Native move across storages:** follow the device's advertised commands: same-device moves use
  the device's move when `access.moves` allows and the destination storage allows create;
  otherwise the move stages through the PC. A device error is reported, not silently retried.
- **Mixed selection / read-only storage:** refuse the whole operation before anything is written
  when any touched storage disallows the operation; drop policy refuses the whole drop with a
  clear line. Menus and pane buttons omit commands based on the target's access.
- **Between two portable devices:** in scope; the generic remote transfer stages through the PC,
  checks destination space, and deletes the source only after the copy is whole.
- **Fork adaptation:** keep the fork's inline phone places/`refresh_phones` and archive routing;
  add `remote_shell/phone.rs` for the write checks. Adapt upstream's menu/drop gating to the
  fork's `menu/build.rs`, `view/context_bar.rs`, `drop_policy.rs`, `dnd.rs` and `sidebar/menu.rs`
  rather than importing upstream-only `menu/side.rs` or unrelated features.

## Decisions left to the builder

- Exact adaptation points in the fork's older `menu/build.rs`/`context_bar.rs`/`sidebar/menu.rs`
  where upstream uses `menu/side.rs` or newer helpers.
- How much of upstream's newer WPD batching/change-notification code to take; only what the write
  feature needs and compiles cleanly against the fork.
