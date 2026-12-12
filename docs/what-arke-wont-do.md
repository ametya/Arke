# What Arke won't do

Some requests come up again and again, and the answer to them is settled. Here is what Arke won't do,
why, and what to use instead, so you don't have to open an issue and wait for the same reply. Issues
that ask for these are closed with a link to the [short list](../README.md#what-arke-wont-do).

## Plugins from other programs

Arke has its own plugin folder, and only that: scripts the user puts in `%APPDATA%\Arke\plugins`
add commands to the context menu and can declare a read-only panel. They are Arke's own, opt-in
extension point, not a way for other programs to load code into it. Lua runs in an embedded
interpreter with an instruction limit; Wasm runs in a built-in interpreter. Arke never loads a
plugin from another program's folder, and Windows' context-menu extensions still run out of process
as before.

**Instead:** other programs work with Arke from the outside, through the [integration
API](integration.md) (read what Arke shows, search the whole computer, open a folder, run a command),
the way launchers and scripts work with Everything.

## Putting code into other programs

Arke doesn't inject code into other processes and doesn't override Windows' own components. So it
won't replace the Open and Save dialogs of other apps: those dialogs run inside each app, and Windows
has no supported way to swap them for another program. Every tool that does it registers its own DLL
in place of the system one, and security software treats that as hijacking.

## Running as administrator on its own

Arke doesn't elevate itself: it runs with normal rights, and even when something starts it as
administrator it starts again with normal rights. A program running as administrator, and every shell
extension it loads, can change anything on your PC, and a file manager is open all day. When an
operation needs administrator rights (pasting into Program Files, say), Arke asks Windows (UAC) for
that operation only, and it runs outside Arke.

## Cloud providers' private APIs

Arke finds Dropbox and Google Drive folders by path and asks their own Windows context-menu
extension for "Copy link"; it doesn't hold cloud credentials or call a provider's private API. One
provider's update can change its own command without breaking Arke.

## Network access you didn't ask for

Arke connects only to the places you add (network shares, SFTP, WebDAV) and to GitHub to check for
updates, which you can turn off (see [network access](system-changes.md#network-access)). Downloads
are checked against their signature. There's no telemetry, and anything that would send data to a
third-party service is off until you turn it on.

## A web browser

No embedded browser: no web pages in the address bar, and no HTML previews that run the page. A
browser engine would add a lot of size, memory and attack surface to every Arke window.

## A setting for every preference

Settings are added when people's habits clearly split and there's no other way, not to turn every
detail into an option. How I weigh interface and design suggestions is in
[About UI and design suggestions](https://github.com/Koimsurai/Arke/discussions/620).

## Anything that makes Arke slower

Speed is the reason Arke exists. A feature that costs time on every folder, every right-click or every
startup doesn't go in, even behind a setting. Work that can wait runs in the background.

## Pull requests (for now)

Arke doesn't take pull requests yet (see [CONTRIBUTING](../CONTRIBUTING.md)); I plan to open them
around 1.0. Until then, an issue that describes the problem, or where in the code you found its cause,
helps more.
