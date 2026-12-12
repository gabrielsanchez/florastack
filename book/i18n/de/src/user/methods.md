<!-- source: 18da0363c776 -->
# Eine Methode wählen {#choosing-a-method}

FloraStack fügt einen Stapel mit einer von vier Methoden zusammen. Sie unterscheiden sich darin, wie sie entscheiden,
aus welcher Aufnahme jeder Teil des Ergebnisses stammt, und damit darin, was ihnen gelingt und was nicht. Die
**Methode** im Reiter Stapeln wählt; **Beide** erstellt aus denselben Aufnahmen ein Pyramiden- und ein
Tiefenkarten-Ergebnis, um sie zu vergleichen oder um das eine aus dem anderen zu [retuschieren](retouching.md).

| | Pyramide | Tiefenkarte | Gewichteter Mittelwert | Wavelet |
|---|---|---|---|---|
| Wie | Das schärfste Detail auf jeder Skala, von fein bis grob | Jedes Pixel aus der Aufnahme, in der es am schärfsten ist | Alle Aufnahmen gemischt, jede nach ihrer Schärfe gewichtet | Wie die Pyramide, auf Detail, das sich nicht mit dem Bild verschiebt |
| Am besten für | Haare, Borsten, Fühler: nahes und fernes Detail, das sich überlagert | Glatte Motive und Hintergründe; exakte Farben und Tonwerte | Schnelle Ergebnisse; einfache Motive ohne feines, überlagertes Detail | Die Motive der Pyramide, für das letzte bisschen feines Detail |
| Schwächen | Kann Kontrast und Rauschen etwas anheben | Halos und Schlieren, wo nahes und fernes Detail aufeinandertreffen | Weicher; Schleier um unscharfe Kanten | Langsam; etwas feine farbige Sprenkel in dunklen Bereichen |
| Einstellungen | Kornglättung, Bereichsgrenze, Tonwerte, Stufen, Entscheidungen | Radius, Glättung, Kontrastschwelle | Radius, Glättung, Stärke | Kornglättung, Rauschgrenze, Bereichsgrenze, Tonwerte, Stufen, Fenster, grobe Tonwerte, Filter, Konsistenz |
| Tempo | Am langsamsten auf der CPU, schnell auf einer GPU | Liest die Aufnahmen zweimal | Am schnellsten | Ein Mehrfaches der Zeit der Pyramide, nur auf der CPU, und liest die Aufnahmen zweimal |

**Beginnen Sie mit der Pyramide.** Sie ist die Vorgabe und die vielseitigste. Versuchen Sie die Tiefenkarte, wenn die
Pyramide glatte Bereiche verrauscht oder ihre Tonwerte verschiebt, oder wenn Sie die Tiefenkarte selbst brauchen (für
[3D](3d-stereo.md) oder [wissenschaftliche Exporte](scientific-exports.md)). Nehmen Sie den gewichteten Mittelwert für
einen schnellen Blick oder für Motive ohne feines, überlagertes Detail. Nehmen Sie die Wavelet-Methode für einen
endgültigen Stapel, dessen feinstes Detail mehr zählt als die Zeit, die er braucht.

## Wie sie aussehen {#what-they-look-like}

Dies sind 100-%-Ausschnitte, 320 Pixel im Quadrat und nicht skaliert, derselben Stellen in vier Ergebnissen mit 20
Megapixeln aus einem Stapel: 8 Aufnahmen vom Kopf eines Insekts, in einer Sekunde mit einer OM System OM-1 Mark II
und einem 60-mm-Makroobjektiv bei f/8 aufgenommen, als Kamera-JPEGs. Neben jedem steht die einzelne Aufnahme, die an
dieser Stelle am schärfsten ist: was ein Foto zeigen kann. Die Stellen sind die, an denen sich das feine Detail von
Pyramide, Tiefenkarte und gewichtetem Mittelwert am stärksten unterscheidet, gewählt von
[dem Skript, das die Ausschnitte erstellt hat](../dev/docs.md#the-method-crops) (auf Englisch).

### Borsten vor dunklem Hintergrund {#bristles-over-a-dark-background}

| Schärfste Aufnahme (5 von 8) | Pyramide |
|---|---|
| ![Borsten vor dunklem Hintergrund in der schärfsten einzelnen Aufnahme](../images/methods/r1-frame.jpg) | ![Dieselben Borsten mit der Pyramide gestapelt](../images/methods/r1-pyramid.jpg) |
| **Tiefenkarte** | **Gewichteter Mittelwert** |
| ![Dieselben Borsten mit der Tiefenkarte gestapelt](../images/methods/r1-depth-map.jpg) | ![Dieselben Borsten mit dem gewichteten Mittelwert gestapelt](../images/methods/r1-average.jpg) |
| **Wavelet** | |
| ![Dieselben Borsten mit der Wavelet-Methode gestapelt](../images/methods/r1-wavelet.jpg) | |

In der einzelnen Aufnahme sind nur einige Borsten scharf. Die Pyramide hat sie alle, knackig, mit sauberem dunklem
Hintergrund dazwischen. Die Tiefenkarte hat sie auch, aber wo eine nahe Borste eine ferne kreuzt, nimmt sie jedes
Pixel aus der einen oder der anderen Aufnahme, und entlang mancher erscheinen Schlieren. Der gewichtete Mittelwert ist
weicher, und ein schwacher Schleier unscharfer Borsten liegt über dem Hintergrund. Die Wavelet-Methode sieht in dieser
Größe aus wie die Pyramide; vergrößert sind die Spitzen ihrer dünnsten Borsten etwas knackiger und der dunkle
Hintergrund ganz leicht körniger.

### Gekreuzte Borsten {#crossing-bristles}

| Schärfste Aufnahme (3 von 8) | Pyramide |
|---|---|
| ![Gekreuzte Borsten in der schärfsten einzelnen Aufnahme](../images/methods/r2-frame.jpg) | ![Gekreuzte Borsten mit der Pyramide gestapelt](../images/methods/r2-pyramid.jpg) |
| **Tiefenkarte** | **Gewichteter Mittelwert** |
| ![Gekreuzte Borsten mit der Tiefenkarte gestapelt](../images/methods/r2-depth-map.jpg) | ![Gekreuzte Borsten mit dem gewichteten Mittelwert gestapelt](../images/methods/r2-average.jpg) |
| **Wavelet** | |
| ![Gekreuzte Borsten mit der Wavelet-Methode gestapelt](../images/methods/r2-wavelet.jpg) | |

Dasselbe, noch deutlicher: Die Schmierflecken der Tiefenkarte sitzen zwischen den Borsten links, wo sich die
Aufnahmen uneinig sind, welche am schärfsten ist.

### Das Facettenauge {#the-compound-eye}

| Schärfste Aufnahme (3 von 8) | Pyramide |
|---|---|
| ![Das Facettenauge in der schärfsten einzelnen Aufnahme](../images/methods/r3-frame.jpg) | ![Das Facettenauge mit der Pyramide gestapelt](../images/methods/r3-pyramid.jpg) |
| **Tiefenkarte** | **Gewichteter Mittelwert** |
| ![Das Facettenauge mit der Tiefenkarte gestapelt](../images/methods/r3-depth-map.jpg) | ![Das Facettenauge mit dem gewichteten Mittelwert gestapelt](../images/methods/r3-average.jpg) |
| **Wavelet** | |
| ![Das Facettenauge mit der Wavelet-Methode gestapelt](../images/methods/r3-wavelet.jpg) | |

Eine gewölbte, gleichmäßig strukturierte Fläche: Die einzelne Aufnahme ist nur in einem Streifen scharf, und jede
Methode macht sie überall scharf. Die Tiefenkarte zeigt schwache Flecken, wo ihre Wahl der Aufnahme wechselt;
Pyramide, Mittelwert und Wavelet-Methode sind gleichmäßig.

Bei diesem Stapel ist die Pyramide die, die man behält. Bei einem glatten Motiv, etwa den Blütenblättern einer Blume
oder den Oberflächen eines Produkts, können die unberührten Tonwerte und das geringere Rauschen der Tiefenkarte
gewinnen: Versuchen Sie **Beide** und vergleichen Sie.

## Pyramide {#pyramid}

Die Pyramide zerlegt jede Aufnahme in Detailschichten, von der feinsten (einzelne Pixel) bis zur gröbsten (die
breiten Tonwerte), und behält in jeder Schicht und an jeder Stelle das Detail der Aufnahme, die dort am meisten davon
hat. Wieder zusammengesetzt, ergeben die Schichten ein Bild, dessen jedes Detail von dort stammt, wo es am schärfsten
war, auf allen Skalen zugleich; deshalb gelingen feine Strukturen vor anderen feinen Strukturen.

Ihre Einstellungen, unter **Erweitert**:

- **Kornglättung** entscheidet, ob das feinste Detail aus der einen schärfsten Aufnahme stammt (niedriger: knackigere
  Struktur) oder aus einer Mischung der schärfsten (höher: weniger sprenkeliges Rauschen in glatten Bereichen).
- **Bereichsgrenze** hält jedes Pixel innerhalb der Helligkeit, die die Aufnahmen dort haben, und verhindert so Halos
  und Überschwinger an Kanten. Lassen Sie sie auf 1, außer Sie wollen den lokalen Kontrast steigen lassen.
- **Tonwerte** sagt, was mit den wenigen Werten geschieht, die die Methode über Weiß oder Schwarz hinausschiebt: weich
  zurückgeholt (die Vorgabe), abgeschnitten oder für eine 32-Bit-Datei behalten.
- **Entscheidungen** nach Luminanz (die Vorgabe) oder nach Kanal; nach Kanal kann Farbsäume verringern, aber Farben
  verschieben.

## Tiefenkarte {#depth-map}

Die Tiefenkarten-Methode ermittelt für jedes Pixel, in welcher Aufnahme es am schärfsten ist (seine *Tiefe*), glättet
diese Karte, damit Nachbarn übereinstimmen, und nimmt jedes Pixel aus den Aufnahmen bei seiner Tiefe. Farben und
weiche Tonwerte bleiben genau so, wie die Aufnahmen sie haben, und die Tiefenkarte lässt sich exportieren oder in ein
3D-Relief verwandeln.

Wo keine Aufnahme heraussticht, etwa bei einem unscharfen Hintergrund oder einer glatten Fläche, ist die schärfste
Aufnahme geraten, und dort dem Rauschen zu folgen, erzeugt Flecken. Die **Kontrastschwelle**, nach der der Reiter vor
dem Stapeln fragt, markiert diese Bereiche, deren Tiefe dann aus den verlässlichen Pixeln ringsum aufgefüllt wird:
Erhöhen Sie sie, bis Rauschen und glatter Hintergrund in ihrem Bild schwarz werden, während das Detail des Motivs
sichtbar bleibt. Wo die Tiefe aufgefüllt wurde, wird jedes Pixel aus einigen Aufnahmen um seine Tiefe gemischt statt
aus der einen oder den zwei dort, was ihr Rauschen und die schwachen Ringe herausmittelt, die Aufnahmen mit leicht
unterschiedlicher Helligkeit in einem glatten Hintergrund hinterlassen würden.

**Radius** (wie breit die Fläche ist, über die Schärfe gemessen wird) und **Glättung** (wie allmählich es von einer
Aufnahme zur nächsten übergeht) wägen feines Detail gegen Nähte und Rauschen ab. [Der Reiter Stapeln](stack-tab.md)
erklärt beide.

## Gewichteter Mittelwert {#weighted-average}

Der gewichtete Mittelwert mischt an jedem Pixel alle Aufnahmen, jede danach gewichtet, wie scharf sie dort ist. Er ist
die schnellste Methode und erzeugt selbst keine Halos, aber unscharfe Aufnahmen tragen immer etwas bei, was das
Ergebnis weicher macht und Schleier um die Kanten eines Motivs hinterlässt. **Stärke** legt fest, wie stark die
schärfste Aufnahme gewinnt.

## Wavelet {#wavelet}

Auch die Wavelet-Methode zerlegt jede Aufnahme in Detailschichten und behält in jeder Schicht und an jeder Stelle das
Detail der Aufnahme, die dort am meisten davon hat. Ihre feinsten Schichten werden nicht verkleinert wie die der
Pyramide, sodass sich das verglichene Detail nicht ändert, wenn sich das Bild um ein Pixel verschiebt, und sie
entscheidet für das waagerechte, senkrechte und diagonale Detail einer Schicht auf einmal. Sie liest die Aufnahmen
zweimal: einmal, um zu entscheiden, welche Aufnahme jede Stelle auf jeder Schicht nimmt, wobei vereinzelte
Entscheidungen durch die Wahl ringsum ersetzt werden, und einmal, um das Ergebnis aufzubauen.

Die Aufnahme mit dem meisten feinen Detail zu wählen, wählt dort, wo es kein Detail gibt, auch die verrauschteste;
deshalb vergleicht die Methode das Detail jeder Aufnahme mit ihrem Rauschen (der **Rauschgrenze**) bei der Helligkeit
der Aufnahme: An einer dunklen Stelle, die nur die scharfe Aufnahme dunkel zeigt, gewinnt das Rauschen der helleren
Aufnahmen nicht. Wo das feinste Detail einer Aufnahme nicht stärker als ihr Rauschen ist, werden die Aufnahmen dort
gleichmäßig gemischt. Bei vier echten Stapeln aus Kamera-JPEGs behielt sie auf den Motiven 2 bis 4,5 % mehr feines
Detail als die Pyramide, und ihre flachen Bereiche reichten von 14 % weniger bis 7 % mehr Rauschen. Sie stapelt nur
auf der CPU, auch wenn FloraStack die GPU verwendet, und brauchte auf der CPU das 3,1- bis 3,5-Fache der Zeit der
Pyramide, bei etwa doppeltem Speicher (3,5 GB für Aufnahmen mit 20 Megapixeln). Ihre Vorschauen in einem Viertel der
Größe sind schnell genug, um einer Einstellung zu folgen.

Ihre Einstellungen, unter **Erweitert**: **Kornglättung**, **Bereichsgrenze**, **Tonwerte** und **Stufen** wirken wie
die der Pyramide; **Rauschgrenze**, **Fenster**, **Grobe Tonwerte**, **Filter** und **Konsistenzfilter** sind ihre
eigenen, und [der Reiter Stapeln](stack-tab.md#noise-floor) erklärt sie. Die Vorgaben passen zu den meisten Stapeln.

## Vorschauen und Ergebnisse {#previews-and-outputs}

Jede Methode kann in wenigen Sekunden eine Vorschau in einem Viertel der Größe erstellen, und jeder vollständige
Stapel bleibt als Ergebnis mit den Einstellungen erhalten, mit denen er entstand; eine andere Methode oder Einstellung
auszuprobieren, kostet also nie ein Ergebnis. Für sehr tiefe Stapel aus Hunderten Aufnahmen stapelt das
[Stapeln in Teilstapeln](slabbing.md) zuerst Gruppen von Aufnahmen und dann die Gruppen.
