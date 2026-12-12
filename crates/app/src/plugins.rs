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
use rust_i18n::t;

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
    pub(crate) kind: Kind,
    /// File extensions without the dot; empty for every file.
    pub(crate) extensions: Vec<String>,
    /// Whether a folder selection offers it too.
    pub(crate) folders: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Kind {
    Lua,
    Wasm,
}

/// The plugins, by index, loaded once until [`refresh`].
static CACHE: parking_lot::RwLock<Option<Arc<Vec<Plugin>>>> = parking_lot::RwLock::new(None);
/// One load at a time: the startup warm-up and the first menu must not read the folder twice.
static LOADING: parking_lot::Mutex<()> = parking_lot::Mutex::new(());

/// The plugins a menu can offer now.
pub(crate) fn all() -> Arc<Vec<Plugin>> {
    if let Some(plugins) = CACHE.read().as_ref() {
        return Arc::clone(plugins);
    }
    let _loading = LOADING.lock();
    if let Some(plugins) = CACHE.read().as_ref() {
        return Arc::clone(plugins);
    }
    let loaded = Arc::new(dir().map_or_else(Vec::new, |dir| load_from(&dir)));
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
    if targets.is_empty() {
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
    let Some(runtime) = wasmtime() else {
        return Err(t!("plugins.no_wasmtime").into_owned());
    };
    let output = std::process::Command::new(runtime)
        .arg("run")
        .arg(&plugin.path)
        .args(paths)
        .env("ARKE_FOLDER", folder)
        .output()
        .map_err(|err| format!("{}: {err}", plugin.label))?;
    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        return Err(format!(
            "{}: {}",
            plugin.label,
            stderr.trim().lines().next().unwrap_or("failed")
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).into_owned())
}

/// `wasmtime`, from `ARKE_WASMTIME` or `PATH`.
fn wasmtime() -> Option<PathBuf> {
    if let Some(path) = std::env::var_os("ARKE_WASMTIME") {
        return Some(PathBuf::from(path));
    }
    let exe = if cfg!(windows) {
        "wasmtime.exe"
    } else {
        "wasmtime"
    };
    std::env::split_paths(&std::env::var_os("PATH")?)
        .map(|dir| dir.join(exe))
        .find(|path| path.is_file())
}

fn load_from(dir: &Path) -> Vec<Plugin> {
    let Ok(entries) = std::fs::read_dir(dir) else {
        return Vec::new();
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
            Err(err) => {
                log::warn!("plugin {} was skipped: {err}", path.display());
                continue;
            }
        };
        plugin.index = plugins.len();
        plugins.push(plugin);
    }
    plugins
}

fn load_one(path: PathBuf, kind: Kind) -> Result<Plugin, String> {
    let label = path
        .file_stem()
        .map_or_else(String::new, |stem| stem.to_string_lossy().into_owned());
    let mut plugin = Plugin {
        index: 0,
        path: path.clone(),
        label,
        kind,
        extensions: Vec::new(),
        folders: false,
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
            // A plugin without `run` is a fragment, not a command.
            let _: Function = table
                .get("run")
                .map_err(|err| format!("{}: {err}", path.display()))?;
            if let Ok(Some(label)) = table.get::<Option<String>>("label") {
                plugin.label = label;
            } else if let Ok(Some(label)) = table.get::<Option<String>>("name") {
                plugin.label = label;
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
                plugin.extensions = manifest["extensions"].as_array().map_or_default(|list| {
                    list.iter()
                        .filter_map(|value| value.as_str())
                        .map(|extension| extension.trim_start_matches('.').to_lowercase())
                        .filter(|extension| !extension.is_empty())
                        .collect()
                });
                plugin.folders = manifest["folders"].as_bool().unwrap_or(false);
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
    fn a_script_without_run_is_not_a_command() {
        let dir = plugin_dir(&[("fragment.lua", "return { label = 'x' }")]);
        assert!(load_from(dir.path()).is_empty());
    }

    #[test]
    fn a_wasm_sidecar_names_it() {
        let dir = plugin_dir(&[
            ("count.wasm", ""),
            (
                "count.json",
                r#"{"label":"Count text","extensions":[".txt"],"folders":false}"#,
            ),
        ]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        assert_eq!(plugins[0].label, "Count text");
        assert_eq!(plugins[0].extensions, ["txt"]);
        assert_eq!(plugins[0].kind, Kind::Wasm);
    }

    #[test]
    fn a_runaway_script_is_stopped() {
        let dir = plugin_dir(&[(
            "spin.lua",
            r#"
            return {
                run = function() while true do end end,
            }
            "#,
        )]);
        let plugins = load_from(dir.path());
        assert_eq!(plugins.len(), 1);
        let err = run_lua(&plugins[0], &[], Path::new(r"C:\work")).unwrap_err();
        assert!(err.contains("too long"), "{err}");
    }

    #[test]
    fn extensions_and_folders_choose_where_a_plugin_applies() {
        let plugin = Plugin {
            index: 0,
            path: PathBuf::new(),
            label: String::new(),
            kind: Kind::Lua,
            extensions: vec!["txt".into()],
            folders: false,
        };
        assert!(applies(&plugin, &[(PathBuf::from(r"C:\a.TXT"), false)]));
        assert!(!applies(&plugin, &[(PathBuf::from(r"C:\a.zip"), false)]));
        assert!(!applies(&plugin, &[(PathBuf::from(r"C:\folder"), true)]));
        assert!(!applies(&plugin, &[]));
    }
}
