# Plugins

Arke reads plugins from `%APPDATA%\Arke\plugins` (or `data\plugins` in a portable copy). Each
script is one command in the file list's context menu. The folder opens from **Plugins › Open
plugins folder** in a folder's background menu, and **Reload plugins** reads it again.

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

## Wasm

A `.wasm` file runs through [wasmtime](https://wasmtime.dev/), which must be on `PATH` (or named by
`ARKE_WASMTIME`). Arke runs:

```text
wasmtime run <plugin.wasm> <selected paths...>
```

with `ARKE_FOLDER` set to the folder shown. The program's output becomes the notice. WASI file
access is what wasmtime grants by default (none); a plugin that needs the filesystem should be given
the paths and opened by the host's own grant if you wrap it yourself.

A sidecar JSON file names the menu row and where it applies:

```json
{ "label": "Count lines", "extensions": ["txt", "md"], "folders": false }
```

Without a sidecar, a `.wasm` command applies to files and is named after the file.

## What plugins cannot do

They don't add panels, settings pages or sidebar sections, and they don't run when Arke starts:
each run is a command you pick. This keeps the surface small enough to test and the release notes
honest. The integration API in [`integration.md`](integration.md) remains the way for other programs
to read what Arke shows.
