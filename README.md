<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Arke logo"></p>

<h1 align="center">Arke+</h1>

<p align="center"><b>A high-feature fork of Arke, bringing together tags, duplicate search and cloud integrations.</b><br>
A file explorer for Windows that never freezes. GPU-rendered, written in Rust.</p>

<p align="center">
  <a href="https://github.com/ametya/Arke/releases"><img src="https://img.shields.io/github/v/release/ametya/Arke?label=version&color=c2410c" alt="Latest release"></a>
  <a href="https://github.com/ametya/Arke/stargazers"><img src="https://img.shields.io/github/stars/ametya/Arke?style=flat&label=stars&color=c2410c" alt="GitHub stars"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 and 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><b>English</b> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <a href="README.de.md">Deutsch</a> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Arke showing a folder with the preview pane and its context menu">
</picture>

<div align="center">

### Download

| | x64 | ARM64 |
| --- | --- | --- |
| **Installer** | [arke-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-setup.exe) | [ARM64](https://github.com/ametya/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Portable** | [arke.exe](https://github.com/ametya/Arke/releases/latest/download/arke.exe) | [ARM64](https://github.com/ametya/Arke/releases/latest/download/arke-arm64.exe) |

[All releases](https://github.com/ametya/Arke/releases)

The GitHub repository, executable (`arke.exe`) and data folder retain their upstream-compatible
names so existing installs and settings continue to work; the displayed product name is Arke+.

</div>

> [!IMPORTANT]
> Upstream Arke is published on [its GitHub Releases](https://github.com/Koimsurai/Arke/releases) and through the [Scoop bucket](https://github.com/Koimsurai/scoop-bucket). This fork's builds are published on [ametya/Arke Releases](https://github.com/ametya/Arke/releases). Other download sites aren't run by either project; `arke-explorer.com` and `github.com/arke-file-explorer` [serve malware](https://github.com/Koimsurai/Arke/issues/1034). Check the SHA-256 listed on the matching release page. Neither build asks for administrator rights on first start.

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0.2 s</h3>20,000 files to the Recycle Bin<br><sub>File Explorer: 47 s</sub></td>
    <td align="center" width="25%"><h3>0.7 s</h3>to open a folder of 100,000 files<br><sub>File Explorer: 2–3 s</sub></td>
    <td align="center" width="25%"><h3>10 s</h3>to index a disk of 4 million files<br><sub>Everything: 21 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>telemetry, accounts<br>or ads<br><sub>free and open source</sub></td>
  </tr>
</table>

## This fork

**Arke+ is an independent modified fork of Arke by Koimsurai**, first updated on 2026-12-12.
It is not affiliated with or endorsed by the upstream project. It remains under AGPL-3.0; the
upstream license and notices are preserved. The rest of this README describes the shared file
manager; the detailed, honest status of this fork is in
**[docs/fork-status.md](docs/fork-status.md)**.

Archives can also be opened as folders, edited like folders when they are zip files, and extracted from the toolbar or menu.

Phones and other USB devices can be written to as far as each device and storage allows: copy, move, rename, delete, and make folders and files. Read-only storages refuse changes up front, deleting is permanent and asks first, free space is checked when the device reports it, partial writes are cleaned up, and a moved original leaves only once its copy is complete.

Settings › Context menu › Customize menu order is a page of its own: switch menu kinds, drag or keyboard-reorder rows, hide entries into a tray, undo or reset, and manage pinned Windows commands and Open with programs. Sidebar folders follow the same order and hidden entries.

Settings › Cloud accounts connects Dropbox or Google Drive with OAuth 2.0 PKCE using your own app credentials, so Copy cloud link creates share links through their official APIs for paths under the selected local folders. Disconnected accounts, unselected roots and API errors fall back to the provider's Windows copy-link command; OneDrive stays on the shell. Secrets and tokens live in the system secret store, never in settings.json. Setup: [docs/cloud.md](docs/cloud.md).

Saved searches can now span several chosen folders: pick Folders in the search options, add the folder shown or others, and search them together with their subfolders. The search saves with its folder list and reopens from Favorites with full paths.

## Key features added in Arke+

### Search and organization

- **Duplicate File Finder:** fast three-stage duplicate detection (file size → first 64 KiB → full
  SHA-256) with a safe, read-only results window.
- **Color tags and smart folders:** mark files with seven colors and browse them across folders
  through tag-based smart folders.
- **Saved searches with scope and names:** save a query for **This PC**, a folder and its
  subfolders, or several chosen folders. It reopens in that scope, and `F2` or Rename gives it a
  name of its own.

### Visual disk analysis

- **Size bars in Details:** an inline visual size indicator for each file and folder.
- **Interactive Treemap:** **Treemap…** in a folder's or the background's context menu shows the
  whole folder tree as proportional nested tiles: each folder's contents are drawn inside its tile,
  and the smallest at each level are summed into **Other**. Click a folder to drill in and use
  **Up** to go back.

### Extensibility and cloud integration

- **Lua 5.4 and WebAssembly (`.wasm`) plugins:** add context-menu commands and declare panels with
  text, editable text/toggle fields and action buttons (values saved in `settings.json`). Wasm runs
  in an **embedded `wasmi` interpreter**, so no external `wasmtime` installation is needed.
  **Settings › Plugins** lists loaded plugins and load errors.
- **Cloud drive detection:** finds mounted **Google Drive** (`My Drive` / `Shared drives`) and
  **Dropbox** (`info.json`), lists them in the sidebar, and offers **Copy cloud link**.

### Performance and upstream changes

- **Measured row-build improvement:** skipping path normalization when no tags are set and caching
  cloud-root normalization cut 100,000-item row construction from `0.15 ms` to `0.14 ms`; frame
  pacing was unchanged in the same scroll test.
- **Upstream `main` changes included:** Linux RC preview (X11/Wayland, deb/rpm/Arch/Nix), faster
  photo thumbnails and HDD indexing, extensionless-file preview, and improved Recycle Bin deletion.
- **Upstream features kept unchanged:** the optional USN-journal index service, out-of-process shell
  extensions with pinning, dual-pane folder compare, and Windows Cloud Files state for registered
  roots.

## Known limitations

- **Treemap detail:** nesting stops below tiles too small to show their children, and the smallest
  tiles at each level are summed into **Other**.
- **Plugin UI:** plugin panels can show text, editable text/toggle fields and action buttons, not
  arbitrary layouts, controls, settings pages, sidebar sections or startup work.
- **Cloud integration:** OAuth link sharing (Dropbox and Google Drive, with your own app
  credentials) covers only Copy cloud link on paths under the selected local roots; there is no
  browsing, upload, sync or share management, OneDrive stays on the shell extension, and unselected
  roots or API errors fall back to it. See [docs/cloud.md](docs/cloud.md). Google Drive's native
  sync state appears only when its client registers a Windows Cloud Files root.
- **Code signing:** the Authenticode infrastructure is integrated, but no trusted certificate is
  configured yet, so current Windows binaries are unsigned and SmartScreen may warn on first launch.
- **Linux packages:** releases include `.deb`, `.rpm` and `.pkg.tar.zst` files, but Arke+ has no
  package repository yet, so `install.sh --package` isn't available and packages update by
  installing a newer release file.

## Why Arke+

- **It stays responsive.** Listing, sorting, thumbnails, search and file operations all run off the UI
  thread. An offline network share or a folder with 100,000 files doesn't stop you from scrolling,
  typing or switching tabs.
- **It finds anything, instantly.** Arke keeps a file name index of your local drives, current the
  moment you open it.
- **It's built for many folders at once.** Tabs in a vertical sidebar, workspaces, and two panes that
  browse in sync or compare their contents.
- **It's safe with your system.** Nothing in Windows changes unless you ask for it ([what can change,
  and how it is undone](docs/system-changes.md)). Shell extensions from other programs run in a
  separate process, so a buggy one can't take Arke down.

If Arke is useful to you, a ⭐ on GitHub helps other people find it.

## Features

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Dragging the Delete button from the toolbar into the layout editor's bin"></picture><br><b>Layout editor</b><br>Drag the toolbar's buttons and the sidebar's sections right on the window, and hide what you don't use.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Scrolling through the Photos view, the months and years beside it"></picture><br><b>Photos view</b><br>Pictures at their own shapes, none cropped, with the months and years beside them.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="A tab split into two panes, details on the left and icons on the right"></picture><br><b>Split view</b><br>Two panes in a tab that browse in sync or compare their contents.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Quick Look showing a Markdown file"></picture><br><b>Quick Look</b><br>Space previews images, camera raw files, PDF, Office, Markdown, code, archives, videos and audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Arke's context menu"></picture><br><b>A fast context menu</b><br>Arke's own, with the full Windows menu one click away.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Theme and accent color settings, light and dark"></picture><br><b>Your colors</b><br>Light, dark and dark gray themes, accent colors, and a background tint or image.</td>
  </tr>
</table>

- **Search**: as you type, in a folder or the whole computer, with filters for type, size and date, and
  inside files ([search syntax](docs/search.md)).
- **Files**: a queue you can pause, undo and redo, batch rename, and a shelf for collecting files.
- **Places**: network shares that fail fast when offline, OneDrive status, phones, SFTP, WebDAV and
  FTP (experimental), and zip, 7z, tar and RAR archives.
- **Windows**: optionally opens folders instead of File Explorer, and scripts and launchers can talk to
  it ([integration](docs/integration.md)).
- **Keyboard and screen readers**: everything can be reached from the keyboard, every shortcut can be
  changed ([keyboard guide](docs/keyboard.md)), and it works with screen readers (checked with NVDA).

[All features](docs/features.md) · [Changelog](CHANGELOG.md)

## Performance

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke opening a folder with 100,000 files, scrolling, re-sorting and filtering it at once, then reporting an offline server within a second while browsing goes on (real time)"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/search-compare.gif" alt="Searching all of C: for one file in File Explorer, Files and Arke (3× speed; the timer shows real seconds)"><br>Finding one file on C: in File Explorer, Files and Arke</td>
    <td width="50%" valign="top"><img src=".github/assets/delete-compare.gif" alt="Sending the same folder of 20,000 files (2.48 GB) to the Recycle Bin: Arke in 0.2 s, File Explorer in 47.3 s, then restoring it from the Recycle Bin (5× speed; the timers show real seconds)"><br>20,000 files to the Recycle Bin in Arke and File Explorer</td>
  </tr>
</table>

| | Arke | For comparison |
| --- | --- | --- |
| Build the whole-disk index from scratch (about 4 million files) | about 10 s, about 130 MB of memory afterwards | Everything 1.4.1: 21 s, about 400 MB |
| Find one file anywhere on C: | results appear as you type | Files 4.3: about 26 s · File Explorer: no result after 30 s* |
| Open a folder with 100,000 files | about 0.7 s, 128 MB | File Pilot 0.8.5: 1.0–1.4 s, 563 MB · File Explorer: 2–3 s |
| Send 20,000 files (2.48 GB) to the Recycle Bin | 0.2 s | File Explorer: 47.3 s |

\* Outside the folders Windows Search indexes; inside them, File Explorer is much faster.
[How this was measured](docs/benchmarks.md)

### Arke+ versus upstream Arke

On an Intel Core i5-10400, Arke+ v0.13.0-rc.5 reached the first listing of the same 100,000-entry
folder in a median 456 ms, versus 491 ms for the official Arke v0.12.3 build (about 7% shorter).
Headless list-and-sort was 105.8 ms versus 107.4 ms (about 1.5% shorter). A no-service, directory-walk
index run over 2.48 million entries had medians of 36.0 s versus 60.9 s, but the upstream runs varied
from 43 to 109 s; this result is noisy and is **not** comparable to the MFT-backed 10-second result
above. In three 100,000-entry scroll runs, both builds stayed at a 16.67 ms median frame interval
with no frames over 33 ms; Arke+'s row-build average was 0.03 ms higher. See the
[full method and caveats](docs/benchmarks.md#arke-0123-vs-arke-0130-rc5).

A follow-up source change cut row-build time from 0.15 ms to 0.14 ms on the same 100,001-entry
scroll test; frame timing was unchanged. This before/after check used the optimized `release-fast`
development profile, not the published RC5 binary.

## Install

Both downloads are the same Arke+, with the same features and updates:

- **Installer**: adds Arke+ to the Start menu and to Settings › Apps, for your account without
  administrator approval, or for all users.
- **Portable**: a single exe that runs from any folder. Settings › About and updates › **Remove Arke
  from this PC** removes it.

Scoop's `arke` package installs upstream Arke, not Arke+. Use the downloads above for Arke+.

Arke+ checks GitHub for a new version about once an hour and verifies the update's minisign
signature before installing it. The exes aren't code-signed for Windows, so SmartScreen may ask for
confirmation the first time.

## FAQ

<details>
<summary><b>Does AGPL affect me if I just use it, at home or at work?</b></summary>

No. The license only adds obligations when you distribute a modified Arke (or offer it over a
network); using it, including inside a company, carries none.

</details>

<details>
<summary><b>What does it change on my system, and how do I remove it?</b></summary>

Nothing unless you ask. The installer, the optional search service and the optional "Open folders in
Arke" setting write to the registry, and each is undone when you remove it or turn it off.
[What Arke changes on your system](docs/system-changes.md) lists every key and file. Settings › About
and updates › **Remove Arke from this PC** removes it all.

</details>

<details>
<summary><b>Why does SmartScreen or my antivirus warn about it?</b></summary>

The exes aren't code-signed, and a new unsigned exe has no reputation with SmartScreen. Each release
comes with SHA-256 checksums and a VirusTotal scan, `gh attestation verify arke-<version>.exe -R
ametya/Arke` confirms that an exe was built by this fork's release workflow, and you can
build it from source yourself.

Some antivirus software blocks each new version until you allow it. If it stops the new version after
an update, Arke puts the version you had back and says so; allow `arke.exe` and update again.

</details>

<details>
<summary><b>Will there be a Linux or macOS version?</b></summary>

Not yet. `crates/core` is mostly platform-independent, but the parts that make Arke fast on Windows
(the MFT index, shell integration) are Windows-specific. Tell me in an issue what you'd need.

</details>

## What Arke won't do

These come up often and are settled; [the reasons and what to use instead](docs/what-arke-wont-do.md).

- **Plugins from other programs.** Arke has its own opt-in plugin folder ([plugins](docs/plugins.md));
  other programs work with it through the [integration API](docs/integration.md).
- **Put code into other programs**, such as replacing their Open and Save dialogs.
- **Run as administrator on its own.** Only the operation that needs it asks.
- **Broad cloud provider APIs.** Dropbox and Google Drive link sharing uses their official OAuth
  APIs only for **Copy cloud link** on selected local roots; there is no browse, upload, sync or
  share management, and OneDrive stays on the Windows shell command.
- **Network access you didn't ask for**, or telemetry.
- **A web browser** inside Arke.
- **A setting for every preference**, or **anything that makes Arke slower**.
- **Pull requests**, until around 1.0.

## Feedback

**Settings › About and updates › Report a problem** fills in an issue with your versions, the main
settings and the latest log lines, with your account, computer, server and file names taken out. If
Arke won't start, the log is `%LOCALAPPDATA%\Arke\arke.log` (on Linux, `~/.local/state/arke/arke.log`).
Ideas and wording corrections are welcome as [issues](https://github.com/ametya/Arke/issues) too.

## Building from source

You need Windows 10 or 11, the MSVC build tools and rustup.

```powershell
.\tools\dev-env.ps1                 # check requirements; no changes
.\tools\dev-env.ps1 -Install        # install missing tools (Administrator for MSVC)
.\tools\dev-env.ps1 -Install -Test  # install missing tools, then run workspace tests
cargo arke                           # run
```

[CONTRIBUTING.md](CONTRIBUTING.md) has the conventions and the release process,
[docs/architecture.md](docs/architecture.md) how the code is laid out.

## Windows code signing

The release workflow supports Authenticode signing when the fork's `WINDOWS_SIGNING_PFX_BASE64` and
`WINDOWS_SIGNING_PFX_PASSWORD` Actions secrets contain a trusted code-signing certificate. They are
not configured in this repository, so current release executables remain unsigned. A valid signature
identifies the publisher, but SmartScreen can still warn until the file or publisher has established
reputation. See [Windows signing setup](docs/windows-signing.md).

The workflow also uses Arke+'s minisign key to verify app updates. That signature is separate from
Authenticode and does not establish SmartScreen reputation.

## Privacy

Arke doesn't collect or send any data about you or your files. It goes online only to check GitHub for
a new version (can be turned off), to download one, and to reach the network locations you open
yourself ([details](docs/system-changes.md#network-access)).

## Acknowledgements

Arke is built on [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui), the UI framework
of the Zed editor. The search syntax follows [Everything](https://www.voidtools.com/), the look owes a
lot to the [Files](https://files.community/) app, and the tab sidebar is a nod to the Arc browser.
Thanks to the [LINUX DO](https://linux.do) community.

Arke was featured in [Ruan Yifeng's tech weekly #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
and is listed in [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) and on
[AlternativeTo](https://alternativeto.net/software/arke/about/).

The name comes from Greek myth: Arke is the twin sister of Iris, both winged messengers.

## License

[AGPL-3.0](LICENSE). Third-party notices are in [THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), the
dependencies' license texts in [THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Arke is copyright © 2026 Koimsurai ([NOTICE](NOTICE)). Arke+ modifications are distributed under
the same AGPL-3.0 license.
