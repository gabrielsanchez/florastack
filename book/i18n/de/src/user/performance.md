<!-- source: 2ffe55ab6694 -->
# GPU, Speicher und Cache {#gpu-memory-and-the-cache}

## Die GPU {#the-gpu}

FloraStack stapelt auf der Grafikkarte, wenn es eine hat, die dasselbe berechnet wie die CPU, und sonst auf der CPU.
Wenn es zum ersten Mal zu stapeln beginnt, wählt es den besten Adapter (über Vulkan, Metal oder DirectX 12), kompiliert
seine Kernel und führt einen Selbsttest gegen die Ergebnisse der CPU aus; eine Karte, die ihn nicht besteht, bleibt
außen vor. Außer dem Grafiktreiber muss nichts installiert werden. Die Statuszeile unten rechts im Fenster sagt, welches
Gerät stapelt: `GPU:` und den Namen der Karte, oder `CPU`.

Die Ergebnisse der GPU stimmen mit denen der CPU innerhalb kleiner, getesteter Toleranzen überein, nicht Bit für Bit.
Fällt eine GPU mitten in einem Stapel aus, beginnt der Stapel auf der CPU von vorn.

**Datei > Einstellungen > Verarbeitung** wählt:

- **Die GPU, wenn sie ihren Test besteht, sonst die CPU** (die Voreinstellung).
- **Nur die CPU**: wenn sich ein Treiber falsch verhält, oder für Ergebnisse, die auf jedem Rechner gleich sind.
- **Jede GPU, auch Software-Renderer**: Software-Renderer wie Mesas lavapipe und WARP von Windows rechnen richtig,
  aber langsamer als die CPU; für Tests.

**GPU testen** führt den Selbsttest erneut aus, etwa nach einer Treiberaktualisierung. Auf der Befehlszeile tut
`--device auto|cpu|gpu` dasselbe, und `compute.info` sagt, welches Gerät gewählt wurde und warum die CPU stapelt, wenn
sie es tut.

Dieselbe Wahl gilt für die Vorschauen des Reiters Anpassen, die der Renderer von LightCraft auf der Grafikkarte
zeichnet (einer echten: er verwendet nie einen Software-Renderer), sofern nicht die CPU gewählt ist; exportierte
Dateien werden immer auf der CPU gerendert, damit sie auf jedem Rechner gleich sind.

Wie viel schneller die GPU ist, hängt von der Karte und der Methode ab. Auf einer Laptop-RTX-3060 gegen 16 Threads der
CPU dauerten 100 Aufnahmen mit 24 Megapixeln 17 s statt 94 s mit dem gewichteten Mittel, 19 s statt 238 s mit der
Pyramide und 31 s statt 112 s mit der Tiefenkarte. Die Wavelet-Methode hat keine GPU-Version: Sie stapelt unabhängig
von der Einstellung auf der CPU.

## Speicher {#memory}

Das Stapeln liest eine Aufnahme nach der anderen und behält nur die laufenden Summen der Methode, sodass ein Stapel
aus Hunderten von Aufnahmen nicht mehr Speicher braucht als einer aus zehn. Die Summen für eine große Arbeitsfläche
brauchen trotzdem Platz: FloraStack hält sie bis zu einem Budget im Speicher und lagert den Rest darüber hinaus Kachel
für Kachel auf die Festplatte aus. Große Stapel gehen dann nie über den Speicher hinaus; sie werden nur langsamer.

**Datei > Einstellungen > Arbeitsspeicher** legt das Budget fest. Der Vorschlag, ein Viertel des eingebauten
Speichers, lässt den Rest für das System und Ihre anderen Programme. Erhöhen Sie ihn auf einem Rechner, der nur zum
Stapeln dient; verringern Sie ihn, wenn der Computer träge wird, während ein Stapel läuft. Auf der GPU liegen die
Summen im Speicher der Karte, innerhalb eines eigenen Budgets, und wandern darüber hinaus in den Speicher des
Computers.

Die Retusche hält das Ergebnis, sein retuschiertes Ergebnis und bis zu drei Quellen auf dieselbe Weise, in der Hälfte
des Budgets (mindestens 64 MiB), damit sich ein großes Ergebnis auf einem kleinen Rechner retuschieren lässt: Malen
liest nur die Kacheln um den Pinsel.

## Der Cache und temporäre Dateien {#the-cache-and-temporary-files}

- **Temporäre Projekte**, die entstehen, wenn Sie Fotos auf das Fenster ziehen, ohne ein Projekt zu benennen, liegen
  im Datenordner der App (unter Windows in `%LOCALAPPDATA%`). Nach 30 Tagen ohne Nutzung, oder wenn sie zusammen mehr
  als 10 GiB belegen (die am längsten nicht genutzten darüber hinaus, unabhängig von ihrem Alter), bietet FloraStack
  beim Start an, sie in den Papierkorb zu verschieben; die Einstellungen legen ein anderes Alter und eine andere
  Grenze fest, 0 für keine. Das geöffnete und das zuletzt genutzte Projekt bleiben immer.
  `florastack-cli project clean-orphans` tut dasselbe auf der Befehlszeile (`--dry-run` listet sie zuerst auf). Das
  Befehlszeilenwerkzeug hält eigene temporäre Projekte, eines pro `stack`-Lauf, im temporären Ordner des Systems
  innerhalb eines Festplattenbudgets, 10 GiB, sofern `--temporary-budget` nichts anderes sagt: Nach jedem Lauf wandern
  die am längsten nicht genutzten darüber hinaus in den Papierkorb
  ([The command-line tool](../reference/cli.md#stack), auf Englisch).
- **Die Arbeit des Stapelns auf der Festplatte**, die Kacheln über dem Speicherbudget, landet im temporären Ordner des
  Systems und wird entfernt, wenn der Stapel endet. Ein abgestürzter Stapel hinterlässt seinen Ordner: FloraStack
  entfernt solche Ordner beim Start, das Befehlszeilenwerkzeug bei jedem Lauf, und **Aufräumen** in den Einstellungen
  jederzeit.
- **Der Cache eines Projekts**, in dessen Ordnern `cache/` und `previews/`, hält entwickelte Aufnahmen, Vorschauen und
  Ergebnisse, damit nichts zweimal berechnet wird. Er wird beim Schließen des Projekts von dem befreit, was das Projekt
  nicht mehr verwendet. Die für die Retusche verzerrten Aufnahmen, sein größter Teil, werden innerhalb von 4 GiB
  gehalten ([Retusche](retouching.md#what-is-kept)).

**Datei > Einstellungen > Cache** zeigt, wie viel jeder Teil belegt, und kann temporäre Projekte und die Arbeit des
Stapelns in einen anderen Ordner verschieben: Ein schnelles lokales Laufwerk mit reichlich Platz ist am besten. Auf
einem Wechsel- oder Netzlaufwerk hat das System womöglich keinen Papierkorb für alte temporäre Projekte und löscht sie
stattdessen endgültig (Windows hat dort keinen Papierkorb); die Einstellungen und das Angebot beim Start weisen darauf
hin, wenn der Cache-Ordner auf einem solchen Laufwerk liegt.
