# Änderungsprotokoll

Von `cargo xtask version` aus den Dateien in `.changeset/` erzeugt; die englische Fassung ist [CHANGELOG.md](CHANGELOG.md).

## 0.16.2 (2027-01-02)

### Korrekturen

- Vorschaubilder fehlen nicht mehr, wenn der Vorschaubild-Helfer auf einem ausgelasteten Rechner länger zum Starten braucht: Er meldet jetzt, dass er bereit ist, bevor die für eine Anfrage erlaubte Zeit beginnt. Auch automatisierte UI-Tests sind stabiler: Der Treemap-Test wartet auf das Ende des Ordner-Scans, und die langsamsten Tests erhalten mehr Zeit, sodass Release-Prüfungen zuverlässiger sind.

## 0.16.1 (2027-01-01)

### Korrekturen

- Plugin-Panels wechseln jetzt mit Tab und Umschalt+Tab zwischen Feldern und Schaltflächen, behalten während einer laufenden Aktion gemachte Änderungen und löschen gespeicherte Werte für Felder, die ein Plugin nicht mehr hat. Entlaufene Wasm-Plugins werden gestoppt statt zu hängen, zurückgegebener Paneltext ist auf 64 KiB begrenzt, Aktionen ignorieren unbekannte Feldschlüssel, bei doppelten Feldern gilt der erste Eintrag, und nach dem Schließen eines Panels kopiert eine verspätet fertige Aktion nicht mehr in die Zwischenablage.
- Ordnerübergreifende Suchen ignorieren jetzt einen gewählten Ordner, der in einem anderen gewählten Ordner liegt, damit Dateien nicht doppelt erscheinen, und eine Suche in einem einzelnen gewählten Ordner zeigt für jedes Ergebnis den vollständigen Pfad. Gespeicherte ordnerübergreifende Suchen werden beim Laden ebenso bereinigt.
- Linux：Die Bibliotheken für den Desktop-Session-Bus (zbus und zvariant) wurden auf Versionen mit Korrekturen für mehrere Denial-of-Service-Probleme aktualisiert.

## 0.16.0 (2026-12-30)

### Funktionen

- Archive (zip, 7z, rar, tar und ähnliche) öffnen sich als Ordner: Ein Doppelklick geht hinein, außer ein anderes Programm ist der Standard für den Typ, und „Als Ordner öffnen“ im Menü tut es immer (#515)
- `arke.exe pack.zip` und Dateitypen, die mit Arke geöffnet werden, gehen in das Archiv; mit aktivem „Ordner in Arke öffnen“ auch ein Archiv, das ein anderes Programm als Ordner öffnet (#1063)
- In einer Zip zeigt die Detailansicht auch die komprimierte Größe und das Verhältnis jeder Datei, und in jedem Archiv markiert ein Schloss, was das Kennwort braucht (#515)
- In einem Archiv zeigt „Eigenschaften“ die komprimierte Größe, das Verfahren und die Prüfsumme, und „Extrahieren“ in der Symbolleiste und im Menü extrahiert alles daneben (#515)
- Eine Zip lässt sich wie ein Ordner ändern: hineinkopieren, Dateien hinein oder direkt auf das Symbol ziehen, herausverschieben, umbenennen, löschen und neue Ordner anlegen, mit Ctrl+Z zum Rückgängigmachen. Die alte Zip wird erst ersetzt, wenn die neue vollständig ist (#515) (#1490)
- Dateien und Ordner lassen sich auf Telefone und andere USB-Geräte kopieren sowie zwischen deren Ordnern und zum oder vom PC verschieben. Ein verschobenes Original wird erst entfernt, wenn seine Kopie vollständig ist.
- Auf Telefonen und anderen USB-Geräten lassen sich Ordner und Dateien umbenennen, löschen und anlegen. Löschen ist dort endgültig und fragt vorher; Verschieben und Umbenennen erledigt das Gerät selbst, sonst läuft es über den PC.
- Telefone und andere Geräte, die nur Lesen erlauben, oder ein nicht änderbarer Speicher lehnen Kopieren, Verschieben, Löschen, Umbenennen und neue Ordner vorab ab. Menüs und Ablegen lassen weg, was das Gerät nicht erlaubt, und sagen warum.
- Der freie Speicher wird vor dem Kopieren auf ein Gerät geprüft, wenn es ihn meldet; läuft es voll oder endet eine Datei zu kurz, wird die unvollständige Datei entfernt und das verschobene Original bleibt. Eine undatierte Datei auf einem Gerät lässt sich anhand ihrer Größe ersetzen.
- Einstellungen › Kontextmenü hat jetzt eine Seite „Menüreihenfolge anpassen“: Menüart wählen, Zeilen per Ziehen oder Tastatur verschieben, Einträge in einen Ablagebereich ausblenden, rückgängig machen oder zurücksetzen sowie angeheftete Windows-Befehle und „Öffnen mit“-Programme dort verwalten. Ordner in der Seitenleiste folgen derselben Reihenfolge und denselben ausgeblendeten Einträgen.
- Einstellungen › Cloud-Konten verbindet Dropbox und Google Drive mit OAuth 2.0 PKCE (eigener App-Schlüssel/Client-ID und eigenes Geheimnis) und erstellt Freigabelinks für „Cloud-Link kopieren“ über die offiziellen APIs. Nur Pfade unter ausgewählten lokalen Stammordnern nutzen die API; getrennte Konten, nicht ausgewählte Stammordner, API-Fehler und OneDrive fallen auf den Windows-Shell-Befehl des Anbieters zurück. Geheimnisse und Tokens bleiben im System-Geheimnisspeicher, nie in settings.json.
- Plugin-Panels sind jetzt bearbeitbar: Lua- und Wasm-Sidecars deklarieren Text- und Schalterfelder sowie Aktionsschaltflächen, und ein Lua-`panel_action` (oder Wasm-Programm) aktualisiert Paneltext, zurückgegebene Feldwerte und Status-/Toast-Meldungen. Feldwerte werden in settings.json unter `plugin_panel_values` gespeichert (nicht im Geheimnisspeicher).
- Gespeicherte Suchen können jetzt mehrere gewählte Ordner umfassen: Wählen Sie in den Suchoptionen „Ordner“, fügen Sie den angezeigten oder andere Ordner hinzu und durchsuchen Sie sie samt Unterordnern gemeinsam. Ergebnisse zeigen vollständige Pfade; gespeicherte Suchen behalten ihre Ordnerliste und öffnen sich wieder aus Favoriten. Bestehende gespeicherte Suchen werden unverändert geladen.
- Unter „Einstellungen › Browsen“ gibt es „Archive als Ordner öffnen“: Archive öffnen sich in Arke, auch wenn WinRAR, 7-Zip oder ein anderes Programm der Standard dafür ist (#2069)

## 0.15.0 (2026-12-30)

### Funktionen

- Die Schaltfläche in der Taskleiste zeigt den Fortschritt laufender Dateivorgänge (#895)
- Die Spaltenansicht hat jetzt für jede Ebene des Pfads eine Spalte, von den Laufwerken bis zum aktuellen Ordner: Seitlich scrollen zeigt die Ebenen darüber, und in jeder davon kann man klicken, ziehen oder ablegen (#247)
- Ein FTP-Server kann als Netzwerkort hinzugefügt werden: durchsuchen, Dateien hinein- und herauskopieren, Ordner anlegen, umbenennen und löschen, mit Namen in UTF-8 oder GBK; Arke fragt vorher, bevor es das Kennwort und die Dateien unverschlüsselt sendet, meldet sich mit einem in `ftp://benutzer:kennwort@host` eingegebenen Kennwort nur für die Sitzung an und kommt auch mit Servern zurecht, die keine Anmeldung brauchen oder bei fehlenden Einträgen ungewöhnlich antworten (#1169)
- Die Treemap zeichnet jetzt den ganzen Ordnerbaum auf einmal und verschachtelt den Inhalt jedes Ordners in seiner Kachel; die kleinsten Kacheln jeder Ebene werden unter „Andere“ zusammengefasst

### Korrekturen

- Der Neuaufbau des Suchindex stoppt, bevor er zu viel Arbeitsspeicher des Computers belegt: Der aktuelle Index bleibt in Betrieb, und der Neuaufbau wird eine Stunde später erneut versucht
- Mit dem Suchdienst merkt sich „Diesen PC durchsuchen“ auch bei ausgelastetem Laufwerk weiter, wo es aufgehört hat: Beim nächsten Start holt es die Änderungen seit Arke geschlossen war von dort nach, statt jedes Mal vom selben alten Punkt (#1389)
- Die Suche auf dem ganzen Computer funktioniert auch dann, wenn eines der Laufwerke nicht gelesen werden kann, etwa eine geschützte Systempartition: Die anderen Laufwerke werden wie gewohnt indiziert, und Arke startet nicht mehr ständig neu und belastet Prozessor und Festplatten dauerhaft (#1499)
- Ein Ordner, in den gerade Dateien kopiert oder verschoben werden, kann erst nach Abschluss umbenannt werden; Arke sagt das jetzt, wo das Umbenennen früher zwei Ordner mit jeweils einem Teil der Dateien hinterließ
- „Bis zum geöffneten Ordner erweitern“ öffnet jetzt auch den Seitenleisten-Baum auf zugeordneten Netzlaufwerken unter „Netzwerk“ (#1830)
- Der Suchindex für den ganzen Computer speichert sich auf einem ausgelasteten Systemlaufwerk nicht mehr alle paar Sekunden neu (etwa 100 GB in 40 Minuten): Änderungen in Ordnern, die er auslässt, werden ignoriert, und der Rest wird in ruhigen Momenten eingefügt (#2009)
- Mit aktiviertem „Diesen PC durchsuchen“ hält Arke nicht mehr ständig einen Teil eines CPU-Kerns beschäftigt, während nichts passiert (#2006)
- Bei aktiviertem „Build-Ordner überspringen“ gelangen geänderte Dateien in den bin- und obj-Ordnern eines .NET-Projekts nicht mehr in den Suchindex für den ganzen Computer (#2007)
- Einen Ordner von der Suche auf dem ganzen Computer auszuschließen, wieder hinzuzufügen oder „Build-Ordner überspringen“ einzuschalten, baut den gesamten Index nicht mehr neu auf: Nur dieser Ordner wird entfernt oder wieder aufgenommen, und Suchergebnisse zeigen keine seit dem letzten Speichern gelöschten Elemente mehr anstelle anderer an
- Die Suche auf dem ganzen Computer lässt standardmäßig weg, was Windows und Programme ständig ändern und niemand sucht: temporäre Dateien, Caches und Browserprofile unter AppData und ProgramData sowie Windows' Ordner für Prefetch, Updates, Kompatibilität, Komponentenspeicher und Container und Arkes eigene Ordner für Einstellungen, Protokoll und Cache. Die Ordner selbst sind weiterhin auffindbar, und die Einstellungen listen sie unter „Standardausschlüsse des Systems“, wo jeder wieder hinzugefügt werden kann (#2009)
- Die Einstellungen unter „Zuletzt am häufigsten aktualisierte Ordner“ listen die aktivsten Ordner jedes Laufwerks, verschieben sich nicht mehr, während man sie ansieht (neuere Zählerstände warten auf „Neueste anzeigen“), lassen mehrere Ordner zum gemeinsamen Ausschließen ankreuzen, zeigen die ausgeschlossenen getrennt und lassen aus, was bereits von den Standardausschlüssen des Systems abgedeckt ist
- Der Neuaufbau des Index für den ganzen Computer durch die Ordner wird von selbst langsamer, während die Festplatte mit etwas anderem beschäftigt ist, statt sie bei 100 % zu halten (#1992)
- „Build-Ordner überspringen“ auszuschalten baut den Index für den ganzen Computer nicht mehr neu auf, wenn der Suchdienst ihn erstellt hat: Nur die Build-Ordner werden erneut aufgenommen
- Der Index der Computer-Suche speichert die verfolgten Änderungen, indem er nur die neuen an sein Protokoll anhängt, statt alle paar Minuten alle erneut zu schreiben; dadurch schreibt er weit weniger auf die Festplatte, und ein durch Stromausfall abgebrochenes Speichern behält alles davor (#2009)
- Der Index der Computer-Suche wächst nicht mehr mit den Namen längst gelöschter Dateien weiter: Beim Zusammenführen der Änderungen werden Namen verworfen, die nichts mehr verwendet
- Der Index der Computer-Suche hält Änderungen seit dem Speichern in viel weniger Arbeitsspeicher und durchsucht sie genauso schnell wie den Rest; Ordner, deren Inhalt sich geändert hat, werden für ihre Größe weiterhin aus dem Index berechnet, statt erneut durchsucht zu werden (#2009)
- Wenn der Index der Computer-Suche seine Änderungen zusammenführt, schreibt er den neuen Index beim Erstellen, statt zuerst eine zweite Kopie im Speicher anzulegen; dadurch steigt der Speicherbedarf nicht mehr jedes Mal um die Größe des Index
- Der Index der Computer-Suche speichert nun eine Datei pro Laufwerk: Ein neu hinzugekommenes Laufwerk wird allein indiziert, ein eine Zeit lang abgezogenes Laufwerk findet seinen Index wieder, und Änderungen auf einem Laufwerk schreiben die Indizes der anderen nicht mehr um. Ein von einer älteren Version gespeicherter Index wird unverändert verwendet und beim nächsten Zusammenführen seiner Änderungen aufgeteilt
- Das Entfernen eines Elements trägt nicht mehr immer wieder dieselbe Entfernung in den Suchindex ein, sodass seine Änderungsliste kleiner bleibt
- Das Umbenennen oder Verschieben eines großen Ordners lässt die Computer-Suche ihn nicht mehr erneut lesen oder den Index neu aufbauen: Seine Dateien erscheinen sofort am neuen Ort
- Ordner, die von der Suche auf dem ganzen Computer ausgeschlossen werden, während der Index noch startet, werden jetzt sofort weggelassen statt erst nach einem Neustart
- Die Suche auf diesem PC indiziert WebDAV-Laufwerke (etwa eine SharePoint-Bibliothek) nicht mehr von selbst, sodass diese Laufwerke nicht mehr getrennt werden; du kannst eines weiterhin von Hand zur Suche hinzufügen (#1592)
- Arke gibt mehr Speicher zurück, während es ohne Fenster im Infobereich wartet und wenn Windows knapp an Speicher ist. Was ein sichtbares Fenster zeigt, bleibt erhalten, und minimierte Fenster geben ihren Grafikspeicher bis zum Wiederherstellen zurück
- Bleibt nur das Infobereichssymbol und läuft keine Kopie, gibt Arke die Grafikkarte frei, sobald Sie weg sind (gesperrt, Bildschirm aus oder Ruhezustand), gibt den Speicher und die Threads zurück, die der Grafiktreiber dafür hielt, und nimmt sie zurück, sobald Sie zurückkehren (#966)
- Die Suche in den Unterordnern eines Ordners durchsucht jedes Element darunter, egal wie viele, braucht weit weniger Speicher und gibt ihn frei, sobald Sie die Suche verlassen (#1912)
- Jedes offene Fenster belegt weniger Grafikspeicher, bei einem Fenster mit 2560×1600 etwa 16 MB weniger
- Beim Umbenennen auf einen bereits vergebenen Namen verhält sich Arke wie der Datei-Explorer: Bei einer Datei wird die nächste freie Nummer angeboten, bei einem Ordner das Zusammenführen mit dem vorhandenen Ordner, und beim Umbenennen mehrerer Elemente werden belegte Nummern übersprungen. Wird ein Umbenennen abgelehnt, kommt das Umbenennen-Feld mit dem eingegebenen Namen zurück (#2150)
- Such- und Filterfelder berücksichtigen jetzt auch die noch zusammengesetzte koreanische Silbe, sodass die Ergebnisse mit jedem Tastendruck folgen statt eine Silbe hinterherzuhinken
- Die Suchergebnisse in „Dieser PC“ aktualisieren sich von selbst: Dateien, die bei geöffneten Ergebnissen erstellt, gelöscht, umbenannt oder verschoben werden, erscheinen oder verschwinden ohne Aktualisierung, und Auswahl sowie Position in der Liste bleiben erhalten (#2343)
- In der Spaltenansicht bleiben die übergeordneten Ordner beim Wechsel in einen Ordner sichtbar, so viele wie ins Fenster passen, statt weggescrollt zu werden; das gilt auch für einen leeren Ordner (#1836)
- „Dieser PC“ meldet nach dem Aufbau des Index oder nach dem Ausschließen eines Ordners von der Suche nicht mehr weiter, dass der Index gerade aufgebaut wird
- Unter Linux findet die Suche in „Dieser PC“ jetzt Dateien in /home und anderen Ordnern, die ein eigenes btrfs-Subvolume sind, wie in der Standardaufteilung von CachyOS, Fedora und openSUSE (#2330)
- Unter Linux umfasst die Suche in „Dieser PC“ jetzt auch feste Datenträger, die die Seitenleiste nicht auflistet, etwa ein `/home` auf einer eigenen Partition oder eine separate `/srv`- oder `/var`-Festplatte. Snapshots, Freigaben, Wechseldatenträger und die eigenen Ordner des Systems bleiben außen vor
- Beim Umbenennen eines gespeicherten Arbeitsbereichs schließt die Schaltfläche „Speichern“ das Umbenennen jetzt ab: Die offenen Registerkarten werden nicht mehr als weiterer Arbeitsbereich gespeichert und der neue Name geht nicht verloren. (#2051)
- Mit eingeschalteter Inhaltssuche verschwinden Ordner nicht mehr, bevor du eingegeben hast, wonach du suchst; bis dahin bleibt die ganze Liste sichtbar
- Wählst du im Sortiermenü oder unter „Sortieren nach“ im Kontextmenü die Spalte, nach der bereits sortiert wird, kehrt sich die Reihenfolge jetzt um – wie im Datei-Explorer
- Die Suche auf dem ganzen Computer lässt auch die Ordner für temporäre Dateien weg, an die die Variablen TEMP und TMP sie verschoben haben (#2371)
- Wird ein Ordner mit einem versteckten Systemordner darin verschoben, bleibt der alte Ort nicht mehr von der Suche ausgeschlossen: Änderungen in einem dort neu angelegten normalen Ordner werden gefunden, der Inhalt des verschobenen versteckten Ordners bleibt außen vor
- Die Sortierung einer „Dieser PC“-Suche nach Datum oder Größe berücksichtigt jetzt alle Treffer: Eine Suche nach `.mp3` mit anschließender Sortierung nach Datum konnte bei mehr als 1.000 Treffern die neuesten Dateien auslassen. Eine Suche nur mit Filtern ordnet Dateien auf Netzlaufwerken jetzt ebenfalls an ihren richtigen Platz unter den anderen ein
- Unter Windows 10 1809 (LTSC 2019) lässt sich das Fenster wieder an der linken, rechten und unteren Kante sowie an den Ecken vergrößern oder verkleinern, nicht nur an der Oberkante (#1868)
- Desktop, Downloads und die anderen Benutzerordner, die du auf ein anderes Laufwerk verschoben hast, behalten ihre Namen und Symbole in der Liste, der Pfadleiste und den Tab-Titeln (#1820)
- Die Protokolldatei enthält nicht mehr die von dir geöffneten Ordner: Persönliche Namen in Pfaden werden schon beim Schreiben verdeckt (#2027)
- Ein geöffneter Papierkorb folgt jetzt Dateien, die im Explorer oder in anderen Programmen gelöscht oder wiederhergestellt wurden, auf jedem Laufwerk, und Aktualisieren listet den Papierkorb erneut auf (#1881)
- Beim Ziehen von Dateien ändert Drücken oder Loslassen von Umschalt, Strg oder Strg+Umschalt die Zeile „Verschieben“, „Kopieren“ oder „Verknüpfung“ auf der Ziehkarte sofort, ohne die Maus zu bewegen (#1474)
- Das erneute Öffnen einer Ordnerverknüpfung von außerhalb von Arke bringt jetzt den Tab nach vorn, der ihr Ziel bereits zeigt, statt jedes Mal einen neuen Tab zu öffnen (#1891)
- Wird in den Einstellungen mit der Tastatur eine Option aus einer Auswahlliste gewählt und die Seite aktualisiert sich dadurch, schließt Arke nicht mehr
- Bei zwei Monitoren öffnen sich Kontextmenüs und Auswahllisten auf dem angeklickten Monitor und nicht mehr gelegentlich auf dem anderen (#2180)
- Ein von einem Makro oder Mauswerkzeug gesendeter Doppelklick auf die Titelleiste maximiert und stellt das Fenster jetzt wieder her wie ein echter Doppelklick (#1754)
- Das Öffnen von Ordnern und Netzwerkfreigaben sowie das Verschieben oder Wechseln von Fenstern schreibt nicht mehr jedes Mal auf die Festplatte: Tabs, Fensterpositionen, zuletzt besuchte Ordner und zuletzt geöffnete Netzwerkfreigaben werden in einer eigenen Datei neben den Einstellungen aufbewahrt und nur dann gespeichert, wenn sie sich geändert haben – beim Wechsel zu einem anderen Programm, beim Schließen eines Fensters, beim Beenden oder wenn der PC in den Ruhezustand geht oder heruntergefahren wird; die Einstellungsdatei wird nur geschrieben, wenn sich eine Einstellung ändert (#977)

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
