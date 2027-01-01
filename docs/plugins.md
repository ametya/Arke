# Plugins

Arke reads plugins from `%APPDATA%\Arke\plugins` (or `data\plugins` in a portable copy). A script
can add one command to the file list's context menu and/or a panel window. Settings › Plugins
lists what loaded, what failed, and each panel; its **Open folder** and **Reload** buttons do the
same as the folder background menu's **Plugins** rows.

Plugins are opt-in, user-installed code: only put scripts there that you trust.

## Lua

A `.lua` file returns a table:

```lua
return {
  label = "Count lines",          -- the menu row; defaults to the file name
  extensions = { "txt", "md" },   -- without the dot; absent: every file
  folders = false,                -- true: a folder selection offers it too
  run = function(ctx)
    local lines = 0
    for _, path in ipairs(ctx.paths) do
      local text = arke.read(path) or ""
      lines = lines + select(2, text:gsub("\n", "\n"))
    end
    return lines .. " lines"
  end,
}
```

`ctx` has `paths` (the selection) and `folder` (the folder shown). The `arke` table has:

| Function | Does |
| --- | --- |
| `arke.toast(text)` | Adds a line to the notice shown when the command ends. |
| `arke.copy(text)` | Puts `text` on the clipboard. The last call wins. |
| `arke.read(path)` | The file's text, or `nil` when it is missing, not text, or over 4 MiB. |
| `arke.list(dir)` | The names directly in a folder, or an empty list. |

Returning a string also adds a line to the notice. The script runs on a worker thread; a loop is
stopped after about fifty million Lua instructions. Errors and the notice appear in Arke.

### Panels

A Lua plugin can declare a panel next to its command. A panel with only text is static:

```lua
return {
  description = "A short note about this plugin",
  panel = {
    title = "Notes",
    body = "Text the host shows in a window of its own.",
  },
  -- run = ... is optional when a panel is declared
}
```

A panel can also have editable fields and action buttons:

```lua
return {
  panel = {
    title = "Greeter",
    body = "Type a name and press Greet.",
    fields = {
      { key = "name", label = "Name", kind = "text", value = "World" },
      { key = "loud", label = "Loud", kind = "toggle", value = false },
    },
    buttons = {
      { label = "Greet", action = "greet" },
    },
  },
  panel_action = function(ctx)
    local name = ctx.values.name
    if ctx.values.loud then
      arke.toast("Greeting " .. name .. " loudly")
      return { body = "HELLO " .. string.upper(name), values = { loud = false } }
    end
    arke.copy("Hello " .. name)
    return "Hello " .. name
  end,
}
```

`fields` is optional: each entry needs a `key`; `label` defaults to the key, `kind` is `"text"`
(default) or `"toggle"`, and `value` is a string or bool (text defaults to `""`, toggle to `false`).
Duplicate field keys keep the first entry. `buttons` entries have a `label` and an `action`; a Lua
panel with buttons must define the top-level `panel_action` function.

`panel_action(ctx)` receives `ctx.action` (the button's action), `ctx.values` (each field's value as
a string or bool according to its kind), `ctx.paths = {}` and `ctx.folder = ""`. The same `arke`
table (`toast`, `copy`, `read`, `list`) is available. It may return a string (the new body) or a
table `{ body = "...", values = { key = value } }` (either key optional; returned values for known
fields update the fields and are saved, unknown keys are ignored, and returned text longer than
64 KiB is cut). Values the user edits while the action runs are kept over returned ones.
`arke.toast` lines show as the panel's status and `arke.copy` copies through the shell. The action
runs on a worker thread, with the same instruction limit as `run`.

The panel opens from Settings › Plugins; it does not run while Settings is drawn, and a panel-only
plugin appears in Settings › Plugins, not in the context menu. Field values are stored as plain text
in `settings.json` under `plugin_panel_values`, keyed `"<plugin file name>|<field key>"` (toggles
are `"true"` or `"false"`). They are not secret storage: do not put passwords or tokens in panel
fields.

## Wasm

A `.wasm` file runs in a built-in [wasmi](https://wasmi-labs.github.io/wasmi/) interpreter with
WASI, so no `wasmtime` install is needed. Arke passes the plugin path and the selected paths as
arguments and sets `ARKE_FOLDER` to the folder shown. The program's output becomes the notice.
There are no filesystem preopens; a plugin that needs files should be given their paths, as the
Lua API does.

A sidecar JSON file names the menu row and where it applies, and may declare a panel with text,
fields and buttons:

```json
{
  "label": "Greeter",
  "description": "Greets a name",
  "extensions": ["txt", "md"],
  "folders": false,
  "panel": {
    "title": "Greeter",
    "body": "Ready",
    "fields": [
      { "key": "name", "label": "Name", "kind": "text", "value": "World" },
      { "key": "loud", "label": "Loud", "kind": "toggle", "value": false }
    ],
    "buttons": [
      { "label": "Greet", "action": "greet" }
    ]
  }
}
```

Wasm panels use the same field and button shape and do not need a `panel_action` export. When a
button is pressed, Arke runs the `.wasm` with no selected paths, an empty `ARKE_FOLDER`, and
`ARKE_PANEL_ACTION` set to the button's action and `ARKE_PANEL_VALUES` set to a JSON object mapping
each field key to a string or bool according to its kind. The program's trimmed output becomes the
new panel body; Wasm actions have no status lines and cannot return updated field values. A panel
with only `title` and `body` is static. Without a sidecar, a `.wasm` command applies to files and
is named after the file. Runaway Wasm programs are stopped by a fuel limit, as Lua plugins are by
their instruction limit.

## What plugins cannot do

Panels can show text, editable text and toggle fields, and action buttons that run `panel_action`
or the Wasm program. Plugins cannot add arbitrary layouts or controls, settings pages, sidebar
sections or startup work, and they do not run when Arke starts. Each command is picked by the user.
This keeps the surface small enough to test and the release notes honest. The integration API in
[`integration.md`](integration.md) remains the way for other programs to read what Arke shows.
