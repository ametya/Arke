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
    /// A read-only panel the plugin declares.
    pub(crate) panel: Option<Panel>,
}

/// A read-only panel a plugin declares: a title and the text the host draws.
#[derive(Clone, Debug, PartialEq, Eq)]
pub(crate) struct Panel {
    pub(crate) title: String,
    pub(crate) body: String,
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

fn run_lua(plugin: &Plugin, paths: &[PathBuf], folder: &Path) -> Result<LuaOut, String> {
    let source = std::fs::read_to_string(&plugin.path)
        .map_err(|err| format!("{}: {err}", plugin.path.display()))?;
    let lua = Lua::new();
    guard(&lua);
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

fn run_wasm(plugin: &Plugin, paths: &[PathBuf], folder: &Path) -> Result<String, String> {
    use wasmi_wasi::sync::WasiCtxBuilder;
    use wasmi_wasi::wasi_common::pipe::WritePipe;

    let bytes =
        std::fs::read(&plugin.path).map_err(|err| format!("{}: {err}", plugin.path.display()))?;
    let engine = wasmi::Engine::default();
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
    builder.stdout(Box::new(stdout.clone()));
    let ctx = builder.build();
    let mut store = wasmi::Store::new(&engine, ctx);
    let mut linker = wasmi::Linker::new(&engine);
    wasmi_wasi::sync::add_to_linker(&mut linker, |ctx| ctx)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    let instance = linker
        .instantiate_and_start(&mut store, &module)
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    // WASI commands export `_start`; it is not the module's start section, so call it here as
    // `wasmtime run` did.
    if let Ok(start) = instance.get_typed_func::<(), ()>(&store, "_start") {
        start
            .call(&mut store, ())
            .map_err(|err| format!("{}: {err}", plugin.label))?;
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
fn load_from(dir: &Path) -> Vec<Plugin> {
    (*load_with_errors(dir).plugins).clone()
}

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
                let body = panel.get::<Option<String>>("body").ok().flatten();
                if let Some(body) = body.filter(|body| !body.trim().is_empty()) {
                    plugin.panel = Some(Panel { title, body });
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
                if let (Some(title), Some(body)) = (
                    manifest["panel"]["title"].as_str(),
                    manifest["panel"]["body"].as_str(),
                ) && !body.trim().is_empty()
                {
                    plugin.panel = Some(Panel {
                        title: title.to_owned(),
                        body: body.to_owned(),
                    });
                }
            }
        }
    }
    Ok(plugin)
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
            })
        );
        assert_eq!(plugins[0].description.as_deref(), Some("A read-only panel"));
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
            })
        );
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
