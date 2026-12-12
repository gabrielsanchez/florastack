<!-- source: 3bdf8077d354 -->
# Automatisierung {#automation}

Alle Verarbeitung und alle Änderungen am Projekt gehen über die Befehls-Registry der Engine. `florastack-cli commands`
gibt die Namen der Befehle aus, ihre Hilfe, Beispiele, Eingabeschemas und Ergebnisschemas. Dieselben Befehle
funktionieren über MCP, den Steuerkanal und Python.

## MCP über stdio {#mcp-over-stdio}

Bauen Sie mit `cargo build -p florastack-cli --release`. Richten Sie einen MCP-Client so ein, dass er Folgendes startet:

```json
{"mcpServers":{"florastack":{"command":"/absolute/path/to/florastack-cli","args":["mcp"]}}}
```

Unter Windows hat die ausführbare Datei die Endung `.exe`. Der Server verwendet das [offizielle Rust-SDK für MCP](https://github.com/modelcontextprotocol/rust-sdk).
Seine Standardausgabe enthält nur MCP-Nachrichten. Jeder Befehl der Registry ist ein Werkzeug mit seinem
ursprünglichen Namen, Parameterschema, Ergebnisschema und seiner Hilfe. Rufen Sie zum Beispiel `project.new` mit
`{}`, `project.addFrames` mit `{"paths":["/photos"]}`, `align.run` mit `{}` und dann `stack.pyramid` mit `{}` auf.
Werkzeugaufrufe warten auf Aufträge und geben deren Endergebnis als strukturierten Inhalt und JSON-Text zurück.
Fehler der Engine sind Werkzeugergebnisse mit `isError: true`, einschließlich stabiler Fehlercodes. Ein Abbruch über
MCP bittet den Auftrag der Engine, an seinem nächsten Prüfpunkt anzuhalten. Der Fortschritt des Auftrags wird
gesendet, wenn der Client ein Fortschritts-Token mitgibt.

`florastack://project` ist eine JSON-Ressource mit dem aktuellen Projekt, dem Pfad, der Markierung für ungespeicherte
Änderungen und den Aufträgen. Ergebnisse mit zwischengespeicherten Vorschauen fügen
`florastack://outputs/<id>/thumbnail` hinzu, mit einem JPEG in Base64. URIs werden nur innerhalb des aktuellen
Projekts aufgelöst; beliebige Dateien lassen sich nicht als Ressourcen lesen. Lesen Sie die Projektressource nach
einem Befehl erneut, um sie zu aktualisieren.

Standardmäßig besitzt MCP eine eigene, isolierte Engine ohne Oberfläche. `--device cpu` vor `mcp` wählt die
Verarbeitung auf der CPU. Unbenannte Projekte bleiben im Wurzelordner der temporären Projekte der CLI; speichern Sie
eines mit `project.saveAs`, um es woanders zu behalten.

## Zugriffsstufen {#access-levels}

Ein MCP-Server und ein Steuerkanal geben ihren Clients eine von drei Zugriffsstufen, danach, was jeder Befehl zu
ändern erklärt (die Spalte *Changes* der [Befehlsreferenz](../reference/commands.md), auf Englisch):

| Stufe | Clients dürfen ausführen |
|---|---|
| `read` | Nur Abfragen: Nichts ändert sich, weder im Projekt noch außerhalb. |
| `project` | Auch die Befehle, die das geöffnete Projekt oder die Sitzung ändern (Aufnahmen hinzufügen, ausrichten, stapeln, retuschieren, speichern) und die in den eigenen Ordner des Projekts schreiben. |
| `full` | Jeden Befehl, auch die, die Dateien außerhalb des Projektordners schreiben: Exporte, Vorgaben, neue Projekte, den überwachten Ordner, den Papierkorb. Die Voreinstellung. |

`florastack-cli mcp --access project` und `florastack --control --control-access project` setzen die Stufe. Einem
Client werden nur die Werkzeuge seiner Stufe angeboten (`commands.list` lässt die anderen weg), und ein Befehl
darüber hinaus wird mit dem Fehlercode `forbidden` abgelehnt, bevor er läuft. Von den eigenen Anfragen der
Desktop-App verlangt `ui.screenshot` die Stufe `full` und `ui.close` mit `discardChanges` die Stufe `project`. Ein
MCP-Server, der mit einer Desktop-App verbunden ist, unterliegt beiden Stufen, seiner eigenen und der der App.

Die Stufen betreffen, was sich ändert, nicht, was gelesen wird: Auf jeder Stufe kann ein Client den Zustand des
Projekts lesen und Dateien lesen lassen, die er nennt (`project.findStacks`, `preset.read`), und auf der Stufe
`project` kann er jeden Projektordner öffnen und jede Bilddatei als Aufnahme hinzufügen. Die Stufe wählt der Host
beim Start; ein Client kann sie nicht erhöhen.

## Steuerung der Desktop-App und Brücke {#desktop-control-and-bridging}

Erzeugen Sie eine Token-Datei mit Python (oder einem gleichwertigen kryptografischen Zufallsgenerator):

```sh
python -c "import os,secrets; f=open(os.open('control-token',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w'); f.write(secrets.token_hex(32)); f.close()"
florastack --control --control-token-file control-token
```

Halten Sie diese Datei privat. Verwenden Sie unter Windows einen benutzereigenen Ordner bzw. eine entsprechende ACL.
Die App gibt `control: 127.0.0.1:PORT` auf der Standardfehlerausgabe aus, ohne das Token. `--control-port PORT`
wählt einen festen Port; null wählt einen freien Port. Die paketierte Windows-App ist ein grafisches Programm ohne
Konsole, daher erscheint diese Zeile in einem Terminal nur, wenn die Fehlerausgabe umgeleitet wird
(`florastack.exe --control ... 2> control.txt`, oder eine Pipe, wie `scripts/readme_screenshots.py` sie liest); oder
legen Sie den Port mit `--control-port` fest. Die Steuerung ist abgeschaltet, sofern `--control` nicht angegeben
ist. Sie bindet sich immer an das IPv4-Loopback; Clients akzeptieren nur numerische Loopback-Adressen. Es gibt keinen
HTTP-Server. Jede Anfrage verlangt eine Authentifizierung, bevor sie den UI-Thread erreicht. Das Token gewährt
dieselben Möglichkeiten über lokale Dateien, Projekte und Geräte wie die Befehle der Engine, innerhalb der
Zugriffsstufe, mit der die App gestartet wurde (`--control-access`, oben).

Um MCP mit dieser App zu verbinden, starten Sie:

```sh
florastack-cli mcp --connect 127.0.0.1:PORT --token-file control-token
```

Werkzeuge, Ressourcen und Aufträge verwenden dann die Engine und den Rückgängig-Verlauf der App. Die App bleibt
während der Aufträge bedienbar.

Das Steuerprotokoll ist eine JSON-Zeile in UTF-8 und eine Antwort pro TCP-Verbindung, abgeschlossen mit LF. Zum
Beispiel:

```json
{"id":1,"token":"<file contents>","method":"command.dispatch","params":{"command":"project.info","params":{}}}
```

Die Antwort ist `{"id":1,"result":...}` oder `{"id":1,"error":{"code":"...","message":"..."}}`.
`command.dispatch` gibt sofort `{"result":...}` zurück oder `{"job":ID}` für einen Auftrag. Fragen Sie `job.get` mit
`{"job":ID}` ab; lesen Sie `state`, `progress`, `result` und `error`. Brechen Sie über `command.dispatch` mit dem
Befehl `job.cancel` ab.

| Methode | Parameter / Ergebnis |
|---|---|
| `commands.list` | `{}` → Definitionen der Registry |
| `command.dispatch` | `{"command":"align.run","params":{}}` → Ergebnis oder Auftrag |
| `job.get` | `{"job":ID}` → aktueller Zustand des Auftrags |
| `resources.list` / `resources.read` | `{}` / `{"uri":"florastack://project"}` → Ressourcen/Inhalte im Format von MCP |
| `ui.state` | `{}` → Reiter, Zoom, Bereitschaft des Betrachters, Zahl der Aufnahmen/Ergebnisse |
| `ui.setView` | Optional `tab` (`stack`, `retouch`, `adjust`, `export`, `batch`, `capture`), ID von `frame` oder `output`, und `zoom` |
| `ui.screenshot` | `{"path":"/absolute/path/ui.png","overwrite":false}` → Pfad, Breite, Höhe, sobald das PNG fertig ist |
| `ui.close` | `{"discardChanges":false}`; geänderte Projekte verlangen Speichern oder ausdrückliches Verwerfen |

Anfragen und Antworten sind auf 24 MiB begrenzt, Miniaturbilder auf 4 MiB. Eine Verbindung hat eine Frist von 30
Sekunden, mit höchstens 16 verbundenen Clients bzw. eingereihten Anfragen. Lange Befehle geben Auftrags-IDs zurück,
damit sie die Frist nicht aufbrauchen. Änderungen werden nie automatisch wiederholt. Behandeln Sie eine
Zeitüberschreitung des Transports während einer Änderung als ungewissen Ausgang, und prüfen Sie den Zustand von
Projekt bzw. Auftrag, bevor Sie entscheiden, ob Sie es erneut versuchen.

## Bildschirmfotos ohne Bildschirm {#offscreen-screenshots}

`florastack --headless --control --control-token-file control-token` lässt dieselbe Oberfläche in eine wgpu-Textur
laufen, ohne ein Fenster zu öffnen oder einen Anzeigeserver zu brauchen. `--width 1200 --height 720` legt ihre Maße
fest (bis 4096 pro Seite). Ein Hardware- oder Software-Adapter ist nötig; WARP unter Windows und Mesas lavapipe
funktionieren. `ui.screenshot` verwendet diese gerenderte Textur, einschließlich des GPU-Bildbetrachters. In einer App
mit Fenster nimmt es den gerenderten Anzeigebereich auf. Warten Sie nach der Wahl eines Bildes auf `ui.state.ready`,
bevor Sie sein Bildschirmfoto anfordern. Die Oberfläche ohne Bildschirm ist auf Englisch, sofern `--language` nicht
den Sprachcode einer anderen Sprache angibt (`--language es`). `--temporary-projects FOLDER` trennt unbenannte
Projekte vom normalen Datenordner der App; das Skript für die Bildschirmfotos verwendet es.

Die Bildschirmfotos im README und in dieser Anleitung erstellt ein Skript über die Steuerung, das die Aufnahmen lädt,
ausrichtet und stapelt und jeden Reiter aufnimmt:

```sh
cargo build -p florastack
python scripts/readme_screenshots.py --frames photos/*.JPG --name Bee
# Without --frames: an original synthetic flower, generated with NumPy
python scripts/readme_screenshots.py
```

Projekt und Token liegen in einem temporären Ordner; nur die Bildschirmfotos werden geschrieben, nach
`book/src/images/`, als WebP-Dateien (über Pillow) oder mit `--format png` als PNG-Dateien.
[Writing the documentation](../dev/docs.md) (auf Englisch) sagt, wann sie neu zu erstellen sind.

## Forschungsabläufe in Python {#python-research-pipelines}

Das separate Crate `python/florastack` verwendet [PyO3](https://pyo3.rs/) und [maturin](https://www.maturin.rs/). Für
Builds aus dem Quellcode installieren Sie Python 3.9+ mit seiner Entwicklungsbibliothek und die festgelegte
Rust-Toolchain, dann:

```sh
python -m venv .venv
# Activate .venv (on Windows: .venv\Scripts\activate; on Unix: source .venv/bin/activate)
python -m pip install 'maturin>=1.12,<2' numpy pytest
python -m maturin develop --manifest-path python/florastack/Cargo.toml --locked
python -m pytest python/florastack/tests
```

```python
import florastack

with florastack.Project() as project:
    project.load_frames(["near.tif", "middle.tif", "far.tif"])
    project.align(rotation=False)
    image = project.stack("pyramid")  # also "average", "depth-map" or "wavelet"
    print(image.shape, image.dtype)   # (height, width, channels), float32
    settings = project.run("stack.get")
# image remains valid here and can be passed to NumPy/SciPy routines.
```

Die Arrays besitzen ihre Daten, liegen C-zusammenhängend im Speicher und behalten volle Genauigkeit, lineare Kodierung
und die Primärfarben des Ergebnisses (RGB, oder RGBA bei weitem Bildausschnitt mit nicht abgedeckten Pixeln). Es
wird keine Anzeigekurve, Quantisierung oder Farbumwandlung angewendet. `project.output(ID)` liest ein vorhandenes
gestapeltes Ergebnis. Das Zeichnen von Retusche und Anmerkungen verwendet die Exportbefehle. Verarbeitet wird
standardmäßig auf der CPU; `project.run("compute.set", {"device":"gpu"})` fordert ausdrücklich die GPU an. Native
Arbeit gibt die GIL frei, und Strg+C bricht einen laufenden Auftrag ab. Fehler der Engine lösen `RuntimeError` aus;
fehlerhaftes JSON und ungültige Python-Argumente lösen Python-Ausnahmen aus. Verwenden Sie `with` oder `close()`, um
die Sperren des Projekts freizugeben. `load_frames` gibt die IDs `added` der Registry und die Dateien/Gründe
`skipped` zurück; prüfen Sie `skipped` auf unlesbare oder doppelte Eingaben.

`cargo xtask python` baut und testet in `target/python-tests` und ist Teil von `cargo xtask ci` und der CI auf allen
drei Plattformen. `PYO3_PYTHON` wählt einen bestimmten Interpreter für die Rust-Builds und das Anlegen der
Testumgebung. Releases enthalten ein Wheel pro Plattform ([FloraStack installieren](install.md#python)), und
`cargo xtask dist --formats wheel` baut eines.
