//! Lua and Wasm plugins: one script, one command in the context menu.
//!
//! A `.lua` file in `%APPDATA%\Arke\plugins` returns a table:
//!
//! ```lua
//! return {
//!   label = "Count lines",
//!   extensions = { "txt", "md" }, -- absent: any file
//!   folders = false,
//!   run = function(ctx)
//!     local lines = 0
//!     for _, path in ipairs(ctx.paths) do
//!       local text = arke.read(path) or ""
//!       lines = lines + select(2, text:gsub("\n", "\n"))
//!     end
//!     return lines .. " lines"
//!   end,
//! }
//! ```
//!
//! The table is read when a menu is built (once, then cached). `run` gets a table with `paths`
//! (the selection) and `folder` (the folder shown) and may call `arke.toast(text)`,
//! `arke.copy(text)`, `arke.read(path)` and `arke.list(dir)`. It runs on a worker thread, never
//! the UI thread; its messages become one notice, and the last `arke.copy` goes to the clipboard.
//! A script can also return a string, shown as the notice.
//!
//! A `.wasm` file is run with `wasmtime` (from `PATH`, or `ARKE_WASMTIME`): the script gets the
//! selected paths as arguments and `ARKE_FOLDER`, and what it prints becomes the notice. A
//! `foo.json` beside `foo.wasm` may name the command and its extensions:
//!
//! ```json
//! { "label": "Count lines", "extensions": ["txt", "md"], "folders": false }
//! ```
//!
//! Both run outside Arke's UI thread. Lua is embedded (Lua 5.4); Wasm needs the `wasmtime`
//! command installed. The folder is read on a background thread at startup, and again after
//! "Reload plugins"; a script runs only when its command is picked.

use std::cell::{Cell, RefCell};
use std::path::{Path, PathBuf};
use std::rc::Rc;
use std::sync::Arc;
use std::sync::atomic::{AtomicBool, Ordering};

use mlua::{Function, HookTriggers, Lua, Table, Value, VmState};

use crate::explorer::AppEvent;
use crate::shell::Shell;

/// A command a plugin adds.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Plugin {
    /// Where it appears in [`all`].
    pub(crate) index: usize,
    pub(crate) path: PathBuf,
    /// What the menu says.
    pub(crate) label: String,
    pub(crate) description: Option<String>,
    pub(crate) kind: Kind,
    /// Whether it contributes a context-menu command.
    pub(crate) command: bool,
    /// File extensions without the dot; empty for every file.
    pub(crate) extensions: Vec<String>,
    /// Whether a folder selection offers it too.
    pub(crate) folders: bool,
    /// A panel the plugin declares.
    pub(crate) panel: Option<Panel>,
}

/// What kind of value a panel field holds.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum FieldKind {
    Text,
    Toggle,
}

/// An editable field in a plugin panel. Toggle values are stored as `"true"` / `"false"`.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PanelField {
    pub(crate) key: String,
    pub(crate) label: String,
    pub(crate) kind: FieldKind,
    pub(crate) value: String,
}

/// An action button in a plugin panel.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct PanelButton {
    pub(crate) label: String,
    pub(crate) action: String,
}

/// A panel a plugin declares: a title, text, optional fields and optional action buttons.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Panel {
    pub(crate) title: String,
    pub(crate) body: String,
    pub(crate) fields: Vec<PanelField>,
    pub(crate) buttons: Vec<PanelButton>,
}

/// What a panel button's action returns.
#[derive(Clone, Debug, Default, PartialEq, Eq)]
pub(crate) struct PanelActionOut {
    /// A new body, when the action returned one.
    pub(crate) body: Option<String>,
    /// Field values the action returned, as `(key, value)` pairs.
    pub(crate) values: Vec<(String, String)>,
    /// Status lines from `arke.toast` (empty for Wasm).
    pub(crate) status: Vec<String>,
}

/// A script that could not be loaded, shown in Settings › Plugins.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct LoadError {
    pub(crate) path: PathBuf,
    pub(crate) message: String,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Lua,
    Wasm,
}

struct Loaded {
    plugins: Arc<Vec<Plugin>>,
    errors: Arc<Vec<LoadError>>,
}

/// The plugins, by index, loaded once until [`refresh`].
static CACHE: parking_lot::RwLock<Option<Arc<Loaded>>> = parking_lot::RwLock::new(None);
/// One load at a time: the startup warm-up and the first menu must not read the folder twice.
static LOADING: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

/// The plugins a menu can offer now.
pub(crate) fn all() -> Arc<Vec<Plugin>> {
    Arc::clone(&loaded().plugins)
}

/// Scripts that could not be loaded, for Settings › Plugins.
pub(crate) fn errors() -> Arc<Vec<LoadError>> {
    Arc::clone(&loaded().errors)
}

fn loaded() -> Arc<Loaded> {
    if let Some(loaded) = CACHE.read().as_ref() {
        return Arc::clone(loaded);
    }
    let _loading = LOADING.lock();
    if let Some(loaded) = CACHE.read().as_ref() {
        return Arc::clone(loaded);
    }
    let loaded = Arc::new(dir().map_or_else(
        || Loaded {
            plugins: Arc::new(Vec::new()),
            errors: Arc::new(Vec::new()),
        },
        |dir| load_with_errors(&dir),
    ));
    *CACHE.write() = Some(Arc::clone(&loaded));
    loaded
}

/// Reads the plugin folder again, after the user changed a script.
pub(crate) fn refresh() {
    *CACHE.write() = None;
}

/// `%APPDATA%\Arke\plugins` (the portable data folder's `plugins` too). Tests never read the
/// machine's real folder: they load a temporary one with [`load_from`].
pub(crate) fn dir() -> Option<PathBuf> {
    if cfg!(test) {
        return None;
    }
    crate::settings::default_path().and_then(|path| path.parent().map(|dir| dir.join("plugins")))
}

/// Reads the folder on a worker thread at startup, so the first menu doesn't wait for it.
pub(crate) fn warm() {
    if cfg!(test) {
        return;
    }
    crate::explorer::spawn_thread("plugins-load", || {
        let _ = all();
    });
}

/// Whether `plugin` applies to these targets (path, is a folder).
pub(crate) fn applies(plugin: &Plugin, targets: &[(PathBuf, bool)]) -> bool {
    if targets.is_empty()
        || targets
            .iter()
            .any(|(path, _)| arke_core::archive_path::in_archive(path))
    {
        return false;
    }
    if targets.iter().any(|(_, folder)| *folder) && !plugin.folders {
        return false;
    }
    if plugin.extensions.is_empty() {
        return true;
    }
    targets.iter().all(|(path, folder)| {
        if *folder {
            return plugin.folders;
        }
        path.extension().is_some_and(|extension| {
            plugin
                .extensions
                .iter()
                .any(|wanted| extension.eq_ignore_ascii_case(wanted))
        })
    })
}

/// Runs the plugin at `index` on `paths`; messages and errors go to the window as notices.
pub(crate) fn run(
    index: usize,
    paths: Vec<PathBuf>,
    folder: PathBuf,
    shell: Arc<dyn Shell>,
    events: flume::Sender<AppEvent>,
) {
    let Some(plugin) = all().get(index).cloned() else {
        return;
    };
    if !plugin.command || paths.iter().any(|p| arke_core::archive_path::in_archive(p)) {
        return;
    }
    crate::explorer::spawn_thread("plugin-run", move || {
        let result: Result<String, String> = match plugin.kind {
            Kind::Lua => match run_lua(&plugin, &paths, &folder) {
                Ok(out) => {
                    if let Some(text) = out.copied {
                        if let Err(err) = shell.set_clipboard_text(&text) {
                            Err(format!("{}: cannot copy: {err}", plugin.label))
                        } else {
                            Ok(out.messages.join("\n"))
                        }
                    } else {
                        Ok(out.messages.join("\n"))
                    }
                }
                Err(err) => Err(err),
            },
            Kind::Wasm => run_wasm(&plugin, &paths, &folder),
        }
        .map(|text| text.trim().to_owned());
        let notice = match result {
            Ok(text) if text.is_empty() => return,
            Ok(text) => AppEvent::Notice(Ok(text)),
            Err(err) => AppEvent::Notice(Err(err)),
        };
        let _ = events.send(notice);
    });
}

/// What a Lua script asked the host to do.
#[derive(Debug, Default)]
struct LuaOut {
    messages: Vec<String>,
    copied: Option<String>,
}

/// Stops a script that runs away: at most 50 million Lua instructions (the hook runs every
/// 10,000; 5,000 times). A plugin that long is a loop, not a command.
fn guard(lua: &Lua) {
    let calls = Cell::new(0u32);
    let _ = lua.set_hook(
        HookTriggers::new().every_nth_instruction(10_000),
        move |_, _| {
            let count = calls.get() + 1;
            calls.set(count);
            if count > 5_000 {
                Err(mlua::Error::runtime("plugin ran too long"))
            } else {
                Ok(VmState::Continue)
            }
        },
    );
}

/// Builds the `arke` table in `lua` (toast/copy/read/list) and sets it as the global `arke`.
fn lua_env(lua: &Lua, plugin: &Plugin) -> Result<Rc<RefCell<LuaOut>>, String> {
    let arke = lua
        .create_table()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let out = Rc::new(RefCell::new(LuaOut::default()));

    let toast_out = Rc::clone(&out);
    arke.set(
        "toast",
        lua.create_function(move |_, message: String| {
            toast_out.borrow_mut().messages.push(message);
            Ok(())
        })
        .map_err(|err| format!("{}: {err}", plugin.label))?,
    )
    .map_err(|err| format!("{}: {err}", plugin.label))?;

    let copy_out = Rc::clone(&out);
    arke.set(
        "copy",
        lua.create_function(move |_, text: String| {
            copy_out.borrow_mut().copied = Some(text);
            Ok(())
        })
        .map_err(|err| format!("{}: {err}", plugin.label))?,
    )
    .map_err(|err| format!("{}: {err}", plugin.label))?;

    arke.set(
        "read",
        lua.create_function(|_, path: String| {
            // A script works with text, and a huge log would only make the Lua heap huge.
            const MAX: u64 = 4 * 1024 * 1024;
            let meta = std::fs::metadata(&path).ok();
            if meta.is_some_and(|meta| meta.len() > MAX) {
                return Ok(None);
            }
            Ok(std::fs::read_to_string(path).ok())
        })
        .map_err(|err| format!("{}: {err}", plugin.label))?,
    )
    .map_err(|err| format!("{}: {err}", plugin.label))?;

    arke.set(
        "list",
        lua.create_function(|_, dir: String| {
            let names: Vec<String> = std::fs::read_dir(dir).map_or_else(
                |_| Vec::new(),
                |entries| {
                    entries
                        .flatten()
                        .map(|entry| entry.file_name().to_string_lossy().into_owned())
                        .collect()
                },
            );
            Ok(names)
        })
        .map_err(|err| format!("{}: {err}", plugin.label))?,
    )
    .map_err(|err| format!("{}: {err}", plugin.label))?;

    lua.globals()
        .set("arke", arke)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    Ok(out)
}

fn run_lua(plugin: &Plugin, paths: &[PathBuf], folder: &Path) -> Result<LuaOut, String> {
    let source = std::fs::read_to_string(&plugin.path)
        .map_err(|err| format!("{}: {err}", plugin.path.display()))?;
    let lua = Lua::new();
    guard(&lua);
    let out = lua_env(&lua, plugin)?;

    let table: Table = lua
        .load(&source)
        .set_name(plugin.path.to_string_lossy())
        .eval()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let run: Function = table
        .get("run")
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let ctx = lua
        .create_table()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let path_list = lua
        .create_sequence_from(paths.iter().map(|path| path.to_string_lossy().into_owned()))
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    ctx.set("paths", path_list)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    ctx.set("folder", folder.to_string_lossy().into_owned())
        .map_err(|err| format!("{}: {err}", plugin.label))?;

    let returned: Value = run
        .call(ctx)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let mut result = out.borrow().messages.clone();
    if let Some(text) = returned.as_string() {
        result.push(text.to_string_lossy());
    }
    Ok(LuaOut {
        messages: result,
        copied: out.borrow().copied.clone(),
    })
}

fn parse_toggle(value: &str) -> bool {
    value.trim().eq_ignore_ascii_case("true")
}

/// Longest body, field value or status line a panel action may return; longer text is cut.
const PANEL_TEXT_MAX: usize = 64 * 1024;

/// At most this many `arke.toast` lines become a panel action's status.
const PANEL_STATUS_LINES: usize = 100;

fn capped_text(mut text: String) -> String {
    if text.len() <= PANEL_TEXT_MAX {
        return text;
    }
    let mut end = PANEL_TEXT_MAX;
    while !text.is_char_boundary(end) {
        end -= 1;
    }
    text.truncate(end);
    text
}

fn bool_string(on: bool) -> String {
    if on {
        "true".to_owned()
    } else {
        "false".to_owned()
    }
}

/// The panel's field defaults with `values` laid over them, in field order first.
fn panel_pairs(plugin: &Plugin, values: &[(String, String)]) -> Vec<(String, String)> {
    let mut pairs: Vec<(String, String)> = Vec::new();
    if let Some(panel) = &plugin.panel {
        for field in &panel.fields {
            let value = values
                .iter()
                .rev()
                .find(|(key, _)| key == &field.key)
                .map_or_else(|| field.value.clone(), |(_, value)| value.clone());
            pairs.push((field.key.clone(), value));
        }
    }
    for (key, value) in values {
        if !pairs.iter().any(|(known, _)| known == key) {
            pairs.push((key.clone(), value.clone()));
        }
    }
    pairs
}

fn field_kind(plugin: &Plugin, key: &str) -> Option<FieldKind> {
    plugin.panel.as_ref().and_then(|panel| {
        panel
            .fields
            .iter()
            .find(|field| field.key == key)
            .map(|field| field.kind)
    })
}

fn run_lua_panel_action(
    plugin: &Plugin,
    action: &str,
    values: &[(String, String)],
    shell: Arc<dyn Shell>,
    cancel: Option<&AtomicBool>,
) -> Result<PanelActionOut, String> {
    let source = std::fs::read_to_string(&plugin.path)
        .map_err(|err| format!("{}: {err}", plugin.path.display()))?;
    let lua = Lua::new();
    guard(&lua);
    let out = lua_env(&lua, plugin)?;
    let table: Table = lua
        .load(&source)
        .set_name(plugin.path.to_string_lossy())
        .eval()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let panel_action: Function = table
        .get("panel_action")
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let ctx = lua
        .create_table()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    ctx.set("action", action)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let values_table = lua
        .create_table()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    for (key, value) in panel_pairs(plugin, values) {
        match field_kind(plugin, &key) {
            Some(FieldKind::Toggle) => {
                values_table
                    .set(key.as_str(), parse_toggle(&value))
                    .map_err(|err| format!("{}: {err}", plugin.label))?;
            }
            Some(FieldKind::Text) | None => {
                values_table
                    .set(key.as_str(), value.as_str())
                    .map_err(|err| format!("{}: {err}", plugin.label))?;
            }
        }
    }
    ctx.set("values", values_table)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let paths = lua
        .create_table()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    ctx.set("paths", paths)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    ctx.set("folder", "")
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let returned: Value = panel_action
        .call(ctx)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let mut result = PanelActionOut {
        status: out
            .borrow()
            .messages
            .iter()
            .take(PANEL_STATUS_LINES)
            .map(|line| capped_text(line.clone()))
            .collect(),
        ..PanelActionOut::default()
    };
    match returned {
        Value::String(text) => result.body = Some(capped_text(text.to_string_lossy())),
        Value::Table(returned) => {
            if let Ok(Some(body)) = returned.get::<Option<String>>("body") {
                result.body = Some(capped_text(body));
            }
            if let Ok(Some(values)) = returned.get::<Option<Table>>("values") {
                for pair in values.pairs::<Value, Value>() {
                    let Ok((key, value)) = pair else {
                        continue;
                    };
                    let Some(key) = key.as_string().map(mlua::String::to_string_lossy) else {
                        continue;
                    };
                    let Some(kind) = field_kind(plugin, &key) else {
                        continue;
                    };
                    let converted = match value {
                        Value::String(text) => {
                            let text = text.to_string_lossy();
                            if kind == FieldKind::Toggle {
                                bool_string(parse_toggle(&text))
                            } else {
                                capped_text(text)
                            }
                        }
                        Value::Boolean(on) => bool_string(on),
                        _ => continue,
                    };
                    result.values.push((key, converted));
                }
            }
        }
        _ => {}
    }
    if let Some(text) = out.borrow().copied.clone()
        && !cancel.is_some_and(|cancel| cancel.load(Ordering::Relaxed))
    {
        shell
            .set_clipboard_text(&text)
            .map_err(|err| format!("{}: cannot copy: {err}", plugin.label))?;
    }
    Ok(result)
}

fn panel_values_json(plugin: &Plugin, values: &[(String, String)]) -> String {
    let mut map = serde_json::Map::new();
    for (key, value) in panel_pairs(plugin, values) {
        let value = match field_kind(plugin, &key) {
            Some(FieldKind::Toggle) => serde_json::Value::Bool(parse_toggle(&value)),
            Some(FieldKind::Text) | None => serde_json::Value::String(value),
        };
        map.insert(key, value);
    }
    serde_json::Value::Object(map).to_string()
}

fn run_wasm_panel_action(
    plugin: &Plugin,
    action: &str,
    values: &[(String, String)],
) -> Result<PanelActionOut, String> {
    let values = panel_values_json(plugin, values);
    let output = run_wasm_with(plugin, &[], Path::new(""), Some((action, &values)))?;
    Ok(PanelActionOut {
        body: Some(capped_text(output.trim().to_owned())),
        ..PanelActionOut::default()
    })
}

/// Runs a panel button's action on a worker thread: returns the new body, changed field values
/// and status lines; `arke.copy` goes to the clipboard through `shell`. When `cancel` is set
/// meanwhile, a finishing action leaves the clipboard alone.
pub(crate) fn run_panel_action_until(
    plugin: &Plugin,
    action: &str,
    values: &[(String, String)],
    shell: Arc<dyn Shell>,
    cancel: Option<&AtomicBool>,
) -> Result<PanelActionOut, String> {
    match plugin.kind {
        Kind::Lua => run_lua_panel_action(plugin, action, values, shell, cancel),
        Kind::Wasm => run_wasm_panel_action(plugin, action, values),
    }
}

fn run_wasm(plugin: &Plugin, paths: &[PathBuf], folder: &Path) -> Result<String, String> {
    run_wasm_with(plugin, paths, folder, None)
}

/// Fuel for a Wasm plugin, comparable to the Lua instruction guard above. Running out stops a
/// runaway loop instead of spinning its worker thread forever.
const WASM_FUEL: u64 = 50_000_000;

fn wasm_error(plugin: &Plugin, err: wasmi::Error) -> String {
    if matches!(err.as_trap_code(), Some(wasmi::TrapCode::OutOfFuel)) {
        format!("{}: plugin ran too long", plugin.label)
    } else {
        format!("{}: {err}", plugin.label)
    }
}

fn run_wasm_with(
    plugin: &Plugin,
    paths: &[PathBuf],
    folder: &Path,
    panel: Option<(&str, &str)>,
) -> Result<String, String> {
    use wasmi_wasi::sync::WasiCtxBuilder;
    use wasmi_wasi::wasi_common::pipe::WritePipe;

    let bytes =
        std::fs::read(&plugin.path).map_err(|err| format!("{}: {err}", plugin.path.display()))?;
    let mut config = wasmi::Config::default();
    config.consume_fuel(true);
    let engine = wasmi::Engine::new(&config);
    let module = wasmi::Module::new(&engine, &bytes[..])
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let stdout = WritePipe::new_in_memory();
    let mut builder = WasiCtxBuilder::new();
    let args: Vec<String> = std::iter::once(plugin.path.to_string_lossy().into_owned())
        .chain(paths.iter().map(|path| path.to_string_lossy().into_owned()))
        .collect();
    builder
        .args(&args)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    builder
        .env("ARKE_FOLDER", &folder.to_string_lossy())
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    if let Some((action, values)) = panel {
        builder
            .env("ARKE_PANEL_ACTION", action)
            .map_err(|err| format!("{}: {err}", plugin.label))?;
        builder
            .env("ARKE_PANEL_VALUES", values)
            .map_err(|err| format!("{}: {err}", plugin.label))?;
    }
    builder.stdout(Box::new(stdout.clone()));
    let ctx = builder.build();
    let mut store = wasmi::Store::new(&engine, ctx);
    store
        .set_fuel(WASM_FUEL)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let mut linker = wasmi::Linker::new(&engine);
    wasmi_wasi::sync::add_to_linker(&mut linker, |ctx| ctx)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let instance = linker
        .instantiate_and_start(&mut store, &module)
        .map_err(|err| wasm_error(plugin, err))?;
    // WASI commands export `_start`; it is not the module's start section, so call it here as
    // `wasmtime run` did.
    if let Ok(start) = instance.get_typed_func::<(), ()>(&store, "_start") {
        start
            .call(&mut store, ())
            .map_err(|err| wasm_error(plugin, err))?;
    }
    drop(store);
    let bytes = stdout
        .try_into_inner()
        .map_err(|_still| format!("{}: output was still in use", plugin.label))?
        .into_inner();
    Ok(String::from_utf8_lossy(&bytes).into_owned())
}

fn load_with_errors(dir: &Path) -> Loaded {
    let mut errors = Vec::new();
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Loaded {
            plugins: Arc::new(Vec::new()),
            errors: Arc::new(errors),
        };
    };
    let mut paths: Vec<PathBuf> = entries
        .flatten()
        .map(|entry| entry.path())
        .filter(|path| {
            path.extension().is_some_and(|extension| {
                extension.eq_ignore_ascii_case("lua") || extension.eq_ignore_ascii_case("wasm")
            })
        })
        .collect();
    paths.sort_by_cached_key(|path| path.file_name().map(|n| n.to_string_lossy().to_lowercase()));
    let mut plugins = Vec::new();
    for path in paths {
        let kind = if path
            .extension()
            .is_some_and(|extension| extension.eq_ignore_ascii_case("lua"))
        {
            Kind::Lua
        } else {
            Kind::Wasm
        };
        let mut plugin = match load_one(path.clone(), kind) {
            Ok(plugin) => plugin,
            Err(message) => {
                log::warn!("plugin {} was skipped: {message}", path.display());
                errors.push(LoadError { path, message });
                continue;
            }
        };
        plugin.index = plugins.len();
        plugins.push(plugin);
    }
    Loaded {
        plugins: Arc::new(plugins),
        errors: Arc::new(errors),
    }
}

/// The loaded plugins, without the errors (tests only).
#[cfg(test)]
pub(crate) fn load_from(dir: &Path) -> Vec<Plugin> {
    (*load_with_errors(dir).plugins).clone()
}

#[expect(
    clippy::too_many_lines,
    reason = "one loader for the Lua and Wasm plugin formats"
)]
fn load_one(path: PathBuf, kind: Kind) -> Result<Plugin, String> {
    let label = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let mut plugin = Plugin {
        index: 0,
        path: path.clone(),
        label,
        description: None,
        kind,
        command: kind == Kind::Wasm,
        extensions: Vec::new(),
        folders: false,
        panel: None,
    };
    match kind {
        Kind::Lua => {
            let source = std::fs::read_to_string(&path)
                .map_err(|err| format!("{}: {err}", path.display()))?;
            let lua = Lua::new();
            guard(&lua);
            let table: Table = lua
                .load(&source)
                .set_name(path.to_string_lossy())
                .eval()
                .map_err(|err| format!("{}: {err}", path.display()))?;
            plugin.command = table
                .get::<Option<Function>>("run")
                .map_err(|err| format!("{}: {err}", path.display()))?
                .is_some();
            if let Ok(Some(label)) = table.get::<Option<String>>("label") {
                plugin.label = label;
            } else if let Ok(Some(label)) = table.get::<Option<String>>("name") {
                plugin.label = label;
            }
            plugin.description = table.get::<Option<String>>("description").ok().flatten();
            if let Ok(Some(panel)) = table.get::<Option<Table>>("panel") {
                let title = panel
                    .get::<Option<String>>("title")
                    .ok()
                    .flatten()
                    .unwrap_or_else(|| plugin.label.clone());
                let body = panel
                    .get::<Option<String>>("body")
                    .ok()
                    .flatten()
                    .unwrap_or_default();
                let fields = lua_panel_fields(&panel);
                let buttons = lua_panel_buttons(&panel);
                if !body.trim().is_empty() || !fields.is_empty() || !buttons.is_empty() {
                    if !buttons.is_empty()
                        && table
                            .get::<Option<Function>>("panel_action")
                            .ok()
                            .flatten()
                            .is_none()
                    {
                        return Err(format!(
                            "{}: a panel with buttons needs a panel_action function",
                            path.display()
                        ));
                    }
                    plugin.panel = Some(Panel {
                        title,
                        body,
                        fields,
                        buttons,
                    });
                }
            }
            if !plugin.command && plugin.panel.is_none() {
                return Err(format!(
                    "{}: a plugin needs a run function or a panel",
                    path.display()
                ));
            }
            plugin.extensions = table
                .get::<Option<Vec<String>>>("extensions")
                .ok()
                .flatten()
                .unwrap_or_default()
                .into_iter()
                .map(|extension| extension.trim_start_matches('.').to_lowercase())
                .filter(|extension| !extension.is_empty())
                .collect();
            plugin.folders = table
                .get::<Option<bool>>("folders")
                .ok()
                .flatten()
                .unwrap_or(false);
        }
        Kind::Wasm => {
            // The sidecar is optional: a .wasm alone still makes a command for files.
            if let Ok(text) = std::fs::read_to_string(path.with_extension("json"))
                && let Ok(manifest) = serde_json::from_str::<serde_json::Value>(&text)
            {
                if let Some(label) = manifest["label"].as_str() {
                    label.clone_into(&mut plugin.label);
                }
                plugin.description = manifest["description"].as_str().map(str::to_owned);
                plugin.extensions = manifest["extensions"].as_array().map_or_default(|list| {
                    list.iter()
                        .filter_map(|value| value.as_str())
                        .map(|extension| extension.trim_start_matches('.').to_lowercase())
                        .filter(|extension| !extension.is_empty())
                        .collect()
                });
                plugin.folders = manifest["folders"].as_bool().unwrap_or(false);
                let panel = &manifest["panel"];
                if panel.is_object() {
                    let title = panel["title"]
                        .as_str()
                        .map_or_else(|| plugin.label.clone(), str::to_owned);
                    let body = panel["body"].as_str().unwrap_or_default().to_owned();
                    let fields = json_panel_fields(panel.get("fields"));
                    let buttons = json_panel_buttons(panel.get("buttons"));
                    if !body.trim().is_empty() || !fields.is_empty() || !buttons.is_empty() {
                        plugin.panel = Some(Panel {
                            title,
                            body,
                            fields,
                            buttons,
                        });
                    }
                }
            }
        }
    }
    Ok(plugin)
}

fn lua_panel_fields(panel: &Table) -> Vec<PanelField> {
    let Ok(Some(fields)) = panel.get::<Option<Table>>("fields") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for value in fields.sequence_values::<Value>() {
        let Ok(Value::Table(entry)) = value else {
            continue;
        };
        let Some(key) = entry
            .get::<Option<String>>("key")
            .ok()
            .flatten()
            .filter(|key| !key.trim().is_empty())
        else {
            continue;
        };
        let label = entry
            .get::<Option<String>>("label")
            .ok()
            .flatten()
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| key.clone());
        let kind = match entry
            .get::<Option<String>>("kind")
            .ok()
            .flatten()
            .as_deref()
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("toggle") => FieldKind::Toggle,
            _ => FieldKind::Text,
        };
        let raw = entry.get::<Value>("value").ok();
        let value = match (kind, raw) {
            (FieldKind::Toggle | FieldKind::Text, Some(Value::Boolean(on))) => bool_string(on),
            (FieldKind::Toggle, Some(Value::String(text))) => {
                bool_string(parse_toggle(&text.to_string_lossy()))
            }
            (FieldKind::Toggle, _) => bool_string(false),
            (FieldKind::Text, Some(Value::String(text))) => text.to_string_lossy(),
            (FieldKind::Text, _) => String::new(),
        };
        if out.iter().any(|field: &PanelField| field.key == key) {
            continue;
        }
        out.push(PanelField {
            key,
            label,
            kind,
            value,
        });
    }
    out
}

fn lua_panel_buttons(panel: &Table) -> Vec<PanelButton> {
    let Ok(Some(buttons)) = panel.get::<Option<Table>>("buttons") else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for value in buttons.sequence_values::<Value>() {
        let Ok(Value::Table(entry)) = value else {
            continue;
        };
        let Some(action) = entry
            .get::<Option<String>>("action")
            .ok()
            .flatten()
            .filter(|action| !action.trim().is_empty())
        else {
            continue;
        };
        let label = entry
            .get::<Option<String>>("label")
            .ok()
            .flatten()
            .filter(|label| !label.trim().is_empty())
            .unwrap_or_else(|| action.clone());
        out.push(PanelButton { label, action });
    }
    out
}

fn json_panel_fields(value: Option<&serde_json::Value>) -> Vec<PanelField> {
    let Some(fields) = value.and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in fields {
        let Some(key) = entry
            .get("key")
            .and_then(serde_json::Value::as_str)
            .filter(|key| !key.trim().is_empty())
            .map(str::to_owned)
        else {
            continue;
        };
        let label = entry
            .get("label")
            .and_then(serde_json::Value::as_str)
            .filter(|label| !label.trim().is_empty())
            .map_or_else(|| key.clone(), str::to_owned);
        let kind = match entry
            .get("kind")
            .and_then(serde_json::Value::as_str)
            .map(str::trim)
            .map(str::to_ascii_lowercase)
            .as_deref()
        {
            Some("toggle") => FieldKind::Toggle,
            _ => FieldKind::Text,
        };
        let raw = entry.get("value");
        let value = match (kind, raw) {
            (FieldKind::Toggle | FieldKind::Text, Some(serde_json::Value::Bool(on))) => {
                bool_string(*on)
            }
            (FieldKind::Toggle, Some(serde_json::Value::String(text))) => {
                bool_string(parse_toggle(text))
            }
            (FieldKind::Toggle, _) => bool_string(false),
            (FieldKind::Text, Some(serde_json::Value::String(text))) => text.clone(),
            (FieldKind::Text, _) => String::new(),
        };
        if out.iter().any(|field: &PanelField| field.key == key) {
            continue;
        }
        out.push(PanelField {
            key,
            label,
            kind,
            value,
        });
    }
    out
}

fn json_panel_buttons(value: Option<&serde_json::Value>) -> Vec<PanelButton> {
    let Some(buttons) = value.and_then(serde_json::Value::as_array) else {
        return Vec::new();
    };
    let mut out = Vec::new();
    for entry in buttons {
        let Some(action) = entry
            .get("action")
            .and_then(serde_json::Value::as_str)
            .filter(|action| !action.trim().is_empty())
            .map(str::to_owned)
        else {
            continue;
        };
        let label = entry
            .get("label")
            .and_then(serde_json::Value::as_str)
            .filter(|label| !label.trim().is_empty())
            .map_or_else(|| action.clone(), str::to_owned);
        out.push(PanelButton { label, action });
    }
    out
}

#[cfg(test)]
mod tests {
    use super::*;

    fn plugin_dir(files: &[(&str, &str)]) -> tempfile::TempDir {
        let dir = tempfile::Builder::new()
            .prefix("arke-plugins-")
            .tempdir()
            .unwrap();
        for (name, text) in files {
            std::fs::write(dir.path().join(name), text).unwrap();
        }
        dir
    }

    fn run_panel_action(
        plugin: &Plugin,
        action: &str,
        values: &[(String, String)],
        shell: Arc<dyn Shell>,
    ) -> Result<PanelActionOut, String> {
        run_panel_action_until(plugin, action, values, shell, None)
    }

    #[test]
    fn a_lua_script_becomes_a_command_and_runs() {
        let dir = plugin_dir(&[
            (
                "hello.lua",
                r#"
                return {
                    label = "Say hello",
                    extensions = { "txt", ".md" },
                    folders = true,
                    run = function(ctx)
                        arke.copy("hello " .. ctx.folder)
                        arke.toast(#ctx.paths .. " files")
                        return "done"
                    end,
                }
                "#,
            ),
            ("notes.txt", "not a plugin"),
        ]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let plugin = &plugins[0];
        assert_eq!(plugin.label, "Say hello");
        assert_eq!(plugin.extensions, ["txt", "md"]);
        assert!(plugin.folders);
        let out = run_lua(plugin, &[PathBuf::from(r"C:\a.txt")], Path::new(r"C:\work")).unwrap();
        assert_eq!(out.messages, ["1 files", "done"]);
        assert_eq!(out.copied.as_deref(), Some(r"hello C:\work"));
    }

    #[test]
    fn a_script_without_run_or_panel_is_an_error() {
        let dir = plugin_dir(&[("fragment.lua", "return { label = 'x' }")]);
        assert!(load_from(dir.path()).is_empty());
        let loaded = load_with_errors(dir.path());
        assert_eq!(loaded.errors.len(), 1);
        assert!(loaded.errors[0].message.contains("run function or a panel"));
    }

    #[test]
    fn a_panel_only_plugin_loads_without_a_command() {
        let dir = plugin_dir(&[(
            "panel.lua",
            r#"
            return {
                description = "A read-only panel",
                panel = { title = "Notes", body = "Hello from the plugin" },
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        assert!(!plugins[0].command);
        assert_eq!(
            plugins[0].panel,
            Some(Panel {
                title: "Notes".into(),
                body: "Hello from the plugin".into(),
                fields: Vec::new(),
                buttons: Vec::new(),
            })
        );
        assert_eq!(plugins[0].description.as_deref(), Some("A read-only panel"));
    }

    #[test]
    fn a_lua_panel_parses_fields_buttons_and_actions() {
        let dir = plugin_dir(&[(
            "settings.lua",
            r#"
            return {
                panel = {
                    title = "Greeting",
                    body = "Hello",
                    fields = {
                        { key = "name", label = "Name", kind = "text", value = "World" },
                        { key = "loud", label = "Loud", kind = "toggle", value = true },
                        { key = "empty", label = "Empty" },
                        { key = "quiet", kind = "toggle" },
                        { key = "name", label = "Again", value = "Dup" },
                        { label = "No key" },
                        "not a table",
                    },
                    buttons = {
                        { label = "Say", action = "say" },
                        { action = "reset" },
                        { label = "No action" },
                    },
                },
                panel_action = function(ctx) return "ok" end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let panel = plugins[0].panel.as_ref().unwrap();
        assert_eq!(panel.title, "Greeting");
        assert_eq!(
            panel.fields,
            [
                PanelField {
                    key: "name".into(),
                    label: "Name".into(),
                    kind: FieldKind::Text,
                    value: "World".into(),
                },
                PanelField {
                    key: "loud".into(),
                    label: "Loud".into(),
                    kind: FieldKind::Toggle,
                    value: "true".into(),
                },
                PanelField {
                    key: "empty".into(),
                    label: "Empty".into(),
                    kind: FieldKind::Text,
                    value: String::new(),
                },
                PanelField {
                    key: "quiet".into(),
                    label: "quiet".into(),
                    kind: FieldKind::Toggle,
                    value: "false".into(),
                },
            ]
        );
        assert_eq!(
            panel.buttons,
            [
                PanelButton {
                    label: "Say".into(),
                    action: "say".into(),
                },
                PanelButton {
                    label: "reset".into(),
                    action: "reset".into(),
                },
            ]
        );
    }

    #[test]
    fn a_lua_panel_with_buttons_needs_panel_action() {
        let dir = plugin_dir(&[(
            "broken.lua",
            r#"
            return {
                panel = {
                    title = "Broken",
                    body = "Press me",
                    buttons = { { label = "Go", action = "go" } },
                },
            }
            "#,
        )]);
        assert!(load_from(dir.path()).is_empty());
        let loaded = load_with_errors(dir.path());
        assert_eq!(loaded.errors.len(), 1);
        assert!(
            loaded.errors[0]
                .message
                .contains("a panel with buttons needs a panel_action function"),
            "{}",
            loaded.errors[0].message
        );
    }

    #[test]
    fn a_lua_panel_action_returns_body_values_and_status() {
        let dir = plugin_dir(&[(
            "action.lua",
            r#"
            return {
                panel = {
                    title = "Greeter",
                    body = "Start",
                    fields = {
                        { key = "name", label = "Name", kind = "text", value = "World" },
                        { key = "loud", label = "Loud", kind = "toggle", value = false },
                    },
                    buttons = {
                        { label = "Greet", action = "greet" },
                        { label = "Reset", action = "reset" },
                    },
                },
                panel_action = function(ctx)
                    if ctx.action == "greet" then
                        local name = ctx.values.name
                        local loud = ctx.values.loud
                        arke.toast("greeted " .. name)
                        arke.copy("hello " .. name)
                        if loud then
                            return { body = "HELLO " .. name, values = { loud = false, name = name .. "!" } }
                        end
                        return "Hello " .. name
                    end
                    arke.toast("reset")
                    return { body = "Start", values = { loud = true } }
                end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let plugin = &plugins[0];
        let shell = Arc::new(crate::tests::FakeShell::default());
        let concrete = Arc::clone(&shell);
        let shell_dyn: Arc<dyn Shell> = concrete;
        let out = run_panel_action(
            plugin,
            "greet",
            &[
                ("name".into(), "Ada".into()),
                ("loud".into(), "true".into()),
            ],
            Arc::clone(&shell_dyn),
        )
        .unwrap();
        assert_eq!(out.body.as_deref(), Some("HELLO Ada"));
        let mut values = out.values;
        values.sort();
        assert_eq!(
            values,
            [
                ("loud".to_owned(), "false".to_owned()),
                ("name".to_owned(), "Ada!".to_owned()),
            ]
        );
        assert_eq!(out.status, ["greeted Ada"]);
        assert_eq!(shell.text_on_clipboard().as_deref(), Some("hello Ada"));

        let out = run_panel_action(
            plugin,
            "greet",
            &[
                ("name".into(), "Ada".into()),
                ("loud".into(), "false".into()),
            ],
            Arc::clone(&shell_dyn),
        )
        .unwrap();
        assert_eq!(out.body.as_deref(), Some("Hello Ada"));
        assert!(out.values.is_empty());
        assert_eq!(out.status, ["greeted Ada"]);

        let out = run_panel_action(plugin, "reset", &[], shell_dyn).unwrap();
        assert_eq!(out.body.as_deref(), Some("Start"));
        assert_eq!(out.values, [("loud".to_owned(), "true".to_owned())]);
        assert_eq!(out.status, ["reset"]);
    }

    #[test]
    fn a_lua_panel_action_can_be_stopped() {
        let dir = plugin_dir(&[(
            "spin.lua",
            r#"
            return {
                panel = {
                    title = "Spin",
                    body = "Press",
                    buttons = { { label = "Spin", action = "spin" } },
                },
                panel_action = function() while true do end end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let err = run_panel_action(
            &plugins[0],
            "spin",
            &[],
            Arc::new(crate::tests::FakeShell::default()),
        )
        .unwrap_err();
        assert!(err.contains("too long"), "{err}");
    }

    #[test]
    fn a_wasm_sidecar_names_it() {
        let dir = plugin_dir(&[
            ("count.wasm", ""),
            (
                "count.json",
                r#"{"label":"Count text","description":"Counts lines","extensions":[".txt"],"folders":false,"panel":{"title":"Count","body":"Pick text files."}}"#,
            ),
        ]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        assert_eq!(plugins[0].label, "Count text");
        assert_eq!(plugins[0].description.as_deref(), Some("Counts lines"));
        assert_eq!(plugins[0].extensions, ["txt"]);
        assert_eq!(plugins[0].kind, Kind::Wasm);
        assert_eq!(
            plugins[0].panel,
            Some(Panel {
                title: "Count".into(),
                body: "Pick text files.".into(),
                fields: Vec::new(),
                buttons: Vec::new(),
            })
        );
    }

    #[test]
    fn a_wasm_sidecar_parses_panel_fields_and_buttons() {
        let dir = plugin_dir(&[
            ("greeter.wasm", ""),
            (
                "greeter.json",
                r#"{"label":"Greeter","panel":{"title":"Greet","body":"Ready","fields":[{"key":"name","label":"Name","kind":"text","value":"World"},{"key":"loud","label":"Loud","kind":"toggle","value":true},{"key":"quiet","kind":"toggle"},{"key":"name","label":"Again","value":"Dup"},{"label":"No key"}],"buttons":[{"label":"Say","action":"say"},{"action":"reset"},{"label":"No action"}]}}"#,
            ),
        ]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let panel = plugins[0].panel.as_ref().unwrap();
        assert_eq!(
            panel.fields,
            [
                PanelField {
                    key: "name".into(),
                    label: "Name".into(),
                    kind: FieldKind::Text,
                    value: "World".into(),
                },
                PanelField {
                    key: "loud".into(),
                    label: "Loud".into(),
                    kind: FieldKind::Toggle,
                    value: "true".into(),
                },
                PanelField {
                    key: "quiet".into(),
                    label: "quiet".into(),
                    kind: FieldKind::Toggle,
                    value: "false".into(),
                },
            ]
        );
        assert_eq!(
            panel.buttons,
            [
                PanelButton {
                    label: "Say".into(),
                    action: "say".into(),
                },
                PanelButton {
                    label: "reset".into(),
                    action: "reset".into(),
                },
            ]
        );
    }

    #[test]
    fn wasm_panel_action_values_are_typed_by_field_kind() {
        let plugin = Plugin {
            index: 0,
            path: PathBuf::from("greeter.wasm"),
            label: "Greeter".into(),
            description: None,
            kind: Kind::Wasm,
            command: false,
            extensions: Vec::new(),
            folders: false,
            panel: Some(Panel {
                title: "Greet".into(),
                body: String::new(),
                fields: vec![
                    PanelField {
                        key: "name".into(),
                        label: "Name".into(),
                        kind: FieldKind::Text,
                        value: "World".into(),
                    },
                    PanelField {
                        key: "loud".into(),
                        label: "Loud".into(),
                        kind: FieldKind::Toggle,
                        value: "false".into(),
                    },
                ],
                buttons: vec![PanelButton {
                    label: "Say".into(),
                    action: "say".into(),
                }],
            }),
        };
        let json = panel_values_json(
            &plugin,
            &[
                ("name".into(), "Ada".into()),
                ("loud".into(), "true".into()),
            ],
        );
        let value: serde_json::Value = serde_json::from_str(&json).unwrap();
        assert_eq!(value, serde_json::json!({"name": "Ada", "loud": true}));
    }

    #[test]
    fn a_lua_panel_action_ignores_unknown_keys_and_caps_text() {
        let dir = plugin_dir(&[(
            "caps.lua",
            r#"
            return {
                panel = {
                    title = "Caps",
                    body = "Start",
                    fields = { { key = "name", kind = "text", value = "" } },
                    buttons = { { label = "Go", action = "go" } },
                },
                panel_action = function()
                    local long = string.rep("x", 70000)
                    arke.toast(long)
                    return {
                        body = long,
                        values = { name = long, typo = long },
                    }
                end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let out = run_panel_action(
            &plugins[0],
            "go",
            &[],
            Arc::new(crate::tests::FakeShell::default()),
        )
        .unwrap();
        assert_eq!(out.body.as_deref().map(str::len), Some(PANEL_TEXT_MAX));
        assert_eq!(
            out.values,
            [("name".to_owned(), "x".repeat(PANEL_TEXT_MAX))]
        );
        assert_eq!(out.status[0].len(), PANEL_TEXT_MAX);
    }

    #[test]
    fn a_cancelled_lua_panel_action_does_not_copy() {
        let dir = plugin_dir(&[(
            "copy.lua",
            r#"
            return {
                panel = {
                    title = "Copy",
                    body = "Press",
                    buttons = { { label = "Copy", action = "copy" } },
                },
                panel_action = function()
                    arke.copy("late")
                    return "done"
                end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let shell = Arc::new(crate::tests::FakeShell::default());
        let concrete = Arc::clone(&shell);
        let shell_dyn: Arc<dyn Shell> = concrete;
        let cancel = AtomicBool::new(true);
        let _ = run_panel_action_until(&plugins[0], "copy", &[], shell_dyn, Some(&cancel)).unwrap();
        assert_eq!(shell.text_on_clipboard(), None);
    }

    #[test]
    fn a_runaway_script_is_stopped() {
        let dir = plugin_dir(&[(
            "spin.lua",
            r"
            return {
                run = function() while true do end end,
            }
            ",
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let err = run_lua(&plugins[0], &[], Path::new(r"C:\work")).unwrap_err();
        assert!(err.contains("too long"), "{err}");
    }

    #[test]
    fn a_wasm_plugin_runs_with_the_built_in_interpreter() {
        // (module (func (export "_start"))) — no imports, so no WASI functions are needed.
        const EMPTY_START: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // magic and version
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00, // type: () -> ()
            0x03, 0x02, 0x01, 0x00, // function 0 uses type 0
            0x07, 0x0a, 0x01, 0x06, b'_', b's', b't', b'a', b'r', b't', 0x00,
            0x00, // export _start
            0x0a, 0x04, 0x01, 0x02, 0x00, 0x0b, // code: no locals, end
        ];
        let dir = plugin_dir(&[]);
        let path = dir.path().join("empty.wasm");
        std::fs::write(&path, EMPTY_START).unwrap();
        let plugin = Plugin {
            index: 0,
            path,
            label: "Empty".into(),
            description: None,
            kind: Kind::Wasm,
            command: true,
            extensions: Vec::new(),
            folders: false,
            panel: None,
        };
        assert_eq!(
            run_wasm(&plugin, &[], Path::new(r"C:\work")),
            Ok(String::new())
        );
    }

    #[test]
    fn a_runaway_wasm_plugin_is_stopped() {
        // (module (func (export "_start") (loop $l (br $l))))
        const LOOP_START: &[u8] = &[
            0x00, 0x61, 0x73, 0x6d, 0x01, 0x00, 0x00, 0x00, // magic and version
            0x01, 0x04, 0x01, 0x60, 0x00, 0x00, // type: () -> ()
            0x03, 0x02, 0x01, 0x00, // function 0 uses type 0
            0x07, 0x0a, 0x01, 0x06, b'_', b's', b't', b'a', b'r', b't', 0x00,
            0x00, // export _start
            0x0a, 0x09, 0x01, 0x07, 0x00, 0x03, 0x40, 0x0c, 0x00, 0x0b,
            0x0b, // code: loop, br 0, end loop, end
        ];
        let dir = plugin_dir(&[]);
        let path = dir.path().join("spin.wasm");
        std::fs::write(&path, LOOP_START).unwrap();
        let plugin = Plugin {
            index: 0,
            path,
            label: "Spin".into(),
            description: None,
            kind: Kind::Wasm,
            command: true,
            extensions: Vec::new(),
            folders: false,
            panel: None,
        };
        let err = run_wasm(&plugin, &[], Path::new(r"C:\work")).unwrap_err();
        assert!(err.contains("too long"), "{err}");
    }

    #[test]
    fn extensions_and_folders_choose_where_a_plugin_applies() {
        let plugin = Plugin {
            index: 0,
            path: PathBuf::new(),
            label: String::new(),
            description: None,
            kind: Kind::Lua,
            command: true,
            extensions: vec!["txt".into()],
            folders: false,
            panel: None,
        };
        assert!(applies(&plugin, &[(PathBuf::from(r"C:\a.TXT"), false)]));
        assert!(!applies(&plugin, &[(PathBuf::from(r"C:\a.zip"), false)]));
        assert!(!applies(&plugin, &[(PathBuf::from(r"C:\folder"), true)]));
        assert!(!applies(&plugin, &[]));
    }
}
