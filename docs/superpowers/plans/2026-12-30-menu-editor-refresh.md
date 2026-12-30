# Menu Editor Refresh Implementation Plan

> **For agentic workers:** REQUIRED SUB-SKILL: Use superpowers:subagent-driven-development or superpowers:executing-plans to implement this plan task-by-task. Steps use checkbox (`- [ ]`) syntax for tracking.

**Goal:** Replace the inline Settings › Context menu list with a dedicated **Customize menu order** page that switches menu kinds, shows a faithful sample menu, and supports drag/keyboard ordering, hiding, Undo and Reset while keeping the fork's `menu_order` / `menu_hidden` model.

**Architecture:** Keep `Settings::menu_order` / `menu_hidden` and `MENU_PREFS`. Add a pure sample-menu module (`explorer/menu/sample.rs`) for eight menu kinds, extend `menu_order` with a separator-free ordering helper for sidebar rows, and add a dedicated `workspace/menu_editor.rs` page over the Context menu settings page. Move the pinned-command and Open-with cards onto the new page.

**Tech Stack:** Rust, GPUI, existing SettingsPanel/registry/menu/reorder/key_reorder infrastructure, `arke_core`/`arke_remote` where menu entries need them.

**Spec:** `docs/superpowers/specs/2026-12-30-menu-editor-cloud-design.md` (Part 1)

## Global Constraints

- Rust 1.100; `cargo fmt --all -- --check`, workspace clippy `-D warnings`, workspace nextest `--locked --profile ci`.
- Cargo commands must run sequentially via `cmd //c "C:\Users\roton\AppData\Local\Temp\opencode\cargo-ws.bat ..."`; only Windows target is installed locally.
- User-facing strings in all 10 fork languages: `en`, `zh-TW`, `zh-CN`, `ja`, `de`, `es`, `pt-BR`, `ru`, `fr`, `ko`.
- Do not push, tag, release or merge unless asked.
- Keep fork features and old settings format: `menu_order`, `menu_hidden`, `menu_pinned`, `open_with_extra` unchanged; no migration.
- Do not port upstream groups, custom commands, `menu_layout` tokens, or icon-row editing.

## Review Focus

- Hidden keys apply consistently in explorer menus and the sidebar folder menu even when `menu_order` is default; ordering only changes sidebar when `menu_order` is customized.
- Core keys (`open`, `new`) cannot be hidden; dragging them to the tray says so and changes nothing.
- `Follow` rows stay with their keyed parent and are not independently focusable/draggable; the icon action row stays last.
- Undo restores both order and hidden list; Reset is one undoable change; no-op changes push no snapshot.
- Existing saved `menu_order` with unknown/future keys still resolves and displays; moving/restoring hidden keys preserves their saved order position.
- Esc/Back returns to Context menu before closing Settings; switching categories closes the editor page.

---

### Task 1: Ordering helpers and sidebar menu integration

**Files:**
- Modify: `crates/app/src/menu_order.rs`
- Modify: `crates/app/src/workspace/sidebar/menu.rs`
- Test: unit tests in both files

**Interfaces:**
- Produces `pub(crate) fn menu_order::arrange_rows<T>(entries: Vec<T>, ranks: Ranks, slot: impl Fn(&T) -> Slot) -> Vec<T>` — stable sort by resolved rank, `Follow` keeps the preceding rank, `Last` uses `u16::MAX`, `Separator` rows are dropped; used for separator-free lists such as the sidebar.
- Produces in `workspace/sidebar/menu.rs`: `fn menu_order_slot(action: &SidebarAction) -> menu_order::Slot` mapping `OpenInNewTab`→`new_tab`, `TogglePin`→`pin`, `OpenTerminal`→`terminal`, `OpenInExplorer`→`reveal`, `CopyPath`→`copy_path`, `Properties`→`properties`, all other actions→`Follow`.
- Sidebar `folder_menu` applies hidden filtering (`menu_hidden`) always and ordering (`arrange_rows`) only when `menu_order::ranks(&settings.menu_order)` is `Some`.

- [ ] **Step 1: Write failing tests**
  - In `menu_order.rs` tests: `arrange_rows` keeps Follow rows with their key, puts Last at end, drops separators, and returns built order when ranks equal default.
  - In `workspace/sidebar/menu.rs` tests: hiding `terminal` removes the terminal row with default order; custom `menu_order` puts `properties` before `open_in_new_tab` in the sidebar menu; default empty order leaves sidebar order as built; a Follow row (e.g. `Rename favorite`) stays with its preceding keyed row.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app menu_order sidebar::menu`
  - Expected: compile error for `arrange_rows`/mapping; sidebar tests fail on hidden/order.
- [ ] **Step 3: Implement helpers and wire `folder_menu`**
  - Add `arrange_rows` to `menu_order.rs`.
  - Add key mapping and apply filter/order in `workspace/sidebar/menu.rs` before returning rows; expose a small `pub(crate) fn sample_keys() -> &'static [(&'static str, &'static str)]` (key, locale label key) for the sidebar sample if needed by Task 2.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app menu_order sidebar::menu`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
  - Expected: PASS, clean.
- [ ] **Step 5: Commit**
  - `git add crates/app/src/menu_order.rs crates/app/src/workspace/sidebar/menu.rs`
  - `git commit -m "feat(menu): order and hide sidebar menu rows by the shared menu order"`

---

### Task 2: Sample menus for every menu kind

**Files:**
- Create: `crates/app/src/explorer/menu/sample.rs`
- Modify: `crates/app/src/explorer/menu.rs` (module declaration/re-exports if needed)
- Modify: `crates/app/src/explorer/menu/build.rs` (make `hide_entries`, `order_slot`, `archive_menu`, `remote_menu`, `phone_menu` `pub(super)` as needed)
- Modify: `crates/app/locales/settings.yml` (10 languages for `menuorder.kind_*`)
- Test: unit tests in `sample.rs`

**Interfaces:**
- `pub(crate) enum MenuKind { File, Folder, Background, Several, Archive, Remote, Search, Sidebar }` with `pub(crate) const ALL: [Self; 8]` and `pub(crate) fn label(self) -> Cow<'static, str>` using `menuorder.kind_file|folder|background|several|archive|remote|search|sidebar`.
- `pub(crate) enum RowKind { Key(&'static str), Follow, Line, Pinned }`.
- `pub(crate) struct SampleRow { pub kind: RowKind, pub label: SharedString, pub icon: Option<Icon>, pub shortcut: Option<&'static str> }`.
- `pub(crate) fn rows(kind: MenuKind, settings: &Settings) -> Vec<SampleRow>`:
  - builds representative `Vec<MenuEntry>` for the kind with fork rows (file/folder/background/several/archive/remote/search/sidebar), including fork-only rows (plugins, tags, cloud link, phone gating, archive extract);
  - inserts `Pinned` rows for `settings.menu_pinned` above `more_options` in pin order;
  - applies `order_slot` + `menu_order::arrange` when `menu_order` is customized, then `hide_entries` with `settings.menu_hidden`;
  - flattens to `SampleRow`: keyed rows as `Key`, unkeyed rows as `Follow`, separators as `Line`, `Slot::Last`/action rows as `Follow`/skipped (not reorderable).
- Sidebar kind uses `workspace/sidebar/menu.rs`'s sample key list and labels, with the same hidden/order rules.

- [ ] **Step 1: Write failing tests**
  - `every_kind_has_its_fork_rows`: File includes Open, Plugins, Tags, Copy cloud link (as built); Folder includes New, Search, Find duplicates, Treemap; Background includes New/Paste/View/Refresh; Archive shows archive restrictions; Remote excludes local-only commands; Sidebar includes Open in new tab, favorite, Terminal, Copy path, Properties.
  - `hidden_and_custom_order_apply_to_samples`: hiding `properties` removes it; `menu_order` moving `properties` first puts its row first; Follow rows stay directly after their keyed row.
  - `pinned_commands_show_above_more_options`: `menu_pinned` keys appear as `Pinned` before `more_options`.
  - `sidebar_keys_match_sidebar_menu_mapping`: sidebar sample keys match the mapping used by `menu_order_slot`.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app explorer::menu::sample`
  - Expected: module/types missing.
- [ ] **Step 3: Implement `sample.rs` and locale keys**
  - Add the 8 kind labels in all 10 languages in `crates/app/locales/settings.yml`.
  - Build static sample menus using existing `MenuEntry`/`lab`/`item`/submenu helpers and `build.rs` filters; apply order/hidden; flatten to rows.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app explorer::menu::sample`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/explorer/menu/sample.rs crates/app/src/explorer/menu.rs crates/app/src/explorer/menu/build.rs crates/app/locales/settings.yml`
  - `git commit -m "feat(menu): build sample menus for the menu order editor"`

---

### Task 3: Editor state, mutations and Undo

**Files:**
- Create: `crates/app/src/workspace/menu_editor.rs` (pure state/mutation part first; UI in Task 4)
- Test: unit tests in `menu_editor.rs`

**Interfaces:**
- `pub(in crate::workspace) struct Editor { pub kind: MenuKind, undo: Vec<(Vec<String>, Vec<String>)>, /* UI fields added in Task 4 */ }`.
- `impl Editor`:
  - `pub(crate) fn new(cx: &mut App) -> Self` (initially no focus/UI fields; Task 4 adds them).
  - `pub(crate) fn set_kind(&mut self, kind: MenuKind)`.
  - `pub(crate) fn move_key_before(&mut self, s: &mut Settings, key: &str, before: Option<&str>)` — moves key in resolved order before `before` (or to end of keys when `None`); stores `menu_order::stored`; snapshots before changed mutation.
  - `pub(crate) fn move_key_by(&mut self, s: &mut Settings, key: &str, to: KeyMove)` — uses `menu_order::moved` and `KeyMove` semantics (earlier/later/first/last).
  - `pub(crate) fn hide_key(&mut self, s: &mut Settings, key: &str) -> bool` — false for `menu_order::CORE` or unknown; adds to `menu_hidden`, snapshots.
  - `pub(crate) fn show_key(&mut self, s: &mut Settings, key: &str)` — removes from `menu_hidden`, preserves `menu_order`, snapshots.
  - `pub(crate) fn show_key_before(&mut self, s: &mut Settings, key: &str, before: Option<&str>)` — removes from hidden and moves/inserts key before target in resolved order, storing order; snapshots.
  - `pub(crate) fn reset(&mut self, s: &mut Settings)` — clears `menu_order` and `menu_hidden` as one snapshot.
  - `pub(crate) fn undo(&mut self, s: &mut Settings) -> bool` — restores last snapshot.
  - Undo history capped at 50; no snapshot when mutation changes nothing.

- [ ] **Step 1: Write failing tests**
  - `moving_keys_stores_only_a_changed_order`: move properties before open → `menu_order == first("properties")`; move back to built order → `menu_order.is_empty()`.
  - `core_keys_cannot_be_hidden`: `hide_key("open")`/`hide_key("new")` return false and leave settings unchanged; `hide_key("shelf")` adds to `menu_hidden`.
  - `showing_hidden_key_keeps_order`: with custom order + hidden `shelf`, `show_key` only removes hidden; `show_key_before` unhides and moves before target.
  - `undo_and_reset_restore_both_lists`: hide+move then undo restores both; reset clears both and undo restores previous; no-op move doesn't add undo step.
  - `unknown_keys_are_ignored`: unknown key in `menu_order` does not break `move_key_before`/`hide_key`.
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app workspace::menu_editor`
- [ ] **Step 3: Implement state/mutations**
  - Use `menu_order::resolve`/`stored`/`moved` and `crate::key_reorder::KeyMove`; snapshot helper pushes `(s.menu_order.clone(), s.menu_hidden.clone())` before mutation and trims oldest over 50.
- [ ] **Step 4: Run tests and clippy**
  - `cargo nextest run --profile ci -p arke-app workspace::menu_editor`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add crates/app/src/workspace/menu_editor.rs`
  - `git commit -m "feat(menu): add menu editor state and undo"`

---

### Task 4: Dedicated menu editor page, moved cards, keys and tests

**Files:**
- Modify: `crates/app/src/workspace/menu_editor.rs` (UI, draw, drag/keyboard/focus)
- Modify: `crates/app/src/workspace/menuprefs.rs` (keep labels/icons + `pinned_card`/`open_with_card`; remove old inline list/preview)
- Modify: `crates/app/src/workspace/settings_panel.rs` (`menu_editor` field, open/close, Esc, render override, category clear)
- Modify: `crates/app/src/workspace/settings_panel/context_menu.rs` (customize card; remove old menu_section output)
- Modify: `crates/app/src/workspace.rs` (bind menu editor keys; keep pinned/open-with key bindings)
- Modify: `crates/app/locales/settings.yml` (all `menuorder.*` strings in 10 languages)
- Modify: `crates/app/src/tests/menu_customize.rs` (update old editor tests to new page; add new tests)
- Test: `crates/app/src/tests/menu_customize.rs`

**Interfaces:**
- `workspace/menu_editor.rs`:
  - `pub(crate) const ROW_CONTEXT: &str = "MenuEditorRow";`
  - `pub(crate) fn bind_keys(cx: &mut App)` binds `HideOrShow` (space/delete), `UndoMenuChange` (ctrl-z), and reorder keys on `ROW_CONTEXT` using `key_reorder` (`Layout::Column`).
  - `pub(super) fn draw(editor: &Editor, s: &Settings, ui: &Ui, cx: &mut Context<SettingsPanel>) -> AnyElement` draws the page: header/Back/Reset, kind dropdown (`menuorder-kind`), card with sample menu rows (`menu-row <key>`, child rows `menu-row-child <key> <ix>`) and hidden tray (`menuorder-hidden`, `menu-hidden <key>`), then pinned and Open-with cards.
  - Page element ids: `menuorder-back`, `menuorder-reset`, `menuorder-kind`, `menu-row <key>`, `menu-hidden <key>`; pinned/open-with keep existing selectors (`menu-pinned <key>`, `openwith-row <path>`).
- `SettingsPanel`: `pub(super) menu_editor: Option<super::menu_editor::Editor>`, `open_menu_editor(window, cx)`, `close_menu_editor(window, cx)`; `Esc` closes dropdown, then editor page, then Settings; `show_category` clears editor; `render_content` draws editor when category is ContextMenu and editor is Some.
- `context_menu.rs`: `draw` returns the **Customize menu order** card with button id `menu-order-edit`; `expand_more` and `copy_path_style` rows stay in registry as before. `menuprefs::menu_section` removed; `pinned_card` and `open_with_card` are `pub(super)` and used by `menu_editor::draw`.
- `workspace.rs`: calls `menuprefs::bind_keys(cx)` and `menu_editor::bind_keys(cx)`; key_reorder binding for `menuprefs::ROW_CONTEXT` stays for pinned/Open-with rows.

- [ ] **Step 1: Write failing/updated GPUI tests**
  - Update `menu_entries_reorder_by_drag_in_settings`: open Settings › Context menu, click `menu-order-edit`, drag `menu-row properties` onto `menu-row open`; assert `menu_order == first("properties")`, `menu-row properties` above open; drag back; assert empty; pinned commands drag on new page; Reset button id `menuorder-reset` clears order/hidden.
  - `menu_editor_switches_menu_kinds`: open page, choose each kind (e.g. via `menuorder-kind` dropdown/options), assert sample rows change (Folder shows New/Search; File shows Open/Plugins; Remote has no Terminal; Archive shows extract rows).
  - `menu_editor_hides_and_restores_through_tray`: hide `properties` by dragging row to tray (or Space), assert `menu_hidden` contains it and `menu-hidden properties` drawn; restore with Space/drag, assert hidden removed and order position preserved; core `open` cannot hide and no change.
  - `menu_editor_keyboard_reorders_and_undoes`: focus row, Alt+Shift+arrows move key; Ctrl+Z restores previous order/hidden; Reset undoable.
  - `menu_editor_follow_rows_move_with_parent_and_skip_focus`: a keyed row with Follow children (e.g. `view` with Sort by/Refresh, or `archive`) moves/hides as a group; Tab/arrow focus visits keyed rows only, never Follow children; screen reader text includes the group's contents.
  - `menu_editor_esc_back_and_category_switch`: Back/Esc returns to Context menu page; switching category while editor open clears it; reopening starts on File kind.
  - `pinned_and_open_with_cards_work_on_menu_editor_page`: existing pinned/Open-with keyboard tests (`shift_alt_arrows_move_a_pinned_command`, `delete_removes_the_row_the_keyboard_is_on`) open the new page first; assert they still pass.
  - `menu_editor_shows_sidebar_and_persists`: Sidebar kind shows rows; custom order/hidden persists across reopening page; existing `the_menu_follows_the_order_set_in_settings` unchanged.
  - A11y: row name/position/hidden announcements (use existing screen helpers).
- [ ] **Step 2: Run tests to verify failure**
  - `cargo nextest run --profile ci -p arke-app menu_customize`
- [ ] **Step 3: Implement UI/page and move cards**
  - Add `Editor` UI fields: kind, drag target/preview, focus handles, hidden/row focus tracking; render with menu styling; handle mouse drag (whole row, insertion line), tray drop, keyboard actions, Ctrl+Z, Reset, Back, kind dropdown.
  - Move `pinned_card`/`open_with_card` to new page; remove old inline menu list/preview and old `DraggedMenuRow`/`REORDER` code from `menuprefs.rs` (keep pinned/Open-with row handling).
  - Wire SettingsPanel state, context_menu customize card, workspace key bindings.
  - Add all `menuorder.*` strings in 10 languages (`title`, `edit`, `back`, `reset`, `kind`, `kind_file|folder|background|several|archive|remote|search|sidebar`, `hidden_title`, `hidden_empty`, `always_shown`, `hidden`, `shown`, `moved`, `undo`, `reset_done`, `pinned_item`, etc.).
  - Add/update `source_checks` shared state entries if new statics are introduced.
- [ ] **Step 4: Run tests, source checks and clippy**
  - `cargo nextest run --profile ci -p arke-app menu_customize source_checks menu_order sidebar::menu explorer::menu::sample`
  - `cargo clippy -p arke-app --all-targets -- -D warnings`
- [ ] **Step 5: Commit**
  - `git add` all changed files
  - `git commit -m "feat(settings): customize menu order on a dedicated page"`

---

### Task 5: Menu editor documentation, 10-language changeset and verification

**Files:**
- Create: `.changeset/1797400021-menu-order-page.md` (10 languages)
- Modify: `docs/features.md`, `docs/fork-status.md`, `docs/keyboard.md`, `README*.md` (10)
- Update: `.superpowers/sdd/` ledger if used

- [ ] **Step 1: Docs and changeset**
  - Document dedicated Customize menu order page: kinds, drag/keyboard, hidden tray, Undo/Reset, sidebar ordering/hiding, moved pinned/Open-with cards.
  - Add 10-language changeset; update READMEs/docs/fork-status/keyboard.
- [ ] **Step 2: Run `cargo xtask status`**
  - Expected: all changesets translated, no missing strings.
- [ ] **Step 3: Full verification**
  - `cargo fmt --all -- --check`
  - `cargo clippy --workspace --all-targets -- -D warnings`
  - `cargo nextest run --locked --workspace --profile ci`
- [ ] **Step 4: Commit**
  - `git commit -m "docs(menu): document the menu order page"`
