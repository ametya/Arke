# Änderungsprotokoll

Von `cargo xtask version` aus den Dateien in `.changeset/` erzeugt; die englische Fassung ist [CHANGELOG.md](CHANGELOG.md).

## 0.13.2 (2026-12-18)

### Korrekturen

- „Problem melden“ öffnet jetzt Arke+s eigene GitHub-Issues; auch Feedback-Links, Paket-Metadaten und die Administratorabfrage verweisen auf diesen Fork.
- Linux: Das Installationsskript lädt jetzt Arke+-Releases herunter und erklärt, dass `--package` nicht verfügbar ist, weil Arke+ noch keine Paketquelle hat.
- Linux: Unter Einstellungen › Updates erklärt ein aus einer Release-Datei installiertes Paket jetzt, dass Arke+ noch keine Paketquelle hat, und verlinkt auf die Release-Seite.

## 0.13.1 (2026-12-17)

### Korrekturen

- Bei geöffnetem Vorschaubereich bewegen die Pfeiltasten in der Schnellansicht über Symbole nach den sichtbaren Zeilen, nicht nach dem breiteren Raster ohne den Bereich (#1483)
- Wird das ARM64-Installationsprogramm auf einem x64-PC gestartet, nennt es das richtige Installationsprogramm zum Herunterladen, statt zu melden, dass Windows nicht unterstützt wird (#1507)
- Sind Namen bereits vergeben, setzt ein Druck auf „Alle ersetzen“, „Alle behalten“ oder „Alle überspringen“ den Tastaturfokus auf „Fortfahren“, sodass die Eingabetaste das Kopieren startet, statt erneut auszuwählen
- Bei geöffnetem Kontextmenü löschen die Tasten Delete und Umschalt+Delete die ausgewählten Dateien nicht mehr, wie im Datei-Explorer; „Löschen“ im Menü selbst (D oder die Schaltfläche) funktioniert weiterhin (#845)
- Startet Arke aus einem PowerShell-Skript mit einem Laufwerk (`Start-Process arke '"D:\"'`), öffnet sich das Laufwerk statt einer Fehlerseite
- „Senden an“ kopiert jetzt immer, wie im Datei-Explorer: Dateien, die an eine Ordnerverknüpfung auf demselben Laufwerk oder derselben Netzwerkfreigabe gesendet wurden, wurden dorthin verschoben
- Wird „Ansicht“ in den Einstellungen für das Kontextmenü ausgeschaltet, wird jetzt auch „Sortieren nach“ im Rechtsklickmenü des Ordners ausgeblendet (#1372)
- Ein USB-Datenträger, der bei laufendem Arke eingesteckt wird, erhält jetzt Miniaturansichten, ohne Arke neu zu starten (#1380)
- Beim Löschen von Dateien, die auf Laufwerken wie Google Drive zu groß für den Papierkorb sind, fragt Arke jetzt wie der Datei-Explorer, ob sie endgültig gelöscht werden sollen, statt bei „Ein unbekannter Fehler ist aufgetreten“ stehenzubleiben (#1132)
- Miniaturansichten in der Fotoansicht verschwinden nach dem Scrollen nicht mehr und bleiben nicht leer (#1638)
- Nach dem Löschen mehrerer Elemente wird das Element direkt danach ausgewählt und nicht mehr eines weiter unten in der Liste (#1587)
- Eine große Datei, die aus einem Archivprogramm auf ein anderes Laufwerk gezogen wird, kommt vollständig an: Arke wartet, bis das Programm sie fertig entpackt hat, statt das bis dahin Vorhandene zu verschieben (#1656)
- Ein Fenster genau dann zu öffnen, wenn Arke sich im Hintergrund aktualisiert, lässt Sie nicht mehr ein paar Sekunden warten
- Eine angeheftete Registerkarte in der Registerkartenleiste zeigt jetzt ihren ganzen Namen, solange Platz ist, mit der Nadel direkt daneben, statt Namen bei einer festen Breite abzuschneiden (#1513)
- Beim Öffnen eines Ordners vom Start aus, etwa des Laufwerks C:, wird der Benutzerordner darin nicht mehr ausgewählt (#1506)
- Ein Klick auf „Rückgängig“ oder „Schließen“ im Hinweis unten rechts klickt nicht mehr zusätzlich die Scrollleiste oder die Liste darunter
- Eine sehr lange Zeile in der Textvorschau einer UTF-16-Datei wird nicht mehr mitten in einem Emoji abgeschnitten, was ein Ersatzzeichen anzeigte (#1573)
- Eine in die Adressleiste eingegebene oder eingefügte Webadresse öffnet sich im Standardbrowser statt mit einer Fehlermeldung über ein Element dieses Namens. Adressen eines gespeicherten WebDAV-Servers öffnen sich weiterhin in Arke; neue gibt man mit davs:// ein (#1627)
- Strg+Eingabe bei mehreren ausgewählten Ordnern öffnet jeden davon in einer neuen Registerkarte, bis zu acht auf einmal, statt nur einen
- Einen Ordner in sich selbst oder in einen Ordner darin einzufügen wird abgelehnt, bevor etwas verschoben oder kopiert wird, und Arke nennt den Grund
- Nach dem Öffnen eines gespeicherten Arbeitsbereichs bringt ein Strg+Umschalt+T alle ersetzten Registerkarten zurück, egal wie viele es waren
- Strg+Z und Strg+Y machen Dateivorgänge auch auf der Startseite, auf der Papierkorb-Seite und in der Seitenleiste rückgängig und wiederholen sie
- Das Kontextmenü schließt sich nicht mehr von selbst, wenn eine Menüerweiterung eines Programms kurz den Fokus übernimmt (#1707)
- Cloudordner mit reinen Online-Dateien zeigen jetzt die Wolke wie im Datei-Explorer statt des Häkchens eines Ordners, der ganz auf diesem PC liegt
- Alt+Eingabe öffnet für Elemente auf einem SFTP- oder WebDAV-Server nicht mehr das Eigenschaftenfenster, das dort Ordner durchlief und Bilder herunterlud; das Menü bot es nie an
- Strg+N in einem Ordner auf einem SFTP- oder WebDAV-Server öffnet ein neues Fenster so wie das Menü für einen Serverordner, ohne zu versuchen, diesen Ordner darin zu öffnen
- Sind zwei Bereiche auf demselben Ordner eines SFTP- oder WebDAV-Servers geöffnet, erscheint eine Änderung in einem Bereich jetzt auch im anderen
- Unter Linux erscheint Arkes Symbol direkt nach der Installation mit `install.sh` im Dock (#1704)
- Unter Linux wird ein symbolischer Link auf einen Ordner als Ordner angezeigt, sortiert und geöffnet (#1703)
- Das Tastenkürzel für die Suche auf diesem PC aus jedem Programm lässt sich jetzt mit Alt und Umschalt plus einer Satzzeichentaste aufnehmen, etwa Alt+Umschalt+. (#1688)
- Ein Name, der mit einem Bindestrich beginnt und in einer schmalen Spalte gekürzt wird, behält seinen Bindestrich, statt nur die Auslassungspunkte zu zeigen (#1345)

## 0.13.0 (2026-12-13)

### Funktionen

- Arke läuft unter Linux als Vorschau in Release Candidates: X11 und Wayland, ein tar.gz, das sich mit install.sh pro Benutzer installiert und selbst aktualisiert, sowie .deb-, .rpm- und Arch-Pakete.
- Linux: Der Hintergrunddienst für die Suche über den ganzen Computer (Einstellungen › Suche › Live-Aktualisierung) kommt zu Linux: Er verfolgt jeden lokalen Datenträger ab dem Start als Ganzes, inklusive btrfs-Subvolumes, sodass Änderungen während Arke geschlossen war, beim nächsten Öffnen ohne erneutes Durchsuchen gefunden werden; jeder Benutzer erfährt nur von Ordnern, die er öffnen kann. Unter NixOS aktiviert ihn das Modul von Arkes Flake (programs.arke.searchService).
- Doppelte Dateien über das Kontextmenü eines Ordners oder seines Hintergrunds finden: Dateien werden nach Größe, dann nach den ersten 64 KiB und schließlich per SHA-256 verglichen; die Kopien werden in einem schreibgeschützten eigenen Fenster nach Inhalt gruppiert. Dort wird nichts gelöscht.
- Die Spalte „Größe“ zeichnet unter der Größe jeder Datei und jedes Ordners einen kleinen Balken, dessen Länge sich an der größten Datei in der Ansicht orientiert.
- Farbetiketten: Dateien und Ordner im Kontextmenü mit einer von sieben Farben markieren; die Farbe folgt dem Eintrag über Ordner und Sitzungen hinweg, erscheint als Punkt neben dem Namen, und jede verwendete Farbe erhält einen intelligenten Ordner in der Seitenleiste mit allem, was so markiert ist.
- Erweiterungen: Lua-Skripte im Plugins-Ordner fügen Kontextmenübefehle hinzu und können schreibgeschützte Panels deklarieren; `.wasm`-Skripte laufen ohne wasmtime-Installation in einem eingebauten Interpreter; Einstellungen › Erweiterungen zeigt, was geladen wurde und was fehlschlug.
- Dropbox- und Google-Drive-Ordner werden auf diesem PC gefunden (einschließlich „My Drive“ und „Shared drives“ eines eingebundenen Google Drive) und in der Seitenleiste angezeigt; Dateien dort tragen die Markierung des Anbieters, und „Cloud-Link kopieren“ führt den eigenen Befehl des Anbieters aus dem Windows-Kontextmenü aus.
- Eine Suche im Suchoptionen-Bereich für diesen PC oder einen Ordnerbereich speichern: Sie erscheint unter „Gespeicherte Suchen“ in den Favoriten, öffnet sich wieder in diesem Bereich und lässt sich über die Zeile mit F2 oder „Umbenennen“ benennen.
- Treemap… im Kontextmenü eines Ordners oder seines Hintergrunds zeigt die Ordner und Dateien direkt darin als proportionale Kacheln; ein Klick auf einen Ordner springt hinein, „Nach oben“ führt zurück.

### Korrekturen

- Ein neues oder wiederhergestelltes Fenster öffnet sich nicht mehr genau über einem offenen: Es rückt nach unten und rechts.
- Beim ersten Start mit einem Ordner öffnet sich die Willkommensseite in einer Registerkarte daneben, statt den Ordner zu ersetzen.
- Dateien ohne Erweiterung werden nach ihrem Inhalt angezeigt: Bilder, PDFs, Videos, Ton, Skripte und Text.
- Foto-Miniaturansichten erscheinen schneller: Sie entstehen aus der eingebetteten Vorschau, und auf Festplatten zeigen große Vorschaubilder diese schon während des Lesens.
- Das Erstellen des Suchindex auf einer Festplatte ist schneller (etwa ein Drittel weniger Zeit bei einem großen Ordnerbaum).
- Das Löschen in einen Papierkorb mit vielen Einträgen bleibt nicht mehr bei „Wird vorbereitet…“ stehen, während der Papierkorb gezählt wird.
- Linux: Die Spalte „Berechtigungen“ zeigt die Rechte jedes Eintrags wie `ls -l` (rwxr-xr-x) und sortiert danach; die Pakete melden Arke per AppStream an Softwarezentren, und ein mit Nix installiertes Arke überlässt Nix die Updates.
- Linux: Arke .deb-, .rpm- und Arch-Pakete werden über den Paketmanager aus Arkes eigenen signierten Repositories aktualisiert (`install.sh --package` richtet sie ein); fehlen sie, erklärt Einstellungen › Updates, wie man sie hinzufügt. Dazu kommen ein offizielles Nix-Flake, die Installationsquelle im Problembericht und Links in Arke (Versionshinweise, Quellcode, Problem melden), die im Browser öffnen.
- Linux: Die Suche über den ganzen Computer verfolgt Änderungen auch auf Datenträgern mit mehr Ordnern, als das System überwachen lässt: Sie überwacht so viele wie möglich, nennt den Rest täglich aktualisiert und durchsucht nicht immer wieder den ganzen Datenträger.
- Der Arke-Fork heißt jetzt Arke+. Windows-Versionen können bei konfiguriertem vertrauenswürdigem Zertifikat Authenticode-Signierung verwenden; bei Windows Cloud Files registrierte Dropbox-Ordner können den nativen Synchronisierungsstatus anzeigen.
- Das Scrollen großer Ordner ist etwas schneller: Ohne Etiketten normalisieren Zeilen keine Pfade mehr, und konfigurierte Cloud-Stammordner werden einmal statt pro Zeile normalisiert (Zeilenaufbau im 100.000-Einträge-Test 0,15 ms → 0,14 ms; Bildtakt unverändert).
- „Ordner in Arke öffnen“ wird während der Laufzeit alle fünf Minuten erneut geprüft, und die Ordnerregistrierung wird repariert, wenn ein Windows-Update oder eine Richtlinie sie geändert hat.
- Update-Hinweise nennen jetzt Arke+, und die Überschriften von What's New sind in allen unterstützten UI-Sprachen übersetzt.
- Die Toasts eines Bereichs erscheinen jetzt über den Willkommens- und Update-Hinweisen statt darunter, und die Hinweise stapeln sich in einer Ecke. „Duplikate suchen“ meldet Dateien jeder nicht leeren Größe (auch eine doppelte 52-Byte-Notiz) und liest die übersprungenen Inhalte Screenreadern vor. Die Bereichsleiste behält „Neuer Ordner“ bei aktiver Auswahl, ein geteilter Tab markiert weiter den durchsuchten Bereich, und japanische Menüschaltflächen erhalten Platz für ihre Beschriftungen; „Tag“, „Plugins“ und „Cloud-Link kopieren“ zeigen keine Ziffern als Zugriffstasten mehr. Die Schaltfläche „Anpassen“ der Willkommensseite reagiert auf Erweitern/Reduzieren von UI Automation, die Laufwerksschalter in den Sucheinstellungen werden grau, solange die PC-Suche aus ist, und `arke.exe --api` liest eine gepipte Anfrage auch ohne `-`. Die Kapazität eines Laufwerks wird von Screenreadern mit seiner Zeile gelesen (der Tooltip, der das „+“ neben Network verdeckte, ist weg), und die Statusleiste für Screenreader bleibt im Fenster.

## 0.12.3 (2026-12-10)

Das Upstream-Arke 0.12.3, von dem dieser Fork ausgeht. Die vollständigen Hinweise stehen im [Upstream-Änderungsprotokoll](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
