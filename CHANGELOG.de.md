# Änderungsprotokoll

Von `cargo xtask version` aus den Dateien in `.changeset/` erzeugt; die englische Fassung ist [CHANGELOG.md](CHANGELOG.md).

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
- Die Toasts eines Bereichs erscheinen jetzt über den Willkommens- und Update-Hinweisen statt darunter, und die Hinweise stapeln sich in einer Ecke.
- „Duplikate suchen“ meldet Dateien jeder nicht leeren Größe (auch eine doppelte 52-Byte-Notiz) und liest die übersprungenen Inhalte Screenreadern vor.
- Die Bereichsleiste behält „Neuer Ordner“ bei aktiver Auswahl, ein geteilter Tab markiert weiter den durchsuchten Bereich, und japanische Menüschaltflächen erhalten Platz für ihre Beschriftungen; „Tag“, „Plugins“ und „Cloud-Link kopieren“ zeigen keine Ziffern als Zugriffstasten mehr.
- Die Schaltfläche „Anpassen“ der Willkommensseite reagiert auf Erweitern/Reduzieren von UI Automation, die Laufwerksschalter in den Sucheinstellungen werden grau, solange die PC-Suche aus ist, und `arke.exe --api` liest eine gepipte Anfrage auch ohne `-`.
- Die Kapazität eines Laufwerks wird von Screenreadern mit seiner Zeile gelesen (der Tooltip, der das „+“ neben Network verdeckte, ist weg), und die Statusleiste für Screenreader bleibt im Fenster.

## 0.12.3 (2026-12-10)

Das Upstream-Arke 0.12.3, von dem dieser Fork ausgeht. Die vollständigen Hinweise stehen im [Upstream-Änderungsprotokoll](https://github.com/Koimsurai/Arke/blob/v0.12.3/CHANGELOG.md).
