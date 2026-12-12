<!-- source: db2d49f6cf55 -->
# Das Bild anpassen {#adjusting-the-image}

Ist ein Ergebnis gestapelt und retuschiert, stellt der Reiter Anpassen es fertig: Er dreht, spiegelt, begradigt und
beschneidet das Bild und stellt Tonwerte, Farbe und Detail für das ganze Bild ein, und ebenso innerhalb von Masken,
Bereichen wie dem Motiv, das ein KI-Modell nach einem Klick umreißt, dem Hintergrund, einem Teil des Motivs in einer
bestimmten Tiefe, einem Verlauf, einer Ellipse oder Pinselstrichen. Anpassungen sind zerstörungsfrei: Es sind
Einstellungen, die mit dem Ergebnis im Projekt aufbewahrt werden, das Ergebnis selbst ändert sich nie, und jede
Änderung ist ein Rückgängig-Schritt. Exporte schreiben das Ergebnis mit seinen Anpassungen, nach seinen
Retuschestrichen und vor seinen Anmerkungen.

## Eine erste Anpassung {#a-first-adjustment}

1. **Das Ergebnis öffnen.** Öffnen Sie den Reiter **Anpassen**: Er öffnet das in der Ergebnisliste ausgewählte
   Ergebnis oder das neueste und zeigt es mit seinen Anpassungen. **Ergebnis** wählt ein anderes.
2. **Das ganze Bild einstellen.** Die Regler unter **Licht**, **Farbe** und **Details** stellen das ganze Bild ein.
   Die Ansicht folgt beim Ziehen, mit einer schnellen Vorschau, während sich der Regler bewegt, und einer vollständigen
   beim Loslassen. Das ganze Ziehen eines Reglers ist ein Rückgängig-Schritt. Um genauer hinzusehen, zoomen Sie mit
   dem Mausrad (oder mit zwei Fingern) und verschieben mit der mittleren oder rechten Taste (oder Leertaste und linker
   Taste), wie im Reiter Retusche; ein Doppelklick passt das Ergebnis wieder in die Ansicht ein. Gezoomt wird nur der
   sichtbare Teil berechnet, in der Größe des Zooms, sodass Schärfen und Rauschreduzierung so erscheinen, wie sie
   geschrieben werden.
3. **Eine Maske hinzufügen.** **Maske hinzufügen** fügt eine Maske aus einer Form (unten) hinzu und wählt sie aus. Das
   Bedienfeld zeigt dann die Maske: ihre Formen, deren Einstellungen und ihre eigenen Regler unter **Anpassungen der
   Maske**, die nur dort wirken, wo die Maske auswählt. **Maske zeigen** färbt den Bereich der ausgewählten Maske rot.
4. **Vergleichen.** **Vorher** zeigt das Ergebnis, wie es gestapelt wurde, ohne seine Anpassungen und seinen
   Zuschnitt.
5. **Rückgängig.** Strg+Z (⌘Z unter macOS) macht die letzte Änderung rückgängig: das Ziehen eines Reglers, eine
   hinzugefügte oder entfernte Maske, einen verschobenen Anfasser oder einen Pinselstrich. **Alles zurücksetzen**
   entfernt alle Anpassungen und Masken des Ergebnisses, Zuschnitt und Drehung eingeschlossen, in einem Schritt.

## Zuschneiden und drehen {#crop-and-rotate}

**Zuschneiden und drehen**, oben im Bedienfeld, ändert, welcher Teil des Ergebnisses erhalten bleibt und wie herum er
steht. Wie jede Anpassung ändert es kein Pixel des Ergebnisses selbst: Ein Zuschnitt lässt sich jederzeit wieder
erweitern.

- **Nach links drehen** und **Nach rechts drehen** drehen das Bild um eine Vierteldrehung, und **Horizontal spiegeln**
  und **Vertikal spiegeln** vertauschen seine Seiten. Sie kopieren die Pixel, wie sie sind; es geht also nichts
  verloren, wie oft Sie sie auch verwenden, und ein Zuschnitt dreht sich mit dem Bild.
- **Begradigen** dreht das Bild um bis zu 45° in beide Richtungen, im Uhrzeigersinn bei höheren Werten. Das Bild
  behält den größten Teil ohne leere Ecken. Dabei wird das Bild einmal neu abgetastet, wie oft Sie den Winkel auch
  ändern.
- **Zuschneiden** zeigt das ganze Bild mit einem Rahmen darauf. Ziehen Sie Ecken und Seiten des Rahmens, um seine
  Größe festzulegen, oder sein Inneres, um ihn zu verschieben; was er auslässt, wird abgedunkelt, und die Linien
  markieren seine Drittel. **Seitenverhältnis** behält die Form des Rahmens: **Original**, **1 : 1**, **5 : 4**,
  **4 : 3**, **3 : 2** oder **16 : 9** (hochkant, wenn der Zuschnitt höher als breit ist), oder **Frei**. **Fertig**,
  Eingabe oder Esc zeigt das beschnittene Bild, und **Zuschnitt zurücksetzen** behält wieder das ganze Bild, nicht
  begradigt.

Masken bleiben auf dem, was sie auswählen: Malen, eine Farbe aufnehmen und Anfasser ziehen wirken auf das Bild, wie Sie
es sehen, gedreht und beschnitten oder nicht.

Exporte werden so geschrieben, wie der Reiter das Ergebnis zeigt, und was daneben geschrieben wird, wird ebenso
gedreht und beschnitten, damit alles deckungsgleich bleibt: Tiefen-, Konfidenz- und Beitragskarten, ausgerichtete
Aufnahmen, 3D-Reliefs und Stereopaare. Karten behalten ihre gemessenen Werte, auch begradigt. Ein Maßstabsbalken
behält seine Kalibrierung und wandert in eine Ecke des beschnittenen Bildes. Der Reiter Retusche zeigt das ganze
Ergebnis, wie es gestapelt wurde.

## Die Regler {#the-sliders}

| Gruppe | Regler | Was er tut |
|---|---|---|
| Licht | **Belichtung** | Helligkeit in Blendenstufen: +1 ist doppelt so hell. |
| | **Kontrast** | Spreizt die Tonwerte um das mittlere Grau auseinander oder rückt sie zusammen. |
| | **Lichter**, **Tiefen** | Die Helligkeit der hellen und der dunklen Tonwerte: niedrigere Lichter holen Detail darin zurück, höhere Tiefen hellen sie auf. |
| | **Weiß**, **Schwarz** | Der Weiß- und der Schwarzpunkt. |
| Farbe | **Temperatur**, **Tönung** | Weißabgleich, ausgehend vom gestapelten Ergebnis: wärmer oder kühler, Magenta oder Grün. |
| | **Dynamik** | Sättigung, die bereits gesättigte Farben schont. Nur für das ganze Bild. |
| | **Sättigung** | Alle Farben gleich; das Minimum ist Schwarzweiß. |
| Details | **Struktur** | Kontrast des feinen Details und der Oberflächenstruktur. |
| | **Klarheit** | Kontrast des mittelgroßen Details: Biss oder Weichheit. |
| | **Dunst entfernen** | Entfernt Dunst oder fügt ihn hinzu. |
| | **Schärfen** | Mit seinem **Radius**, **Details** und **Maskieren**, das es auf Kanten beschränkt. |
| | **Rauschreduzierung** | Luminanzrauschen, mit seinem **Details**; und **Farbrauschen**. |

Die eigenen Regler einer Maske sind dieselben, ohne Dynamik, mit **Schärfe** und **Rauschen** für das Detail und mit
einer **Stärke**, wie kräftig die Maske sie anwendet.

## Masken und ihre Formen {#masks-and-their-shapes}

Eine Maske besteht aus einer oder mehreren Formen. Der Bereich der ersten ist der der Maske; **Form hinzufügen** fügt
eine weitere hinzu, die zu ihr addiert, von ihr abgezogen oder mit ihr geschnitten wird (**Hinzufügen**,
**Abziehen**, **Schnittmenge**). **Umkehren** wählt aus, was eine Form oder die ganze Maske auslässt. **Kanten
verbessern** lässt die Kanten der Maske denen des Bildes folgen, was eine Motiv- oder gepinselte Maske am meisten
braucht.

- **Motiv (KI)** und **Hintergrund (KI)**: Klicken Sie im Bild auf das Motiv, und das KI-Modell (SAM 3 von Meta)
  umreißt es; klicken Sie erneut, um einen Teil hinzuzufügen, den es übersehen hat, und mit Alt-Klick, um einen
  auszulassen, den es genommen hat. Der Hintergrund ist dieselbe Auswahl, umgekehrt. Die Auswahl wird mit der Maske
  aufbewahrt, sodass Vorschauen und Exporte das Modell nie wieder brauchen. Es braucht das Modell (unten); die erste
  Auswahl auf einem Ergebnis lädt das Modell und liest das Bild, was auf einem Rechner ohne unterstützte GPU eine
  Minute dauern kann, und jede weitere dauert etwa eine Sekunde.
- **Beschrieben (KI)**: Tippen Sie ein, was ausgewählt werden soll, eine kurze Nominalphrase wie *insect*, *flower*
  oder *the red berries* (auf Englisch), und das Modell wählt alles aus, was sie benennt.
- **Scharfe Bereiche** und **Weiche Bereiche**: wo der Stapel feines Detail hat und wo nicht, ohne Modell gefunden.
  Ein Fokusstapel vereint alles, was seine Aufnahmen scharf hatten, in einem scharfen Bild und lässt den Rest so weich,
  wie die Aufnahmen ihn sahen; deshalb trennen diese ein Motiv gut von einem unscharfen Hintergrund. Sie schaffen es
  nicht, wenn das Motiv auf einer Fläche steht, die ebenfalls scharf war, einem strukturierten Boden oder einem Blatt,
  die sie einbeziehen; und sie lassen einen glatten Teil des Motivs aus, der breiter als etwa ein Hundertstel des
  Bildes ist, einen glänzenden Panzer oder die klare Membran eines Flügels, der kein feines Detail zum Finden hat.
  Nehmen Sie dort Motiv (KI).
- **Tiefenbereich**: der Teil der scharfen Bereiche, der in einem Bereich der Aufnahmen des Stapels scharf ist,
  **Von** 0, der ersten Aufnahme, **Bis** 1, der letzten (der nächsten und der fernsten oder umgekehrt, je nachdem, wie
  der Stapel aufgenommen wurde), ausblendend über die **Weiche Kante**. Er braucht die Tiefenkarte des Stapels: Ein
  Tiefenkarten-Ergebnis hat seine eigene; bei den anderen Methoden misst **Tiefe kartieren** einmal den Fokus der
  Aufnahmen, in einem Viertel ihrer Größe, und bewahrt die Karte beim Ergebnis auf (das Hinzufügen eines
  Tiefenbereichs erledigt das für Sie). Die Masken eines Ergebnisses können höchstens fünf verschiedene Tiefenbereiche
  auswählen.
- **Linearer Verlauf**: volle Wirkung vor seinem ersten Anfasser, ausblendend bis zu keiner am zweiten; ziehen Sie die
  Anfasser auf dem Bild.
- **Radialer Verlauf**: eine Ellipse, mit Anfassern für ihren Mittelpunkt und ihre beiden Radien, und ihrer **Weiche
  Kante** und ihrem **Winkel**.
- **Pinsel**: Ziehen Sie auf dem Bild, um zu malen, mit **Größe**, **Weiche Kante** und **Fluss** des Pinsels;
  **Löschen** nimmt weg, was frühere Striche gemalt haben. Jeder Strich ist ein Rückgängig-Schritt.
- **Luminanzbereich**: die Tonwerte von **Dunkelster** bis **Hellster**, in Blendenstufen: 0 liegt acht Stufen unter
  Weiß, 1 ist Weiß (bei 1 auch alles Hellere).
- **Farbbereich**: die Farben nahe den aufgenommenen: **Farbe aufnehmen**, dann ins Bild klicken; bis zu 16 Proben,
  mit einer **Toleranz**.
- **Ganzes Bild**: alles, für Anpassungen, die nach anderen Masken kommen sollen.

## Das KI-Modell installieren {#installing-the-ai-model}

FloraStack enthält das KI-Modell nicht und kann es nicht für Sie herunterladen: Sein Hersteller, Meta, verlangt von
jeder Person, seine Lizenz (die [SAM License](https://github.com/facebookresearch/sam3/blob/main/LICENSE), keine
Open-Source-Lizenz) auf Hugging Face anzunehmen, bevor sie es herunterlädt. Einmalig:

1. Öffnen Sie [facebook/sam3 auf Hugging Face](https://huggingface.co/facebook/sam3), melden Sie sich an und nehmen
   Sie die Lizenz an.
2. Laden Sie über den Reiter **Files** `model.safetensors` (3,4 GB), `vocab.json` und `merges.txt` in einen Ordner
   herunter.
3. Fügen Sie im Reiter Anpassen eine Maske Motiv (KI) hinzu und drücken Sie **Ordner des Modells wählen…**. FloraStack
   prüft die Dateien (dass die Gewichte die offiziellen sind, was bei 3,4 GB einen Moment dauert) und merkt sich den
   Ordner; die Dateien bleiben, wo sie sind.

Das Modell belegt etwa 3,5 GB Speicher, solange ein Ergebnis zum Anpassen geöffnet ist, und gibt ihn frei, wenn Sie
das Projekt schließen. Auf einem Mac läuft es auf der GPU, sonst auf der CPU. KI-Auswahlen sind in der
Browser-Version nicht verfügbar, auf dem Desktop erstellte Auswahlen werden dort aber gezeigt.

## Skripte {#scripting}

Jede Änderung läuft über die `adjust.*`-Befehle der Engine (die [Befehlsreferenz](../reference/commands.md), auf
Englisch), sodass Skripte, der Steuerkanal und MCP-Clients Ergebnisse so anpassen wie der Reiter: `adjust.set` nimmt
alle Einstellungen auf einmal, `adjust.rotate`, `adjust.mirror` und `adjust.crop` drehen und beschneiden,
`adjust.addMask`, `adjust.setMask`, `adjust.removeMask`, `adjust.moveMask` und `adjust.stroke` ändern Masken,
`adjust.select` und `adjust.describe` erstellen KI-Auswahlen (`adjust.setModel` nennt den Ordner des Modells), und
`output.save` oder `export.run` schreiben das Ergebnis. Die Anpassungen gehören zur Reproduzierbarkeitsdatei eines
Exports, sodass `export.reproduce` dieselbe Datei erneut schreibt.
