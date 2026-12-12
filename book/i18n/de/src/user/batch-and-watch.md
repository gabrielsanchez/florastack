<!-- source: b62c35c094b4 -->
# Serienverarbeitung und überwachte Ordner {#batch-and-watch-folders}

Zwei Wege, zu stapeln, ohne am Reiter Stapeln zu sitzen: Eine **Serienverarbeitung** stapelt jeden Stapel in einem
Ordner, einen nach dem anderen, und ein **überwachter Ordner** stapelt einen Stapel, während er fotografiert wird, mit
jedem Foto, das ankommt. Beide nehmen ihre Einstellungen aus einer [Vorgabe](export.md#presets), und beide gibt es in
der Desktop-App (die Reiter **Serienverarbeitung** und **Fotografieren**) und im Kommandozeilenwerkzeug (`batch` und
`watch`).

## Mehrere Stapel in einem Ordner {#several-stacks-in-one-folder}

Ein Tag Fotografieren hinterlässt oft mehrere Stapel in einem Ordner. **Datei > Stapel aus einem Ordner
importieren…** findet, wo ein Stapel endet und der nächste beginnt, und listet sie auf; wählen Sie einen, um seine
Aufnahmen hinzuzufügen. Es achtet darauf, was sich zwischen aufeinanderfolgenden Dateien ändert: eine Lücke in der
Aufnahmezeit, eine andere Szene, ein Sprung im Bildausschnitt oder im Abbildungsmaßstab. `project.findStacks` tut
dasselbe als Engine-Befehl.

## Serienverarbeitung {#batch}

Der Reiter **Serienverarbeitung** nimmt einen Ordner mit Stapeln, einen Ergebnisordner und eine Vorgabe, und
**Serienverarbeitung starten** stapelt jeden davon:

- **Ein Ordner mit Stapelordnern**: Jeder direkte Unterordner ist ein Stapel.
- **Ein Ordner mit Aufnahmen**: Er wird wie oben in Stapel aufgeteilt.

Jeder Stapel wird zu einem benannten Projekt und einer Ergebnisdatei im Ergebnisordner, wie es die
Ausgabeeinstellungen der Vorgabe sagen (ein 16-Bit-TIFF, sofern sie nichts anderes sagen, mit den Karten und
ausgerichteten Aufnahmen, die sie verlangen). Die Methode ist die des Reiters Stapeln. `summary.csv` im Ergebnisordner
hält jeden Stapel fest: seine Zahl an Aufnahmen, Methode, Verarbeitungszeit, Ausrichtungswarnungen (darunter bewegte
oder unscharfe Aufnahmen), Projekt, Ergebnis und jeden Fehler. Ein Stapel, der scheitert, wird festgehalten, und die
Serienverarbeitung läuft weiter.

Auf der Kommandozeile:

```sh
florastack-cli batch --in stacks --out results --preset builtin:insect-macro --method depthmap
```

Der Ergebnisordner muss außerhalb der Eingabe liegen und neu sein: Vorhandene Dateien und eine vorhandene
`summary.csv` werden abgelehnt, und dort erscheint nichts, bis die Serienverarbeitung es veröffentlicht, sodass eine
abgebrochene Serienverarbeitung nichts halb Geschriebenes hinterlässt. `--template` benennt die Ergebnisdateien
(Standard `{stack}-{method}-{range}.tif`): `{stack}` ist der Name des Stapels, `{method}` die Methode, `{first}` und
`{last}` die Dateinamen der ersten und letzten Aufnahme, `{range}` beide zusammen, `{date}` das Verarbeitungsdatum
(`YYYY-MM-DD`, UTC) und `{params}` die Einstellungen der Methode. Der Befehl endet mit Code 1, wenn ein Stapel
gescheitert ist.

### Eine unterbrochene Serienverarbeitung {#an-interrupted-batch}

Bis zur Veröffentlichung arbeitet eine Serienverarbeitung in einem Ordner `.queue` im Ergebnisordner und hält dort
jeden fertigen Stapel fest. Wird sie unterbrochen (der Rechner ist abgestürzt oder ohne Strom, der Prozess wurde
beendet, oder ein Fehler hat sie gestoppt), starten Sie sie erneut mit derselben Eingabe, demselben Ergebnisordner,
derselben Vorgabe, Methode und Namensvorlage: Sie macht beim ersten Stapel weiter, den sie nicht fertig hatte, und
`resumed` in ihrem Ergebnis sagt, wie viele sie behalten hat. Mit anderen Einstellungen gestartet, lehnt sie ab und
sagt, warum; `--restart` (`restart` bei `batch.run`) verwirft die Arbeit der unterbrochenen Serienverarbeitung und
beginnt neu. Eine Serienverarbeitung abzubrechen, verwirft ihre Arbeit, wie gewünscht.

## Überwachter Ordner {#watch-folder}

Ein überwachter Ordner stapelt einen Stapel, während er fotografiert wird: Jedes Foto, das im Ordner ankommt, wird
gelesen, an den vorigen ausgerichtet und in eine laufende Vorschau gestapelt, und wenn eine Weile kein neues Foto
kommt, wird der Stapel in voller Qualität fertiggestellt und gespeichert. So stapelt man beim Tethering, auf jeder
Plattform; [Fotografieren](capture.md) zeigt, wie man die Tethering-Software der Kamera auf den Ordner richtet.

Wählen Sie im Reiter **Fotografieren** den überwachten Ordner, einen separaten Ergebnisordner und eine Vorgabe, dann
**Ordner überwachen und stapeln**. Auf der Kommandozeile:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Wie es entscheidet, dass ein Foto angekommen ist:

- Eine Datei muss Größe und Änderungszeit während des **Beruhigungs**intervalls (`--settle-ms`, standardmäßig eine
  Sekunde) behalten, sich dekodieren lassen und unverändert bleiben, während sie gelesen wird. Eine Datei, die noch
  geschrieben wird, wird später erneut versucht. Temporäre Namen werden übergangen, bis die Datei mit einer
  Bild-Endung umbenannt wird.
- Die Überwachung wacht bei den Dateiereignissen des Systems auf und prüft den Ordner auch regelmäßig, sodass auch
  Netzfreigaben und Ordner ohne Ereignisse funktionieren. Sie überwacht die Dateien des Ordners selbst, keine
  Unterordner, und schließt die Fotos ein, die schon dort liegen.
- Die Aufnahme wartet auf ihr erstes Foto und endet, sobald während der **Leerlauf**zeit (`--idle`, standardmäßig 5
  Sekunden) kein neues oder geändertes Foto mehr angekommen ist, gezählt ab dem Moment, in dem die Vorschau des
  neuesten Fotos fertig ist, wie lange sie auch gedauert hat: Stellen Sie sie länger ein als die Zeit zwischen den
  Fotos, Belichtung und Übertragung eingeschlossen. Ein Foto, das nach dem Lesen ersetzt wurde, stoppt die Aufnahme
  mit einem Fehler.

Eine Vorgabe mit ausgeschalteter Ausrichtung (`[align]` `enabled = false`, oder `--no-align` für
`florastack-cli stack`) stapelt Serien und Aufnahmen wie aufgenommen: Bei jeder Aufnahme wird nur geprüft, ob sie die
Größe des Stapels hat ([Ohne Ausrichtung](stack-tab.md#skipping-alignment)).

Am Ende werden die Aufnahmen als Ganzes erneut ausgerichtet, und das Projekt, das gestapelte TIFF, eine Vorschau,
`summary.csv` und `captures.json` (welche Aufnahmen jede Aufnahmesitzung genommen hat) werden im Ergebnisordner
gespeichert (standardmäßig ein Ordner neben dem überwachten, namens `<folder>-stacked`). Mit `--json-progress` trägt
das Ereignis jeder Aktualisierung Pfad und Aufnahmezahl der laufenden Vorschau (`job.preview.path`,
`job.preview.frames`), damit andere Programme sie zeigen können.

### Mehrere Stapel in einer Sitzung {#several-stacks-in-one-session}

Jede Überwachung erstellt einen Stapel. Um Stapel um Stapel in denselben Ordner zu fotografieren, lassen Sie die
Überwachung scharf:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --captures 0
```

`--captures N` erstellt N Stapel nacheinander, jeden gestartet vom nächsten Foto, nachdem der vorige fertig ist; `0`
überwacht weiter, bis der Prozess gestoppt wird (Strg+C), was den laufenden Stapel für die nächste Überwachung zum
Fortsetzen zurücklässt (unten). Jeder Stapel lässt die Fotos der vorigen aus, wird nach ihnen nummeriert
(`capture-capture`, `capture-capture-2`, …) und fügt seine Zeile zu `summary.csv` hinzu. `--append` hängt eine neue
Überwachung auf dieselbe Weise an die Stapel an, die schon in einem Ergebnisordner liegen (`append` bei `watch.run`).

### Eine unterbrochene Aufnahme {#an-interrupted-capture}

Eine Aufnahme hält jedes Foto, das sie nimmt, im Ordner `.queue` des Ergebnisordners fest. Wird sie unterbrochen (ein
Absturz, ein Stromausfall, ein gestoppter Prozess), starten Sie die Überwachung erneut mit denselben Ordnern, derselben
Vorgabe, Methode und Namensvorlage: Sie öffnet die Aufnahme dort, wo sie war, mit den Fotos, für die sie schon eine
Vorschau hatte, nimmt die seither angekommenen und endet, sobald die Leerlaufzeit verstrichen ist. Ein seitdem
geändertes oder entferntes Foto stoppt sie mit einem Fehler; `--restart` beginnt die Aufnahme stattdessen neu. Eine
Überwachung im Reiter Fotografieren zu stoppen, was sie abbricht, verwirft die laufende Aufnahme.
