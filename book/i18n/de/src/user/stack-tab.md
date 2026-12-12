<!-- source: 15a044813917 -->
# Der Reiter Stapeln {#the-stack-tab}

Der Reiter Stapeln, rechts im Fenster der Desktop-App, führt einen Stapel Fotos in drei Schritten von den Aufnahmen zum fertigen Bild: Aufnahmen hinzufügen, ausrichten und stapeln. Seine Einstellungen sind immer zu sehen; die, die die meisten Stapel nie brauchen, liegen unter **Erweitert**. Jede Einstellung hat einen Tooltip, und ihr **?** öffnet ihren Abschnitt dieser Seite in einem Fenster, aus der Kopie dieses Handbuchs, die mit der App kommt: Sie braucht also kein Netz und passt zu der Version, die Sie verwenden.

Wenn Sie eine Stapeleinstellung ändern, entsteht eine Vorschau in einem Viertel der Größe, sobald die Aufnahmen ausgerichtet sind: die erste in wenigen Sekunden, während die Aufnahmen gelesen werden, die nächsten in unter einer Sekunde, aus den verkleinerten Aufnahmen, die FloraStack aufbewahrt. Ein Stapel in voller Größe läuft im Hintergrund: Währenddessen können Sie weiter Einstellungen ändern und Vorschauen ansehen, und jeder Stapel, den Sie erstellen, bleibt in der Ergebnisliste erhalten.

## Arbeitsablauf {#workflow}

1. **Aufnahmen.** Ziehen Sie Fotos oder einen Ordner damit auf das Fenster, oder verwenden Sie **Aufnahmen hinzufügen…**. RAW-Dateien, DNG, TIFF, JPEG und PNG funktionieren.
2. **Ausrichten.** Die Ausrichtung ermittelt, wie sehr sich jede Aufnahme gegenüber ihrer Nachbarin verschoben, gedreht und in der Größe verändert hat, und korrigiert das. Jede Aufnahme in der Liste zeigt danach, wie gut sie übereinstimmte (von 0 bis 1, mit einem Balken), ob sie die Referenzaufnahme ist, an der die anderen ausgerichtet werden, und ob sie verworfen wurde; ihr Tooltip nennt die Korrektur. Aufnahmen, die als unscharf, bewegt oder jenseits einer Grenze markiert sind, verdienen einen Blick: Entfernen Sie das Häkchen einer Aufnahme, um sie auszulassen, und richten Sie neu aus, nachdem Sie geändert haben, welche Aufnahmen dabei sind. Die Ausrichtung ist optional: Entfernen Sie das Häkchen bei **Aufnahmen ausrichten**, um die Aufnahmen so zu stapeln, wie sie aufgenommen wurden ([Ohne Ausrichtung](#skipping-alignment)).
3. **Stapeln.** **Vorschau** zeigt eine Fassung in einem Viertel der Größe; **Aufnahmen stapeln** erstellt das Ergebnis in voller Größe. Bei der Tiefenkarten-Methode kommt zuerst die Kontrastschwelle.

## Methode {#method}

- **Pyramide** wählt das schärfste Detail Skala für Skala. Sie ist die vielseitigste und die beste, wo nahe und ferne Details sich überlagern, etwa bei Haaren, Borsten und Fühlern. Sie kann Kontrast und Rauschen etwas anheben.
- **Tiefenkarte** nimmt jedes Pixel aus der Aufnahme, in der es am schärfsten ist. Farben und glatte Hintergründe bleiben genau wie aufgenommen, aber Kanten zwischen nahen und fernen Teilen können Halos zeigen. Sie fragt vor dem Stapeln nach ihrer [Kontrastschwelle](#contrast-threshold).
- **Gewichteter Mittelwert** mischt alle Aufnahmen, jede nach ihrer Schärfe gewichtet: schnell und weich, aber weniger scharf als die anderen.
- **Wavelet** wählt das schärfste Detail Skala für Skala, wie die Pyramide, und behält etwas mehr vom feinsten Detail, bei etwa gleich viel Rauschen. Sie stapelt nur auf der CPU und braucht ein Mehrfaches der Zeit der Pyramide; sie eignet sich daher eher für einen endgültigen Stapel als zum Ausprobieren von Einstellungen.
- **Beide** erstellt aus denselben Aufnahmen ein Pyramiden- und ein Tiefenkarten-Ergebnis, um sie zu vergleichen oder später das eine aus dem anderen zu retuschieren. Seine Vorschauen zeigen die beiden Methoden im Vergleich, geteilt oder nebeneinander, je nachdem, wie der Vergleich der Ergebnisse eingestellt ist; eine geänderte Einstellung einer Methode erneuert die Vorschau dieser Methode.

## Radius {#radius}

Wie groß die Fläche ist, in Pixeln der Aufnahmen in voller Größe, über die Schärfe gemessen wird (gewichteter Mittelwert und Tiefenkarte). Ein größerer Radius übergeht Rauschen, verwischt aber die Grenze zwischen Aufnahmen; ein kleinerer folgt feinem Detail wie dünnen Haaren. Erhöhen Sie ihn, wenn Rauschen für Detail gehalten wird. Pyramide und Wavelet haben keinen Radius.

## Glättung {#smoothing}

Wie allmählich das Ergebnis von einer Aufnahme zur nächsten übergeht, in Pixeln. Erhöhen Sie sie, um Nähte und Halos zu verbergen, wo die scharfe Aufnahme wechselt; verringern Sie sie, wenn feines Detail verschmiert aussieht. Pyramide und Wavelet haben keine Glättung.

## Ohne Ausrichtung {#skipping-alignment}

**Aufnahmen ausrichten**, standardmäßig an, richtet die Aufnahmen aus, bevor sie gestapelt werden. Schalten Sie es aus, um sie so zu stapeln, wie sie aufgenommen wurden, wenn sie keine Ausrichtung brauchen:

- Aufnahmen, die schon eine andere Software ausgerichtet hat oder die ausgerichtet aus einem früheren Stapel exportiert wurden;
- Aufnahmen mit unbewegter Kamera und unbewegtem Motiv durch ein Objektiv, das nicht „atmet“ (dessen Abbildungsmaßstab sich beim Fokussieren nicht ändert), etwa über den Fokustrieb eines Mikroskops.

Mit ausgeschalteter Ausrichtung wird **Ausrichten** zu **Aufnahmen prüfen**: Es liest jede Aufnahme, um zu prüfen, dass alle gleich groß sind, und um die Vorschauen des Filmstreifens zu erstellen, korrigiert aber nichts: keine Verschiebung, Skalierung, Drehung, Helligkeit oder Farbe, und keine Aufnahme wird markiert oder verworfen. Sie müssen es nicht drücken: **Vorschau** und **Aufnahmen stapeln** prüfen die Aufnahmen zuerst, wenn es nötig ist. Verarbeitungsreihenfolge, Referenzaufnahme, Bildausschnitt und die Maske für Staub und Hotpixel gelten weiter; die Korrekturen und ihre Grenzen unter **Ausrichtung** und **Erweitert** nicht, und sie sind ausgegraut.

Aufnahmen, die eine Ausrichtung gebraucht hätten, werden unscharf, doppelt oder mit Farbsäumen an den Kanten, wenn man sie wie aufgenommen stapelt: Setzen Sie das Häkchen bei **Aufnahmen ausrichten** wieder und stapeln Sie erneut. Das Ein- oder Ausschalten verlangt eine neue Ausrichtung, was der Reiter anzeigt. Auch eine Vorgabe kann die Ausrichtung ausschalten (`[align]` `enabled = false`), für [Serienverarbeitung und überwachte Ordner](batch-and-watch.md).

## Ausrichtung {#alignment}

Welche Korrekturen die Ausrichtung vornimmt:

- **Verschiebung**: Aufnahmen, die sich seitlich oder nach oben und unten bewegt haben. Lassen Sie sie an, außer die Kamera war fest und nichts konnte sich bewegen.
- **Skalierung**: die Änderung des Abbildungsmaßstabs, wenn sich der Fokus bewegt (Fokusatmung) oder eine Schiene die Kamera bewegt. Lassen Sie sie bei den meisten Stapeln an.
- **Drehung**: Aufnahmen, die sich leicht gedreht haben. Schalten Sie sie bei Stapeln auf einer Schiene aus, die sich nicht drehen kann, damit die Ausrichtung schneller und stabiler wird.
- **Helligkeit**: gleicht die Helligkeit jeder Aufnahme an die der Referenz an, bei flackerndem Licht oder schwankender Belichtung.
- **Weißabgleich**: gleicht die Farbe jeder Aufnahme mit einem Faktor pro Farbkanal an die der Referenz an, bei JPEGs mit automatischem Weißabgleich oder Licht, das die Farbe wechselt (eine Wolke, Tageslicht gemischt mit Lampen). Er ändert die Farbe, nicht die Helligkeit, die **Helligkeit** angleicht. Standardmäßig aus; der Tooltip einer Aufnahme in der Aufnahmeliste zeigt ihre Faktoren.

Eine Änderung daran verlangt eine neue Ausrichtung: Der Reiter sagt es, und **Ausrichten** führt sie erneut aus. Er sagt es auch, wenn sich die Entwicklungseinstellungen oder die Maske für Staub und Hotpixel seit dem Ausrichten geändert haben oder wenn Aufnahmen hinzugefügt, aktiviert oder verschoben wurden. Ein Stapel, der vor dem erneuten Ausrichten entsteht, verwendet die Ausrichtung, wie sie ist.

Wenn die Aufnahmen nicht in der Reihenfolge ihres Abbildungsmaßstabs liegen, nennt der Reiter ihre Zahl und bietet **Nach Skalierung sortieren** an: Fokussieren ändert den Abbildungsmaßstab stetig, eine Aufnahme außerhalb dieser Reihenfolge liegt also außerhalb der Fokusreihenfolge. Die Fokus-Stacking-Modi mancher Kameras nehmen zuerst die Aufnahme am Fokuspunkt auf und dann von der nächsten bis zur fernsten, sodass die erste Aufnahme falsch steht. Das Sortieren bringt die Aufnahmen in Reihenfolge und richtet sie erneut aus, als ein Rückgängig-Schritt; direkt nach einer Ausrichtung liest es jede Aufnahme nur einmal.

## Bildausschnitt {#framing}

Das Blickfeld des Ergebnisses, das beim Stapeln gilt (keine neue Ausrichtung nötig):

- **Eng** beschneidet auf das Blickfeld des engen Endes des Stapels, sodass jede Aufnahme jedes Pixel abdeckt. Die sichere Vorgabe.
- **Weit** behält das weiteste Blickfeld; seine Ränder stammen aus weniger Aufnahmen, und Teile, die keine Aufnahme abdeckt, sind transparent.
- **Gemeinsam** beschneidet auf das, was jede Aufnahme nach der Ausrichtung abdeckt.

## Kontrastschwelle {#contrast-threshold}

Die Tiefenkarten-Methode folgt der schärfsten Aufnahme eines Pixels nur dort, wo diese Aufnahme klar heraussticht. In glatten oder unscharfen Bereichen, etwa einem unscharfen Hintergrund, tut das keine, und dort dem Rauschen zu folgen, erzeugt Flecken. Unter der Kontrastschwelle wird die Tiefe eines Pixels stattdessen aus den verlässlichen Pixeln ringsum aufgefüllt.

Wenn Sie per Tiefenkarte stapeln, zeigt der Reiter zuerst die Schwelle, über einer Vorschau des Tiefenkarten-Stapels in einem Viertel der Größe in seinen Farben: **schwarze** Bereiche liegen darunter. Erhöhen Sie die Schwelle, bis Rauschen und glatter Hintergrund schwarz werden, während das Detail des Motivs sichtbar bleibt, und drücken Sie dann **Weiter**.

- **Automatisch** wählt eine Schwelle aus dem Bild.
- **Perzentil** füllt mindestens diesen Anteil des Bildes auf.
- **Wert** legt den Kontrast direkt fest, um eine Schwelle über mehrere Stapel zu wiederholen.

Das erste Bild dauert so lange wie eine Vorschau in einem Viertel der Größe, da jede Aufnahme gelesen wird (nach einer Tiefenkarten-Vorschau weniger); danach folgt das Bild dem Regler sofort. Seine Farben bleiben die der Schwelle des ersten Bildes; sie weichen von denen des Stapels vor allem dort ab, wo das Bild schwarz ist.

## Kornglättung {#grit}

Das feinste Detail der Pyramide und der Wavelet-Methode kann aus der einen schärfsten Aufnahme stammen oder aus einer Mischung der schärfsten. Die Kornglättung legt fest, wie stark sie sich mischen: Erhöhen Sie sie, um sprenkeliges Rauschen in glatten Bereichen zu verringern; verringern Sie sie für knackigere feine Struktur. 0 schaltet die Mischung aus und wählt die schärfste Aufnahme, wie es die gröberen Stufen tun.

## Bereichsgrenze {#range-limit}

Hält jedes Pixel eines Pyramiden- oder Wavelet-Stapels innerhalb der Helligkeit, die seine Aufnahmen dort haben, und verhindert so die Halos und Überschwinger, die die Methode sonst an Kanten erzeugen kann. Senken Sie sie nur, um den lokalen Kontrast steigen zu lassen.

## Stufen {#levels}

Wie viele Detailskalen die Pyramide oder die Wavelet-Methode hat; 0 wählt sie nach der Bildgröße. Selten muss man sie ändern.

## Tonwerte {#tone}

Was mit den wenigen Werten geschieht, die die Pyramide oder die Wavelet-Methode über Weiß oder Schwarz hinausschiebt: **Komprimieren** holt sie weich zurück, **Abschneiden** kappt sie, und **Behalten** lässt sie stehen, zum späteren Bearbeiten in einer 32-Bit-Datei.

## Entscheidungen {#decisions}

Ob die Pyramide das schärfste Detail einmal für alle Farben wählt (**Nach Luminanz**, die Vorgabe) oder für jeden Farbkanal einzeln (**Nach Kanal**), was bei Farbsäumen helfen, aber Farben verschieben kann.

## Rauschgrenze {#noise-floor}

Wie verrauscht die Aufnahmen sind, in Prozent von Weiß, für die Wavelet-Methode. Die Methode vergleicht das Detail jeder Aufnahme mit diesem Rauschen bei der Helligkeit der Aufnahme, damit an einer dunklen Stelle, die nur die scharfe Aufnahme dunkel zeigt, das Rauschen der helleren, unscharfen Aufnahmen nicht gewinnt und als farbige Sprenkel erscheint. Wo das feinste Detail einer Aufnahme nicht stärker als dieses Rauschen ist, mischt diese Stelle die Aufnahmen gleichmäßig, statt die verrauschteste zu nehmen, und hält so flache Bereiche glatt (mit **Kornglättung** über 0). Die Vorgabe, 0.4, passt zu Kamera-JPEGs bei niedriger ISO; erhöhen Sie sie (auf 1 oder mehr) für Aufnahmen mit hoher ISO, deren flache Bereiche körnig aussehen, und senken Sie sie oder setzen Sie 0, um sie auszuschalten, wenn feine Struktur weichgezeichnet wirkt. Die Vorschau teilt sie durch vier, da eine Aufnahme in einem Viertel der Größe etwa ein Viertel des Rauschens hat.

## Fenster {#window}

Über wie viele Pixel Breite die Wavelet-Methode Detail misst, bevor sie eine Aufnahme wählt: **3 px** (die Vorgabe) folgt feinem Detail am engsten, und **5 px** übergeht mehr Rauschen, kann aber ein dünnes Haar aus einer Aufnahme nehmen, in der es etwas weich ist.

## Grobe Tonwerte {#coarse-tones}

Woher die Wavelet-Methode die breiten Tonwerte unterhalb des feinsten Details nimmt:

- **Aus scharfen Aufnahmen** (die Vorgabe) nimmt sie an jeder Stelle aus den scharfen Aufnahmen, sodass ein dunkler Fleck, den nur die scharfen Aufnahmen zeigen, so dunkel bleibt, wie sie ihn zeigen.
- **Mittelwert** nimmt den Mittelwert aller Aufnahmen. Glatt, aber dunkle Objekte, die nur die scharfen Aufnahmen dunkel zeigen, werden heller, als Mittel der unscharfen Aufnahmen.
- **Meistgewählte Aufnahme** nimmt sie aus der Aufnahme, die an jeder Stelle am häufigsten gewählt wurde. Dunkle Objekte bleiben dunkel, aber glatte Hintergründe können Flecken zeigen, wo die Wahl wechselt.

## Filter {#filter}

Das Wavelet, mit dem die Methode die Aufnahmen zerlegt. **Bior 2.2** (die Vorgabe) ist symmetrisch, das Detail bleibt also dort, wo es gemessen wurde; **Daubechies 2** ist zum Vergleichen da.

## Konsistenzfilter {#consistency}

Ersetzt eine Aufnahme, die an einer einzelnen Stelle gewählt wurde, wie Rauschen es tut, durch die Aufnahme, die ringsum gewählt wurde, auf jeder Skala (Wavelet-Methode). Lassen Sie ihn an; ohne ihn bekommen glatte Bereiche Sprenkel.

## Stärke {#power}

Wie stark die schärfste Aufnahme im gewichteten Mittelwert gewinnt. Erhöhen Sie sie für ein schärferes Ergebnis, senken Sie sie für ein weicheres.

## Verfeinern {#refine}

Nachdem jede Aufnahme an ihrer Nachbarin ausgerichtet wurde, wird sie erneut direkt an der Referenzaufnahme ausgerichtet, damit sich kleine Fehler entlang eines langen Stapels nicht aufsummieren. Das hilft am meisten bei flachen Stapeln ähnlicher Aufnahmen; tiefe Stapel, deren ferne Aufnahmen wenig Detail mit der Referenz teilen, behalten ihre verkettete Ausrichtung. Eine Aufnahme, die nicht gut genug zu ihrer Nachbarin passt und verworfen würde, wird stattdessen an der Referenz ausgerichtet, wenn sie zu dieser passt.

## Grenzen {#limits}

Wie weit die Ausrichtung eine Aufnahme gegenüber der Referenz verschieben (in Prozent der Aufnahme), skalieren (in Prozent) oder drehen (in Grad) darf. Eine Aufnahme, die eine Grenze überschreiten würde, wird markiert, und verworfen, wenn **Gescheiterte Aufnahmen verwerfen** an ist. Erhöhen Sie eine Grenze, wenn gute Aufnahmen markiert werden, weil sie sie erreichen.

## Mindestübereinstimmung {#match-score}

Wie gut eine Aufnahme zu ihrer Nachbarin passen muss, um als ausgerichtet zu gelten, von 0 bis 1. Nachbarn in einem guten Stapel erreichen über 0.9. Senken Sie sie bei schwierigen Stapeln mit wenig Detail.

## Verwerfen {#reject}

Mit **Gescheiterte Aufnahmen verwerfen** bleiben Aufnahmen, deren Ausrichtung gescheitert ist oder eine Grenze erreicht hat, aus dem Stapel heraus. Ohne werden sie nur markiert.

## Auflösung {#resolution}

Die längere Seite in Pixeln, auf die die Aufnahmen für die Ausrichtung verkleinert werden. Die Ausrichtung ist bei dieser Größe bereits subpixelgenau; höhere Werte kosten also Zeit für wenig Gewinn.

## Reihenfolge {#order}

Standardmäßig wird der Stapel von seinem Ende mit dem engeren Blickfeld aus verarbeitet, damit jede Aufnahme das Ergebnis abdeckt. **Reihenfolge umkehren** verarbeitet ihn vom anderen Ende aus. Nur die Reihenfolge zu ändern, verlangt keine neue Ausrichtung: **Ausrichten** ordnet dann den ausgerichteten Stapel neu, ohne die Aufnahmen zu lesen.

Die Aufnahme, von der aus der Stapel verarbeitet wird, ist auch die Referenz, an der die anderen ausgerichtet werden: Sie werden an ihre Helligkeit und Farbe angeglichen, und die Bildausschnitte **weit** und **gemeinsam** verwenden ihre Pixel. Um die Referenz selbst zu wählen, klicken Sie mit der rechten Maustaste auf eine Aufnahme in der Aufnahmeliste und wählen **Zur Referenz machen**; die Aufnahmeliste kennzeichnet die Referenz. Ein ausgerichteter Stapel wird ohne Lesen der Aufnahmen auf die neue Referenz umgerechnet, und spätere Ausrichtungen behalten Ihre Wahl, solange die Aufnahme aktiviert ist und sich ausrichten lässt. Wählen Sie bei dieser Aufnahme **Den Stapel die Referenz wählen lassen**, um zurückzukehren. Der Bildausschnitt **eng** behält das Blickfeld des engen Endes, ganz gleich, welche Aufnahme die Referenz ist.

## Unschärfe {#out-of-focus}

Aufnahmen mit weniger scharfem Detail als diesem Anteil werden als unscharf markiert: typischerweise die unscharfen Aufnahmen am Anfang und Ende eines Stapels, die nichts als Unschärfe beitragen. Sie werden nur markiert; entfernen Sie ihr Häkchen, um sie auszulassen.

## Bewegung {#motion}

Aufnahmen, in denen sich ein Teil des Motivs gegenüber der vorigen Aufnahme um mindestens so viele Pixel bewegt hat, werden als bewegt markiert. Nur Bewegung dort, wo die Aufnahme scharf ist, zählt: Ein unscharfer Vorder- oder Hintergrund ändert seine Form, wenn sich der Fokus bewegt, und der Stapel nimmt diese Teile ohnehin aus anderen Aufnahmen. Spielen Sie den [Filmstreifen](#filmstrip) ab, um zu sehen, was sich bewegt hat. Unscharfe Spitzlichter (runde Lichtscheiben) können trotzdem als Bewegung durchgehen, da sie mit dem Fokus wachsen und wandern.

## Defekte {#defects}

**Staub und Hotpixel erkennen** findet die Punkte, die in jeder Aufnahme an derselben Stelle des Sensors bleiben, und übermalt sie vor dem Ausrichten. Standardmäßig aus: Prüfen Sie eine erkannte Maske, bevor Sie sich auf sie verlassen.

## Filmstreifen {#filmstrip}

Ziehen Sie über den Miniaturen in der Aufnahmeliste auf und ab, um den Stapel Aufnahme für Aufnahme im Betrachter abzuspielen, oder drücken Sie **Abspielen**. Die Aufnahmen laufen standardmäßig ausgerichtet ab, sodass das, was sich noch bewegt, das Motiv ist: das Bein eines Insekts, ein Blatt im Wind. **Wie aufgenommen** spielt sie vor der Ausrichtung ab. Drücken Sie Esc, um zum Betrachter zurückzukehren.

Die Miniaturen sind klein, daher ist eine Bewegung von wenigen Pixeln darin nicht zu sehen. Zoomen Sie den Betrachter auf die zu prüfende Stelle, in einer Aufnahme, der Vorschau oder einem Ergebnis, und drücken Sie **Bei 100 % ausschneiden**: FloraStack liest jede Aufnahme in voller Größe und schneidet diesen Bereich ausgerichtet aus, und der Filmstreifen spielt dann die Ausschnitte bei 100 % ab (**100-%-Ausschnitt**). Das dauert etwa so lange, wie die Aufnahmen einmal zu lesen; die Ausschnitte laufen ab, sobald sie eintreffen. Entfernen Sie das Häkchen bei **100-%-Ausschnitt**, um wieder die Miniaturen abzuspielen, und drücken Sie erneut **Bei 100 % ausschneiden** für einen anderen Bereich.

## Ergebnisse {#outputs}

Jeder Stapel bleibt mit seiner Methode und seinen wichtigsten Parametern in der Ergebnisliste erhalten; alle Parameter stehen in seinem Tooltip. Klicken Sie auf ein Ergebnis, um es anzusehen. Setzen Sie bei zwei Ergebnissen das Häkchen **Vergleichen**, um sie zu vergleichen, entweder mit einer **Geteilt**-Linie, die Sie über die Ansicht ziehen, oder **Nebeneinander**, mit gemeinsamem Zoom und Verschieben. Ergebnisse mit unterschiedlichem Bildausschnitt oder unterschiedlich zugeschnitten liegen nach dem übereinander, was sie zeigen, nicht nach ihren Pixeln; eines, das gegenüber dem anderen gedreht oder gespiegelt ist, liegt nicht deckungsgleich. Ergebnisse mit Retuschestrichen oder Anpassungen werden, allein oder im Vergleich, so gezeigt, wie sie geschrieben werden: mit ihnen.
