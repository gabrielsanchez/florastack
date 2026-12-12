<!-- source: 796dbd38ac05 -->
# Aufnahmen für Fokus-Stacking {#shooting-for-focus-stacking}

Die meisten Probleme beim Stapeln beginnen an der Kamera. Ein Stapel, dessen Aufnahmen sich im Fokus überlappen, gleich
belichtet sind und stillhalten, lässt sich mit jeder Methode sauber stapeln; einer mit Lücken, Flackern oder einem
bewegten Motiv hinterlässt Streifen, Flecken und Geisterbilder, die keine Einstellung ganz beheben kann. Dieses Kapitel
sammelt, worauf es ankommt.

## Die ganze Tiefe abdecken, mit Überlappung {#cover-the-whole-depth-with-overlap}

Jede Aufnahme ist über eine dünne Schicht des Motivs scharf. Aufeinanderfolgende Schichten müssen sich überlappen,
sonst hat das Ergebnis weiche Streifen dazwischen: einen unscharfen Streifen quer über ein Bein, einen Ring um die
Mitte einer Blüte.

- **Vorn beginnen, hinten aufhören.** Beginnen Sie etwas vor dem nächsten Punkt, der scharf sein soll, und hören Sie
  etwas hinter dem fernsten auf. Die zusätzlichen Aufnahmen an jedem Ende kosten wenig: Die Ausrichtung markiert sie
  als **unscharf**, und Sie können ihr Häkchen entfernen.
- **Die Schrittweite wählen.** Nehmen Sie bei der Fokusreihe einer Kamera bei starker Vergrößerung einen kleinen
  Schritt (eine feinere „Fokusdifferenz“) und bei Produkten und Landschaften einen größeren; zu klein kostet nur
  Aufnahmen und Zeit, zu groß hinterlässt Streifen. Mit einer Schiene gibt der **Schrittweitenrechner (Beugung)** im
  [Reiter Fotografieren](capture.md#physical-step-calculator) aus Abbildungsmaßstab und Blende eine Schrittweite mit
  50 % Überlappung an: bei 1:1 und f/4 etwa 70 µm; bei 5:1 und f/2.8 etwa 12 µm.
- **Den ersten Stapel prüfen.** Sehen Sie sich das Ergebnis bei 100 % auf weiche Streifen an und verkleinern Sie die
  Schrittweite, wenn Sie welche finden.

## Blende: nicht abblenden, um Tiefe zu gewinnen {#aperture-dont-stop-down-to-gain-depth}

Das Stapeln gibt Ihnen die Schärfentiefe; lassen Sie die Blende für Schärfe sorgen. Die meisten Objektive sind zwei
oder drei Stufen unter Offenblende am schärfsten. Bei Makro-Abbildungsmaßstäben ist die *effektive* Blende größer als
die eingestellte, um den Abbildungsmaßstab plus eins: f/8 bei 1:1 verhält sich wie f/16, und Beugung macht jede
Aufnahme weicher. Statt abzublenden, um das Motiv mit weniger Aufnahmen abzudecken, machen Sie mehr Aufnahmen bei
einer schärferen Blende. Der Schrittweitenrechner gibt die Größe der Beugungsunschärfe in Pixeln an: unter zwei Pixeln
löst der Sensor sie auf; über mehreren geht feines Detail durch Beugung verloren, wie auch immer gestapelt wird.

## Belichtung und Farbe konstant halten {#keep-exposure-and-color-constant}

- **Manuelle Belichtung.** Legen Sie Blende, Verschlusszeit und ISO fest, damit jede Aufnahme gleich hell ist. Der
  Term **Helligkeit** der Ausrichtung korrigiert kleine Unterschiede (flackerndes Licht, einen schwankenden Blitz),
  nicht aber eine Kamera, die ihre Belichtung zwischen den Aufnahmen ändert.
- **Fester Weißabgleich** bei JPEGs: Mit automatischem Weißabgleich kann jede Aufnahme eine andere Farbe bekommen.
  RAW-Dateien werden gemeinsam mit einem Weißabgleich für den ganzen Stapel entwickelt und haben dieses Problem nicht.
- **RAW ist am besten.** FloraStack entwickelt RAW-Aufnahmen einmal für den ganzen Stapel in lineare Farbe, mit
  denselben Einstellungen für jede Aufnahme. Kamera-JPEGs funktionieren, bringen aber Schärfung, Rauschminderung und
  Tonkurve der Kamera mit. Ein 16-Bit-TIFF aus einem RAW-Konverter funktioniert auch, wenn jede Aufnahme mit denselben
  Einstellungen exportiert wurde.

## Licht {#light}

- **Konstant oder gleichmäßig.** Dauerlicht ist am einfachsten. Blitz funktioniert, wenn jede Aufnahme dieselbe
  Leistung bekommt: Geben Sie ihm zwischen den Aufnahmen Zeit zum Nachladen, oder senken Sie seine Leistung, damit er
  es immer schafft.
- **Streuen Sie es.** Großes, weiches Licht verringert Glanzlichter, die sich mit dem Fokus verschieben und die Wahl
  der Aufnahme durch die Methoden verwirren. Ein Diffusor um ein kleines Motiv hilft mehr als jede Einstellung.
- **Auf Flackern achten.** LED- und Leuchtstofflampen können bei kurzen Verschlusszeiten flackern; der
  Helligkeitsterm korrigiert einen Teil davon, eine längere Verschlusszeit oder flackerfreies Licht den Rest.

## Stillhalten {#keep-still}

- **Die Kamera ruhig halten.** Ein Stativ oder Reprostativ, ein Fernauslöser oder der Selbstauslöser und ein
  elektronischer Verschluss oder eine Auslöseverzögerung bewahren die Aufnahmen vor Verwackeln. Die Ausrichtung
  korrigiert Verschiebung, Skalierung und Drehung, aber keine Unschärfe innerhalb einer Aufnahme.
- **Lebende Motive schnell fotografieren.** Die Fokusreihe einer Kamera mit hoher Bildrate nimmt einen Stapel in ein
  bis zwei Sekunden auf, bevor sich ein Insekt bewegt. Die Ausrichtung markiert Aufnahmen, in denen sich ein Teil des
  Motivs **bewegt** hat; spielen Sie den [Filmstreifen](stack-tab.md#filmstrip) ab, um zu sehen, was sich bewegt hat,
  und entfernen Sie das Häkchen oder retuschieren Sie.
- **Auf den Wind achten** im Freien: Schirmen Sie das Motiv ab, oder warten Sie auf eine Flaute.

## Staub und Hotpixel {#dust-and-hot-pixels}

Staub auf dem Sensor zeigt sich als weicher dunkler Fleck an derselben Stelle in jeder Aufnahme. Die Ausrichtung
verschiebt die Aufnahmen, um das Motiv zur Deckung zu bringen, sodass diese Flecken im Stapel nicht mehr übereinander
liegen: Aus einem Fleck wird eine Spur von Flecken. Hotpixel (helle Punkte, schlimmer bei Langzeitbelichtungen und
warmen Kameras) tun dasselbe.

- **Den Sensor reinigen** vor einer wichtigen Sitzung, und mit einer Aufnahme einer gleichmäßig beleuchteten,
  einfarbigen Fläche bei kleiner Blende prüfen.
- **FloraStack sie finden lassen.** **Staub und Hotpixel erkennen**, unter **Erweitert** im Reiter Stapeln, sucht in
  jeder Aufnahme nach Flecken an derselben Sensorposition (es braucht mindestens 5) und übermalt sie vor dem
  Ausrichten. Prüfen Sie, was es gefunden hat: `defects.export` schreibt die Maske als Bild, und Sie können Ihre
  eigene zeichnen (schwarze Flecken auf Weiß, in der Größe der Aufnahmen) und mit `defects.import` importieren, oder
  mit `--dust-mask` auf der Kommandozeile.
- **Kürzere Belichtungen** und eine Kamera bei Raumtemperatur erzeugen weniger Hotpixel; viele Kameras können sie
  auch ausblenden („Pixel-Mapping“).

## Jeden Stapel zusammenhalten {#keep-each-stack-together}

Legen Sie die Aufnahmen jedes Stapels in einen eigenen Ordner, in Fokusreihenfolge. Dateinamen von der Kamera sind
meist in Aufnahmereihenfolge, und das ist die Fokusreihenfolge. Ein Ordner mit mehreren Stapeln lässt sich über
[**Datei > Stapel aus einem Ordner importieren…**](batch-and-watch.md#several-stacks-in-one-folder) aufteilen, das
findet, wo ein Stapel endet und der nächste beginnt.

## Einstellungen für den Anfang {#settings-to-start-from}

Die mitgelieferten Vorgaben (**Vorgaben > Mitgelieferte Vorgaben**) stellen Ausrichtung und Stapeln für häufige Arten
von Motiven ein:

| Vorgabe | Für |
|---|---|
| Insekten-Makro | Insekten und andere kleine Motive, aus der Hand oder auf einer Schiene |
| Produktfoto | Unbewegte Gegenstände auf einem Stativ unter kontrolliertem Licht |
| Landschaft | Szenen von nah bis fern auf einem Stativ |
| Mikroskop | Stapel durch ein Mikroskop, mit zwischen den Aufnahmen bewegtem Tisch |

[Export, Vorgaben und Einstellungen](export.md#presets) erklärt, was jede einstellt und wie Sie eigene anlegen.
