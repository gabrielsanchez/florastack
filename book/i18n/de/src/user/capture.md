<!-- source: 9eed1000f77e -->
# Fotografieren {#capture}

Der Hauptweg des Reiters Fotografieren ist auf jeder Plattform ein überwachter Ordner. Wählen Sie einen Eingabeordner, einen separaten Ergebnisordner und eine Vorgabe (zum Beispiel `builtin:insect-macro`), dann **Ordner überwachen und stapeln**. Der Pfad einer Vorgabedatei lässt sich in das Vorgabefeld einfügen. Fotos, deren Schreiben abgeschlossen ist, werden dekodiert, ausgerichtet und in eine laufende Vorschau gestapelt. Das endgültige Projekt, das Ergebnis, die Vorschau und die CSV werden gespeichert, sobald die Aufnahme zur Ruhe kommt. Der eigenständige Überwachungsbefehl verarbeitet einen Stapel und endet; stellen Sie seine Leerlaufzeit länger ein als den Abstand zwischen den Fotos, Belichtungs- und Übertragungszeit eingeschlossen.

Viele aktuelle Kameras bieten eine Fokusreihe in der Kamera. Stellen Sie Fokusbereich, Bildanzahl und Schrittweite an der Kamera ein, und übertragen Sie mit ihrer unterstützten Tethering-Software jedes Original in den überwachten Ordner. Auch eine Kamera, die die Reihe nur auf ihre Karte schreibt, lässt sich nutzen: Kopieren Sie die fertige Reihe in den Ordner, oder öffnen Sie sie direkt im Reiter Stapeln. Der Rechner unten kann einen physischen Abstand nicht in die willkürliche Fokusschrittweite eines Herstellers übersetzen.

Richten Sie unter Windows die Tethering-App des Kameraherstellers so ein, dass sie in den überwachten Ordner speichert: [Canon EOS Utility](https://www.usa.canon.com/support/eos-utilities), [Nikon NX Tether](https://downloadcenter.nikonimglib.com/en/products/578/NX_Tether.html), [Sony Imaging Edge Desktop Remote](https://support.d-imaging.sony.co.jp/app/imagingedge/en/instruction/4_5_remote.php) oder [Fujifilm X Acquire](https://fujifilm-x.com/global/products/software/x-acquire/). Ob Tethering und automatische Übertragung verfügbar sind, hängt von Modell, Verbindung, Firmware und Anwendung ab. Prüfen Sie die Kompatibilitätsliste des Herstellers. Die eingebaute Kamerasteuerung nutzt libgphoto2 unter Linux/macOS; Windows nutzt diesen Weg über den überwachten Ordner und hat dieselben Bedienelemente für serielle Schienen.

## Tethering unter Windows, Schritt für Schritt {#tethered-capture-on-windows-step-by-step}

Windows-Builds haben keine eingebaute Kamerasteuerung: Die Tethering-App des Kameraherstellers nimmt die Fotos auf und
speichert sie, und FloraStack stapelt sie, sobald sie ankommen. Dieselben Schritte funktionieren unter macOS und Linux
mit jeder Tethering-App.

1. **Zwei leere Ordner anlegen**, zum Beispiel `C:\Capture\Bee` für die Fotos und `C:\Capture\Bee-results` für das,
   was FloraStack erstellt. Halten Sie den Ergebnisordner außerhalb des Fotoordners.
2. **Die Tethering-App einrichten** (EOS Utility, NX Tether, Imaging Edge Desktop, X Acquire oder eine andere), damit
   sie jedes Foto in `C:\Capture\Bee` speichert, mit einer Datei pro Foto und ihrem endgültigen Namen. RAW oder JPEG
   funktionieren beide; RAW ist am besten.
3. **Die Kamera einstellen** wie für jeden Stapel (siehe [Aufnahmen für Fokus-Stacking](shooting.md)): manuelle
   Belichtung, fester Weißabgleich, Autofokus aus. Nutzen Sie ihre Fokusreihe, wenn sie eine hat, oder eine Schiene.
4. **Überwachung starten.** Wählen Sie im Reiter **Fotografieren** von FloraStack `C:\Capture\Bee` als überwachten
   Ordner, `C:\Capture\Bee-results` als Ergebnisordner und eine Vorgabe (zum Beispiel **Insekten-Makro**) und drücken
   Sie dann **Ordner überwachen und stapeln**.
5. **Fotografieren.** Jedes Foto erscheint kurz nach seiner Ankunft in einem laufenden Stapel im Betrachter, und der
   Reiter Fotografieren zählt die bisher gestapelten Aufnahmen.
6. **Aufhören zu fotografieren.** Wenn während der Leerlaufzeit kein neues Foto angekommen ist, richtet FloraStack den
   ganzen Stapel erneut aus, stapelt ihn in voller Qualität und speichert Projekt, gestapeltes TIFF und eine
   Zusammenfassung im Ergebnisordner. Öffnen Sie das Projekt von dort, um es zu retuschieren oder anders zu
   exportieren.

Schreibt die Kamera die Reihe nur auf ihre Karte, kopieren Sie die fertige Reihe stattdessen in den überwachten
Ordner, oder ziehen Sie sie auf den Reiter Stapeln. Mit einer seriellen Schiene kann der Reiter Fotografieren die
Schiene auch zwischen den Fotos bewegen und auf jedes warten ([Serielle Schienen](#serial-rails), unten).

## Die eigenständige Überwachung {#the-standalone-watcher}

Für eine eigenständige Überwachung bietet die CLI:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Verwenden Sie einen neuen Ergebnisordner. Dateien müssen Größe und Änderungszeit während des Beruhigungsintervalls (standardmäßig eine Sekunde) behalten, sich fehlerfrei dekodieren lassen und während des Lesens unverändert bleiben. Verwenden Sie einen endgültigen Dateinamen pro Foto. Halb geschriebene Dateien werden erneut versucht; eine bereits übernommene Datei zu ersetzen, stoppt den Lauf. Legen Sie die Ergebnisse nicht in die Eingabe. Das laufende TIFF wird im Betrachter gezeigt und über die Auftragsereignisse mit der Zahl der übernommenen Aufnahmen bereitgestellt. Die obere Leiste zeigt Fortschritt und Abbruch.

## Kamerasteuerung unter Linux und macOS {#camera-control-on-linux-and-macos}

Der Standard-Build hat keine eingebaute Kamerasteuerung. Schalten Sie die optionale Funktion unter Linux oder macOS ein:

```sh
cargo build -p florastack --features gphoto
cargo build -p florastack-cli --features gphoto
```

Windows-Builds müssen `gphoto` weglassen; es dort einzuschalten, ergibt einen ausdrücklichen Build-Fehler. Das optionale FFI-Modul ist aus Windows- und Standard-Builds ausgeschlossen. Es gibt weder statisches Linken noch ein LGPL-Rust-Crate noch eine Build-Abhängigkeit von den Headern von libgphoto2. Installieren Sie eine aktuelle gemeinsam genutzte libgphoto2-Bibliothek mit der Paketverwaltung des Systems (`sudo apt install libgphoto2-6` unter Debian/Ubuntu, `brew install libgphoto2` unter macOS). Schließen Sie konkurrierende Foto-Importprogramme und Tethering-Anwendungen, schließen Sie genau eine unterstützte Kamera an, dann **Kamera verbinden**. Die Erkennung ist auch über `capture.camera` mit `action=discover` verfügbar; mehrdeutige Verbindungen werden abgelehnt.

Die Bibliothek steht unter LGPL-2.1. FloraStack lädt zur Laufzeit `libgphoto2.so.6` unter Linux oder `libgphoto2.6.dylib` unter macOS: unter macOS zuerst die Kopie im App-Paket, dann die üblichen absoluten Pfade von Homebrew. Die Release-Pakete ([Packaging-Anleitung](../dev/packaging.md#camera-control-and-libgphoto2), auf Englisch) bringen sie in der macOS-App und im Flatpak mit, als separate gemeinsam genutzte Bibliotheken, gebaut aus festgelegten Quellen, die jedes Release anhängt; .deb und .rpm hängen vom Paket der Distribution ab, und Tarball, AppImage und CLI-Archive verwenden die installierte. Windows-Pakete enthalten sie nie. Um einen anderen kompatiblen Build zu verwenden, setzen Sie `FLORASTACK_GPHOTO_LIBRARY` vor dem Start der App auf den **absoluten** Pfad seiner gemeinsam genutzten Bibliothek (und `CAMLIBS` und `IOLIBS` auf die Ordner seiner Treiber, wenn diese nicht dort liegen, wo er sie beim Bauen erwartet). Seine Treiber, der USB-Zugriff und begleitende Bibliotheken bleiben Sache der installierten Bibliothek. Fehlende Bibliotheken, Symbole oder Berechtigungen und nicht unterstützte Operationen erzeugen Fehler. [Öffentliche API](https://gphoto.sourceforge.io/doc/api/) und [Kameraunterstützung und Fokussteuerung](https://gphoto.sourceforge.io/doc/remote/) (auf Englisch).

**Live-Ansicht aktualisieren** holt ein Standbild der Live-Ansicht; aktualisieren Sie nach dem Fokussieren erneut. Mit einem unterstützten `manualfocusdrive` bewegen Sie sich in Impulsschritten nah/fern und markieren beide Endpunkte von dieser Ansicht aus. Schalten Sie den kontinuierlichen Autofokus aus, vermeiden Sie vom Auslöser ausgelösten Autofokus und berühren Sie weder den Fokusring noch die Fokuseinstellungen der Kamera. Marken zählen relative Motorbefehle innerhalb der Verbindung; sie sind keine gemessenen Objektivpositionen und können weder Umkehrspiel noch Schlupf noch ungleichmäßige optische Bewegung korrigieren. Neuverbindungen, Fokusfehler und **Objektivmarken zurücksetzen** machen beide Marken ungültig. Setzen Sie sie nach jeder unsicheren Bewegung zurück. Nicht unterstützte Fähigkeiten von Kamera/Treiber erzeugen einen Fehler, statt vorzutäuschen, eine Bewegung sei gelungen.

Wählen Sie **Reihe zwischen den Objektivmarken** und die Aufnahme mit eingebauter Kamerasteuerung. Die Fotoanzahl schließt beide Endpunkte ein: 21 Fotos bedeuten 20 Abstände. Die Positionen sind ganzzahlige Motorimpulse, über die markierte Spanne verteilt; es muss mindestens einen Impuls pro Abstand geben. Die Folge kehrt zur nahen Marke zurück und bewegt sich dann Richtung fern. Testen Sie Bereich und Überlappung am tatsächlichen Objektiv vor einer langen Reihe.

Downloads behalten ihr ursprüngliches kodiertes Format und erscheinen unter eindeutigen Namen `capture-00000-<random>.<extension>` erst, nachdem die temporäre `.part`-Datei geschrieben und veröffentlicht wurde, ohne eine vorhandene Datei zu ersetzen. Die Überwachung behandelt diese Dateien genau wie Tethering-Fotos. Die gesteuerte Aufnahme meldet ihr Ende ausdrücklich, sodass Leerlauf während langer Belichtungen sie nicht beenden kann. Ein Abbruch stoppt künftige Operationen, wartet, bis ein laufender blockierender Kameraaufruf zurückkehrt, und bewahrt jedes fertige Original; er kann nicht jede USB-Transaktion oder Belichtung jeder Kamera unterbrechen. Eine gescheiterte Folge behält die Originale, veröffentlicht aber keinen teilweisen Endstapel. Originale sind schrittweise externe Wirkungen und keine rückgängig zu machenden Projektänderungen.

## Serielle Schienen {#serial-rails}

Stellen Sie das serielle Gerät (`COM3`, `/dev/ttyACM0` usw.), die Baudrate, den Firmware-Dialekt, die Kalibrierung und die sichere Weggrenze ein. Die Leitungseinstellungen sind 8N1 ohne Flusssteuerung. Legen Sie **vor dem Verbinden** einen sicheren physischen Nullpunkt fest. Die Weggrenze ist die absolute Verschiebung, die von diesem Nullpunkt aus in jede Richtung erlaubt ist, keine automatische Referenzfahrt und kein Hardware-Endschalter. Es gibt keine automatische Referenzfahrt; verwenden Sie das eigene Verfahren der Steuerung und die Hardware-Grenzen. Bewegungen außerhalb des eingestellten Bereichs werden abgelehnt. Der Befehl `capture.rail` mit `action=ports` listet die verfügbaren Anschlüsse auf.

Die unterstützten Dialekte sind ausdrücklich, ohne Protokollerkennung:

| Adapter | Initialisierung | Relative Bewegung und Abschluss | Auslöser | Stopp |
|---|---|---|---|---|
| Marlin-G-Code, X-Achse | `G21`, dann `G91`, jeweils `ok` | `G1 X<mm> F<mm/min>`, dann `M400`; jeder muss `ok` antworten | Externes Tethering-Foto | `M112`-Notstopp; Steuerung vor dem erneuten Verbinden zurücksetzen |
| FloraStack-DIY-Arduino-Zeilenprotokoll | `HELLO` → `DONE` | `MOVE <signed integer steps>` → `DONE` **nach der physischen Bewegung** | `SHUTTER` → `DONE` nach dem Belichtungs-/Auslösezyklus der Steuerung | `STOP`, sofort verarbeitet, auch während der Bewegung |
| Zaber ASCII | Nicht verfügbarer Platzhalter; Verbindung abgelehnt | Öffentliches Protokoll, vorgesehen für künftige Prüfung mit Hardware | — | — |

Der DIY-Vertrag ist eine Firmware-Schnittstelle, die auf einem Arduino umzusetzen ist, keine Behauptung, dass jede Arduino-Schiene sie schon verwendet. Befehle und Antworten sind zeilenweise ASCII, höchstens 256 Antwortbytes pro Zeile. `MOVE` verwendet kalibrierte Mikrometer pro Schritt der Steuerung und rundet auf den nächsten ganzen Schritt; eine von null verschiedene Anforderung, die kleiner als ein darstellbarer Schritt ist, wird abgelehnt. Halten Sie den gewünschten Abstand auf einem ganzzahligen Vielfachen der Kalibrierung, um Rundungsfehler zu vermeiden. Die Firmware muss einen Fehler mit `ERROR <reason>` melden und darf den Abschluss nie schon bestätigen, wenn die Bewegung nur eingereiht ist. `STOP` verlangt keine Bestätigung und muss die Bewegung stoppen, ohne auf eingereihte Bewegungen zu warten; Antworten werden durch erneutes Verbinden verworfen. Der serielle Transport prüft beim Lesen höchstens alle 100 ms auf Abbruch, mit einer Gesamtfrist pro Operation; Zeitüberschreitungen, fehlerhafte Antworten und Verbindungsabbrüche machen die Schienenposition ungültig und senden einen Stopp nach bestem Bemühen. Ein Stopp verlangt ein erneutes Verbinden an einem bekannten Nullpunkt. Die akzeptierten Busy-/Echo-Zeilen von Marlin zählen nicht als Abschluss. Quellen (auf Englisch): [Marlin M400](https://marlinfw.org/docs/gcode/M400.html), [M112](https://marlinfw.org/docs/gcode/M112.html) und [Zabers öffentliches ASCII-Handbuch](https://www.zaber.com/protocol-manual?protocol=ascii). Proprietäre kommerzielle Protokolle werden nicht per Reverse Engineering nachgebaut.

Für eine gesteuerte Schienenfolge verwenden Sie einen leeren Eingabeordner und wählen Fotoanzahl, vorzeichenbehafteten Schienenabstand, Beruhigungszeit und Auslösequelle. Das erste Foto wird an der aktuellen Schienenposition aufgenommen; es gibt `photos-1` Bewegungen. Die Steuerung muss jede Bewegung beenden, bevor die Beruhigung beginnt. Wählen Sie:

- **Aufnahme mit eingebauter Kamerasteuerung** bei unterstützten Linux-/macOS-Builds, für automatische Aufnahme und automatischen Download.
- **Auslösung über die Steuerung und Tethering-Datei** für den Auslöseausgang der DIY-Steuerung, wobei die Tethering-Anwendung eines Kameraherstellers das Foto überträgt. Stellen Sie die Zeitgrenze pro Aufnahme so ein, dass sie die volle Belichtung, Übertragung und Vorschauverarbeitung einschließt.
- **An jeder Position auf ein externes Foto warten**, auch unter Windows, um jedes Foto von der Kamera oder der Tethering-App auszulösen. Warten Sie, bis die Schiene ihre Bewegung und Beruhigung beendet hat, bevor Sie auslösen. Dieser Ablauf verlangt ein Foto pro Position; lassen Sie keine unabhängige wiederholte Aufnahme und keine Serie laufen. Die nächste Bewegung wartet, bis die neue Datei dekodiert, ausgerichtet und in der Vorschau gezeigt ist.

**Aufnahme stoppen** sendet den Abbruch des Auftrags, auch während Geräte beschäftigt sind; es stoppt die folgenden Aufnahmen/Bewegungen und sendet einen Schienenstopp nach bestem Bemühen. Der Notstopp der physischen Steuerung bleibt der sofortige Stopp für ein Gerät, das nicht reagiert. Ein eingereihter `capture.rail`-Stopp kann einen aktiven Geräteauftrag nicht vorwegnehmen; verwenden Sie dafür `job.cancel` für diesen Auftrag. Stapeln und normale schwere Aufträge können neben der Gerätespur laufen. Es läuft immer nur eine Geräteoperation.

## Physischer Schrittweitenrechner {#physical-step-calculator}

Der Rechner verwendet den Beugungsterm (Wellenoptik) aus [Nikon MicroscopyUs Schärfentiefe-Gleichung](https://www.microscopyu.com/microscopy-basics/depth-of-field-and-depth-of-focus) (auf Englisch). Den geometrischen Term für Detektor/Zerstreuungskreis lässt er bewusst weg:

```text
λ = 0.55 µm (green light), refractive index n = 1 (air)
m = image size / object size
N = marked f-number at infinity, pupil magnification assumed 1
N_eff = N (1 + m)
NA ≈ m / (2 N_eff)                 [paraxial object-space numerical aperture]
diffraction depth = λ / NA² = 4 λ (N_eff / m)²  [µm, object space]
recommended step = diffraction depth / 2       [50% overlap]
sensor Airy diameter = 2.44 λ N_eff / pixel_pitch [pixels]
```

Bei 1:1, eingestellter Blende f/4 und Pixeln von 4 µm: effektiv f/8, Beugungstiefe 140.8 µm, empfohlener Abstand **70.4 µm**, Airy-Durchmesser 2.684 Pixel. Bei 5:1, eingestellter Blende f/2.8 und Pixeln von 4 µm: effektiv f/16.8, Tiefe 24.83712 µm und Abstand **12.41856 µm**. Ein anderer Pixelabstand ändert den Bericht zur Abtastung, nicht den wellenoptischen Abstand. Ein Airy-Durchmesser unter zwei Pixeln weist auf Unterabtastung hin; Beugung über mehrere Pixel begrenzt feines Detail. Abblenden erhöht die axiale Überlappung, verringert aber die laterale Auflösung.

Dies ist ein paraxiales Modell mit Pupillenmaßstab eins, in Luft, mit einer vorsichtig festgelegten Überlappung, keine Garantie für jedes Objektiv, jede Wellenlänge, jede Blende, jedes Mikroskopobjektiv mit hoher NA oder jedes verdeckende Motiv. Ein Pupillenmaßstab ungleich eins, Immersion, Aberrationen, Fokusatmung und physische Bewegung verändern das Ergebnis. Prüfen Sie einen Teststapel und verringern Sie den Abstand bei Bedarf. Das Ergebnis ist die Verschiebung der Schiene entlang der optischen Achse, nie Motorimpulse des Objektivs oder die willkürliche Reihenschrittweite einer Kamera. Verwenden Sie eine eingestellte Blende, keine bereits umgerechnete effektive Blendenzahl.

## Engine-Befehle und Prüfung {#engine-commands-and-verification}

`capture.info` liest den zwischengespeicherten Verbindungszustand; `capture.calculate` ist eine reine Abfrage. `capture.camera`, `capture.rail` und `capture.run` sind Aufträge der Gerätespur mit typisierten JSON-Schemas und Prüfung. Sie ändern das aktuelle Projekt nicht; die gesteuerte Übernahme besitzt ein eigenes Projekt, genau wie `watch.run`. Eine Beispielanfrage für eine gesteuerte Schiene:

```json
{"watch":{"input":"C:/Capture","output":"C:/Results","preset":"builtin:insect-macro"},"frames":20,"mode":"rail","trigger":"external","stepMicrometers":50,"settleMs":300,"frameTimeoutMs":120000}
```

Standard-Builds/-Tests laufen unter Windows, Linux und macOS; Linux und macOS prüfen zusätzlich alle Ziele mit dem Linter und testen die Capture-/Engine-Crates mit `--features gphoto`. Die simulierten Kamera- und Schienentests verwenden JSON-Dispatch, echte überwachte TIFF-Dateien, eine laufende Vorschau vor dem Ende der Aufnahme und einen Endstapel, dazu lange Belichtungen, Abbruch, Verbindungsabbruch, Bestätigungen externer Aufnahmen und Objektivmarken. Die Tests des seriellen Parsers und die optischen Referenztests brauchen keine Hardware. Die physische Kompatibilität von Kamera/Schiene verlangt weiterhin Tests mit dem tatsächlichen Gerät und seiner Firmware.
