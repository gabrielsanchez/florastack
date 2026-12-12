<!-- source: f3789c1a6117 -->
# Retusche {#retouching}

Das Stapeln kann nicht immer erkennen, welche Aufnahme richtig ist: eine Borste vor einem unscharfen Hintergrund, ein
Halo entlang einer Kante, ein Haar, das sich zwischen den Aufnahmen bewegt hat. Der Reiter Retusche behebt das von
Hand, indem Sie aus einer Aufnahme (oder aus einem anderen Ergebnis) auf das Ergebnis malen. Die Retusche ist
zerstörungsfrei: Jeder Strich ist ein Eintrag, der im Projekt aufbewahrt wird, Ebene für Ebene, und das Ergebnis ist
das gestapelte Ergebnis mit seinen darübergemalten Strichen; Striche lassen sich also rückgängig machen, Ebenen
ausblenden und die Arbeit in einer späteren Sitzung wieder aufnehmen.

![Der Reiter Retusche: die Quelle links, das Ergebnis rechts](../images/retouch.webp)

## Eine erste Retusche, Schritt für Schritt {#a-first-retouch-step-by-step}

1. **Das Ergebnis öffnen.** Stapeln Sie die Aufnahmen und öffnen Sie dann den Reiter **Retusche**: Er öffnet das in
   der Ergebnisliste ausgewählte Ergebnis oder das neueste. Das Ergebnis steht rechts; die Quelle, das Bild, aus dem
   die Striche malen, steht links. Beide Ansichten zoomen und verschieben sich gemeinsam.
2. **Einen Fehler finden.** Zoomen Sie mit dem Mausrad in das Ergebnis und verschieben Sie mit der mittleren oder
   rechten Taste (oder Leertaste und linker Taste). Sehen Sie entlang von Kanten nach, wo etwas Nahes etwas Fernes
   kreuzt: eine verschmierte Borste, ein Halo, ein doppeltes Haar.
3. **Die Quelle wählen.** Strg+Klick auf den Fehler (⌘-Klick unter macOS): Die Quelle wird die Aufnahme, in der dieser
   Punkt am schärfsten ist, und die linke Ansicht zeigt sie. Ein Tiefenkarten-Ergebnis kennt seine schärfsten
   Aufnahmen schon; bei einem Pyramiden- oder Mittelwert-Ergebnis drücken Sie zuerst einmal **Schärfste Aufnahmen
   kartieren**, was den Fokus der Aufnahmen misst und die Karte beim Ergebnis aufbewahrt. Prüfen Sie die linke
   Ansicht: Die Borste sollte dort scharf sein. Ist sie es nicht, wählen Sie unter **Aufnahme** eine benachbarte.
4. **Den Pinsel wählen.** **Details**, die Vorgabe, ist der Pinsel für die meisten Reparaturen: Er malt das Detail der
   Quelle mit an das Ergebnis angeglichener Helligkeit und Farbe, damit sich der Strich einfügt. Für eine dunkle
   Borste vor hellem Hintergrund malt **Abdunkeln** nur dort, wo die Quelle dunkler ist, und lässt den Hintergrund
   zwischen den Borsten in Ruhe; **Aufhellen** tut das Gegenteil.
5. **Die Größe einstellen.** `[` und `]` machen den Pinsel kleiner und größer; sein Kreis erscheint in beiden
   Ansichten, sodass Sie sehen, was ein Strich bringt, bevor Sie malen. Machen Sie ihn etwas breiter als den Fehler.
6. **Malen.** Ziehen Sie im Ergebnis über den Fehler. Der Strich erscheint beim Zeichnen und wird beim Loslassen zu
   einem Rückgängig-Schritt: Strg+Z nimmt ihn zurück, Strg+Umschalt+Z stellt ihn wieder her.
7. **Gruppieren und vergleichen.** Der erste Strich legt „Layer 1“ an. **Ebene hinzufügen** beginnt eine weitere, für
   die nächste Gruppe von Reparaturen; entfernen Sie das Häkchen einer Ebene, um ihre Striche auszublenden und das
   Ergebnis ohne sie zu sehen.
8. **Behalten.** Speichern Sie das Projekt (Strg+S): Die Striche gehören dazu. Das Exportieren des Ergebnisses (Reiter
   Export) schreibt es mit seinen sichtbaren Strichen.

### Aus einem anderen Ergebnis malen {#painting-from-another-output}

Ein Stapel, der mit **Beide** entstand, hat ein Pyramiden- und ein Tiefenkarten-Ergebnis derselben Aufnahmen. Wo eine
Methode richtig liegt und die andere nicht (die knackigen Borsten der Pyramide, der glatte Hintergrund der
Tiefenkarte), retuschieren Sie das eine aus dem anderen: Wählen Sie das andere Ergebnis unter **Anderes Ergebnis** als
Quelle und malen Sie, mit **Pixel**, um es genau zu kopieren, oder mit **Details**, um es einzufügen. Die Teilstapel
eines in Teilstapeln gestapelten Stapels sind ebenfalls Ergebnisse, jeder im Fokus nahe an seinem Teil des Motivs. Nur
Ergebnisse mit demselben Bildausschnitt können Quelle sein.

## Wie es funktioniert {#how-it-works}

- **Zwei Ansichten.** Links steht die Quelle, rechts das Ergebnis, das retuschiert wird, mit gekoppeltem Zoom und
  Verschieben. Der Kreis des Pinsels erscheint in beiden am selben Punkt.
- **Die Quelle.** Wählen Sie im Bedienfeld eine Aufnahme oder ein anderes Ergebnis. Oder klicken Sie mit Strg auf
  einen Punkt des Ergebnisses, und die Quelle wird die Aufnahme, in der dieser Punkt am schärfsten ist. Mit **Der
  schärfsten Aufnahme folgen** genügt es, den Zeiger auf einem Punkt ruhen zu lassen. Während eine Aufnahme in voller
  Größe lädt, vertritt sie in der linken Ansicht ihre kleine ausgerichtete Vorschau (ohne angeglichene Helligkeit),
  sodass Sie sofort sehen, welche Aufnahme kommt.
- **Malen.** Ziehen Sie auf dem Ergebnis, um zu malen; der Strich erscheint beim Zeichnen und wird beim Loslassen zu
  einem Rückgängig-Schritt. Verschieben Sie mit der mittleren oder rechten Taste oder mit Leertaste und linker Taste;
  zoomen Sie mit dem Rad. `[` und `]` machen den Pinsel kleiner und größer.
- **Ebenen.** Striche kommen in die im Bedienfeld gewählte Ebene oder in die oberste; der erste Strich legt „Layer 1“
  an. Blenden Sie eine Ebene aus, um das Ergebnis ohne ihre Striche zu sehen.
- **Rückgängig und Wiederherstellen** malen die Striche dort neu, wo sie sich geändert haben. Malt ein Strich dort aus
  einer Aufnahme, die nicht mehr im Speicher ist (FloraStack behält die letzten drei Quellen), wird die Aufnahme zuerst
  im Hintergrund geladen, was einige Sekunden dauert: Die Ergebnisansicht sagt es, und der Pinsel wartet, bis es
  fertig ist.

## Pinsel {#brushes}

- **Details** (die Vorgabe) malt das Detail der Quelle mit an das Ergebnis angeglichener Helligkeit und Farbe, sodass
  eine Aufnahme, die etwas heller oder anders getönt ist als der Stapel, nahtlos malt. Seine Kante ist hart, wo es
  feines Detail gibt (damit ein Haar ganz durchkommt, ohne Geisterbild), und sonst so weich, wie seine Härte es
  vorgibt (damit er sich einfügt).
- **Pixel** malt die Quelle genau so, wie sie ist.
- **Abdunkeln** und **Aufhellen** malen nur dort, wo die Quelle dunkler (oder heller) ist als das Ergebnis: eine dunkle
  Borste vor hellem Hintergrund, ohne den Hintergrund zwischen den Borsten zu berühren.
- **Radierer** stellt das Ergebnis wieder her, wie es gestapelt wurde.

Jeder Pinsel hat eine Größe (seinen Durchmesser in Pixeln des Ergebnisses), eine Härte (wie viel von ihm voll malt,
bevor seine Kante ausblendet) und eine Deckkraft. Mit **Stiftdruck verwenden** macht der Druck eines Stifts den Pinsel
kleiner, wo das System ihn meldet (Windows). Die **Aufhellung** zeigt beide Ansichten heller, um in dunklen Bereichen
zu arbeiten; sie ändert nur, was Sie sehen.

## Was aufbewahrt wird {#what-is-kept}

- Striche werden in `project.json` aufbewahrt, jeder mit seinem Pinsel, seinen Einstellungen, seiner Quelle und dem
  Weg des Zeigers, in Pixeln des Ergebnisses. Sie erneut über dieselben Bilder zu malen, ergibt dieselben Pixel, Bit
  für Bit; deshalb ist Rückgängig exakt und sind spätere Sitzungen verlässlich.
- Wenn das Projekt gespeichert wird (und wenn ein anderes Ergebnis zur Retusche geöffnet wird), wird das retuschierte
  Ergebnis beim Ergebnis zwischengespeichert, sodass erneutes Öffnen keine Neuberechnung braucht. Als Quelle
  verwendete Aufnahmen werden ebenfalls zwischengespeichert, auf die Leinwand des Ergebnisses verzerrt, damit sie
  gelesen statt erneut dekodiert werden. Sie belegen bei 24 MP jeweils etwa 300 MB, daher werden jenseits von 4 GiB
  (**Einstellungen > Cache**) die am längsten nicht verwendeten entfernt; eine, die wieder gebraucht wird, wird erneut
  verzerrt, zu denselben Pixeln.
- Das Exportieren eines retuschierten Ergebnisses (Reiter Export, `output.save`) schreibt es mit seinen sichtbaren
  Strichen.
- Ein Strich, dessen Quelle das Projekt verlassen hat (eine entfernte oder nicht mehr ausgerichtete Aufnahme; ein
  entferntes Ergebnis), lässt sich nicht erneut malen. Das Ergebnis auf dem Bildschirm zeigt ihn vielleicht noch,
  aber Rückgängig, das Ausblenden einer Ebene, das Exportieren und das erneute Öffnen ohne zwischengespeichertes
  Ergebnis malen die Striche ohne ihn neu. Der Abschnitt Ebenen sagt, welche Striche welcher Ebene betroffen sind und
  warum; die Aufnahme wieder hinzuzufügen und erneut auszurichten, bringt sie zurück.
- Die Ansichten zeigen ein Ergebnis in voller Größe bis zur doppelten größten Textur der GPU (16384 Pixel bei den
  meisten GPUs) und kacheln es jenseits dieser Textur; ein größeres Ergebnis wird verkleinert gezeigt.
