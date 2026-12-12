<!-- source: 3ed632614099 -->
# 3D-Reliefs und synthetisches Stereo {#3d-reliefs-and-synthetic-stereo}

Wählen Sie im Reiter Exportieren ein **Tiefenkarte**-Ergebnis und öffnen Sie **3D-Modell und Stereo**. Drücken Sie
**3D-Vorschau erstellen**, dann ziehen Sie zum Umkreisen, scrollen zum Zoomen oder doppelklicken zum Zurücksetzen. Der
Betrachter verwendet wgpu mit einem Tiefenpuffer. Geänderte Flächeneinstellungen verlangen, die Vorschau neu zu
erstellen. Die Exportknöpfe verwenden die aktuellen Einstellungen.

Die Tiefenkoordinate ist die aufgezeichnete Eingabereihenfolge des Ergebnisses: Null ist standardmäßig am nächsten.
Schalten Sie **Tiefenrichtung umkehren** für Aufnahmen von fern nach nah ein. Die Fokusreihenfolge allein bestimmt
weder die physische Entfernung noch die Kalibrierung der Kamera; diese Ergebnisse veranschaulichen relative Tiefe,
sie sind keine Messtechnik und keine vollständige 3D-Rekonstruktion. Die Momentaufnahmen der Ergebnisse, die
Reihenfolge der Teilstapel eingeschlossen, bleiben unabhängig von späteren Änderungen der Reihenfolge der Aufnahmen im
Projekt. Sichtbare Retusche ist enthalten.

**Mindestkonfidenz** entfernt unsichere Pixel. Die nach Konfidenz gewichtete Box-Glättung verringert das
Tiefenrauschen, ohne maskierte Pixel wiederherzustellen. Ein grobes Netz lässt außerdem Zellen weg, die ein maskiertes
Pixel überspannen. **Größter Tiefensprung** entfernt Dreiecke über große Tiefensprünge hinweg. **Reliefhöhe** ist ein
Bruchteil der längsten Bildseite, die eine Modelleinheit ist; positives Z zeigt zum Betrachter, X nach rechts, Y nach
oben. Die Grenzen für Bildgröße und Netzraster beschränken Speicher und Dateigröße; Eingabebild und Karten werden
trotzdem in ihrer ursprünglichen Größe dekodiert. Das Netz ist ein offenes Relief.

- **GLB** schreibt `model.glb`, einen glTF-2.0-Container mit eingebettetem sRGB-PNG, UV-Koordinaten und einem
  doppelseitigen, unbeleuchteten Material, das das Aussehen der Zusammensetzung bewahrt.
- **OBJ** schreibt `model.obj`, `material.mtl` und `texture.png`. Halten Sie die drei Dateien zusammen. Das Textur-V
  von OBJ ist nach dessen Konvention von links unten gespiegelt; GLB und der Betrachter verwenden UVs von links oben.
- **Parallelblick** schreibt `parallel.png` mit dem linken Auge zuerst. **Kreuzblick** schreibt `cross-eyed.png` mit
  dem rechten Auge zuerst. **Rot-Cyan** schreibt `anaglyph.png`, mit Rot von links und Grün/Blau von rechts.
- **Wackel-GIF** schreibt `rocking.gif`, eine gleichmäßige, endlos wiederholte sinusförmige Kamerabewegung. In der
  App sind es standardmäßig 32 Bilder mit 16 fps. GIF hat eine Palette von 256 Farben pro Bild und eine Zeitangabe in
  Hundertstelsekunden.

Die Basis ist ein Bruchteil der Bildbreite des Ergebnisses, von 0 bis 0.25. Die Ansichten treffen sich bei der
relativen Tiefe 0.5: `x_view = x - camera_offset * baseline * width * (0.5 - depth)`, mit Kameraversätzen von -0.5
(links) und +0.5 (rechts). Nahe Punkte wandern im linken Auge nach rechts und im rechten Auge nach links; ferne Punkte
umgekehrt. Der Vordergrund gewinnt, wenn sich projizierte Punkte überlagern. Die Rückprojektion kann verdeckte Flächen
nicht sichtbar machen: Freigelegte Bereiche und maskierte Werte bleiben im PNG transparent und im GIF schwarz. Halten
Sie die Basis klein, um Lücken und unangenehmes Stereosehen zu begrenzen.

Alles ist über abbrechbare Aufträge der Engine verfügbar, auch über den allgemeinen Befehl `run` der CLI:

```sh
florastack-cli run specimen.florastack --cmd parallax.mesh --params '{"output":3,"folder":"model","format":"glb","settings":{"confidence":0.5,"smoothing":2}}'
florastack-cli run specimen.florastack --cmd parallax.stereo --params '{"output":3,"folder":"stereo","mode":"cross-eyed","settings":{"baseline":0.04}}'
florastack-cli run specimen.florastack --cmd parallax.animate --params '{"output":3,"folder":"animation","frames":48,"fps":24}'
```

`parallax.preview` gibt den Pfad eines zwischengespeicherten texturierten Netzes für die App zurück. Alle
Exportbefehle lehnen vorhandene Dateien ab, sofern `overwrite` nicht wahr ist. Die Dateien werden vor der
Veröffentlichung bereitgestellt, nach dem letzten Abbruchpunkt. Wählen Sie für jedes Ergebnis einen eigenen
Zielordner. Diese abgeleiteten Exporte tragen derzeit nicht die Begleitdatei zur wissenschaftlichen Reproduktion;
behalten Sie das Projekt oder einen Export über `export.run`, um die Aufzeichnung der Verarbeitung zu bewahren.

Der Integrationstest für GLB verwendet den offiziellen Validator von Khronos, festgelegt auf
`gltf-validator@2.0.0-dev.3.10`. Installieren Sie Node.js/npm und führen Sie dann einmal `cargo xtask gltf-validator`
aus, um ihn außerhalb des Repositorys zu holen. `cargo xtask ci` und die CI bereiten diese Testdatei vor den Tests vor.
Direkte Testläufe ohne sie zeichnen einen wegen fehlender Testdatei übersprungenen Test auf. Der Validator-Test lehnt
sowohl Fehler als auch Warnungen ab. Weitere Tests prüfen die Richtung der Parallaxe an synthetischen Stapeln,
Konfidenzlöcher, die Umlaufrichtung der Dreiecke, die Anordnung des Stereopaars, Dekodierung und Zeitangaben des GIF,
den Abbruch und feindselige Parameter.
