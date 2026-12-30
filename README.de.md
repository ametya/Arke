<p align="center"><img src="crates/app/assets/brand/arke.svg" width="96" alt="Arke-Logo"></p>

<h1 align="center">Arke+</h1>

<p align="center"><b>Ein Dateimanager für Windows, der nie hängt.</b><br>
GPU-gerendert, in Rust geschrieben, eine kleine exe.</p>

<p align="center">
  <a href="https://github.com/ametya/Arke/releases"><img src="https://img.shields.io/github/v/release/ametya/Arke?label=version&color=c2410c" alt="Neueste Version"></a>
  <a href="https://github.com/ametya/Arke/stargazers"><img src="https://img.shields.io/github/stars/ametya/Arke?style=flat&label=stars&color=c2410c" alt="GitHub-Sterne"></a>
  <img src="https://img.shields.io/badge/Windows-10%20%7C%2011-c2410c" alt="Windows 10 und 11">
  <a href="LICENSE"><img src="https://img.shields.io/badge/license-AGPL--3.0-c2410c" alt="AGPL-3.0"></a>
</p>

<p align="center"><a href="README.md">English</a> · <a href="README.zh-CN.md">简体中文</a> · <a href="README.zh-TW.md">繁體中文</a> · <a href="README.ja.md">日本語</a> · <b>Deutsch</b> · <a href="README.es.md">Español</a> · <a href="README.pt-BR.md">Português (Brasil)</a> · <a href="README.ru.md">Русский</a> · <a href="README.fr.md">Français</a> · <a href="README.ko.md">한국어</a></p>

<picture>
  <source media="(prefers-color-scheme: dark)" srcset=".github/assets/hero-dark.webp">
  <img src=".github/assets/hero.webp" alt="Arke zeigt einen Ordner mit Vorschaubereich und Kontextmenü">
</picture>

<div align="center">

### Download

| | x64 | ARM64 |
| --- | --- | --- |
| **Installer** | [arke-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-setup.exe) | [arke-arm64-setup.exe](https://github.com/ametya/Arke/releases/latest/download/arke-arm64-setup.exe) |
| **Portabel** | [arke.exe](https://github.com/ametya/Arke/releases/latest/download/arke.exe) | [arke-arm64.exe](https://github.com/ametya/Arke/releases/latest/download/arke-arm64.exe) |

[Alle Releases](https://github.com/ametya/Arke/releases)

</div>

> [!IMPORTANT]
> Arke+-Builds erscheinen unter [ametya/Arke Releases](https://github.com/ametya/Arke/releases). Upstream Arke gibt es unter [Koimsurai/Arke](https://github.com/Koimsurai/Arke). Andere Download-Seiten gehören keinem der Projekte; `arke-explorer.com` und `github.com/arke-file-explorer` verbreiten Schadsoftware. Prüfen Sie die SHA-256 auf der passenden Release-Seite. Die exe- und Datenordnernamen bleiben aus Kompatibilitätsgründen Arke.

## Arke+ Fork

**Arke+** ist ein unabhängiger, veränderter Fork von [Arke](https://github.com/Koimsurai/Arke) mit Dateiorganisation, Datenträger-Visualisierung, Cloud-Erkennung und Plugin-Erweiterungen, der die Reaktionsfähigkeit der ursprünglichen App beibehält. Der Rest dieser README beschreibt den gemeinsamen Dateimanager; der vollständige Fork-Status steht in [docs/fork-status.md](docs/fork-status.md) (Englisch).

Archive lassen sich auch als Ordner öffnen, Zips wie Ordner bearbeiten und über die Symbolleiste oder das Menü extrahieren.

Telefone und andere USB-Geräte lassen sich so weit beschreiben, wie es Gerät und Speicher erlauben: kopieren, verschieben, umbenennen, löschen sowie Ordner und Dateien anlegen. Schreibgeschützte Speicher lehnen Änderungen vorab ab, Löschen ist endgültig und fragt vorher, freier Speicher wird geprüft, wenn das Gerät ihn meldet, unvollständige Schreibvorgänge werden bereinigt, und ein verschobenes Original geht erst weg, wenn seine Kopie vollständig ist.

Einstellungen › Kontextmenü › „Menüreihenfolge anpassen“ ist eine eigene Seite: Menüarten wechseln, Zeilen per Ziehen oder Tastatur umordnen, Einträge in einen Ablagebereich ausblenden, rückgängig machen oder zurücksetzen sowie angeheftete Windows-Befehle und „Öffnen mit“-Programme verwalten. Ordner in der Seitenleiste folgen derselben Reihenfolge und denselben ausgeblendeten Einträgen.

Einstellungen › Cloud-Konten verbindet Dropbox oder Google Drive mit OAuth 2.0 PKCE und eigenen App-Zugangsdaten, sodass „Cloud-Link kopieren“ für Pfade unter den ausgewählten lokalen Ordnern Freigabelinks über die offiziellen APIs erstellt. Getrennte Konten, nicht ausgewählte Stammordner und API-Fehler fallen auf den Windows-Befehl „Link kopieren“ des Anbieters zurück; OneDrive bleibt bei der Shell-Erweiterung. Geheimnisse und Tokens liegen im System-Geheimnisspeicher, nie in settings.json. Einrichtung: docs/cloud.md.

Gespeicherte Suchen können jetzt mehrere gewählte Ordner umfassen: Wählen Sie in den Suchoptionen „Ordner“, fügen Sie den angezeigten oder andere Ordner hinzu und durchsuchen Sie sie samt Unterordnern gemeinsam. Die Suche wird mit ihrer Ordnerliste gespeichert und öffnet sich aus Favoriten wieder mit vollständigen Pfaden.

- **Suchen und Organisieren:** dreistufige Duplikatsuche (Größe → erste 64 KiB → SHA-256), sieben Farbtags mit intelligenten Ordnern sowie Suchspeicherung für „Dieser PC“, einen Ordner oder mehrere gewählte Ordner samt Unterordnern mit eigenen Namen.
- **Datenträger-Visualisierung:** Größenbalken in Details und eine Treemap mit Drill-down im Kontextmenü, die den ganzen Ordnerbaum als verschachtelte proportionale Kacheln zeigt.
- **Erweiterungen und Cloud:** Lua-5.4- und `.wasm`-Plugins (eingebettetes `wasmi`, kein externer Runtime nötig) mit Panels mit Text, bearbeitbaren Text-/Schalterfeldern und Aktionsschaltflächen (Werte in settings.json, nicht im Geheimnisspeicher); Erkennung von eingebundenem Google Drive (`My Drive` / `Shared drives`) und Dropbox (`info.json`).
- **Leistung und Upstream:** Zeilenaufbau für 100.000 Einträge von 0,15 ms auf 0,14 ms verbessert, Bildtakt unverändert; enthält Upstream-`main`-Verbesserungen wie Linux-Vorschau, schnellere Miniaturansichten und HDD-Indexierung.

Bekannte Grenzen: Die Treemap verschachtelt nur bis zu Kacheln, die groß genug für ihre Kinder sind, und fasst zu kleine Kacheln je Ebene als „Andere“ zusammen; Plugin-Panels bieten nur Text, bearbeitbare Text-/Schalterfelder und Aktionsschaltflächen, keine beliebigen Layouts, Steuerelemente, Einstellungsseiten, Seitenleistenbereiche oder Startvorgänge; die Cloud-APIs beschränken sich auf das Erstellen von Freigabelinks (eigene App-Zugangsdaten, ausgewählte lokale Ordner; sonst Shell-Befehl), OneDrive bleibt bei der Shell-Erweiterung; Windows-Binaries haben noch keine Authenticode-Signatur.

<table align="center">
  <tr>
    <td align="center" width="25%"><h3>0,2 s</h3>20.000 Dateien in den Papierkorb<br><sub>Datei-Explorer: 47 s</sub></td>
    <td align="center" width="25%"><h3>0,7 s</h3>um einen Ordner mit 100.000 Dateien zu öffnen<br><sub>Datei-Explorer: 2–3 s</sub></td>
    <td align="center" width="25%"><h3>10 s</h3>um einen Datenträger mit 4 Millionen Dateien zu indizieren<br><sub>Everything: 21 s</sub></td>
    <td align="center" width="25%"><h3>0</h3>Telemetrie, Konten<br>oder Werbung<br><sub>kostenlos und Open Source</sub></td>
  </tr>
</table>

## Warum Arke+

- **Es bleibt reaktionsfähig.** Auflisten, Sortieren, Vorschaubilder, Suche und Dateivorgänge laufen
  alle außerhalb des UI-Threads. Eine nicht erreichbare Netzwerkfreigabe oder ein Ordner mit 100.000
  Dateien hindert Sie nicht daran, zu scrollen, zu tippen oder zwischen Registerkarten zu wechseln.
- **Es findet alles, sofort.** Arke führt einen Dateinamen-Index Ihrer lokalen Laufwerke, der beim
  Öffnen schon aktuell ist.
- **Es ist für die Arbeit in vielen Ordnern gleichzeitig gebaut.** Registerkarten in einer vertikalen
  Seitenleiste, Arbeitsbereiche und zwei Bereiche, die synchron navigieren oder ihren Inhalt
  vergleichen.
- **Es geht sorgsam mit Ihrem System um.** Unter Windows ändert sich nichts, solange Sie es nicht
  verlangen ([was sich ändern kann und wie es rückgängig gemacht wird](docs/system-changes.md), auf
  Englisch). Shell-Erweiterungen anderer Programme laufen in einem separaten Prozess, sodass eine
  fehlerhafte Erweiterung Arke nicht zum Absturz bringen kann.

Wenn Arke Ihnen nützt, hilft ein ⭐ auf GitHub anderen, es zu finden.

## Funktionen

<table>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/layout-editor-dark.webp"><img src=".github/assets/layout-editor.webp" alt="Die Schaltfläche „Löschen“ wird aus der Symbolleiste in den Papierkorb des Layout-Editors gezogen"></picture><br><b>Layout-Editor</b><br>Ziehen Sie die Schaltflächen der Symbolleiste und die Bereiche der Seitenleiste direkt im Fenster an ihren Platz und blenden Sie aus, was Sie nicht brauchen.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/photos-dark.webp"><img src=".github/assets/photos.webp" alt="Scrollen durch die Ansicht „Fotos“, daneben die Monate und Jahre"></picture><br><b>Ansicht „Fotos“</b><br>Bilder in ihrem eigenen Seitenverhältnis, keines beschnitten, mit den Monaten und Jahren daneben.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/split-view-dark.webp"><img src=".github/assets/split-view.webp" alt="Eine in zwei Bereiche geteilte Registerkarte, links Details, rechts Symbole"></picture><br><b>Geteilte Ansicht</b><br>Zwei Bereiche in einer Registerkarte, die synchron navigieren oder ihren Inhalt vergleichen.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/quick-look-dark.webp"><img src=".github/assets/quick-look.webp" alt="Die Schnellansicht zeigt eine Markdown-Datei"></picture><br><b>Schnellansicht</b><br>Die Leertaste zeigt eine Vorschau von Bildern, Kamera-Rohdateien, PDF, Office, Markdown, Code, Archiven, Videos und Audio.</td>
  </tr>
  <tr>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/context-menu-dark.webp"><img src=".github/assets/context-menu.webp" alt="Das Kontextmenü von Arke"></picture><br><b>Ein schnelles Kontextmenü</b><br>Arkes eigenes Menü, das vollständige Windows-Menü ist einen Klick entfernt.</td>
    <td width="50%" valign="top"><picture><source media="(prefers-color-scheme: dark)" srcset=".github/assets/themes-dark.webp"><img src=".github/assets/themes.webp" alt="Einstellungen für Design und Akzentfarbe, hell und dunkel"></picture><br><b>Ihre Farben</b><br>Helles, dunkles und dunkelgraues Design, Akzentfarben sowie eine Hintergrundtönung oder ein Hintergrundbild.</td>
  </tr>
</table>

- **Suche**: schon während der Eingabe, in einem Ordner oder auf dem ganzen Computer, mit Filtern für
  Typ, Größe und Datum und auch in Dateien ([Suchsyntax](docs/search.md), auf Englisch).
- **Dateien**: eine Warteschlange, die sich anhalten lässt, Rückgängig und Wiederholen, Stapelumbenennung
  und eine Ablage zum Sammeln von Dateien.
- **Orte**: Netzwerkfreigaben, die schnell fehlschlagen, wenn sie offline sind, OneDrive-Status,
  Smartphones, SFTP, WebDAV und FTP (experimentell) sowie zip-, 7z-, tar- und RAR-Archive.
- **Windows**: öffnet auf Wunsch Ordner statt des Datei-Explorers, und Skripte und Launcher können mit
  Arke zusammenarbeiten ([Integration](docs/integration.md), auf Englisch).
- **Tastatur und Screenreader**: alles ist per Tastatur erreichbar, jede Tastenkombination lässt sich
  ändern ([Tastaturanleitung](docs/keyboard.md), auf Englisch), und es funktioniert mit Screenreadern
  (mit NVDA geprüft).

[Alle Funktionen](docs/features.md) (auf Englisch) · [Änderungsprotokoll](CHANGELOG.md)

## Leistung

<p align="center"><img src=".github/assets/responsive.gif" alt="Arke öffnet einen Ordner mit 100.000 Dateien, scrollt, sortiert neu und filtert ihn gleichzeitig und meldet dann innerhalb einer Sekunde einen Server als offline, während das Navigieren weitergeht (Echtzeit)"></p>

<table>
  <tr>
    <td width="50%" valign="top"><img src=".github/assets/search-compare.gif" alt="Suche nach einer Datei auf dem gesamten Laufwerk C: im Datei-Explorer, in Files und in Arke (3-fache Geschwindigkeit; der Timer zeigt echte Sekunden)"><br>Eine Datei auf C: finden, im Datei-Explorer, in Files und in Arke</td>
    <td width="50%" valign="top"><img src=".github/assets/delete-compare.gif" alt="Derselbe Ordner mit 20.000 Dateien (2,48 GB) wird in den Papierkorb verschoben: Arke in 0,2 s, der Datei-Explorer in 47,3 s, danach das Wiederherstellen aus dem Papierkorb (5-fache Geschwindigkeit; die Timer zeigen echte Sekunden)"><br>20.000 Dateien in den Papierkorb, in Arke und im Datei-Explorer</td>
  </tr>
</table>

| | Arke | Zum Vergleich |
| --- | --- | --- |
| Den Index des gesamten Datenträgers von Grund auf aufbauen (etwa 4 Millionen Dateien) | etwa 10 s, danach etwa 130 MB Arbeitsspeicher | Everything 1.4.1: 21 s, etwa 400 MB |
| Eine Datei irgendwo auf C: finden | Ergebnisse erscheinen während der Eingabe | Files 4.3: etwa 26 s · Datei-Explorer: kein Ergebnis nach 30 s* |
| Einen Ordner mit 100.000 Dateien öffnen | etwa 0,7 s, 128 MB | File Pilot 0.8.5: 1,0–1,4 s, 563 MB · Datei-Explorer: 2–3 s |
| 20.000 Dateien (2,48 GB) in den Papierkorb verschieben | 0,2 s | Datei-Explorer: 47,3 s |

\* Außerhalb der Ordner, die die Windows-Suche indiziert; innerhalb davon ist der Datei-Explorer
deutlich schneller.
[So wurde gemessen](docs/benchmarks.md) (auf Englisch)

## Installation

Beide Downloads sind dasselbe Arke+, mit denselben Funktionen und Updates:

- **Installer**: fügt Arke dem Startmenü und Einstellungen › Apps hinzu, für Ihr Konto ohne
  Administratorgenehmigung oder für alle Benutzer.
- **Portabel**: eine einzelne exe, die aus jedem Ordner läuft. Einstellungen › Info und Updates ›
  **Arke von diesem PC entfernen** entfernt sie.

Scoop installiert mit `arke` das Upstream-Arke, nicht Arke+. Für Arke+ die Downloads oben verwenden.

Arke+ prüft etwa einmal pro Stunde auf GitHub, ob es eine neue Version gibt, und installiert nur
Dateien, die mit seinem eigenen Schlüssel signiert sind. Die exe-Dateien sind für Windows nicht
codesigniert, daher fragt SmartScreen beim ersten Mal möglicherweise nach einer Bestätigung.

## FAQ

<details>
<summary><b>Betrifft mich die AGPL, wenn ich es nur verwende, privat oder bei der Arbeit?</b></summary>

Nein. Die Lizenz begründet nur dann Pflichten, wenn Sie ein verändertes Arke weitergeben (oder über
ein Netzwerk anbieten); die Nutzung, auch in einem Unternehmen, bringt keine mit sich.

</details>

<details>
<summary><b>Was ändert es an meinem System, und wie entferne ich es?</b></summary>

Nichts, solange Sie es nicht verlangen. Der Installer, der optionale Suchdienst und die optionale
Einstellung „Ordner in Arke öffnen“ schreiben in die Registrierung, und jedes davon wird rückgängig
gemacht, wenn Sie es entfernen oder ausschalten.
[What Arke changes on your system](docs/system-changes.md) (auf Englisch) listet jeden Schlüssel und
jede Datei auf. Einstellungen › Info und Updates › **Arke von diesem PC entfernen** entfernt alles.

</details>

<details>
<summary><b>Warum warnen SmartScreen oder mein Virenscanner davor?</b></summary>

Die exe-Dateien sind nicht codesigniert, und eine neue unsignierte exe hat bei SmartScreen keinen Ruf.
Jede Version bringt SHA-256-Prüfsummen und einen VirusTotal-Scan mit, `gh attestation verify
arke-<version>.exe -R ametya/Arke` bestätigt, dass eine exe vom Release-Workflow dieses
Repositorys gebaut wurde, und Sie können sie auch selbst aus dem Quellcode bauen.

Manche Virenscanner blockieren jede neue Version, bis Sie sie erlauben. Wenn einer die neue Version
nach einem Update stoppt, stellt Arke die zuvor genutzte Version wieder her und sagt es Ihnen;
erlauben Sie `arke.exe` und aktualisieren Sie erneut.

</details>

<details>
<summary><b>Wird es eine Linux- oder macOS-Version geben?</b></summary>

Noch nicht. `crates/core` ist größtenteils plattformunabhängig, aber die Teile, die Arke unter
Windows schnell machen (der MFT-Index, die Shell-Integration), sind Windows-spezifisch. Sagen Sie mir
in einem Issue, was Sie bräuchten.

</details>

## Was Arke nicht macht

Diese Wünsche kommen oft und sind entschieden; [die Gründe und was Sie stattdessen nutzen
können](docs/what-arke-wont-do.md) (auf Englisch).

- **Plugins, die in Arke laufen.** Andere Programme arbeiten über die
  [Integrations-API](docs/integration.md) mit ihm zusammen.
- **Code in andere Programme einschleusen**, etwa um deren Öffnen- und Speichern-Dialoge zu ersetzen.
- **Sich selbst als Administrator ausführen.** Nur der Vorgang, der es braucht, fragt danach.
- **Sonderunterstützung für ein einzelnes Programm.**
- **Netzwerkzugriffe, um die Sie nicht gebeten haben**, oder Telemetrie.
- **Ein Webbrowser** in Arke.
- **Eine Einstellung für jede Vorliebe** oder **alles, was Arke langsamer macht**.
- **Pull Requests**, bis etwa 1.0.

## Rückmeldung

**Einstellungen › Info und Updates › Problem melden** füllt ein Issue mit Ihren Versionen, den
wichtigsten Einstellungen und den letzten Protokollzeilen aus, wobei Ihr Konto sowie Computer-,
Server- und Dateinamen entfernt werden. Wenn Arke nicht startet, liegt das Protokoll unter
`%LOCALAPPDATA%\Arke\arke.log`. Ideen und Korrekturen am Wortlaut sind ebenfalls als
[Issues](https://github.com/ametya/Arke/issues) willkommen.

## Aus dem Quellcode bauen

Sie brauchen Windows 10 oder 11, die MSVC-Buildtools und rustup.

```bash
cargo arke                     # run
cargo nextest run --workspace  # tests
```

[CONTRIBUTING.md](CONTRIBUTING.md) enthält die Konventionen und den Release-Prozess,
[docs/architecture.md](docs/architecture.md) den Aufbau des Codes (beide auf Englisch).

## Code-Signing-Richtlinie

Free code signing provided by [SignPath.io](https://about.signpath.io/), certificate by
[SignPath Foundation](https://signpath.org/) (kostenlose Code-Signierung von SignPath.io, Zertifikat
ausgestellt von der SignPath Foundation). Commits, Review und Freigabe:
[Koimsurai](https://github.com/Koimsurai). Signiert werden nur exe-Dateien, die der Release-Workflow
dieses Repositorys auf GitHub Actions aus einem getaggten Commit baut, und jede Version wird vor dem
Signieren von Hand freigegeben.

## Datenschutz

Arke erhebt oder sendet keine Daten über Sie oder Ihre Dateien. Es geht nur online, um auf GitHub
nach einer neuen Version zu suchen (abschaltbar), um eine herunterzuladen und um die
Netzwerkorte zu erreichen, die Sie selbst öffnen
([Details](docs/system-changes.md#network-access), auf Englisch).

## Danksagung

Arke baut auf [GPUI](https://github.com/zed-industries/zed/tree/main/crates/gpui) auf, dem
UI-Framework des Zed-Editors. Die Suchsyntax folgt [Everything](https://www.voidtools.com/), das
Aussehen verdankt der App [Files](https://files.community/) sehr viel, und die
Registerkarten-Seitenleiste ist eine Verbeugung vor dem Arc-Browser. Danke an die
[LINUX DO](https://linux.do)-Community.

Arke wurde in [Ruan Yifengs Tech-Wochenrückblick #420](https://www.ruanyifeng.com/blog/2026/11/weekly-issue-420.html)
vorgestellt und ist in [awesome-rust](https://github.com/rust-unofficial/awesome-rust),
[awesome-gpui](https://github.com/zed-industries/awesome-gpui) und bei
[AlternativeTo](https://alternativeto.net/software/arke/about/) gelistet.

Der Name stammt aus der griechischen Mythologie: Arke ist die Zwillingsschwester der Iris, beide sind
geflügelte Götterboten.

## Lizenz

[AGPL-3.0](LICENSE). Hinweise zu Drittanbietern stehen in
[THIRD_PARTY_NOTICES.md](THIRD_PARTY_NOTICES.md), die Lizenztexte der Abhängigkeiten in
[THIRD_PARTY_LICENSES.md](THIRD_PARTY_LICENSES.md).

Copyright © 2026 Koimsurai ([NOTICE](NOTICE))
