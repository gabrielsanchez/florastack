<!-- source: 317bebeba0c5 -->
# Ihr erster Stapel in fünf Minuten {#your-first-stack-in-five-minutes}

Sie brauchen einen Stapel: eine Reihe von Fotos eines Motivs, jedes etwas weiter entfernt fokussiert als das vorige,
vom nächsten Punkt, der scharf sein soll, bis zum fernsten. Die Fokusreihe einer Kamera erzeugt einen, ebenso eine
Fokussierschiene, und ebenso ein Stativ, wenn Sie zwischen den Aufnahmen den Fokusring ein wenig drehen.
[Aufnahmen für Fokus-Stacking](shooting.md) erklärt, wie ein guter entsteht; für einen ersten Versuch tun es beliebige
5 bis 30 Fotos eines kleinen Motivs. RAW-Dateien, DNG, TIFF, JPEG, PNG, WebP und OpenEXR funktionieren alle.

Dieses Kapitel gibt es auch als [Fünf-Minuten-Video](https://www.youtube.com/watch?v=RiN_XMd93IQ "Ihr erster Stapel in fünf Minuten")
(auf Englisch), das eine Grille von Anfang bis Ende stapelt.

## 1. Aufnahmen hinzufügen {#1-add-the-frames}

Starten Sie FloraStack und ziehen Sie die Fotos oder den Ordner, der sie enthält, auf sein Fenster, oder kopieren Sie
sie im Explorer oder Finder und fügen Sie sie mit Strg+V (Cmd+V auf dem Mac) ins Fenster ein. (Oder **Datei >
Aufnahmen hinzufügen…**.) Sie werden zu den Aufnahmen eines neuen, vorläufigen Projekts und erscheinen links in der
Aufnahmeliste, in der Reihenfolge ihrer Dateinamen; der Betrachter in der Mitte zeigt die ausgewählte.

Die Reihenfolge zählt: Aufnahmen werden von einem Ende des Fokusbereichs zum anderen gestapelt, und die Dateinamen
einer Kamera oder einer Schiene sind schon in dieser Reihenfolge. Wenn Ihre es nicht sind, siehe
[Stapel in falscher Reihenfolge](troubleshooting.md#out-of-order-stacks).

## 2. Ausrichten {#2-align}

Drücken Sie **Ausrichten** im Reiter Stapeln rechts (oder **Stapel > Aufnahmen ausrichten**, oder Strg+L; ⌘L unter
macOS). Die Ausrichtung misst, wie sich jede Aufnahme gegenüber ihrer Nachbarin verschoben, gedreht und in der Größe
verändert hat, und korrigiert es; Fokussieren ändert den Abbildungsmaßstab eines Objektivs ein wenig, und selbst ein
Stativ bewegt sich. Bei einer Handvoll Aufnahmen dauert es wenige Sekunden.

Jede Aufnahme in der Liste zeigt danach, wie gut sie zu ihrer Nachbarin passte, von 0 bis 1. Ein guter Stapel liegt
überall über 0.9. Aufnahmen, die als **unscharf** (die verschwommenen an den Enden), **bewegt** oder **niedrige
Übereinstimmung** markiert sind, verdienen einen Blick; entfernen Sie das Häkchen einer Aufnahme, um sie auszulassen,
und richten Sie erneut aus.

Aufnahmen, die schon ausgerichtet sind, durch eine andere Software oder weil sich beim Fotografieren nichts bewegt
hat, können diesen Schritt überspringen: Entfernen Sie das Häkchen bei **Aufnahmen ausrichten**, und sie werden wie
aufgenommen gestapelt ([Ohne Ausrichtung](stack-tab.md#skipping-alignment)).

## 3. Stapeln {#3-stack}

Die Methode im Reiter Stapeln ist standardmäßig **Pyramide**, die vielseitigste. Sobald die Aufnahmen ausgerichtet
sind, erscheint im Betrachter eine Vorschau in einem Viertel der Größe: Die erste dauert einige Sekunden, während die
Aufnahmen gelesen werden, und sie entsteht in unter einer Sekunde neu, wann immer Sie eine Einstellung ändern.

Drücken Sie **Aufnahmen stapeln** für das Ergebnis in voller Größe. Es läuft im Hintergrund, mit Fortschritt und
Restzeit in der oberen Leiste; Sie können währenddessen weiter Einstellungen ändern und Vorschauen ansehen. Das
Ergebnis erscheint in der Liste **Ergebnisse** unter den Einstellungen und im Betrachter.

![Der Reiter Stapeln, mit der Aufnahmeliste links und dem Ergebnis im Betrachter](../images/stack.webp)

Zoomen Sie auf 100 % (Strg+1, oder **Ansicht > Zoom auf 100 %**) und sehen Sie sich das feine Detail an. Bilder bis
16.384 Pixel an der längeren Seite zeigen bei 100 % jedes Pixel; größere werden auf diese Größe verkleinert gezeigt.
Wenn Sie Halos an Kanten, verschmierte Haare oder Flecken sehen, erklärt [Eine Methode wählen](methods.md), was jede
Methode gut kann, und **Beide** erstellt ein Pyramiden- und ein Tiefenkarten-Ergebnis zum Vergleichen: Setzen Sie bei
zwei Ergebnissen das Häkchen **Vergleichen**, um sie nebeneinander oder mit einer Trennlinie zu sehen.

## 4. Exportieren {#4-export}

Öffnen Sie den Reiter **Export**, wählen Sie das Ergebnis und drücken Sie **Exportieren…**: Wählen Sie einen Ordner,
und das gestapelte Bild wird dort geschrieben, als 16-Bit-TIFF mit den Metadaten der ersten Aufnahme, sofern Sie die
Exporteinstellungen nicht ändern. TIFF bewahrt alles zum Bearbeiten; JPEG ist zum Teilen.
[Export, Vorgaben und Einstellungen](export.md) erklärt die Möglichkeiten.

![Der Reiter Export](../images/export.webp)

## 5. Das Projekt behalten oder nicht {#5-keep-the-project-or-not}

Das Projekt enthält die Ausrichtung der Aufnahmen, jedes Ergebnis und seine Retusche. Bis Sie ihm einen Namen geben,
ist es vorläufig: **Datei > Speichern unter…** benennt es und legt es in einem Ordner Ihrer Wahl ab, als
`<name>.florastack/`, das **Datei > Projekt öffnen…** wieder öffnet. Vorläufige Projekte, die 30 Tage lang nicht
genutzt wurden, werden beim nächsten Start von FloraStack für den Papierkorb angeboten.

Ein Projekt verweist auf Ihre Fotos dort, wo sie liegen; es enthält keine Kopie davon. Bewahren Sie den
Projektordner bei den Fotos auf, im selben Ordner oder einem benachbarten, dann können Sie beide zusammen verschieben,
auf ein anderes Laufwerk oder einen anderen Rechner: Das Projekt findet seine Aufnahmen über ihre Lage relativ zu sich
selbst. Beim Öffnen eines Projekts sagt FloraStack, welche Aufnahmen fehlen oder sich seit dem Hinzufügen geändert
haben.

## Dasselbe auf der Kommandozeile {#the-same-from-the-command-line}

```sh
florastack-cli stack path/to/photos --out result.tif
```

richtet die Fotos in diesem Ordner aus, stapelt sie mit der Pyramide und schreibt ein 16-Bit-TIFF. Unter Windows
können Sie die Fotos im Explorer auch auf `florastack-cli.exe` ziehen: Es stapelt sie mit den
Standardeinstellungen in `<first photo>-stacked.tif`, neben ihnen. [Das Kommandozeilenwerkzeug](../reference/cli.md)
(auf Englisch) führt jede Option auf.

## Wie es weitergeht {#next}

- **Hilfe > Tastenkürzel** (F1) listet die Tastenkürzel auf, und Strg+K (⌘K unter macOS) öffnet die Befehlspalette,
  die jeden der [Befehle](../reference/commands.md) (auf Englisch) von FloraStack über seinen Namen ausführt. Ein
  Befehl mit Parametern öffnet sie als Formular, ausgefüllt nach einem Beispiel: Setzen Sie bei einer Einstellung ein
  Häkchen, um sie von ihrem Standardwert zu ändern, oder setzen Sie es bei **Als JSON bearbeiten**, um sie stattdessen
  als JSON zu schreiben.
- [Retusche](retouching.md) repariert, was keine Methode allein richtig macht, indem Sie aus den Aufnahmen malen.
- [Das Bild anpassen](adjusting.md) stellt es fertig: Tonwerte, Farbe und Detail, für das ganze Bild und innerhalb von
  Masken wie dem Motiv oder einem Bereich seiner Tiefe.
- [Der Reiter Stapeln](stack-tab.md) erklärt jede Einstellung.
- [Aufnahmen für Fokus-Stacking](shooting.md) macht den nächsten Stapel leichter zu stapeln.
