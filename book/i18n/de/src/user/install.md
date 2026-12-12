<!-- source: f07d17e60651 -->
# FloraStack installieren {#installing-florastack}

Jede Version auf der [Releases-Seite](https://github.com/gabrielsanchez/florastack/releases) enthält Pakete für
Windows, macOS und Linux, das Kommandozeilenwerkzeug allein und ein Python-Paket. Jedes ist in der Datei
`SHA256SUMS.txt` der Version aufgeführt: `sha256sum --check SHA256SUMS.txt --ignore-missing` im Download-Ordner prüft
die heruntergeladenen (`Get-FileHash <file>` in PowerShell zeigt den Hash einer Datei zum Vergleich mit bloßem Auge).

Sie brauchen keine GPU: FloraStack stapelt auf der Grafikkarte, wenn eine vorhanden ist, die einen Selbsttest
besteht, und sonst auf der CPU. Stapel aus Hunderten Aufnahmen mit 24 Megapixeln funktionieren auf einem Rechner mit
8 GB Speicher, da das Stapeln jeweils eine Aufnahme im Speicher hält und seine Arbeit jenseits eines
[Speicherbudgets](performance.md) auf die Festplatte verlagert.

## Windows {#windows}

Windows 10 und 11, auf x64 oder Arm (`windows-x64` oder `windows-arm64` in den Dateinamen).

- **Das Installationsprogramm**, `FloraStack-<version>-windows-x64.msi`, legt die Desktop-App und das
  Kommandozeilenwerkzeug in `C:\Program Files\FloraStack` ab, trägt FloraStack ins Startmenü ein und, wenn Sie diese
  Option eingeschaltet lassen, den Ordner in den `PATH`, damit `florastack-cli` in jedem Terminal funktioniert. Eine
  neuere Version ersetzt beim Installieren die ältere; über **Einstellungen > Apps** wird sie deinstalliert.
- **Das portable .zip** enthält dieselben Dateien. Entpacken Sie es an einem beliebigen Ort und starten Sie
  `florastack.exe`; nichts wird installiert.

Die Pakete sind noch nicht signiert, daher kann Windows SmartScreen warnen, dass der Herausgeber unbekannt ist:
Wählen Sie **Weitere Informationen > Trotzdem ausführen**.

Die Desktop-App ist ein Fensterprogramm. Aus einem Terminal gestartet, kehrt sie sofort zurück und gibt nichts aus,
außer ihre Ausgabe wird umgeleitet (`florastack.exe --version | more`); für Terminals und Skripte ist das
Kommandozeilenwerkzeug `florastack-cli.exe` gedacht.

## macOS {#macos}

macOS 11 oder neuer, auf Apple Silicon wie auf Intel: `FloraStack-<version>-macos-universal.dmg` enthält eine App für
beide. Öffnen Sie das .dmg und ziehen Sie FloraStack in den Ordner Programme. Das Kommandozeilenwerkzeug liegt in der
App: `/Applications/FloraStack.app/Contents/MacOS/florastack-cli`; Sie können es in Ihren `PATH` verlinken:

```sh
sudo ln -s /Applications/FloraStack.app/Contents/MacOS/florastack-cli /usr/local/bin/florastack-cli
```

Eine Version, deren App mit einer Developer ID signiert und notarisiert wurde, öffnet sich wie jede andere App. Ein
Build ohne diese Signatur öffnet sich beim ersten Mal per Rechtsklick (oder Control-Klick) **> Öffnen** oder über
**Systemeinstellungen > Datenschutz & Sicherheit > Trotzdem öffnen**.

Die App enthält libgphoto2 für die [Kamerasteuerung](capture.md).

## Linux {#linux}

x86_64 und aarch64, auf Distributionen mit glibc 2.35 oder neuer (Ubuntu 22.04, Debian 12, Fedora 36 und später).
Wählen Sie das Format, das Ihr System bevorzugt:

| Paket | Installation | Hinweise |
|---|---|---|
| `.deb` | `sudo apt install ./florastack_<version>_amd64.deb` | Debian, Ubuntu und Ableger; bringt libgphoto2 für die Kamerasteuerung mit |
| `.rpm` | `sudo dnf install ./florastack-<version>-1.x86_64.rpm` | Fedora, openSUSE und andere; bringt libgphoto2 mit |
| `.flatpak` | `flatpak install --user FloraStack-<version>-linux-x86_64.flatpak` | Jede Distribution mit Flatpak; bringt eine eigene libgphoto2 mit; läuft auf der freedesktop.org-Laufzeit von Flathub |
| `.AppImage` | `chmod +x FloraStack-<version>-linux-x86_64.AppImage`, dann starten | Eine Datei, nichts wird installiert; nutzt die libgphoto2 des Systems, falls vorhanden |
| `.tar.gz` | Entpacken, dann `bin/florastack` starten | Die Programme mit Desktop-Eintrag und Symbolen, zum Installieren von Hand |

Das Flatpak darf Ihren persönlichen Ordner lesen und beschreiben, die GPU und USB-Geräte nutzen, sonst nichts: kein
Netz. Damit eine Kamera nutzbar ist, braucht das System die Geräteregeln von libgphoto2, die das Paket `libgphoto2`
Ihrer Distribution installiert.

Auf einem Wayland-Desktop läuft die App über XWayland, wenn ein X-Server verfügbar ist, weil das Ablegen von Dateien
auf einem nativen Wayland-Fenster noch nicht funktioniert; setzen Sie `FLORASTACK_WAYLAND=1`, um Wayland selbst zu
verwenden.

## Nur das Kommandozeilenwerkzeug {#the-command-line-tool-alone}

`florastack-cli-<version>-<platform>.zip` (Windows) oder `.tar.gz` (macOS, Linux) enthält das Kommandozeilenwerkzeug
und die Lizenzdateien, für Server und Skripte. [Das Kommandozeilenwerkzeug](../reference/cli.md) (auf Englisch)
beschreibt es.

## Python {#python}

Das Python-Paket braucht Python 3.9 oder neuer; ein Wheel pro Plattform dient jeder Version:

```sh
python -m pip install florastack-<version>-cp39-abi3-<platform>.whl
python -c "import florastack"
```

[Automatisierung, MCP und Python](automation.md) zeigt, wie man es verwendet.

## Aus dem Quellcode bauen {#building-from-source}

Installieren Sie [rustup](https://rustup.rs) und unter Windows die Visual-Studio-C++-Buildtools („Desktopentwicklung
mit C++“). In einem Klon des Repositorys:

```sh
cargo run -p florastack --release        # the desktop app
cargo run -p florastack-cli --release -- --help
```

Die Toolchain ist in `rust-toolchain.toml` festgelegt, und rustup installiert sie beim ersten Build, der auch die
Bild-Crates von LightCraft herunterlädt, die FloraStack verwendet. Unter Linux und macOS fügt `--features gphoto` die
eingebaute Kamerasteuerung hinzu, mit libgphoto2 aus Ihrer Paketverwaltung (`sudo apt install libgphoto2-6`,
`brew install libgphoto2`). [Packaging and releasing](../dev/packaging.md) (auf Englisch) beschreibt, wie die Pakete
oben gebaut werden.
