<!-- source: a026345b904e -->
# Fehlerbehebung {#troubleshooting}

Jedes Problem unten beginnt mit dem, was Sie sehen, dann folgen seine üblichen Ursachen und was jeweils zu tun ist.
Betrachten Sie das Ergebnis bei 100 % (Strg+1): Die meisten zeigen sich nur dort. [Eine Methode
wählen](methods.md#what-they-look-like) zeigt Ausschnitte davon, was die Methoden an einem echten Stapel gut und
schlecht machen.

## Halos {#halos}

*Ein heller oder dunkler Saum entlang der Kante des Motivs, meist vor einem unscharfen Hintergrund.*

- **Die Tiefenkarte an einer Kante zwischen nah und fern.** Jedes Pixel stammt aus einer Aufnahme, und nahe einer Kante
  zeigt die Aufnahme, in der der Hintergrund am schärfsten ist, die unscharfe Kante des Motivs darüber verteilt.
  Stapeln Sie mit **Pyramide**, deren Bereichsgrenze jedes Pixel innerhalb dessen hält, was die Aufnahmen dort haben.
  Oder behalten Sie die Tiefenkarte und erhöhen **Glättung**, oder [retuschieren](retouching.md) Sie die Kante aus der
  Aufnahme, in der sie am schärfsten ist.
- **Die Pyramide mit gesenkter Bereichsgrenze.** Setzen Sie **Bereichsgrenze** (unter **Erweitert**) zurück auf 1.
- **Der Schleier des gewichteten Mittels.** Unscharfe Aufnahmen hinterlassen ein weiches Leuchten um das Motiv.
  Verwenden Sie die Pyramide, oder lassen Sie die Aufnahmen weg, die weit hinter das Motiv fokussiert sind.

## Streifen am Rand {#edge-streaks}

*Verschmierte, gedehnte oder weiche Bänder entlang der Ränder des Ergebnisses.*

- **Weiter Bildausschnitt.** Fokussieren ändert das Bildfeld ein wenig (Fokusatmung), sodass die Aufnahmen an einem
  Ende des Stapels mehr sehen als die am anderen. Mit dem Bildausschnitt **Weit** stammen die Ränder nur aus den
  Aufnahmen, die sie sehen, und die können dort alle unscharf sein; Teile, die keine Aufnahme abdeckt, sind
  transparent. Verwenden Sie den Bildausschnitt **Eng** (die Voreinstellung), der auf das enge Ende zuschneidet, oder
  **Gemeinsam**, der auf das zuschneidet, was jede Aufnahme abdeckt.
- **Aufnahmen, die sich gedreht oder verschoben haben, ohne korrigiert zu werden.** Ist **Drehung** oder
  **Verschiebung** aus und hat sich die Kamera bewegt, passen die Kanten nicht zusammen. Schalten Sie den Term ein und
  richten Sie erneut aus.
- **Licht, das zu den Ecken hin abfällt** und sich mit dem Fokus ändert. Schalten Sie **Helligkeit** ein, das die
  Helligkeit jeder Aufnahme an die der Masteraufnahme angleicht.

## Staubspuren {#dust-trails}

*Eine Linie oder Kurve kleiner dunkler Flecken, derselbe Fleck wiederholt, oft in einer glatten Fläche wie dem Himmel
oder dem Hintergrund.*

Staub auf dem Sensor liegt in jeder Aufnahme an derselben Stelle. Die Ausrichtung verschiebt die Aufnahmen, um das
Motiv zur Deckung zu bringen, sodass die Staubflecken in jeder an einer etwas anderen Stelle landen, und der Stapel
zeigt sie alle, in einer Reihe. Hotpixel erzeugen auf dieselbe Weise helle Spuren.

- **Staub und Hotpixel erkennen**, unter **Erweitert** im Reiter Stapeln, findet, was in jeder Aufnahme an derselben
  Sensorposition bleibt (ab mindestens 5 Aufnahmen), und übermalt es vor der Ausrichtung. Richten Sie nach dem
  Einschalten erneut aus.
- **Die Maske prüfen**: `defects.export` schreibt sie als Bild (schwarze Flecken auf Weiß). Zeichnen Sie Ihre eigene
  oder korrigieren Sie die erkannte, und importieren Sie sie mit `defects.import` oder
  `florastack-cli stack --dust-mask mask.png`.
- **Den Sensor reinigen**, vor der nächsten Sitzung ([Aufnahmen für Fokus-Stacking](shooting.md#dust-and-hot-pixels)).

## Flaues Ergebnis {#washed-out-output}

*Das Ergebnis wirkt flach, dunstig oder heller als die Aufnahmen.*

- **RAW-Aufnahmen werden linear entwickelt.** FloraStack entwickelt RAW-Dateien in lineare, szenenbezogene Farbe, ohne
  die Tonkurve und den „Look“, die Ihre Kamera oder Ihr RAW-Konverter hinzufügen und die nach dem Stapeln kommen. Das
  Ergebnis wirkt flacher als das JPEG der Kamera: Wenden Sie Ihre übliche Kurve oder Vorgabe in einem Editor an, oder
  exportieren Sie ein **DNG** und entwickeln Sie es in Ihrem RAW-Konverter.
- **Ein Betrachter, der Farbprofile ignoriert.** Eine Datei in einem weiten Farbraum (ProPhoto RGB, Rec. 2020) oder
  einem linearen Profil wirkt blass in einem Programm, das das eingebettete Profil ignoriert. Exportieren Sie mit dem
  Profil **sRGB** für das Web und für solche Programme.
- **Eine 32-Bit-Datei mit erweitertem Bereich.** Werte, die über Weiß hinaus erhalten bleiben, brauchen im Editor ein
  Tone-Mapping; ohne es wirken sie abgeschnitten oder blass. Schalten Sie **Erweiterten Bereich behalten** aus, oder
  exportieren Sie mit 16 Bit.
- **Dunst aus unscharfen Aufnahmen.** Das gewichtete Mittel mischt jede Aufnahme ein wenig ein, und Aufnahmen, die
  weit hinter das Motiv fokussiert sind, legen einen Schleier darüber. Lassen Sie die als **unscharf** markierten
  Aufnahmen weg, oder verwenden Sie die Pyramide.

## Farbverschiebung {#color-shift}

*Die Farben weichen von denen der Aufnahmen ab: ein Farbstich über dem ganzen Bild, oder farbige Säume und Flecken an
manchen Stellen.*

- **Aufnahmen mit unterschiedlichem Weißabgleich.** Mit automatischem Weißabgleich aufgenommene JPEGs können jede eine
  andere Farbe haben, und der Stapel mischt sie. Schalten Sie **Weißabgleich** unter **Ausrichtung** ein und richten
  Sie erneut aus: Die Farbe jeder Aufnahme wird an die der Masteraufnahme angeglichen. Legen Sie beim nächsten Mal den
  Weißabgleich der Kamera fest. RAW-Aufnahmen werden mit einem Weißabgleich für den ganzen Stapel entwickelt; wählen
  Sie ihn mit `develop.set` (wie aufgenommen, automatisch, oder Farbtemperatur und Tönung).
- **Entscheidungen nach Kanal.** **Entscheidungen: Nach Kanal** der Pyramide wählt das Detail jeder Farbe für sich,
  was Farben verschieben kann. Verwenden Sie **Nach Luminanz**, die Voreinstellung.
- **Farbiges Gesprenkel in dunklen, glatten Flächen** eines Wavelet-Stapels. Wo nur Rauschen übrig ist, etwa in einem
  dunklen Fleck, den eine Aufnahme scharf zeigt, können die Entscheidungen der Wavelet-Methode zwischen benachbarten
  Pixeln von Aufnahme zu Aufnahme wechseln, und das Farbrauschen der Aufnahmen zeigt sich als feines Gesprenkel, wo
  die Pyramide sauber ist. Die Methode vergleicht das Detail jeder Aufnahme mit ihrem Rauschen, was das meiste davon
  fernhält, und **Rauschgrenze** (unter **Erweitert**) legt dieses Rauschen fest: Erhöhen Sie sie für verrauschte
  Aufnahmen. Was bleibt, zeigt sich nur, wenn das Bild aufgehellt wird; stapeln Sie mit der Pyramide, oder retuschieren
  Sie diese Flächen aus einem Pyramiden-Ergebnis, wenn es darauf ankommt.
- **Farbige Säume entlang von Kanten** (laterale chromatische Aberration). Bei RAW-Aufnahmen misst und korrigiert der
  Entwicklungsschritt sie standardmäßig (`"chromatic_aberration": "auto"`) und findet nichts zu korrigieren bei einer
  Aufnahme mit zu wenigen kräftigen Kanten: Stellen Sie die Korrektur dann mit `develop.set` von Hand ein. Bei anderen
  Dateien korrigieren Sie sie vor dem Stapeln im RAW-Konverter.
- **RAW-Farben anders als im JPEG der Kamera.** FloraStack verwendet die Farbmatrix der Kamera, ohne die Farbstile des
  Herstellers. Eine Kamera ohne bekannte Matrix wird mit einem neutralen Ersatz entwickelt, den `develop.get` meldet.
  Wandeln Sie die Dateien in DNG oder in Ihrem RAW-Konverter in 16-Bit-TIFFs um, um die Farben dieses Konverters zu
  bekommen.
- **Die Pyramide in glatten Flächen** kann Tonwerte leicht verschieben. Die **Tiefenkarte** behält die Farbe jedes
  Pixels so, wie eine Aufnahme sie hat.

## Stapel in falscher Reihenfolge {#out-of-order-stacks}

*Viele Aufnahmen mit niedrigem Wert oder einer Grenze markiert, eine Ausrichtung, die auf halbem Weg scheitert, oder
ein Ergebnis mit weichen Bändern und doppeltem Detail.*

Die Aufnahmen müssen in Fokusreihenfolge sein, von einem Ende des Bereichs zum anderen. Dateien von zwei Karten,
umbenannte Dateien oder zwei Reihen in einem Ordner brechen diese Reihenfolge.

- **Aufnahmen nach Skalierung sortieren** behebt das: Fokussieren ändert den Abbildungsmaßstab gleichmäßig, sodass die
  Skalierungen der Aufnahmen ihre Reihenfolge ergeben. Sind die Aufnahmen ausgerichtet, sagt der Reiter Stapeln, wie
  viele nicht in der Reihenfolge ihres Abbildungsmaßstabs sind, und bietet **Nach Skalierung sortieren** an; oder
  starten Sie es über die Befehlspalette (Strg+K, „Aufnahmen nach Skalierung sortieren“) oder als Engine-Befehl
  `align.sortByScale`. Es sortiert die Aufnahmen und richtet sie erneut aus, als ein Rückgängig-Schritt, und misst
  zuerst ihre Skalierungen, wenn der Stapel noch nicht ausgerichtet ist. Es scheitert, ohne etwas zu ändern, wenn sich
  die Skalierungen zu wenig unterscheiden, um danach zu sortieren, etwa bei einer Schiene, die das Motiv statt der
  Kamera bewegt.
- **Aufnahmen ziehen** in der Aufnahmeliste, um sie von Hand zu ordnen, dann erneut ausrichten.
- **Mehrere Stapel in einem Ordner** gehören getrennt: **Datei > Stapel aus einem Ordner importieren…** findet, wo
  jeder beginnt ([Serienverarbeitung und überwachte Ordner](batch-and-watch.md#several-stacks-in-one-folder)).
- Ein vom falschen Ende her verarbeiteter Stapel, mit Aufnahmen, die wegen einer erreichten Grenze verworfen wurden,
  braucht womöglich **Reihenfolge umkehren** (unter **Erweitert**).

## Nicht unterstützte RAW-Dateien {#unsupported-raw-files}

*Eine RAW-Datei wird mit der Meldung der Engine, auf Englisch, abgelehnt: „files of this kind can't be decoded yet:
convert them to DNG (Adobe DNG Converter does) or to a 16-bit TIFF in your raw converter first“ (Dateien dieser Art
lassen sich noch nicht dekodieren: wandeln Sie sie zuerst in DNG oder ein 16-Bit-TIFF um).*

FloraStack liest DNG, Canon CR2, CR3 und CRW, Nikon NEF und NRW, Sony ARW, Fujifilm RAF, Panasonic RW2, Pentax PEF,
unkomprimiertes Olympus ORF, Samsung SRW und einige mehr, aber nicht jede Variante jedes Formats: Die komprimierten
ORF-Dateien, die die meisten Kameras von Olympus und OM System schreiben, und Nikons High-Efficiency-NEF gehören zu
denen, die es noch nicht lesen kann.

- **In DNG umwandeln** mit Adobes kostenlosem DNG Converter, der die RAW-Daten behält: FloraStack entwickelt DNGs wie
  jede RAW-Datei.
- **Oder 16-Bit-TIFFs exportieren** aus Ihrem RAW-Konverter, mit denselben Einstellungen für jede Aufnahme und ohne
  Schärfung.
- **Oder die JPEGs der Kamera stapeln**, für ein schnelles Ergebnis.

Eine Datei, die als „damaged or not a valid“ (beschädigt oder ungültig) gemeldet wird, ist abgeschnitten oder
beschädigt: Kopieren Sie sie erneut von der Karte.

## Andere Probleme {#other-problems}

- **Als bewegt markierte Aufnahmen.** Ein Teil des Motivs hat sich zwischen den Aufnahmen bewegt: das Bein eines
  Insekts, ein Blatt im Wind. Spielen Sie den [Filmstreifen](stack-tab.md#filmstrip) ab, um es zu sehen; nehmen Sie
  die Häkchen der Aufnahmen heraus, oder retuschieren Sie die Stelle aus einer Aufnahme.
- **Eine als abweichend markierte Aufnahme.** In einem Stapel, der sich sonst gleichmäßig von Aufnahme zu Aufnahme
  ändert, wie auf einer Schiene oder mit gleichmäßigen Fokusschritten, liegen Verschiebung, Skalierung oder Drehung
  dieser Aufnahme weit von dem, was ihre Nachbarn vorhersagen. Meist ist sie außerhalb der Fokusreihenfolge, wie die
  erste Aufnahme der Fokus-Stacking-Modi mancher Kameras: **Nach Skalierung sortieren** setzt sie an ihren Platz.
  Sonst wurde die Kamera angestoßen, oder ihre Ausrichtung ist verrutscht: Spielen Sie den
  [Filmstreifen](stack-tab.md#filmstrip) über sie hinweg im Modus **Ausgerichtet** ab, und nehmen Sie ihr Häkchen
  heraus, wenn sie nicht passt. Freihändig aufgenommene Stapel, deren jede Aufnahme wandert, werden nicht markiert.
- **Niedrige Übereinstimmungswerte** bei einem Stapel mit wenig Detail (eine glatte Fläche, ein Objektträger): Senken
  Sie **Mindestübereinstimmung** unter **Erweitert**.
- **Die GPU wird nicht verwendet.** `compute.info`, oder das `CPU` der Statuszeile, sagt warum: kein Adapter, oder
  einer, der den Selbsttest nicht bestanden hat (dessen Meldung sagt, was abwich). Aktualisieren Sie den
  Grafiktreiber und drücken Sie in den Einstellungen **GPU testen**.
- **Das Stapeln ist langsam oder der Computer träge.** Siehe [GPU, Speicher und Cache](performance.md): ein größeres
  Speicherbudget auf einem dafür bestimmten Rechner, ein kleineres auf einem ausgelasteten, und ein schnelles Laufwerk
  für den Cache.
- **Kästchen statt Zeichen** in Datei- oder Projektnamen. FloraStack zeichnet Schriften, die seinen eigenen
  Schriftarten fehlen, mit denen des Systems, und keine der installierten hat diese Zeichen. Installieren Sie eine
  (unter Debian und Ubuntu `fonts-noto-cjk` für Chinesisch, Japanisch und Koreanisch, und `fontconfig`, falls es
  fehlt) und starten Sie FloraStack neu.
- **Die Desktop-App gibt in einem Windows-Terminal nichts aus.** Sie ist ein Fensterprogramm: Leiten Sie ihre Ausgabe
  um (`florastack.exe --version | more`), oder verwenden Sie `florastack-cli`.
- **Etwas anderes.** Starten Sie mit gesetztem `FLORASTACK_LOG=debug` für ein ausführliches Protokoll auf der
  Standardfehlerausgabe, und [eröffnen Sie ein Issue](https://github.com/gabrielsanchez/florastack/issues/new/choose)
  mit ihm, Ihrem System und, wenn möglich, einer Probe des Stapels.
