<!-- source: 7332d71425e2 -->
# Zusammenarbeit mit Bildbearbeitungen {#photo-editor-integrations}

Das Plugin für Lightroom Classic und das Skript für darktable rendern die ausgewählten Fotos mit ihren Bearbeitungen,
stapeln die gerenderten TIFFs über die CLI und importieren ein Ergebnis neben die Originale. Andere Programme können
Dateien an die Desktop-App übergeben oder das CLI-Rezept unten verwenden. Eine gespeicherte Vorgabe steuert die
Parameter für Ausrichtung und Stapeln; die Methodenauswahl der Integration wählt Pyramide, Tiefenkarte, gewichtetes
Mittel oder Wavelet.

## Bauen und installieren {#build-and-install}

Bauen Sie beide ausführbaren Dateien und bereiten Sie die Integrationen vom Wurzelordner des Repositorys aus vor:

```sh
cargo build -p florastack -p florastack-cli --release
python scripts/package_integrations.py
```

Das Paketierungsskript braucht Python 3.11+ (nur die Standardbibliothek) und liest die Produktidentität aus
`branding.toml`. Es erstellt `target/integrations/` mit `FloraStack.lrplugin/`, `darktable/` und dem Desktop-Eintrag.
`--out FOLDER` wählt ein anderes Ziel. Kopieren Sie die erzeugten Pakete an einen dauerhaften Ort, bevor Sie sie
aktivieren; den Quellordnern allein fehlen die erzeugte Identität und die gemeinsamen Brückenmodule. Die Pfade unten
verwenden die aktuellen Namen aus `branding.toml`.

### Lightroom Classic (Windows und macOS) {#lightroom-classic-windows-and-macos}

Folgen Sie der [Installationsanleitung des Plugins](https://github.com/gabrielsanchez/florastack/blob/main/packaging/lightroom/README.md)
(auf Englisch). Wählen Sie im Dialog Export **Export To > FloraStack**, geben Sie den absoluten Pfad zu
`florastack-cli.exe` unter Windows oder zu `florastack-cli` unter macOS ein, und wählen Sie eine Vorgabe und eine
Methode. Grafische Anwendungen können einen anderen `PATH` haben als Ihr Terminal, verwenden Sie daher einen absoluten
Pfad zur ausführbaren Datei. Vorgaben akzeptieren `builtin:insect-macro`, `builtin:product-shot`,
`builtin:landscape`, `builtin:microscope` oder den absoluten Namen einer TOML-Datei. Speichern Sie diese Felder als
Exportvorgabe von Lightroom, um sie wiederzuverwenden.

Wählen Sie mindestens zwei Fotos in Fokusreihenfolge aus. Der Export verwendet immer sRGB-TIFFs in voller Größe mit
16 Bit und ZIP-Kompression, schließt die eingebetteten Metadaten ein und schaltet Ausgabeschärfung und Wasserzeichen
ab. Das Plugin wartet vor dem Stapeln auf jede Renderung. Das fertige TIFF wird dem Katalog hinzugefügt und unter dem
ersten Original gestapelt. Fotos aus mehreren Ordnern sind erlaubt; das erste Original bestimmt den Ergebnisordner und
die Quelle der Metadaten. Lightroom in der Cloud unterstützt diese Lua-Plugins nicht.

Der Dienst verwendet den von Adobe dokumentierten
[Lebenszyklus von Exportanbietern](https://developer.adobe.com/lightroom-classic/) (auf Englisch). Er verlangt SDK 6
oder neuer; die tatsächliche Kompatibilität mit dem Host braucht weiterhin die manuellen Prüfungen unten. Zusätzliche
Exportfilter von Drittanbietern können gerenderte Pixel und Metadaten ändern; schalten Sie sie für einen
reproduzierbaren Stapel ab.

### darktable (Desktop-Builds mit Lua) {#darktable-lua-enabled-desktop-builds}

Kopieren Sie den Inhalt des erzeugten Ordners `target/integrations/darktable/` in den Ordner `lua/` im
Konfigurationsordner von darktable. Die entstehende Struktur ist:

```text
lua/
  florastack.lua
  florastack/
    Branding.lua
    Bridge.lua
```

Der Konfigurationsordner ist normalerweise `~/.config/darktable` unter Linux, `~/.config/darktable` unter macOS oder
`%LOCALAPPDATA%\darktable` unter Windows; starten Sie mit `darktable -d lua`, um das Laden zu untersuchen, und
verwenden Sie den Konfigurationsordner, den Ihre Installation meldet, wenn er abweicht. Fügen Sie diese Zeile zu
`luarc` in diesem Konfigurationsordner hinzu und starten Sie darktable neu:

```lua
require "florastack"
```

Stellen Sie unter **Preferences > Lua options** die ausführbare Datei der CLI, die Vorgabe und die Methode ein. Wählen
Sie im Exportbereich **Stack with FloraStack** als Speicherziel, **TIFF** als Format, ein einheitliches Ausgabeprofil
(sRGB ist eine portable Wahl), und schließen Sie EXIF, IPTC und XMP in den Metadatenoptionen ein. Wählen Sie
mindestens zwei Aufnahmen aus und exportieren Sie. Das Skript erzwingt vor dem Rendern eine Ausgabe mit 16 Bit und
unbegrenzte Abmessungen. Nur TIFF wird angeboten. Es sortiert die Originalpfade lexikalisch, bei Gleichstand nach den
Bild-IDs, und nummeriert die bereitgestellten TIFFs in dieser Reihenfolge, unabhängig davon, in welcher Reihenfolge
die Exporte fertig werden. Verwenden Sie mit Nullen aufgefüllte Dateinamen in Fokusreihenfolge und eine einheitliche
Bearbeitung bzw. ein einheitliches Profil über die ganze Auswahl. Es importiert das erfolgreiche Ergebnis und
gruppiert es mit dem ersten Original. Bei einem Fehler meldet es diesen in darktable und hinterlässt Diagnosedaten.

Dies ist ein eigenständiges Skript, das die dokumentierte
[Speicher-API](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.register_storage/), die
[TIFF-Parameter](https://docs.darktable.org/lua/stable/lua.api.manual/types/dt_imageio_module_format_data_tiff/) und
den [Datenbankimport](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.database/) verwendet
(auf Englisch). Weder Code von darktable noch vorhandener Lua-Skriptcode wurde verwendet. Builds in einer Sandbox
müssen die CLI ausführen und die Ordner der ausgewählten Fotos lesen und beschreiben dürfen.

## Dateien, Metadaten und Fehler {#files-metadata-and-failures}

Für ein Original namens `near.raw` ist das Ergebnis `near-stacked.tif` daneben. Ein erneuter Lauf wählt
`near-stacked-2.tif` und so weiter. Vorhandene Ergebnisse, Begleitdateien und Eingabeordner bleiben erhalten. Der
benachbarte Ordner `near-stacked-inputs/` enthält die nummerierten gerenderten TIFFs, `cli.log` (die Fehlerausgabe)
und `result.json` (die Standardausgabe, mit dem Pfad des von der CLI gespeicherten Projekts). Nur die für diesen Lauf
bereitgestellten TIFFs werden an die CLI übergeben, sodass vorhandene Ergebnisse und fremde Fotos keine zusätzlichen
Eingabeaufnahmen werden können. Ein Fehler der CLI, ein unvollständiger Export oder ein fehlendes Ergebnis verhindern
den Import; ein fehlgeschlagener Import lässt das fertige TIFF für den manuellen Import liegen. Die Originale werden
nie verändert.

Die Engine kopiert eingebettete EXIF-, IPTC- und XMP-Daten aus der ersten Eingabe und fügt ihre Metadaten zu Software
und Aufnahmezahl hinzu. Felder, die nur im Katalog stehen, muss zuerst der TIFF-Export des Programms einschließen. Die
CLI schreibt ein TIFF mit 16 Bit, ihrem Standard-Ausgabeprofil und einer Begleitdatei `.tif.json` zur
Reproduzierbarkeit. Der Befehl `stack` der CLI verwendet die Verarbeitungseinstellungen der gewählten Vorgabe; seine
ausdrückliche Ausgabetiefe und seine Standardangaben für den TIFF-Export haben Vorrang vor der Gruppe `[output]` der
Vorgabe.

Behalten Sie den Ordner `-inputs/`, solange Sie das gespeicherte Projekt erneut öffnen oder
`florastack-cli reproduce` ausführen müssen: Diese Aufzeichnungen verweisen auf die gerenderten Aufnahmen. Brauchen
Sie nur noch das fertige TIFF, können Sie seinen Eingabeordner selbst löschen. Fehlgeschlagene oder abgebrochene Läufe
können einen unvollständigen Eingabeordner hinterlassen. Löschen Sie keine Eingaben, während die CLI läuft. Lightroom
gibt seine eigenen temporären Renderungen nach dem Export frei; darktable verwaltet seine temporären Exporte getrennt
von unseren aufbewahrten Kopien. Unter Windows behält das darktable-Skript außerdem `stack.cmd` in diesem Ordner, um
die [dokumentierte Einschränkung bei mehreren Argumenten in Anführungszeichen](https://docs.darktable.org/lua/stable/lua.scripts.api.manual/dtutils.system/windows_command/)
(auf Englisch) seiner Prozess-API ohne zusätzliche Lua-Bibliothek zu umgehen.

Die Programme bleiben bedienbar, während ihre dokumentierten Prozess-APIs auf die CLI warten. Ihre Abbrechen-Knöpfe
können einen bereits laufenden Kindprozess nicht beenden: Warten Sie, bis er endet. Lightroom prüft den Abbruch vor
dem Aufruf der CLI und erneut vor dem Import; darktable lehnt unvollständige Exportsätze ab. Verwenden Sie die
eigenständige App, wenn Sie das Stapeln interaktiv abbrechen können müssen.

Alle Shell-Argumente stehen in Anführungszeichen. POSIX-Pfade dürfen Leerzeichen, Anführungszeichen, Dollarzeichen und
Shell-Satzzeichen enthalten. Unter Windows werden Argumente mit `%`, `!`, `"` oder `^` abgelehnt, weil `cmd.exe` sie
anders deuten kann; verwenden Sie einen anderen Pfad oder direkt die CLI. NUL-Zeichen und Zeilenumbrüche werden auf
jeder Plattform abgelehnt.

## digiKam und allgemeines „Öffnen mit“ {#digikam-and-generic-open-with}

Legen Sie unter Linux die ausführbare Desktop-Datei in den `PATH` und installieren Sie den erzeugten Eintrag:

```sh
mkdir -p ~/.local/share/applications
cp target/integrations/io.github.gabrielsanchez.FloraStack.desktop ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

Wählen Sie in digiKam oder einem Dateimanager mehrere Dateien aus und verwenden Sie **Öffnen mit > Open with
FloraStack**. Der Eintrag verwendet `%F` und übergibt alle lokalen Dateien an einen einzigen Desktop-Prozess. Die App
lädt sie in ein temporäres Projekt; richten Sie in der App aus, stapeln und exportieren Sie. Wählen Sie unter
Windows/macOS die ausführbare Desktop-Datei bzw. die App mit der Aktion „Öffnen mit“ des Programms, oder übergeben Sie
die ausgewählten Dateien auf ihrer Befehlszeile. Verfügbarkeit und Verhalten bei Mehrfachauswahl hängen vom Programm
ab. „Öffnen mit“ übergibt die vorhandenen Dateien; um noch nicht geschriebene Anpassungen des Programms einzuschließen,
exportieren Sie zuerst TIFF-Kopien.

Für unbeaufsichtigtes Stapeln exportieren Sie eine Auswahl in einen neuen Ordner mit TIFFs in voller Größe und 16
Bit, mit einem gemeinsamen ICC-Profil und eingebetteten Metadaten. Verwenden Sie Dateinamen in Fokusreihenfolge.
Legen Sie das Ergebnis außerhalb dieses Ordners ab, damit künftige Eingaben eindeutig bleiben:

```sh
florastack-cli stack "/photos/bee-rendered" --preset builtin:insect-macro --method pyramid --depth 16 --out "/photos/bee-stacked.tif"
```

Oder übergeben Sie ausdrücklich Dateien in Fokusreihenfolge:

```sh
florastack-cli stack "/photos/near.tif" "/photos/far.tif" --preset "/presets/macro.toml" --method depthmap --depth 16 --out "/photos/stack.tif"
```

Prüfen Sie den Exit-Status 0 und dass das Ergebnis existiert, bevor Sie es wieder in das Programm importieren.
Vorhandene Ergebnisse werden abgelehnt. Rufen Sie in PowerShell eine ausführbare Datei mit absolutem Pfad mit
`& 'C:\Program Files\FloraStack\florastack-cli.exe' stack ...` auf. Der Desktop-Eintrag öffnet ein Projekt für die
interaktive Arbeit; diese Rezepte erzeugen das fertige TIFF.

## LightCraft {#lightcraft}

LightCraft dokumentiert **Settings > General > External Editing** und **Photo > Edit In > Edit in Other Editor** in
seinen [Versionshinweisen](https://github.com/storytold/lightcraft/blob/main/docs/whats-new.md) (auf Englisch).
Stellen Sie dort TIFF/16 Bit ein, wenn Sie einzelne entwickelte Kopien an ein anderes Programm übergeben. Dieser
Ablauf pro Foto ermöglicht weder die Übergabe einer Auswahl aus mehreren Aufnahmen noch den automatischen Import
eines anders benannten Stapelergebnisses. Für einen ganzen Fokusstapel exportieren Sie die Auswahl als nummerierte
TIFFs und verwenden „Öffnen mit“ oder das CLI-Rezept oben, dann importieren Sie das Ergebnis in LightCraft.

Für die Automatisierung bietet LightCraft einen
[MCP-Server](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md) (auf Englisch). Starten Sie
`lightcraft-cli mcp /photos/shoot` für eine Sitzung ohne Oberfläche, oder starten Sie die Desktop-App mit
`lightcraft --control 7980` und verbinden Sie sie mit `lightcraft-cli mcp --connect 127.0.0.1:7980`. Die Optionen des
Steuerkanals finden Sie in der Hilfe der installierten Version. Verwenden Sie immer nur einen Besitzer der
Bibliothek; verbinden Sie sich mit der geöffneten App, wenn sie die Bibliothek bereits besitzt.

Ein MCP-Client, der lokale Prozesse ausführen kann, kann den Hin- und Rückweg steuern:

1. Ermitteln Sie die Aufnahmen mit `query_photos` von LightCraft, ordnen Sie ihre IDs nach dem Fokus und exportieren
   Sie jede über `export`, zum Beispiel
   `{"id": 42, "path": "/photos/bee-rendered/000001.tif", "format": "tiff", "bitDepth": 16, "colorSpace": "srgb"}`.
   Exportieren Sie jede Aufnahme in voller Größe in einen neuen Ordner und warten Sie jedes Ergebnis ab.
2. Führen Sie das CLI-Rezept von FloraStack mit diesem Ordner und der gewählten Vorgabe aus; warten Sie auf den
   Exit-Status 0. Der MCP-Server von LightCraft stellt Fotobefehle bereit; der Steuernde übernimmt den lokalen Aufruf
   der CLI.
3. Rufen Sie `import` von LightCraft mit `{"paths": ["/photos/bee-stacked.tif"]}` auf. Prüfen Sie die Metadaten und
   gruppieren Sie das Ergebnis in LightCraft mit seinen Originalen.

Das MCP-Rezept verwendet die derzeit dokumentierten Hilfsparameter von LightCraft. Erkunden Sie Werkzeuge und
Befehlshilfe der installierten Version, bevor Sie es automatisieren. Unser eigener [MCP-Server](automation.md) steht
ebenfalls zur Verfügung, für Clients, die die Befehle der Engine dem Starten von `stack` vorziehen.

Die automatischen Prüfungen der Integrationen, und was in jedem Programm von Hand zu prüfen ist, bevor sie als
getestet gelten, stehen in [Manual release checks](../dev/manual-checks.md#photo-editor-integrations) (auf Englisch).
