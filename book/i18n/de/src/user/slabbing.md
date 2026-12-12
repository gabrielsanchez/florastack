<!-- source: a1dd6b6e37aa -->
# Tiefe Stapel in Teilstapeln {#slabbing-deep-stacks}

Ein Stapel aus Hunderten Aufnahmen, von einem Mikroskop oder einer Schiene bei starker Vergrößerung, lässt sich in
zwei Stufen stapeln: zuerst in *Teilstapeln* aufeinanderfolgender Aufnahmen, jeder Teilstapel zu einem eigenen Bild,
dann die Teilstapel zum Ergebnis. Jeder Teilstapel deckt eine Schicht der Tiefe des Motivs ab, scharf, wo seine
Aufnahmen es sind, und die letzte Stufe fügt einige Dutzend Teilstapel statt Hunderter Aufnahmen zusammen.

Warum in Teilstapeln:

- **Sauberere tiefe Stapel.** Jede Aufnahme, die eine Methode liest, trägt etwas von ihrem Rauschen und ihrer
  Unschärfe zu den Entscheidungen bei. Zuerst Teilstapel zu stapeln, hält das lokal: Die Unschärfe eines Teilstapels
  stammt nur aus Aufnahmen, die im Fokus nahe bei ihm liegen.
- **Schnellere zweite Versuche.** Jeder Teilstapel wird ein Ergebnis des Projekts, aufbewahrt mit dem, woraus er
  entstand. Stapeln Sie mit anderen Endeinstellungen erneut, etwa einer anderen Kontrastschwelle, werden nur die
  Teilstapel gelesen, nicht die Aufnahmen.
- **Bessere Quellen zum Retuschieren.** Ein Teilstapel ist über eine ganze Schicht des Motivs scharf, was ihn zu einer
  besseren Quelle zum [Retuschieren](retouching.md) macht als jede einzelne von Hunderten Aufnahmen.

Bei Stapeln aus einigen Dutzend Aufnahmen bringen Teilstapel wenig: Stapeln Sie sie direkt.

## Teilstapel und Überlappung {#slabs-and-overlap}

Die Aufnahmen werden in der Reihenfolge, in der sie gestapelt werden, in Teilstapel aus **Teilstapelgröße**
aufeinanderfolgenden Aufnahmen aufgeteilt, wobei benachbarte Teilstapel mindestens **Überlappung** Aufnahmen teilen,
damit zwischen zwei Teilstapeln nichts verloren geht. Standardmäßig enthält ein Teilstapel die aufgerundete
Quadratwurzel der Zahl der Aufnahmen, und Nachbarn teilen ein Fünftel eines Teilstapels: 200 Aufnahmen ergeben
Teilstapel aus 15 Aufnahmen, die sich 3 teilen. Jeder Teilstapel wird mit der **Teilstapel-Methode** gestapelt und die
Teilstapel mit der **Endmethode**, standardmäßig beide Male mit der Pyramide, jeweils mit den Stapeleinstellungen des
Projekts, sofern Sie keine anderen angeben.

Teilstapel werden als 16-Bit-Gleitkommadateien aufbewahrt, die das enthalten, was die letzte Stufe von ihnen braucht
(jeden Wert auf etwa drei signifikante Stellen und die Werte jenseits von Weiß), auf etwa 2,5-mal weniger Platz als
32-Bit-Gleitkommadateien: Die 22 Teilstapel eines Stapels aus 300 Aufnahmen mit 24 Megapixeln belegen 2 bis 3 GB. Wo
nicht alle Aufnahmen das Bild abdecken (weiter Bildausschnitt), blendet jeder Teilstapel an seinem Rand aus, wie seine
Aufnahmen es tun, sodass die letzte Stufe ohne Naht darüber hinweg mischt.

Die Pyramide ergibt die sauberste letzte Stufe. Eine Tiefenkarte aus Teilstapeln kann glatte Bereiche aus unscharfen
Teilstapeln dahinter auffüllen und dunkle Punkte entlang von Kanten hinterlassen; nehmen Sie daher lieber die Pyramide
als Endmethode, oder retuschieren Sie diese Stellen aus einem Teilstapel.

## In der Desktop-App {#in-the-desktop-app}

Das Stapeln in Teilstapeln hat noch keine eigene Schaltfläche: Führen Sie es aus der Befehlspalette aus. Richten Sie
die Aufnahmen aus, drücken Sie Strg+K (⌘K unter macOS), tippen Sie „slabs“ und wählen Sie **In Teilstapeln stapeln**.
Seine Parameter öffnen sich als Formular; entfernen Sie alle Häkchen für die Vorgaben, oder setzen Sie das Häkchen bei
**Als JSON bearbeiten** und schreiben Sie sie, zum Beispiel:

```json
{ "slabSize": 12, "overlap": 3, "slabs": { "method": "pyramid" }, "final": { "method": "pyramid", "grit": 0.75 } }
```

Jeder Teilstapel erscheint in der Ergebnisliste („Pyramid slab 3 of 15“), gefolgt vom Endergebnis („Slabbed
pyramid“), alle als ein Rückgängig-Schritt hinzugefügt.

## Auf der Kommandozeile {#from-the-command-line}

`--slab SIZE:OVERLAP` stapelt in Teilstapeln mit der gewählten Methode, für beide Stufen:

```sh
florastack-cli stack photos --slab 15:3 --method pyramid --out result.tif
```

Für unterschiedliche Methoden der Teilstapel und der letzten Stufe führen Sie den Engine-Befehl auf einem Projekt aus:

```sh
florastack-cli run Specimen.florastack --cmd stack.slabbed --params '{"slabs":{"method":"pyramid"},"final":{"method":"depth-map","threshold":"percentile","percentile":40}}'
```

[`stack.slabbed`](../reference/commands.md#stackslabbed) (auf Englisch) führt jeden Parameter auf.
