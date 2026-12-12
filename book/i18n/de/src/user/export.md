<!-- source: 151387197627 -->
# Export, Vorgaben und Einstellungen {#exporting-presets-and-preferences}

## Der Reiter Export {#the-export-tab}

Jeder Stapel, den Sie erstellen, ist ein *Ergebnis* des Projekts und bleibt erhalten, bis Sie es entfernen. Der Reiter
Export schreibt ein Ergebnis in eine Datei, mit dem, was dazugehört. Wählen Sie das Ergebnis in der Liste, prüfen Sie
die Einstellungen und drücken Sie **Exportieren…**, um einen Ordner zu wählen. Die Einstellungen gehören zum Projekt,
werden mit ihm gespeichert, und eine [Vorgabe](#presets) kann sie mitbringen.

![Der Reiter Export](../images/export.webp)

| Einstellung | Möglichkeiten |
|---|---|
| **Format** | **TIFF** zum Bearbeiten; **PNG** verlustfrei fürs Web; **JPEG** zum Teilen; **DNG**, um den Stapel in einem RAW-Konverter als RAW-Datei zu entwickeln; **OpenEXR** für Compositing, in 32-Bit-Gleitkomma |
| **Farbtiefe** | 16 Bit erhalten weiche Verläufe bei späterer Bearbeitung; 8 Bit genügen für ein fertiges Bild; 32-Bit-Gleitkomma behält jeden Wert und den erweiterten Bereich; 16-Bit-Gleitkomma (TIFF) behält auch den erweiterten Bereich, auf etwa drei signifikante Stellen, in einer etwa 2,5-mal kleineren Datei als 32-Bit-Gleitkomma. Jedes Format bietet, was es aufnehmen kann |
| **Komprimierung** | TIFF: Deflate oder LZW (kleiner, verlustfrei) oder keine (öffnet sich überall). OpenEXR: ZIP, PIZ (verrauschte Bilder) und andere, alle verlustfrei, und Half-Floats. DNG: verlustfreies JPEG für 16-Bit-Dateien und Deflate für 32-Bit-Gleitkomma, oder keine, und **Vorschau einbetten** (standardmäßig an), ein kleines Bild am Anfang der Datei, das Dateibrowser ohne Entwickeln zeigen. JPEG: Qualität (90 bis 95 zum Aufbewahren, 75 bis 85 fürs Web) und Farbdetail |
| **Farbprofil** | **Profil der Aufnahmen behalten** (die Vorgabe: das, in dem sie aufgenommen oder exportiert wurden), **sRGB** (das sicherste zum Teilen) oder ein großer Farbraum (**ProPhoto RGB** oder **Rec. 2020**), der gesättigte Farben fürs Bearbeiten erhält |
| **Metadaten kopieren von Aufnahme** | Kamera, Objektiv, Belichtung, Datum, Ort und Stichwörter dieser Aufnahme (in der Aufnahmeliste ab 1 gezählt), in der Datei |
| **Dateiname** | Der Name ohne Endung; `{project}`, `{name}` (der des Ergebnisses), `{method}`, `{frames}`, `{first}`, `{last}` (die Dateinamen der ersten und letzten Aufnahme), `{date}` und `{id}` werden eingesetzt |
| **Auch exportieren** | Die **Tiefenkarte** und die **Konfidenzkarte** eines Tiefenkarten-Ergebnisses, als graue 16-Bit-TIFFs daneben; die **ausgerichteten Aufnahmen**, jede auf die Leinwand des Ergebnisses verzerrt, als 16-Bit-TIFFs in einem eigenen Ordner, zum Retuschieren in anderen Programmen, oder mit **Im Format des Ergebnisses** in Format, Farbtiefe, Komprimierung und Profil, die für das Ergebnis eingestellt sind |

Ein 32-Bit-Gleitkomma-DNG hält Weiß bei 1 und braucht einen RAW-Konverter, der DNG 1.4 oder neuer liest. TIFF- und
DNG-Dateien werden stückweise geschrieben, sodass der Export kaum Speicher über das Ergebnis selbst hinaus braucht;
eine, deren Samples 4 GB überschreiten könnten, wird als BigTIFF geschrieben, das die meiste aktuelle Software liest,
ältere aber vielleicht nicht.

**Erweiterten Bereich behalten** (nur Gleitkommadateien) behält die Werte, die die Pyramide über Schwarz und Weiß
hinausgeschoben hat, bevor sie in den Bereich zurückgeholt wurden. Der Reiter zeigt die Größe, die der Export belegen
wird, und den Namen der Hauptdatei; ein Export, der eine Datei ersetzen würde, hält an und nennt sie, außer
**Vorhandene Dateien ersetzen** ist an. Die Größe einer komprimierten Datei hängt vom Bild ab: Der Reiter zeigt zuerst
eine typische Größe und einen Moment später eine, die an einigen mit den Einstellungen geschriebenen Ausschnitten des
Ergebnisses gemessen wurde, meist auf ein Fünftel genau.

Jeder Export schreibt neben das Bild auch eine JSON-*Begleitdatei* (`<file>.json`), die die Softwareversion, jede
Einstellung und die Hashes der Eingaben festhält und aus der `florastack-cli reproduce` dasselbe Bild erneut erstellt.
[Wissenschaftliche Exporte und Anmerkungen](scientific-exports.md) beschreibt sie, mit der kalibrierten Tiefe, den
Beitragskarten je Aufnahme, der Ausrichtungs-CSV und den Maßstabsbalken und Beschriftungen des Abschnitts
**Wissenschaftliche Ergebnisse und Anmerkungen** des Reiters; [3D-Reliefs und Stereo](3d-stereo.md) den Abschnitt
**3D-Modell und Stereo**.

## Vorgaben {#presets}

Eine Vorgabe ist eine TOML-Datei mit einem Teil der Einstellungen eines Projekts, in vier Gruppen: **RAW-Entwicklung**,
**Ausrichtung**, **Stapeln** und **Ergebnis**. Das Menü **Vorgaben** wendet eine an und speichert die Einstellungen des
Projekts als eine.

- **Mitgelieferte Vorgaben** sind ein Ausgangspunkt für häufige Motive: **Insekten-Makro**, **Produktfoto**,
  **Landschaft** und **Mikroskop**. Der Tooltip jeder Vorgabe sagt, was sie einstellt.
- **Vorgabedatei anwenden…** wendet eine Vorgabe an, die Sie gespeichert oder bekommen haben. Beim Anwenden wird
  gefragt, welche ihrer Gruppen übernommen werden sollen, sodass Sie etwa nur die Ausgabeeinstellungen einer Vorgabe
  nehmen können.
- **Als Vorgabe speichern…** speichert die Einstellungen des Projekts. Standardmäßig enthält die Datei nur, was Sie
  gegenüber den Standardwerten geändert haben, sodass sie sich beim Anwenden über andere Einstellungen legt; **Alle
  Einstellungen, auch die Standardwerte** speichert alle, für eine Vorgabe, die unabhängig vom Projekt dieselben
  Einstellungen ergibt.

Vorgaben legen sich übereinander: Eine anzuwenden, ändert nur die Einstellungen, die sie enthält. Eine Vorgabe für
die RAW-Entwicklung Ihrer Kamera und eine für Ihr Ausgabeformat lassen sich nacheinander anwenden. Das
Kommandozeilenwerkzeug nimmt eine Vorgabe mit `--preset FILE` an, oder eine mitgelieferte als
`--preset builtin:insect-macro` (`product-shot`, `landscape`, `microscope`).

Eine Vorgabedatei sieht so aus; jeder Schlüssel ist optional:

```toml
[preset]
name = "Rail, 5x"
description = "Microscope objective on a rail: shift only, the pyramid with low grit."

[develop]
white_balance = "as-shot"

[align]
shift_x = true
shift_y = true
scale = false
rotation = false
framing = "common"

[stack.pyramid]
grit = 0.25

[output]
format = "tiff"
depth = "u16"
profile = "srgb"
```

Die [Engine-Befehle](../reference/commands.md) (auf Englisch) `develop.set`, `align.set`, `stack.set` und `export.set`
nehmen dieselben Schlüssel, und `develop.get`, `align.get`, `stack.get` und `export.get` zeigen sie alle mit ihren
aktuellen Werten.

## Einstellungen {#preferences}

**Datei > Einstellungen…** (Strg+,) enthält, was zu diesem Rechner statt zu einem Projekt gehört:

- **Arbeitsspeicher**: wie viel Speicher das Stapeln verwenden darf, bevor es seine Arbeit auf die Festplatte
  verlagert; vorgeschlagen wird ein Viertel des eingebauten Speichers. [GPU, Speicher und Cache](performance.md)
  erklärt es.
- **Verarbeitung**: die GPU, wenn sie ihren Test besteht, nur die CPU oder jede GPU (auch Software-GPUs, zum Testen);
  **GPU testen** führt ihren Selbsttest erneut aus, etwa nach einer Treiberaktualisierung.
- **Cache**: wohin vorläufige Projekte und die Arbeit des Stapelns auf der Festplatte gehen, wie viel jedes belegt,
  nach wie vielen Tagen ohne Nutzung ein vorläufiges Projekt für den Papierkorb angeboten wird und wie viel Platz die
  vorläufigen Projekte belegen dürfen, bevor die am längsten nicht genutzten es werden (standardmäßig 10 GiB, 0 für
  keine Grenze), wie viel Platz die für die Retusche verzerrten Aufnahmen im Cache eines Projekts belegen dürfen
  (standardmäßig 4 GiB; darüber hinaus gehen die am längsten nicht genutzten), und **Aufräumen**, das entfernt, was
  abgestürzte Stapel hinterlassen haben.
- **Automatisch speichern**: speichert das Projekt einige Minuten nach der ersten ungespeicherten Änderung (0 für nie).
- **Darstellung**: das Design (dunkel oder hell, auch mit Strg+Umschalt+T) und die Sprache, auch unter **Ansicht >
  Sprache (Language)**, die sofort wechselt. **Systemsprache** folgt der Sprache Ihres Systems (im Browser der des
  Browsers), wenn FloraStack sie hat, und ist sonst Englisch. Neben Englisch gibt es Spanisch, brasilianisches
  Portugiesisch, Französisch, Deutsch und Japanisch, jeweils als „Beta“ gekennzeichnet, weil noch niemand mit der
  jeweiligen Sprache die Übersetzung durchgesehen hat. Die Einführung und das Benutzerhandbuch dieses Handbuchs und die
  Hilfefenster, die „?“ öffnet, gibt es in all diesen Sprachen (das Sprachmenü oben auf jeder Seite des Handbuchs
  wechselt sie); der Rest des Handbuchs, das Kommandozeilenwerkzeug und die Einzelheiten von Fehlern sind unabhängig
  von der Sprache Englisch. [Translating the app](../dev/translating.md) (auf Englisch) sagt, wie man eine Übersetzung
  korrigiert oder hinzufügt.
- **Bildschirmprofil**: wie die Farben des Betrachters für Ihren Monitor aufbereitet werden. **Automatisch** verwendet
  das Profil, das Ihr System für den Bildschirm hat, auf dem das Fenster liegt (die Anzeigeeinstellungen von Windows,
  ColorSync unter macOS oder eine Farbverwaltung wie colord unter Linux mit X11), und sieht erneut nach, wenn Sie das
  Fenster auf einen anderen Bildschirm ziehen; **sRGB** übergeht es; und **Profildatei** verwendet auf jedem
  Bildschirm eine ICC-Datei, die Sie wählen, etwa eine, die Ihre Kalibrierungssoftware erstellt hat. Ein fehlendes
  oder unbrauchbares Profil fällt auf sRGB zurück, und der Dialog sagt, warum. Wo das System die Farben selbst für den
  Bildschirm umrechnet (die automatische Farbverwaltung von Windows oder HDR), sendet der Betrachter sRGB und überlässt
  ihm die Umrechnung, damit sie nie doppelt geschieht. Nur der Betrachter wird so farbverwaltet: Exportierte Dateien
  sind nicht betroffen.

FloraStack sendet nichts irgendwohin: keine Telemetrie, keine Nutzungsstatistiken, keine Absturzberichte, keine Suche
nach Updates.
