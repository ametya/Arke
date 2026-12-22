# Änderungsprotokoll

Von `cargo xtask version` aus den Dateien in `.changeset/` erzeugt; die englische Fassung ist [CHANGELOG.md](CHANGELOG.md).

## 0.14.1 (2026-12-22)

### Korrekturen

- Die Ordner, die der Seitenleistenbaum öffnet, um dem aktuellen Ordner zu folgen, bleiben jetzt offen, wenn du zu einem anderen Ordner wechselst – bis du sie selbst schließt (#2192)
- Der Zweig eines Netzlaufwerks im Seitenleistenbaum bleibt offen, nachdem du das Laufwerk verlassen hast (#2193)
- Aus einem anderen Computer über ein Tool zum Teilen der Zwischenablage eingefügte oder abgelegte Dateien melden dem Tool jetzt wie im Datei-Explorer ihre Ankunft, sodass es den Rest sendet; Abbrechen beendet ein Einfügen, das noch auf das Tool wartet (#1705)
- Das Kandidatenfenster der Eingabemethode erscheint in jedem Textfeld neben dem eingegebenen Text, auch im Umbenennungsfeld der Dateiliste, statt an der falschen Stelle oder gar nicht (#2140)
- Chinesisch mit einer Eingabemethode in einem Textfeld, auch im Suchfeld, einzugeben, wird nicht mehr zu einfachen Buchstaben: Die Eingabemethode bleibt eingeschaltet, solange das Feld den Tastaturfokus hat (D#2075)
- Beim Schließen eines Fensters werden Grafik, Touchpad-Gesten und Bildschirmleser-Unterstützung freigegeben, solange das Fenster noch existiert, und zwar in der Reihenfolge, die Windows erwartet. Das war wahrscheinlich der Grund, warum Arke nach dem Schließen des letzten Fensters manchmal nicht mehr reagierte; tritt es weiterhin auf, zeigt das Protokoll, bei welchem Schritt es hängen blieb (#1409)
- Schlägt ein Update mittendrin fehl, etwa weil ein Sicherheitsprogramm die neue Version entfernt, fehlt danach nicht mehr Arkes Programmdatei – zuvor meldete der Explorer für jeden Ordner „Klasse nicht registriert“ (#2169)
- Nach dem Schließen von Arkes Fenstern halten in Arke kopierte Dateien andere Programme nicht mehr an der Zwischenablage auf, was das Kopieren von Dateien aus einer Remotedesktop-Sitzung verhindern konnte (#1888)

## 0.14.0 (2026-12-21)

### Funktionen

- In der Symbolsicht zeigt eine Verknüpfung zu einem Bild oder Video die Miniaturansicht ihres Ziels mit dem Verknüpfungspfeil, wie im Datei-Explorer (#1660)
- Ein freigegebener Ordner lässt sich als Netzwerkort ohne Laufwerksbuchstaben hinzufügen: Wählen Sie als Buchstaben „Keiner“, erscheint er unter „Netzwerk“ mit seinem Namen und bleibt nach einem Neustart erhalten (#1291)
- Einstellungen › Durchsuchen › Standardansicht hat einen Schieberegler für die Größe, mit der Symbole öffnen, und bei Fotos für die Größe der Bilder, in Ordnern ohne eigene Größe (#1287, #1737)
- Ein Doppelklick auf eine Registerkarte kann sie schließen: Aktivieren Sie dies unter Einstellungen › Registerkarten und Fenster › Registerkarten. Angeheftete Registerkarten schließen so nie (#471)

### Korrekturen

- „\\tsclient“ in einer Remotedesktop-Sitzung zu öffnen listet die von Ihrem eigenen Computer umgeleiteten Laufwerke auf, statt mit „Die Netzwerkadresse ist ungültig“ zu scheitern (#1804)
- Eine Registerkarte auf einem Laufwerk oder einer Netzwerkfreigabe zeigt das Laufwerkssymbol statt eines Ordners – ebenso die zuletzt besuchten Orte der Adressleiste sowie die Menüs „Zurück“ und „Vorwärts“
- Werden Dateien mit gleichem Namen und verschiedenen Endungen wie `trip.docx` und `trip.pdf` zusammen komprimiert, erhält das ZIP ihren Namen statt den des Ordners
- Ist über einem Bereich ein Dialog geöffnet (Namen bereits vergeben, eine Bestätigung), erreichen Tasten wie Strg+L, F5 oder Strg+V den Bereich dahinter nicht mehr
- Eine symbolische Verknüpfung zu einer Datei zeigt das Symbol oder die Miniaturansicht ihres Ziels mit dem Verknüpfungspfeil statt eines weißen Blatts (#1854)
- Unter Windows 11 listet „Ändern…“ in den Eigenschaften wieder die Apps auf, statt nur auf die Einstellungen zu verweisen (#1865)
- Unter Windows 10 bietet die Auswahl einer App zum Öffnen einer Datei „Immer diese App verwenden“ (#1004), und „Ändern…“ in den Eigenschaften listet die Apps auf, statt auf die Einstellungen zu verweisen (#1019)
- Ein Update bringt eine gelöschte oder verschobene Verknüpfung auf dem Desktop oder im Startmenü nicht mehr zurück (#1712)
- Registerkarten zeigen das benutzerdefinierte Symbol eines Ordners, so wie die Favoriten in der Seitenleiste (#1176)
- Das Kopieren einer Datei ab 256 MB auf ein über Remotedesktop umgeleitetes Laufwerk funktioniert, statt mit „Der Parameter ist falsch“ zu scheitern (#1804)
- Der Verknüpfungspfeil sieht bei jedem Element gleich aus: Auf Bild-Miniaturansichten und symbolischen Verknüpfungen ist er jetzt ebenfalls der blaue Windows-Pfeil wie bei den Verknüpfungen daneben
- Auf einem Windows ohne PDF-Komponente sagt die PDF-Vorschau dies, statt zu behaupten, die Datei sei möglicherweise geschützt oder beschädigt, und PDF-Miniaturansichten fragen nicht mehr weiter danach (#1729)
- Ein über „Weitere Optionen“ an Schnellzugriff angehefteter Ordner erscheint sofort in der Seitenleiste, ohne das Fenster erneut zu aktivieren (#1735)
- Die Verlaufsliste der Adressleiste zeigt bei langen Pfaden jetzt die letzten Ordner und lässt die Mitte weg, damit Orte mit gleichem Anfang unterscheidbar sind; der vollständige Pfad steht im Tooltip (#1724)
- Ausgewählte Elemente heben sich im dunklen Design deutlicher ab (#1308)
- Beim Umschalten eines Ordners auf Fotos oder Symbole gilt die Standardgröße unter Einstellungen › Durchsuchen, sofern der Ordner keine eigene Größe hat (#1737)
- Der Problembericht verbirgt die Namen auch in einem zweiten Pfad in derselben Protokollzeile (#1646)
- Wird Start in einer Seite eines geteilten Tabs geöffnet, nimmt es nur diese Seite ein, und der Ordner auf der anderen Seite bleibt sichtbar (#1031)
- In einem geteilten Tab öffnet „Start“ in der Seitenleiste auf der Seite, in der Sie sich befinden, auch wenn die andere Seite bereits Start zeigt (#1031)
- Das Schließen einer Teilung, die durch Ziehen einer Registerkarte auf eine andere entstand, gibt beide Registerkarten mit ihrer Anheftung und ihrem Namen zurück; eine mit der Schaltfläche erstellte Teilung behält weiterhin nur die genutzte Seite (#1300)
- Wird Start aus einer angehefteten Registerkarte geöffnet, erhält es eine eigene Registerkarte wie ein Ordner, und die angeheftete Registerkarte zeigt weiterhin ihren Ordner (#1558)
- Der Hinweis der Statusleiste für „Ausgeblendete Elemente anzeigen“ nennt die Taste, die Sie dafür vergeben haben, und lässt sie weg, wenn Sie sie entfernt haben (#1778)
- Mit „Auf aktuellen Ordner erweitern“ klappt der Baum unter „Dieser PC“ jetzt bis zum aktuellen Ordner auf, auch wenn er ein Favorit ist, und der Favorit bleibt die markierte Zeile (#1486)
- Das Löschen oder Verschieben eines großen Ordners ist schneller: Seine Größe wird nicht mehr immer wieder neu berechnet, während er sich leert
- Ein aus dem Startmenü geöffneter Ordner kommt in den Vordergrund; das Startmenü bleibt nicht mehr über Arke geöffnet (#1824)
- Die Leertaste gedrückt zu halten öffnet und schließt die Schnellansicht nicht mehr wieder und wieder: Nur das Drücken selbst löst sie aus (#1801)
- In der geteilten Ansicht zoomen Strg+Mausrad und Zwei-Finger-Geste über dem Teil der Schnellansicht, der über der anderen Seite liegt, jetzt die Vorschau und nicht die Dateiliste der anderen Seite dahinter (#1802)
- Ordner mit Zehntausenden von Elementen öffnen sich schneller
- Aus einem Programm wie WinSCP gezogene Dateien, das sie als Dateien auflistet, aber ihr Vorhandensein verneint, werden jetzt in den Ordner abgelegt, statt dass das Ziehen abgelehnt wird (#699)
- In den Einstellungen zeigt eine kurze Aufklappliste alle Auswahlmöglichkeiten auf einmal, statt die letzte hinter einem Scrollen zu verstecken
- Die Eingabetaste auf einer ausgegrauten Zeile des Rechtsklickmenüs lässt das Menü geöffnet, statt es zu schließen, wie es ein Klick tut (#1431)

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
