<!-- source: d27585e046de -->
# FloraStack {#florastack}

FloraStack ist eine freie, quelloffene Anwendung für Fokus-Stacking. Sie richtet eine Reihe von Fotos aus, die auf
verschiedene Entfernungen fokussiert sind, und fügt die scharfen Teile jedes Fotos zu einem Bild mit mehr Schärfentiefe
zusammen, als eine einzelne Belichtung erlaubt: für Makro-, Mikroskop-, Produkt- und Landschaftsfotografie.

![Der Reiter Stapeln mit einer gestapelten Stechmücke](images/stack.webp)

Es gibt sie als Desktop-App, als Kommandozeilenwerkzeug und als Python-Paket, alle drei auf derselben Engine, sodass
jedes von ihnen kann, was die anderen können. Sie läuft unter Windows, macOS und Linux, auf der GPU, wenn diese ihren
Selbsttest besteht, und sonst auf der CPU. Sie sendet nichts irgendwohin: keine Telemetrie, keine Nutzungsstatistiken,
keine Absturzberichte, keine Suche nach Updates.

## Dieses Handbuch {#this-guide}

- Das **Benutzerhandbuch** beginnt mit dem [Installieren von FloraStack](user/install.md) und [einem ersten
  Stapel](user/first-stack.md), erklärt dann [die Stapelmethoden](user/methods.md) und jeden Teil der App, wie man
  [einen Stapel fotografiert](user/shooting.md), der sich gut stapeln lässt, und was zu tun ist, wenn ein Ergebnis
  [nicht richtig aussieht](user/troubleshooting.md).
- Die **Referenz** (auf Englisch) führt [die Optionen des Kommandozeilenwerkzeugs](reference/cli.md) und jeden
  [Engine-Befehl](reference/commands.md) auf, die Operationen, die Skripte, die Befehlspalette und MCP-Clients aufrufen.
- Das **Entwicklerhandbuch** (auf Englisch) richtet sich an Mitwirkende: [wie der Code aufgebaut
  ist](dev/architecture.md), welchen Regeln er folgt und wie man [eine Stapelmethode hinzufügt](dev/new-method.md), die
  Qualität prüft und [eine Version veröffentlicht](dev/packaging.md).

Der Quellcode, der Issue-Tracker und die Versionen liegen auf
[GitHub](https://github.com/gabrielsanchez/florastack). FloraStack steht nach Ihrer Wahl unter der MIT-Lizenz oder der
Apache License, Version 2.0.

Die Fotos in diesem Handbuch sind Ausschnitte und Bildschirmfotos von Stapeln, die der Betreuer des Projekts
(gabrielsanchez) mit einer OM System OM-1 Mark II und dem M.Zuiko 60mm f/2.8 Macro aufgenommen hat, unter
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
