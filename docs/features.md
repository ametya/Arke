# Features

What Arke does, in more detail than the [README](../README.md). What changed when is in the
[changelog](../CHANGELOG.md), every shortcut in the [keyboard guide](keyboard.md).

*Experimental* features are covered by automated tests and local test servers but not yet widely
used. Feedback in [issues](https://github.com/ametya/Arke/issues) is welcome.

This fork adds color tags and tag smart folders, duplicate search, Size-column bars and a treemap
window, saved searches across this PC, one folder or several chosen folders with custom names,
Lua/Wasm plugins with read-only panels, Dropbox/Google Drive detection, and writing to phones and
other USB devices as far as each allows; [fork status](fork-status.md) says exactly what is and
isn't done.

## Browse

- Details, icons (any size up to 256 px, Ctrl+mouse wheel), columns and Photos views. In Details,
  folders can expand in place, and you can sort by several columns, reorder columns and show link
  targets or picture dimensions. Picking the sorted column again in the Sort menu or the
  right-click "Sort by" reverses the order, as in File Explorer. Items can be grouped, and a click
  on a group's header collapses it.
- In the icons view a shortcut to a picture or video shows the target's thumbnail with the
  shortcut arrow, as File Explorer does. Only targets on fixed local disks are looked at: one on a
  server, a removable drive or online-only keeps the shortcut's icon.
- A symbolic link to a file shows the icon or thumbnail of what it leads to, with the shortcut
  arrow. A target that is gone or on another drive or server is told by its name and never read.
- The Photos view (Ctrl+Shift+9) lays pictures out in close columns at their own shapes, none
  cropped, with the month on top and the years along the scrollbar.
- Find duplicates… in a folder's or the folder background's menu compares files by size, their
  first 64 KiB and a full SHA-256, and lists the copies in a window of its own, biggest waste
  first; nothing is deleted there.
- The Size column draws a small bar under each item's size, as long as it is big beside the
  biggest item in view.
- Treemap… in a folder's or the folder background's menu opens proportional tiles for the whole
  folder tree, with each folder's contents nested inside its tile and the smallest at each level
  summed into Other. Clicking a folder drills into it; Up goes back.
- Color tags: mark files and folders from the context menu with one of seven colors. The dot
  follows the item across folders, and every color in use gets a smart folder in the sidebar with
  everything tagged with it, wherever it is.
- Save a search from the search options panel, in this PC, one folder's subfolders, or several
  chosen folders. It appears under Saved searches in Favorites, reopens in that scope with its
  chosen folders, and can be renamed from its row (F2 or Rename).
- Each folder remembers its view and sort.
- The columns view has a column for every level of the path, from the drives down, with the folder
  you went into marked in each, then the current folder and the preview. The levels above stay in
  view as far as they fit beside a roomy current folder; scroll sideways (Shift+mouse wheel, a
  touchpad or the scrollbar) for the rest. A click goes to any folder in them, and they take drops
  and drag out like the list.
- User folders you moved to another drive (Desktop, Downloads, Documents and so on) keep their names
  and icons in the list, the path bar and tab titles.
- Tabs you can pin, name or save as workspaces, in the sidebar, on top or in the title bar.
  Middle-click or Ctrl+click a folder in the sidebar, on Home or in the address bar to open it in a
  new tab (Ctrl+double-click in the file list); Ctrl+middle-click opens it and switches to it.
  Settings › Tabs and windows can have a double click close a tab (never a pinned one).
- Split a tab into two panes with one shared preview, synchronized browsing and folder compare. Each
  pane has its own row with Up, its path and its view buttons, so each side keeps its own filter.
  Two tabs dragged together into a split come apart into the same two tabs when you close the split.
  Home opened in one side takes only that side.
- Drag a tab out to give it a window of its own, or drop files on a tab to copy or move them into
  its folder.
- Favorites at the top of the sidebar and on Home, as tiles and a list: add a folder or a tab from
  its menu, or drag it there. Drag them to reorder or out to remove them, and rename them without
  renaming the folder. Folders pinned to Quick Access in File Explorer show up too.
- A Home page with your favorites, recent files, drives and network locations, each with its own
  right-click menu (drives get eject, Format, Disk Cleanup and Properties).
- Spring-loaded folders, and a shelf for collecting files from different folders.
- One window by default: folders from other apps, Win+E and starting Arke again add a tab to the
  window you used last. Turn off "Single window" in Settings for a window each.
- With "New windows open to: Last tabs", the windows open when you quit Arke (or Windows shuts
  down) come back with their tabs. A window you close while others stay open isn't kept.
- Opening folders and network shares and moving or switching windows write nothing to the disk
  each time: the tabs, window places, recent folders and the network shares opened lately (the
  one used last first) are saved (in `session.json`, beside the settings) when you switch to
  another program, close a window, quit, or the PC sleeps or shuts down, and only when they
  changed. They aren't part of a settings backup.
- The › before the drive in the path bar jumps to Home, Documents, any drive or a network share you
  opened; the ⌄ at its end lists the folders you visited last.
- Swipe with two fingers on a touchpad to go back and forward, pinch to size the icons.

## Arrange the window

- Right-click menus and drop-down lists open on the monitor you clicked, also after the window moved
  to a monitor with another display scale.
- Double-clicking the title bar maximizes and restores the window, also when a macro or mouse tool
  sends the double-click rather than a hand.
- The layout editor, the pen beside Refresh: drag the pane bar's buttons and the sidebar's sections
  where you want them and hide what you don't use. It works from the keyboard too, and Reset all puts
  everything back.
- The sidebar can be made wider by dragging its edge and collapses to a column of icons (Ctrl+B),
  which can open over the content when you rest the pointer on it (off by default). Its sections
  collapse with a click on their heading, and the folder tree follows the folder you're in (also
  when it is a favorite, which stays the marked row, or on a mapped drive under Network); what it
  opens on the way stays open until you close it.
- Light, dark and dark gray themes, accent colors, and a background tint or image.
- Interface scale from 80% to 150%, on top of Windows' own scale.
- A command palette (Ctrl+Shift+P) for every command, and shortcuts you can change.

## Preview

- A resizable preview pane and Quick Look (Space) for images (SVG too), camera raw files, PDF, Word,
  Excel and PowerPoint, text and code with syntax highlighting, Markdown, archives, `.gz` files and
  folders. Quick Look also plays videos and audio files.
- Camera raw files (CR2, CR3, NEF, ARW, DNG, RAF, ORF, RW2 and more) show the preview they carry,
  with the camera and exposure, without any raw codec installed.
- Text in a preview can be selected and copied.
- Videos show a frame, PDFs their first page and EPUB books their cover as their thumbnail.
- Quick Look zooms text, documents and PDF pages (Ctrl+wheel), and Space can go to another preview
  program, such as QuickLook, instead.

## Search

- As you type, in this folder, its subfolders, several chosen folders or the whole computer, with
  fuzzy matching and filters for type, size and date ([search syntax](search.md)).
- Chosen folders are added from the search options panel (Alt+↓) and searched together with their
  subfolders; results show their full paths, and a saved search keeps the folder list.
- Whole-computer results keep up by themselves: a file made, deleted, renamed or moved anywhere it
  covers comes or goes within a moment, and the list, the selection and the cursor stay where they
  are.
- Sorting whole-computer results by date or size picks from every match, not just the ones whose
  names match best, and a search with only filters puts files on network locations in order with
  the rest.
- Typing with a Chinese, Japanese or Korean input method shows its candidate window next to the
  text in every text box, the rename box in the file list included, and keeps the input method on
  while the box has the keyboard, so composed text isn't committed as plain letters (#2140, D#2075).
  A Korean syllable still being composed is matched right away, so search results follow each key
  (#2318).
- Whole-computer search leaves out by default the temporary files, caches and browser profiles
  under AppData and ProgramData, Windows' own stores, and Arke's own settings, log and cache
  folders; excluding a folder or adding one back changes the index without rebuilding it. Renaming
  or moving a folder, however large, shows in its results at once, without reading the folder
  again. Settings lists the default exclusions under System default exclusions, where each can be
  added back, and the busiest folders of every drive in the last hour, with checkboxes to exclude
  several at once.
- Search inside files, including PDF and Office documents, in a folder and its subfolders; turning
  content search on keeps the folder's items, folders included, until you type what to look for.
- A search of a folder's subfolders goes through every item below it however many there are, and
  lets go of the memory it used as soon as you leave the search.
- Rebuilding the search index stops if it would take too much of the computer's memory: the current
  index keeps serving, and the rebuild is tried again an hour later. While the disk is busy with
  something else, the rebuild slows down by itself instead of keeping the disk at 100%. Changes
  inside folders the index leaves out are ignored, and the rest are folded in at quiet moments
  instead of saving the index over and over on a busy system drive. The changes recorded since the
  index was built take far less memory and are searched as fast as the rest, and a folder whose
  contents changed still has its size taken from the index instead of being walked again, and when
  the index folds its changes in it writes the new one as it works it out rather than holding a
  second copy in memory (#2009). Each local drive has its own index file: adding a drive indexes
  only that drive, a drive that is away keeps its file for a month and is picked up again when it
  comes back, and changes on one drive don't rewrite the others' index; an index saved by an
  earlier version is used as it is and split into a file per drive the next time it folds its
  changes in. If one drive can't be read (a protected system partition, say), the other drives are
  indexed as usual; a drive that is away keeps what the index had of it and is picked up again
  when it comes back, without rebuilding over and over (#1499). On Linux, whole-computer search
  covers the computer's fixed disks: btrfs subvolumes mounted below a root, such as `/home`, are
  indexed once each (#2330), and a disk mounted where the sidebar shows no drive (a `/home` on a
  partition of its own) has its own root. Never btrfs snapshots, the btrfs top level, shares,
  removable disks or `/proc`, `/sys`, `/dev`, `/run`.
- Network drives and recently opened shares join whole-computer search automatically, except WebDAV
  locations (such as SharePoint libraries), which only join when you add them by hand (#1592).
- Files and folders you open often come first in whole-computer results.

## Files

- Copy and move through the Windows shell engine with progress, undo and redo. Jobs on the same drive
  queue up and can be paused, with optional verify after copy or hand-off to another copy program
  such as TeraCopy (experimental). Many small files between local SSDs are copied several at a time,
  much faster than one by one.
- While dragging, Shift moves, Ctrl copies and Ctrl+Shift makes shortcuts, on any drive, as in File
  Explorer; the drag card says so as soon as a key goes down or up.
- Big folders go to the Recycle Bin at once on local drives, since Windows doesn't check every file
  first. Restore works as usual, and anything Arke can't vouch for (network drives, OneDrive, files
  in use, policies) is left to Windows. It can be turned off in Settings. Loose files take a few
  milliseconds each, still two to six times faster than Windows.
- An open Recycle Bin follows deletes and restores made anywhere (Arke, File Explorer, other
  programs) on every drive, and Refresh lists the bin again.
- Batch rename, "Move to new folder", and a move/copy/shortcut menu when you drag with the right mouse
  button or drop with Alt held.
- A rename the system refuses (a name taken, a file in use) brings the rename box back with what you
  typed, unless you have gone on to something else.
- Renaming a file to a name another file has asks whether to use the first free number instead
  ("two (2).txt"). Renaming a folder to a name another folder has asks whether to merge them: files
  of the same name inside are asked about as in any move, what you skip stays in the old folder, and
  Ctrl+Z brings the old folder back. Both as in File Explorer; renaming several items at once skips
  the numbers already taken.
- A folder that files are still being copied or moved into can't be renamed until that is done; Arke
  says so instead of leaving two folders with part of the files each.
- Pasting a picture or text makes a new file of it. Files pasted or dropped as virtual files
  (Outlook attachments, browser images, files in zip folders, clipboard sharing between computers)
  are written out and moved into place like copies; the source program is told once they arrived,
  as File Explorer tells it, so tools that wait for that finish sending, and Cancel stops a paste
  still waiting on a slow source (#1705).
- A Properties window of its own (Alt+Enter): sizes, where a folder's space goes, attributes, the app
  a file opens with, SHA-256 and unblocking downloaded files. Windows' own is one click away. A whole
  drive is counted in seconds, from the search index or, with the search service, from the drive's
  file table the way WizTree does.

## Places

- Network shares that fail fast when a server is offline and show the last known contents;
  `\\server` lists its shares. SFTP, WebDAV and FTP locations (experimental; plain http and FTP
  only after you allow the unencrypted connection for that location; FTP is plain FTP, passive
  mode, with names in UTF-8 or GBK, no FTPS yet; servers that need no sign-in and servers that
  answer oddly about an item that is not there are read by the standard replies). An address typed
  with its password (`ftp://user:password@host`) signs in with it for the session, as File Explorer
  does, without the password showing anywhere. Mapped drives and network places can get names of
  their own, kept in Arke only.
- A shared folder can be added as a network location without a drive letter (choose None in "Add
  network location"): it is kept as one of Windows' own network locations, listed under Network as
  "share on server", signed in with Windows' stored credentials, and still there after a restart.
- OneDrive and other cloud folders with sync status. Previews never download online-only files.
  Dropbox and Google Drive folders are found by path too (including a mounted Google Drive's
  `My Drive` and `Shared drives`), listed in the sidebar, and mark their files with the provider's
  badge. **Settings › Cloud accounts** connects Dropbox and Google Drive with OAuth 2.0 PKCE
  (using your own app credentials) so **Copy cloud link** creates a share link through their APIs
  for paths under the selected local roots; otherwise it runs the provider's own Windows command.
  OneDrive stays on the shell command. Setup: [docs/cloud.md](cloud.md).
- Phones and other devices connected by USB show under This PC: browse them, open files and change
  them as far as each device and storage allows (copy, move, rename, delete, new folders and files).
  Read-only storages refuse changes up front; deleting on a device is permanent and asks first.
  Free space is checked when the device reports it, partial writes are cleaned up, and a moved
  original leaves only once its copy is complete.
- Archives open as folders, with their own place in the path bar, tabs, history and favorites. A
  double click goes in unless another program is the default for the type (Settings › Browsing has
  it always go in); "Open as a folder" in the menu always does. `arke.exe pack.zip`, a path
  through an archive, and an archive another program opens as a folder (with "Open folders in
  Arke" on) lead into it too. A zip shows compressed size and ratio as columns, and what needs a
  password has a lock. Properties shows what the archive
  says of an item, and "Extract" in the toolbar and the background menu extracts all of it.
- Out of an archive, files open, copy, drag to folders and other programs, compress and preview
  like any others. Programs get a copy, so changes aren't saved back. A password is asked for once,
  when something is taken out or the archive hides its names, and kept until Arke quits.
- A zip can be changed like a folder: paste into it, drop files in it or on its icon, cut or move
  items out, rename, delete (for good, after asking), make folders and files, and undo all but a
  deletion or a replaced file, as long as nothing else changed the zip. Arke writes the new zip
  beside the old one, reads it back and only then puts it in its place, so a full disk, a cancel or
  a crash leaves the old one whole; what isn't touched is copied as it is, without compressing it
  again. What goes into a zip with a password gets the same password. Other formats, split or
  signed zips and archives in archives say why they can't be changed, and don't offer it.
- Archives: preview and extract zip and 7z (password-protected ones too), tar (.gz, .xz, .bz2, .zst)
  and RAR, compress to zip. Files out of a downloaded archive keep its mark of the web, as in
  File Explorer, whichever way they come out. RAR and the xz / bzip2 / zstd tars need Windows 11 (they use the
  libarchive built into it; 23H2 and later reads them all). The format is told by the file's first
  bytes, the extension only when they say nothing, so a compressed tar called `.tar` opens too.
  Where only administrators may write, compressing, extracting and copying or moving out of an archive
  ask for permission before they start; the archive itself is read and written without it, and only
  the result is put in place with it. A move takes out of the archive only what got there.
  Extracting into the folder itself asks about files whose names are taken there (Keep both,
  Replace, Skip), as a copy does; the rest comes out without asking.

## Windows

- A context menu of its own, with the full Windows menu under "More options" or, if you like, in the
  main menu. Windows commands you pin (Git Bash, Windows Terminal, VS Code, 7-Zip, NanaZip...) show as
  soon as the menu opens, and Shift+right-click adds the extended ones, as in File Explorer.
  Settings › Context menu › **Customize menu order** opens a page showing a sample of each kind of
  menu (file, folder, empty space, several items, archive, server/phone, search, sidebar folder):
  drag rows or move them with the keyboard, hide entries into the tray, undo or reset, and manage
  pinned commands and "Open with" programs there. Sidebar folders follow the same order and hidden
  entries.
- Optionally (experimental) open folders in Arke instead of File Explorer (folders opened from other
  apps included), also "Show in folder" from browsers and "Open file location" from other apps. File
  Explorer you start yourself (Win+E, the taskbar, Start) stays File Explorer unless you also turn on
  "Win+E and the File Explorer icon open Arke too". Opening a folder shortcut from outside Arke
  again brings forward the tab already showing where it leads instead of opening another tab. See
  [what it changes](system-changes.md#open-folders-in-arke).
- Launchers and scripts (Listary, ALTRun, AutoHotkey, PowerShell) can read Arke's windows, tabs and
  selection, search the whole computer and open folders through one JSON interface
  ([integration](integration.md)).
- Plugins: `.lua` scripts in `%APPDATA%\Arke\plugins` add commands to the context menu and can
  declare a read-only panel; they run on a worker thread with a small `arke` API and are stopped if
  they loop. `.wasm` commands run in a built-in interpreter, with no `wasmtime` install needed
  ([plugins](plugins.md)). Settings › Plugins lists what loaded and what failed.
- Updates download quietly in the background and install the next time Arke restarts, never while
  files are being copied and never over a metered connection. One that can't be installed leaves the
  version you have in place, also when a security program takes the new version away.
- Quiet when idle: nothing on screen changing means nothing redrawn, minimized included. Folder sizes,
  indexing and the search service run at low priority in Windows' efficiency mode, and with only the
  tray icon left Arke frees its caches and, once no copy runs and you are away (locked, screen off
  or asleep), lets go of the graphics card, taking it back as you return. When Windows runs short of
  memory, Arke drops the caches of what is not on screen (what a visible window shows stays) and
  minimized windows give back their graphics memory until you restore them. A folder's size is
  worked out again only after something inside it changed, and on a hard disk folder sizes and
  thumbnails read one at a time.
- Clipboard formats left promised are completed when the last window closes, so other programs never
  wait on a background Arke. Closing a window releases its graphics, gesture and screen-reader
  support while it still exists, so closing Arke's last window doesn't freeze it.
- Running file operations show their progress on Arke's taskbar button, yellow while one waits for
  your answer (#895).
- Taskbar jump list, safe USB eject, system tray, settings backup. x64 and ARM64 builds, both tested
  on real hardware.

## Accessibility

Arke works with Windows screen readers through UI Automation, the interface Narrator and NVDA use;
JAWS should work too. It has been checked with NVDA and with UI Automation tools. Feedback from people
who use a screen reader every day is very welcome, other screen readers included.

What works, from the keyboard and with a screen reader: the file list, the sidebar, tabs, the path
bar, the toolbar, search, Settings, menus and the Properties window. F6 and Shift+F6 move between the
areas. Some dialogs haven't been checked yet. If something can't be reached or isn't announced, please
[open an issue](https://github.com/ametya/Arke/issues) and mention your screen reader and its
version.
