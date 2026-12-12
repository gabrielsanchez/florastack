<!-- source: 9be8eb1afdcc -->
# Wissenschaftliche Exporte und Anmerkungen {#scientific-exports-and-annotations}

Der Abschnitt **Wissenschaftliche Ergebnisse und Anmerkungen** des Reiters Exportieren verwendet dieselben Befehle der
Registry wie Skripte und die CLI. `export.set` speichert die Exporteinstellungen des Projekts; `export.run` kann sie
für einen Export überschreiben. `output.save` sowie Exporte der Serienverarbeitung und der Ordnerüberwachung schreiben
außerdem Manifeste zur Reproduzierbarkeit.

| Option | Datei und Werte |
|---|---|
| `depth_map` | Graustufen-TIFF mit 16 Bit ohne Profil: `sample / 65535 * (N - 1)` ist der gebrochene Index in den direkten Eingaben des Ergebnisses, in der Reihenfolge der Zusammensetzung. |
| `calibrated_depth` | Graustufen-TIFF mit 32-Bit-Gleitkommazahlen ohne Profil, `-depth-um.tif`, mit Werten in Mikrometern. Verlangt `z_step_micrometers`. |
| `confidence_map` | Graustufen-TIFF mit 16 Bit ohne Profil: normalisierte Konfidenz, mit 0.5 an der Kontrastschwelle der Methode. Das ist weder eine Wahrscheinlichkeit noch eine Tiefenunsicherheit. |
| `aligned_frames` | TIFFs mit 16 Bit in einem Ordner `aligned`, entwickelt, von Defekten bereinigt, ausgerichtet und mit dem aufgezeichneten Helligkeitsfaktor multipliziert. |
| `contribution_maps` | Ein Graustufen-TIFF mit 16 Bit ohne Profil pro Eingabeaufnahme, in einem Ordner `contributions`: das normalisierte Gewicht der Tiefenzusammensetzung, einschließlich der weich auslaufenden Abdeckung, der breiteren Überblendung dort, wo die Tiefe aufgefüllt wurde, und des Rückgriffs auf die nächste abdeckende Aufnahme. Die Gewichte ergeben zusammen 1, bis auf ganzzahlige Rundung, außer an nicht abgedeckten Pixeln, wo alle null sind. |
| `alignment_csv` | Aufnahme- und Stapelindex jeder Aufnahme, Eingabepfad, Verschiebung von der Masteraufnahme zur Eingabe in Pixeln, isotrope Skalierung, Drehung im Bogenmaß, Helligkeitsfaktor, Ausrichtungswert und die Faktoren des Weißabgleichs pro Farbkanal (`wb_red`, `wb_green`, `wb_blue`; 1, wenn er nicht korrigiert wurde). CSV-Felder mit Pfaden stehen in Anführungszeichen. |

Die kalibrierte Tiefe verwendet die beim Stapeln aufbewahrte Tiefe in voller Genauigkeit, ohne die Quantisierung der
16-Bit-Karte. Z ist `z_origin_micrometers + capture_index * z_step_micrometers`, interpoliert zwischen den Aufnahmen
zu beiden Seiten der Tiefe. Aufnahmeindizes zählen ab null in der Reihenfolge der Aufnahmen, die beim Erstellen des
Ergebnisses aufgezeichnet wurde, abgeschaltete oder verworfene Aufnahmen eingeschlossen. Ein negativer Schritt kehrt
die Fahrtrichtung um. Bringen Sie die Aufnahmen vor dem Stapeln in Aufnahmereihenfolge, wenn die Dateien ungeordnet
hinzugefügt wurden. Die Schritte des Fokusmotors eines Objektivs sind keine physische Kalibrierung des Weges. Die
Tiefe eines Endstapels aus Teilstapeln indiziert Teilstapel, daher verlangen kalibrierte Tiefe und Beiträge pro
Aufnahme ein Tiefenkarten-Ergebnis, das direkt aus den Aufnahmen erstellt wurde.

Ergebnisse behalten ihre Entwicklungseinstellungen, die aufgelöste RAW-Entwicklung, die Ausrichtung, die Reihenfolge
der Aufnahmen und die Defektmaske. Spätere Änderungen dieser Einstellungen oder der Reihenfolge der Aufnahmen im
Projekt ändern ihre wissenschaftlichen Exporte nicht. Ergebnissen älterer Projekte fehlt diese Aufzeichnung: Stapeln
Sie sie neu, um wissenschaftliche Genauigkeit und einen unveränderlichen Verarbeitungszustand zu erhalten.

`calibration.get` und `calibration.set` verwalten eine Bibliothek benannter Profile für Objektiv/Abbildungsmaßstab.
Jedes misst Pixel pro Mikrometer im Eingabebild der Masteraufnahme der Ausrichtung. Die Engine berücksichtigt beim
Zeichnen des Balkens den Maßstab einer schmalen Arbeitsfläche. Die Bibliothek liegt in `calibrations.json` neben dem
Ordner für temporäre Projekte beim Start der Anwendung, unabhängig von Projekten und Vorgaben. Ein Profil zu wählen,
kopiert seinen Namen und Wert in `calibration_name` und `pixels_per_micrometer` in den Ausgabeeinstellungen des
Projekts. Spätere Änderungen der Bibliothek lassen diese Messung unberührt. Mit einem JSON-`null` löschen Sie über
`export.set` einen optionalen Schritt oder eine laterale Kalibrierung.

`annotation.get` listet die Ebenen eines Ergebnisses auf; `annotation.set` ersetzt die Liste in einem Rückgängig-
Schritt. Ebenen werden mit dem Projekt gespeichert und können ein- und ausgeblendet oder entfernt werden.
Textbeschriftungen verwenden gebrochene Bildkoordinaten, eine ganzzahlige Bitmap-Schriftgröße und schwarze oder weiße
Farbe. Die mitgelieferte Schrift deckt Lateinisch und Griechisch ab; nicht unterstützte Zeichen werden abgelehnt.
Maßstabsbalken unterstützen alle vier Ecken, die Stile durchgehend oder Klammer, eine feste Länge oder eine
automatische Länge nach 1/2/5, die in höchstens ein Viertel der Bildbreite passt. Ein sichtbarer Balken verlangt eine
laterale Kalibrierung. Balken und Beschriftungen, die nicht passen, ergeben einen Fehler, der sagt, was zu tun ist.
`annotations: false` exportiert das Ergebnis, ohne seine Ebenen zu zeichnen. Das Zeichnen ändert nur die exportierte
Kopie des Ergebnisses; Tiefe, Konfidenz, Beitragskarten und das gespeicherte Bild bleiben unverändert.

Jeder Export hat daneben eine Begleitdatei `<image filename>.json` mit versioniertem Format, Softwareversion, allen
Verarbeitungs- und Exporteinstellungen, den ursprünglichen SHA-256-Prüfsummen der Eingaben, dem unveränderlichen
Eingabezustand jedes Ergebnisses, den Abhängigkeiten des Ergebnisses, den Retusche- und Anmerkungsebenen, den
Koordinatenkonventionen und den Prüfsummen der erzeugten Dateien. Masken, die sich nicht neu erzeugen lassen, sind
eingebettet; Pixel des Ergebnisses und RAW-Eingaben nicht. Die Vorbereitung des Exports lässt sich abbrechen; die
vollständige Begleitdatei wird zuletzt veröffentlicht. Vorhandene Bild- oder Begleitdateien werden abgelehnt, sofern
nicht Überschreiben verlangt wird.

Das Nachvollziehen verlangt die ursprünglichen Eingaben an ihren aufgezeichneten absoluten Pfaden und die
Softwareversion, die die Begleitdatei nennt:

```sh
florastack-cli reproduce 'exports/specimen.tif.json' --out reproduced
```

Das ruft `export.reproduce` auf. Der Befehl prüft die Prüfsummen der Eingaben und der eingebetteten Masken, berechnet
den Abhängigkeitsgraphen des Stapelns mit der aufgezeichneten Ausrichtung und Entwicklung neu, spielt die sichtbaren
Retusche- und Anmerkungsebenen erneut ab und schreibt dieselben Exportoptionen in ein separat gewähltes Ziel. Er
braucht weder das ursprüngliche Projekt noch den Ergebnis-Cache und schreibt nie in Zielpfade aus dem Manifest. Das
Nachvollziehen verwendet die CPU für eine deterministische Prüfung. CPU-Exporte reproduzieren mit derselben
Softwareversion dieselben dekodierten Werte; Gleitkommaarithmetik der GPU und Codecs der Plattform können leicht
abweichen. Die Prüfsummen über die Bytes der Dateien schließen Metadaten und Details des Containers ein; vergleichen
Sie daher die dekodierten Werte, wenn diese abweichen.
