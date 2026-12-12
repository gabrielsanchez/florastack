<!-- source: 8ff2be255668 -->
# Im Browser {#in-the-browser}

FloraStack läuft auch in einem Webbrowser: dieselbe Desktop-App, nach WebAssembly kompiliert, auf einer Seite. Nichts
wird installiert, und nichts verlässt Ihren Rechner. Die Aufnahmen, die Sie der Seite geben, bleiben in ihr, die Seite
stapelt sie auf Ihrem eigenen Prozessor oder Ihrer Grafikkarte, und was Sie exportieren, kommt als Downloads zurück.

Die Browser-Version ist zum Ausprobieren von FloraStack gedacht, für einen schnellen Stapel auf einem Rechner, auf dem
Sie es nicht installieren können, und für Websites, die es anbieten wollen. Für große Stapel, RAW-Dateien zu Hunderten,
Projekte, die Sie aufbewahren, Serienverarbeitung und Kamerasteuerung verwenden Sie die [Desktop-App](install.md).

## Was Sie brauchen {#what-you-need}

- **Einen aktuellen Browser**, der WebAssembly auf mehreren Threads ausführt. Getestet wird in Chrome und Edge;
  Firefox und Safari haben, was nötig ist, wurden aber noch nicht ausprobiert.
- **Eine Website, die sie richtig ausliefert.** Die Seite braucht Header, die sie *cross-origin-isoliert* machen, was
  gemeinsamer Speicher zwischen Threads verlangt. Fehlen sie, sagt die Seite das, statt zu starten. Sie können eine
  eigene betreiben, siehe unten.
- **Zum Stapeln auf der GPU WebGPU:** Chrome und Edge haben es, ebenso Safari 26 und Firefox unter Windows. Ohne es
  stapelt FloraStack auf den Threads der CPU und zeichnet sein Fenster mit WebGL; auf der CPU stapelt es auch, wenn
  die GPU ihren Selbsttest nicht besteht.

## Verwendung {#using-it}

Die Seite öffnet die App auf dem Reiter Stapeln, wie die Desktop-App.

1. **Aufnahmen übergeben.** Ziehen Sie Bild- oder RAW-Dateien auf die Seite, oder wählen Sie **Datei > Aufnahmen
   hinzufügen…**, was die Dateiauswahl des Browsers öffnet. Ein Browser kann keine Ordner öffnen: Wählen Sie die
   Dateien selbst (Strg+A in der Auswahl nimmt die Dateien eines Ordners). **Datei > Stapel aus Dateien importieren…**
   öffnet ebenfalls die Auswahl und teilt die gewählten Dateien in ihre Stapel auf.
2. **Ausrichten und stapeln** wie in [Ihr erster Stapel](first-stack.md): Strg+L richtet aus, Strg+Eingabe stapelt.
3. **Retuschieren** Sie im Reiter Retusche, wenn der Stapel es braucht ([Retusche](retouching.md)).
4. **Exportieren.** Im Reiter Export schreibt **Exportieren…** das Ergebnis mit den Einstellungen darüber, und der
   Browser lädt die Dateien herunter: Sehen Sie in Ihrem Download-Ordner nach.

Die Statuszeile sagt, wo die Stapel laufen: `GPU: WebGPU` oder `CPU`. Die GPU wird einmal pro Seite getestet, beim
Start der App: Bis der Test endet, steht in der Statuszeile `CPU`, und ein Stapel, der in der Zwischenzeit startet,
wartet auf ihn.

## Was anders ist {#whats-different}

- **Nichts bleibt erhalten, wenn die Seite schließt.** Das Projekt lebt im Speicher der Seite: **Datei > Speichern**
  bewahrt es dort auf, für Rückgängig und Retusche, aber Schließen oder Neuladen der Seite verliert es. Exportieren
  Sie, was Sie behalten wollen. Projekte lassen sich weder aus Ihren Ordnern öffnen noch dort speichern, und es gibt
  keine zuletzt verwendeten Projekte.
- **Der Speicher ist begrenzt.** Eine Seite kann höchstens 4 GB belegen, die Grenze des 32-Bit-Speichers von
  WebAssembly, und die ihr übergebenen Dateien höchstens die Hälfte davon. Dateien, die nicht passen, werden mit einer
  Meldung abgelehnt, die ihre Größe nennt, ebenso ein Stapel, der beim Stapeln nicht passen würde, und eine Aufnahme,
  die zu groß ist, um neben den Dateien der Seite gelesen zu werden (über etwa 97 Megapixel in einer leeren Seite);
  sie wird schon beim Hinzufügen abgelehnt. Ein Stapel aus 20 JPEGs mit 24 Megapixeln passt, 100 RAW-Dateien nicht.
  Stapel lagern Kacheln jenseits eines Budgets von 512 MB in das private Dateisystem des Browsers aus, das die Website
  für sich allein bekommt und das beim Schließen der Seite geleert wird.
- **Keine Serienverarbeitung, keine überwachten Ordner, kein Fotografieren.** Die Reiter Serienverarbeitung und
  Fotografieren, die Ordner und Geräte brauchen, fehlen.
- **Der Betrachter** zeichnet auf der GPU, wie der der Desktop-App, wo der Browser die Seite mit WebGPU oder WebGL
  zeichnet und die Shader des Betrachters dort funktionieren; sonst über egui, wobei sehr große Bilder verkleinert
  gezeigt werden. Die 3D-Ansicht wird genauso gezeichnet.
- **Langsamer.** WebAssembly ist langsamer als der native Code der Desktop-App, und unter WebGPU wird jede Aufnahme in
  den Thread kopiert, dem die GPU gehört, was bei kleinen Stapeln mehr kostet, als es spart: 20 Aufnahmen mit
  480 x 360 stapeln in 0,5 bis 0,7 s auf den Threads der CPU und in 0,9 bis 4 s unter WebGPU. Ein Browser gibt einer
  Seite weniger GPU-Speicher, als die Desktop-App hat: Ein Stapel, dem er ausgeht, beginnt auf der CPU von vorn, was
  die Zeit kostet, die er bis dahin gebraucht hat. Um auf der CPU zu stapeln, führen Sie **Rechengerät festlegen** aus
  der Befehlspalette (Strg+K) mit `{"device": "cpu"}` aus.

## Eine eigene betreiben {#running-your-own}

Die Browser-Version ist eine statische Website ohne serverseitigen Code. Bauen Sie sie aus dem Quellcode mit
`cargo xtask web` ([Building and packaging the browser version](../dev/web.md), auf Englisch), oder bauen Sie das
Docker-Image im Wurzelverzeichnis des Repositorys, das sie mit nginx ausliefert:

```sh
docker build -t florastack-web .
docker run --rm -p 8080:8080 florastack-web
```

und öffnen Sie dann <http://localhost:8080/>. Jeder Webserver funktioniert, wenn er die Header für die
Cross-Origin-Isolierung bei jeder Datei sendet:

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

[Die Hinweise zum Hosting](https://github.com/gabrielsanchez/florastack/blob/main/packaging/web/README.md) (auf
Englisch) geben die vollständige Liste der Header, mit Beispielen für nginx, Apache, Caddy, Netlify und Cloudflare
Pages, und was hinter einem Proxy oder in einem Frame zu beachten ist. Liefern Sie sie über HTTPS aus: Browser geben
Threads nur sicheren Seiten (und `localhost`).

## Optionen der Seite {#page-options}

Optionen stehen hinter der Adresse der Seite, wie in `https://example.org/florastack/?threads=4`:

| Option | Wirkung |
|---|---|
| `threads=N` | Wie viele Threads stapeln (standardmäßig so viele, wie der Browser Kerne meldet) |
| `log=debug` | Ein ausführliches Protokoll in der Konsole des Browsers (`info`, `debug` oder `trace`; standardmäßig `warn`) |

## Skripte {#scripts}

Die Seite hat `window.florastack.dispatch(name, params)`, das jeden [Engine-Befehl](../reference/commands.md) (auf
Englisch) ausführt und ein Promise auf sein Ergebnis liefert; das Promise eines Auftrags wartet auf dessen Ende. Ein
Skript auf der Seite, etwa ein Browsertest, kann die App so steuern: `await florastack.dispatch('align.run', {})`.
Dateien, die ein Skript unter `/downloads/` schreibt (etwa der `folder` eines Exports), werden heruntergeladen, sobald
kein Auftrag mehr läuft.
