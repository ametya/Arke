# Plugins

Arke reads plugins from `%APPDATA%\Arke\plugins` (or `data\plugins` in a portable copy). A script
can add one command to the file list's context menu and/or a read-only panel. Settings › Plugins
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

A Lua plugin can declare a read-only panel next to its command:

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

The panel is static text. It does not run while Settings is drawn and it has no controls; a panel-
only plugin appears in Settings › Plugins, not in the context menu.

## Wasm

A `.wasm` file runs in a built-in [wasmi](https://wasmi-labs.github.io/wasmi/) interpreter with
WASI, so no `wasmtime` install is needed. Arke passes the plugin path and the selected paths as
arguments and sets `ARKE_FOLDER` to the folder shown. The program's output becomes the notice.
There are no filesystem preopens; a plugin that needs files should be given their paths, as the
Lua API does.

A sidecar JSON file names the menu row and where it applies, and may declare a panel:

```json
{
  "label": "Count lines",
  "description": "Counts lines in the selected text files",
  "extensions": ["txt", "md"],
  "folders": false,
  "panel": { "title": "Count lines", "body": "Pick text files and run the command." }
}
```

Without a sidecar, a `.wasm` command applies to files and is named after the file.

## What plugins cannot do

Panels are read-only: plugins cannot add arbitrary controls, settings pages or sidebar sections,
and they do not run when Arke starts. Each command is picked by the user. This keeps the surface
small enough to test and the release notes honest. The integration API in
[`integration.md`](integration.md) remains the way for other programs to read what Arke shows.
