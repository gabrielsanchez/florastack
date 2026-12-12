# The desktop app's German strings (Project Fluent: https://projectfluent.org/): one translation for every region. A
# draft that no one who speaks German has reviewed yet, so LANGUAGES marks it beta (book/src/dev/translating.md).
#
# How it is written: buttons, menu items and commands are infinitives at the end ("Aufnahmen ausrichten"); explanations
# address the user as "Sie". Numbers keep the decimal point. „ “ are the quotation marks. Setting names keep their
# capital inside an output's description, as German nouns do (stack_tab.rs, made_with).
#
# Glossary:
#   frame               Aufnahme (f.); an animation's frames are Bilder
#   stack, to stack     Stapel (m.), stapeln; stacking: Stapeln; focus stacking: Fokus-Stacking
#   output, result      Ergebnis
#   master frame        Referenzaufnahme
#   alignment           Ausrichtung; shift, scale, rotation: Verschiebung, Skalierung, Drehung
#   framing             Bildausschnitt
#   pyramid             Pyramide
#   depth map           Tiefenkarte
#   weighted average    gewichteter Mittelwert
#   wavelet             Wavelet
#   slab                Teilstapel
#   tile                Kachel
#   grit                Korn (setting-grit, which lessens it when raised: Kornglättung)
#   contrast threshold  Kontrastschwelle
#   halo                Halo
#   focus, in focus     Fokus, scharf; sharpness: Schärfe; sharpening: Schärfen
#   retouch             Retusche, retuschieren
#   brush, stroke, dab  Pinsel, Strich, Tupfer
#   source              Quelle
#   layer               Ebene
#   adjustment          Anpassung; a setting is an Einstellung, so that the two aren't confused
#   mask                Maske; feather: weiche Kante; subject: Motiv; range: Bereich
#   develop (RAW)       entwickeln, Entwicklung
#   preset              Vorgabe
#   job                 Auftrag
#   preview             Vorschau
#   filmstrip           Filmstreifen
#   focusing rail       Schiene
#   display             Bildschirm
#   trash               Papierkorb
#   to remove           entfernen; to delete for good: löschen

untitled = Unbenannt
title-unsaved = { $name } (nicht gespeichert)

## Menus

menu-file = Datei
menu-edit = Bearbeiten
menu-stack = Stapel
menu-view = Ansicht
menu-language = Sprache (Language)
menu-help = Hilfe
menu-recent = Zuletzt geöffnet
menu-recent-none = Keine zuletzt geöffneten Projekte
menu-about = Über { $name }

## Actions: menu items, the command palette and Help > Shortcuts

action-new = Neues Projekt
action-open = Projekt öffnen…
action-add-frames = Aufnahmen hinzufügen…
action-import-stacks = Stapel aus einem Ordner importieren…
action-import-stacks-web = Stapel aus Dateien importieren…
action-save = Speichern
action-save-as = Speichern unter…
action-close = Projekt schließen
action-quit = Beenden
action-undo = Rückgängig
action-undo-named = Rückgängig: { $what }
action-redo = Wiederholen
action-redo-named = Wiederholen: { $what }
action-palette = Befehlspalette…
action-align = Aufnahmen ausrichten
action-preview = Stapelvorschau
action-stack = Aufnahmen stapeln
action-cancel-jobs = Laufende Aufträge abbrechen
action-zoom-fit = An Fenster anpassen
action-zoom-100 = Zoom auf 100 %
action-zoom-200 = Zoom auf 200 %
action-zoom-in = Vergrößern
action-zoom-out = Verkleinern
action-next-frame = Nächste Aufnahme
action-previous-frame = Vorherige Aufnahme
action-remove-frame = Aufnahme entfernen
action-toggle-theme = Zwischen dunkel und hell wechseln
action-shortcuts = Tastenkürzel
action-preferences = Einstellungen…
action-brush-smaller = Kleinerer Pinsel
action-brush-larger = Größerer Pinsel

## Workflow tabs

tab-stack = Stapeln
tab-retouch = Retusche
tab-adjust = Anpassen
tab-export = Export
tab-batch = Serienverarbeitung
tab-capture = Fotografieren
capture-workflow = Verwenden Sie die Fokusreihe der Kamera oder ein Tethering-Programm, das jedes Foto in einem überwachten Ordner speichert. Laufende Stapel erscheinen im Betrachter.
capture-windows = Die eingebaute Kamerasteuerung verwendet libgphoto2 unter Linux und macOS; unter Windows verwenden Sie das Tethering-Programm des Kameraherstellers.
capture-help = Ablauf der Aufnahme und Einrichtung der Geräte
capture-input = Überwachter Aufnahmeordner
capture-output = Ergebnisordner
capture-preset = Vorgabedatei oder builtin:id
capture-choose-preset = Mitgelieferte Vorgabe wählen
capture-watch = Ordner überwachen und stapeln
capture-calculator = Schrittweitenrechner (Beugung)
capture-magnification = Abbildungsmaßstab (Bild / Objekt)
capture-aperture = Angegebene Blende (Blendenzahl)
capture-pitch = Pixelabstand des Sensors (µm)
capture-calculate = Schrittweite berechnen
capture-use-step = Empfohlenen Schienenabstand verwenden
capture-rail = Serielle Schiene
capture-port = Serieller Anschluss
capture-baud = Baudrate
capture-arduino = Zeilenprotokoll für Eigenbau-Arduino
capture-marlin = Marlin-G-Code (X-Achse)
capture-zaber = Zaber ASCII (nicht verfügbar)
capture-calibration = Mikrometer pro Steuerungsschritt
capture-travel = Verfahrgrenze ab Nullpunkt (µm)
capture-zero = Legen Sie vor dem Verbinden einen sicheren physischen Nullpunkt fest. Nach einem Stopp muss an einem bekannten Nullpunkt neu verbunden werden.
capture-connect-rail = Schiene verbinden
capture-disconnect-rail = Schiene trennen
capture-jog = Schiene um einen Schritt bewegen
capture-camera = Kamera und Objektiv
capture-focus-note = Schalten Sie den kontinuierlichen Autofokus aus und berühren Sie den Fokusring nicht. Setzen Sie die Marken nach jeder unsicheren Bewegung zurück. Objektivimpulse haben keinen kalibrierten physischen Abstand.
capture-connect-camera = Kamera verbinden
capture-disconnect-camera = Kamera trennen
capture-live-view = Live-Ansicht aktualisieren
capture-near = Einen Impuls näher fokussieren
capture-far = Einen Impuls weiter fokussieren
capture-mark-near = Nahpunkt markieren
capture-mark-far = Fernpunkt markieren
capture-invalidate = Objektivmarken zurücksetzen
capture-frames = Fotos (einschließlich beider Objektivendpunkte)
capture-step = Schienenabstand (µm, mit Vorzeichen)
capture-settle = Beruhigungszeit nach der Bewegung (ms)
capture-timeout = Zeitlimit für externe Aufnahmen (ms)
capture-lens = Reihe zwischen den Objektivmarken
capture-controller = Auslösung über die Steuerung und Tethering-Datei
capture-external = An jeder Position auf ein externes Foto warten
capture-built-in = Aufnahme mit eingebauter Kamerasteuerung
capture-start = Reihe aufnehmen und stapeln
capture-stop = Aufnahme stoppen
capture-progress = Gestapelte Aufnahmen: { $frames }
capture-preset-insect = Insekten-Makro
capture-preset-product = Produktfoto
capture-preset-landscape = Landschaft
capture-preset-microscope = Mikroskop

## Jobs

job-cancel = Abbrechen
job-cancelling = Wird abgebrochen…
job-eta = { $stage }, noch { $time }

## Status line

notice-dismiss = Schließen
notice-saved-as = Gespeichert als { $path }
notice-no-stacks = In diesem Ordner wurden keine Stapel gefunden.
notice-no-stacks-web = Unter diesen Dateien wurden keine Stapel gefunden.
notice-exported = { $count ->
    [one] Eine Datei
   *[other] { $count } Dateien
} nach { $folder } exportiert
notice-downloaded = { $count ->
    [one] Eine Datei
   *[other] { $count } Dateien
} heruntergeladen
web-files-too-large = Diese Dateien belegen { $size } GB, und die Seite enthält schon { $held } GB: Eine Browserseite kann { $limit } GB an Dateien aufnehmen. Fügen Sie weniger oder kleinere Aufnahmen hinzu (zum Beispiel JPEG statt TIFF), oder stapeln Sie sie in der Desktop-App.
device-gpu = GPU: { $name }
device-cpu = CPU

## Frame list

frames-heading = Aufnahmen
frames-empty = Ziehen Sie Aufnahmen oder einen Ordner hierher, oder fügen Sie sie hinzu:
frames-empty-web = Ziehen Sie Aufnahmen hierher, oder fügen Sie sie hinzu:
frames-enabled = Diese Aufnahme in Stapeln verwenden
frames-check = { $missing ->
    [0] { $changed ->
        [one] Die Datei einer Aufnahme hat sich seit dem Hinzufügen geändert.
       *[other] Die Dateien von { $changed } Aufnahmen haben sich seit dem Hinzufügen geändert.
    }
    [one] Die Datei einer Aufnahme fehlt{ $changed ->
        [0] .
       *[other] , und { $changed } haben sich geändert.
    }
   *[other] Die Dateien von { $missing } Aufnahmen fehlen{ $changed ->
        [0] .
       *[other] , und { $changed } haben sich geändert.
    }
}

flag-limit = Grenze
flag-limit-help = Die Ausrichtung hat eine Grenze erreicht (Verschiebung, Skalierung oder Drehung) und hätte sie überschritten.
flag-low-score = niedrige Übereinstimmung
flag-low-score-help = Die Aufnahme stimmt mit ihrer Nachbarin weniger gut überein als die Mindestübereinstimmung.
flag-repeating-pattern = Wiederholungsmuster
flag-repeating-pattern-help = Ein sich wiederholendes Muster passt an mehreren Stellen: Die Ausrichtung kann um eine Periode danebenliegen.
flag-no-match = keine Übereinstimmung
flag-no-match-help = Die Aufnahme hat kein Detail mit ihrer Nachbarin gemeinsam.
flag-not-refined = nicht verfeinert
flag-not-refined-help = Die Verfeinerung an der Referenzaufnahme passte nicht gut genug; die verkettete Schätzung bleibt.
flag-out-of-focus = unscharf
flag-out-of-focus-help = Die Aufnahme hat kein scharfes Detail. Sie wird nur markiert: Lassen Sie sie weg, wenn sie nichts beiträgt.
flag-moved = bewegt
flag-moved-help = Ein Teil des Motivs hat sich gegenüber der benachbarten Aufnahme bewegt.
flag-off-trend = abweichend
flag-off-trend-help = Verschiebung, Skalierung oder Drehung der Aufnahme weichen weit von dem ab, was ihre Nachbarinnen vorhersagen, in einem Stapel, der sich sonst gleichmäßig von Aufnahme zu Aufnahme ändert: Sie steht nicht in der Fokusreihenfolge (Nach Skalierung sortieren stellt sie an ihren Platz), die Kamera wurde angestoßen, oder die Ausrichtung ist verrutscht. Spielen Sie den Filmstreifen an dieser Stelle ab, und lassen Sie die Aufnahme weg, wenn sie nicht passt.
frame-master-help = Die Aufnahme, an der die anderen ausgerichtet werden, gewählt durch die Verarbeitungsreihenfolge. Klicken Sie mit der rechten Maustaste auf eine Aufnahme, um stattdessen sie zur Referenz zu machen.
frame-master-chosen-help = Die Aufnahme, an der die anderen ausgerichtet werden, von Ihnen gewählt. Klicken Sie sie mit der rechten Maustaste an, damit der Stapel wieder selbst wählt.
frame-make-master = Zur Referenz machen
tip-make-master = Richtet die anderen Aufnahmen an dieser aus: Sie werden an ihre Helligkeit und Farbe angeglichen. Ein bereits ausgerichteter Stapel wird auf sie umgestellt, ohne die Aufnahmen zu lesen.
frame-master-automatic = Den Stapel die Referenz wählen lassen
tip-master-automatic = Die Verarbeitungsreihenfolge wählt die Referenz wieder: standardmäßig die Aufnahme am engen Ende des Stapels.

## Stack tab

stack-no-project = Öffnen Sie ein Projekt oder fügen Sie Aufnahmen hinzu, um zu beginnen.
step-frames = 1. Aufnahmen: { $count }
step-align = 2. Ausrichten
step-stack = 3. Stapeln
stack-align = Ausrichten
tip-align = Richtet die Aufnahmen aneinander aus und korrigiert, was unter Ausrichtung angehakt ist.
stack-check-frames = Aufnahmen prüfen
tip-check-frames = Liest die Aufnahmen, um zu prüfen, dass alle gleich groß sind, und verwendet sie wie aufgenommen. Vorschau und Stapeln tun das vorher von selbst.
align-enabled = Aufnahmen ausrichten
tip-align-enabled = Schalten Sie es aus für Aufnahmen, die schon ein anderes Programm ausgerichtet hat, oder die ohne jede Bewegung und mit einem Objektiv ohne Fokusatmung aufgenommen wurden: Sie werden dann wie aufgenommen gestapelt, ohne die Zeit und die Markierungen der Ausrichtung.
stack-preview = Vorschau
stack-run = Aufnahmen stapeln
stack-show-preview = Vorschau zeigen
tip-preview = Stapelt in wenigen Sekunden eine Version in Viertelgröße, um zu sehen, wie der ganze Stapel aussehen wird. Eine geänderte Einstellung löst das von selbst aus.
tip-stack = Stapelt die ausgerichteten Aufnahmen in voller Größe zu einem neuen Ergebnis, im Hintergrund: Währenddessen können Sie weiter Einstellungen ändern und Vorschauen ansehen.
align-none = Noch nicht ausgerichtet.
align-off = Die Ausrichtung ist ausgeschaltet: Die Aufnahmen werden wie aufgenommen gestapelt.
align-as-shot = { $count ->
    [one] Eine Aufnahme geprüft, wird wie aufgenommen gestapelt.
   *[other] { $count } Aufnahmen geprüft, werden wie aufgenommen gestapelt.
}
align-summary = { $aligned } von { $count } Aufnahmen ausgerichtet, { $flagged } markiert, { $rejected } verworfen.
align-changed = Die Ausrichtungseinstellungen haben sich seit dem Ausrichten geändert: Richten Sie die Aufnahmen erneut aus.
align-develop-changed = Die Entwicklungseinstellungen haben sich seit dem Ausrichten geändert: Richten Sie die Aufnahmen erneut aus.
align-defects-changed = Die Maske für Staub und Hotpixel hat sich seit dem Ausrichten geändert: Richten Sie die Aufnahmen erneut aus.
align-moved = Die Reihenfolge der Aufnahmen hat sich seit dem Ausrichten geändert: Richten Sie sie erneut aus.
align-order-changed = Die Verarbeitungsreihenfolge hat sich geändert: Ausrichten ordnet den Stapel neu, ohne die Aufnahmen zu lesen.
align-out-of-order = { $count ->
    [one] Eine Aufnahme steht nicht in der Reihenfolge ihres Abbildungsmaßstabs: Der Stapel steht nicht in der Fokusreihenfolge.
   *[other] { $count } Aufnahmen stehen nicht in der Reihenfolge ihres Abbildungsmaßstabs: Der Stapel steht nicht in der Fokusreihenfolge.
}
align-sort = Nach Skalierung sortieren
tip-align-sort = Bringt die Aufnahmen in die Reihenfolge ihres Abbildungsmaßstabs, die ihre Fokusreihenfolge ist, und richtet sie erneut aus. Bis dahin wird jede Aufnahme an einer Nachbarin ausgerichtet, die ihr im Fokus nicht am nächsten liegt, und ein enger Bildausschnitt behält womöglich das Bildfeld einer Aufnahme, die nicht die engste ist.
align-missing = { $count ->
    [one] Eine Aufnahme ist noch nicht ausgerichtet: Richten Sie erneut aus.
   *[other] { $count } Aufnahmen sind noch nicht ausgerichtet: Richten Sie erneut aus.
}
learn-more = Mehr erfahren
help-title = Hilfe
help-missing = Diese Version der Anleitung hat keinen solchen Abschnitt.
help-online = Die ganze Anleitung online öffnen

stack-method = Methode
method-pyramid = Pyramide
method-depth-map = Tiefenkarte
method-average = Gewichteter Mittelwert
method-wavelet = Wavelet
method-both = Beide (Pyramide und Tiefenkarte)
tip-method-pyramid = Wählt Skala für Skala das schärfste Detail. Der beste Allrounder, und am besten dort, wo nahe und ferne Details sich überlagern, wie Haare, Borsten und Fühler. Kann Kontrast und Rauschen etwas erhöhen.
tip-method-depth-map = Nimmt jedes Pixel aus der Aufnahme, in der es am schärfsten ist. Behält Farben und glatte Hintergründe genau wie aufgenommen und braucht eine Kontrastschwelle. Am besten für Motive ohne sich überlagernde Details; an Kanten kann sie Halos hinterlassen.
tip-method-average = Mischt alle Aufnahmen, jede nach ihrer Schärfe gewichtet. Schnell und glatt, aber weicher als die anderen. Für schnelle Ergebnisse oder einfache Motive.
tip-method-wavelet = Wählt Skala für Skala das schärfste Detail, wie die Pyramide, und behält etwas mehr vom feinsten Detail, bei etwa gleichem Rauschen. Stapelt nur auf der CPU, um ein Mehrfaches langsamer als die Pyramide.
tip-method-both = Erstellt aus denselben Aufnahmen ein Pyramiden- und ein Tiefenkarten-Ergebnis, um sie zu vergleichen oder das eine aus dem anderen zu retuschieren.

setting-radius = Radius
setting-smoothing = Glättung
tip-radius = Wie groß die Fläche in Pixeln ist, über die die Schärfe gemessen wird. Erhöhen Sie ihn, wenn Rauschen für Detail gehalten wird; verringern Sie ihn, um feine Details wie dünne Haare zu behalten.
tip-smoothing = Wie allmählich das Ergebnis von einer Aufnahme zur nächsten übergeht, in Pixeln. Erhöhen Sie sie, um Nahtstellen und Halos zu verbergen; verringern Sie sie, wenn feines Detail verschmiert wirkt.
tip-radius-pyramid = Die Pyramidenmethode hat weder Radius noch Glättung: Sie wählt das Detail Skala für Skala. Ihre wichtigste Einstellung, Kornglättung, steht unter Erweitert.
tip-radius-wavelet = Die Wavelet-Methode hat weder Radius noch Glättung: Sie wählt das Detail Skala für Skala. Ihre Einstellungen stehen unter Erweitert.

align-terms = Ausrichtung
align-shift = Verschiebung
align-scale = Skalierung
align-rotation = Drehung
align-brightness = Helligkeit
tip-align-shift = Korrigiert Aufnahmen, die sich seitlich oder nach oben und unten verschoben haben. Lassen Sie es an, außer die Kamera war fixiert und das Motiv kann sich nicht bewegen.
tip-align-scale = Korrigiert die Änderung des Abbildungsmaßstabs, wenn sich der Fokus bewegt (Fokusatmung) oder eine Schiene die Kamera bewegt. Für die meisten Stapel eingeschaltet lassen.
tip-align-rotation = Korrigiert Aufnahmen, die sich leicht gedreht haben. Schalten Sie es für Stapel auf einer Schiene aus, die sich nicht drehen kann: Die Ausrichtung wird schneller und stabiler.
tip-align-brightness = Gleicht die Helligkeit jeder Aufnahme an die der Referenz an, bei flackerndem Licht oder abdriftender Belichtung.
align-white-balance = Weißabgleich
tip-align-white-balance = Gleicht die Farbe jeder Aufnahme an die der Referenz an, bei JPEGs mit automatischem Weißabgleich oder Licht, das seine Farbe ändert. Ändert die Farbe, nicht die Helligkeit.

setting-framing = Bildausschnitt
framing-narrow = Eng
framing-wide = Weit
framing-common = Gemeinsam
tip-framing-narrow = Beschneidet auf das Bildfeld am engen Ende des Stapels: Jede Aufnahme deckt jedes Pixel ab. Die sichere Voreinstellung.
tip-framing-wide = Behält das weiteste Bildfeld: Die Ränder stammen aus weniger Aufnahmen, und Teile, die keine Aufnahme abdeckt, sind transparent.
tip-framing-common = Beschneidet auf das, was alle Aufnahmen nach der Ausrichtung abdecken.

advanced = Erweitert
setting-grit = Kornglättung
tip-grit = Wie stark das feinste Detail aus den schärfsten Aufnahmen gemischt statt aus der einzelnen schärfsten genommen wird. Erhöhen Sie sie, um körniges Rauschen in glatten Flächen zu verringern; verringern Sie sie für knackigere feine Textur.
setting-range-limit = Bereichsgrenze
tip-range-limit = Hält jedes Pixel innerhalb der Helligkeit, die die Aufnahmen dort haben, was die Halos und Überschwinger verhindert, die die Pyramidenmethode erzeugen kann. Nur verringern, um mehr Kontrast zuzulassen.
setting-levels = Stufen
tip-levels = Wie viele Detailskalen die Pyramide hat (0 wählt nach der Bildgröße). Muss selten geändert werden.
setting-tone = Tonwerte
tone-compress = Komprimieren
tone-clip = Abschneiden
tone-keep = Behalten (ungeclippt)
tip-tone = Was mit den wenigen Werten geschieht, die die Pyramide über Weiß oder Schwarz hinausschiebt: weich zurückkomprimiert, abgeschnitten oder für die spätere Bearbeitung in einer 32-Bit-Datei behalten.
setting-decisions = Entscheidungen
decisions-luminance = Nach Luminanz
decisions-channels = Nach Kanal
tip-decisions = Ob das schärfste Detail einmal für alle Farben gewählt wird oder für jeden Farbkanal einzeln. Nach Kanal kann gegen Farbsäume helfen, aber Farben verschieben.
setting-noise-floor = Rauschgrenze
tip-noise-floor = Wie verrauscht die Aufnahmen sind, in Prozent von Weiß (0 schaltet es aus). Feines Detail, das schwächer ist, gilt als Rauschen und wird aus mehreren Aufnahmen gemischt, statt aus der verrauschtesten genommen. Erhöhen Sie sie für Aufnahmen mit hoher ISO; zu hoch, weicht sie feines Detail auf.
setting-window = Fenster
window-small = 3 px
window-large = 5 px
tip-window = Über wie viele Pixel Breite die Wavelet-Methode das Detail misst. 3 folgt feinem Detail am genauesten; 5 ignoriert mehr Rauschen.
setting-lowpass = Grobe Tonwerte
lowpass-focus = Aus scharfen Aufnahmen
lowpass-average = Mittelwert
lowpass-select = Meistgewählte Aufnahme
tip-lowpass = Woher die Wavelet-Methode die groben Tonwerte nimmt: aus den an jeder Stelle scharfen Aufnahmen (Standard), aus dem Mittelwert aller Aufnahmen (der dunkle Objekte aufhellen kann) oder aus der am häufigsten gewählten Aufnahme (die auf glatten Hintergründen Flecken zeigen kann).
setting-wavelet = Filter
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = Der Wavelet-Filter. Bior 2.2, der Standard, ist symmetrisch und lässt Kanten an ihrem Platz; Daubechies 2 ist eine Alternative zum Vergleichen.
setting-consistency = Konsistenzfilter
tip-consistency = Ersetzt vereinzelte Wahlen einer Aufnahme, die Rauschen verursacht, durch die ringsum gewählte Aufnahme. Eingeschaltet lassen.
setting-power = Stärke
tip-power = Wie stark sich die schärfste Aufnahme in der Mischung durchsetzt. Erhöhen für ein knackigeres Ergebnis, verringern für ein weicheres.
threshold-when-stacking = Ihre Kontrastschwelle wird beim Stapeln festgelegt.

align-heading = Ausrichtung
align-refine = An der Referenz verfeinern
tip-align-refine = Richtet jede Aufnahme noch einmal direkt an der Referenzaufnahme aus, damit sich kleine Fehler entlang eines langen Stapels nicht aufsummieren, und behält eine Aufnahme, die zur Referenz passt, wo ihre Nachbarin sie verworfen hätte. Hilft am meisten bei kurzen Stapeln ähnlicher Aufnahmen.
align-max-shift = Größte Verschiebung (%)
align-max-scale = Größte Skalierungsänderung (%)
align-max-rotation = Größte Drehung (°)
tip-align-limits = Wie weit die Ausrichtung eine Aufnahme gegenüber der Referenz verschieben, skalieren oder drehen darf. Erhöhen Sie eine Grenze, wenn Aufnahmen markiert werden, weil sie sie erreichen.
align-min-score = Mindestübereinstimmung
tip-align-min-score = Wie gut eine Aufnahme zu ihrer Nachbarin passen muss, um als ausgerichtet zu gelten, von 0 bis 1. Verringern Sie sie für schwierige, detailarme Stapel.
align-reject = Gescheiterte Aufnahmen verwerfen
tip-align-reject = Lässt die Aufnahmen weg, deren Ausrichtung gescheitert ist oder eine Grenze erreicht hat. Ausgeschaltet werden sie nur markiert.
align-resolution = Auflösung der Ausrichtung
tip-align-resolution = Die Größe in Pixeln, auf die die Aufnahmen für die Ausrichtung verkleinert werden. Die Ausrichtung ist bereits subpixelgenau; höhere Werte kosten Zeit bei wenig Gewinn.
align-automatic-order = Am engen Ende beginnen
tip-align-automatic-order = Richtet vom Ende des Stapels mit dem engeren Bildfeld aus, damit jede Aufnahme das Ergebnis abdeckt.
align-reverse-order = Reihenfolge umkehren
tip-align-reverse-order = Verarbeitet den Stapel von seinem anderen Ende.
align-min-sharp = Unschärfegrenze
tip-align-min-sharp = Markiert Aufnahmen mit weniger scharfem Detail als diesem, etwa die unscharfen am Anfang und Ende eines Stapels, damit Sie sie weglassen können.
align-min-motion = Kleinste markierte Bewegung (px)
tip-align-min-motion = Markiert Aufnahmen, in denen sich ein Teil des Motivs um mindestens so viele Pixel gegenüber der vorigen Aufnahme bewegt hat, dort, wo die Aufnahme scharf ist.
align-detect-defects = Staub und Hotpixel erkennen
tip-align-detect-defects = Findet Staub und Hotpixel, die in jeder Aufnahme an derselben Stelle bleiben, und retuschiert sie vor dem Ausrichten weg.
stack-reset = Stapeleinstellungen zurücksetzen
align-reset = Ausrichtungseinstellungen zurücksetzen

threshold-title = Kontrastschwelle
threshold-text = Schwarze Bereiche liegen unter der Schwelle: zu glatt oder unscharf, um zu erkennen, welche Aufnahme am schärfsten ist, daher wird ihre Tiefe aus der Umgebung aufgefüllt. Erhöhen Sie sie, bis Rauschen und glatter Hintergrund schwarz werden, während das Detail des Motivs sichtbar bleibt.
threshold-auto = Automatisch
threshold-percentile = Perzentil
threshold-level = Wert
tip-threshold-mode = Automatisch wählt eine Schwelle aus dem Bild; Perzentil füllt mindestens diesen Anteil des Bildes; Wert legt den Kontrast direkt fest.
tip-threshold = Ziehen Sie, um die Schwelle zu erhöhen oder zu senken; das Bild folgt.
threshold-measuring = Schärfe wird gemessen…
threshold-below = { $share } % des Bildes liegen unter der Schwelle.
threshold-continue = Weiter

outputs-heading = Ergebnisse
output-compare = Vergleichen
tip-compare = Wählen Sie zwei Ergebnisse, um sie nebeneinander oder mit einer Trennlinie zu vergleichen.
compare-split = Geteilt
compare-side = Nebeneinander
compare-hint = Wählen Sie zwei Ergebnisse zum Vergleichen.
made-auto = automatische Schwelle
made-percentile = füllt { $value } %
made-level = Schwelle { $value }

## Filmstrip

film-play = Abspielen
film-stop = Stopp
film-as-shot = Wie aufgenommen
film-aligned = Ausgerichtet
film-crop = 100-%-Ausschnitt
film-crop-make = Bei 100 % ausschneiden
tip-film-crop = Liest jede Aufnahme in voller Größe und schneidet den Bereich, den der Betrachter zeigt, ausgerichtet aus, damit der Filmstreifen Bewegungen von wenigen Pixeln zeigt, die die kleinen Vorschauen verbergen. Dauert etwa so lange wie das einmalige Lesen der Aufnahmen.
tip-film-crop-play = Spielt die 100-%-Ausschnitte statt der kleinen Vorschauen ab.
tip-film = Ziehen Sie über den Miniaturen nach oben und unten, um den Stapel Aufnahme für Aufnahme abzuspielen und zu sehen, was sich zwischen den Aufnahmen bewegt hat. Escape kehrt zum Betrachter zurück.
film-thumbnail = Vorschau von { $name }
tip-film-as-shot = Spielt die Aufnahmen wie aufgenommen statt ausgerichtet ab: Die Korrekturen der Ausrichtung erscheinen dann als Bewegung.
film-caption = Aufnahme { $index } von { $count }: { $name } ({ $how })
quality-master = Referenz
quality-rejected = verworfen
quality-score = Übereinstimmung { $score }
quality-tip = Übereinstimmung { $score } · Verschiebung { $x }, { $y } px · Skalierung { $scale } % · Drehung { $rotation }° · Helligkeit ×{ $gain }
quality-tip-white-balance = Weißabgleich: Rot ×{ $red } · Grün ×{ $green } · Blau ×{ $blue }

## Retouch tab

retouch-nothing = Stapeln Sie zuerst die Aufnahmen: Die Retusche malt auf ein Ergebnis.
retouch-output = Ergebnis
retouch-pick-output = Ergebnis wählen
retouch-opening = Ergebnis wird zur Retusche geöffnet…
retouch-repainting = Quellen werden geladen, um die Striche neu zu malen…
retouch-hint = Wählen Sie im rechten Bereich ein Ergebnis zum Retuschieren.
retouch-layers = Ebenen
retouch-no-layers = Noch keine Ebenen: Der erste Strich legt eine an.
retouch-layer = { $name } ({ $strokes ->
    [one] ein Strich
   *[other] { $strokes } Striche
})
retouch-left-out = { $strokes ->
    [one] Ein Strich von { $layer } malt
   *[other] { $strokes } Striche von { $layer } malen
} aus { $why ->
    [frame-removed] Aufnahme { $source }, die aus dem Projekt entfernt wurde
    [frame-not-aligned] Aufnahme { $source }, die die Ausrichtung nicht mehr enthält
   *[output-removed] Ergebnis { $source }, das entfernt wurde
}: { $strokes ->
    [one] Er wird
   *[other] Sie werden
} beim Neumalen der Striche ausgelassen.
tip-left-out = Das angezeigte Ergebnis kann diese Striche noch enthalten, gemalt, als ihre Quelle noch da war. Rückgängig, das Ausblenden einer Ebene und der Export malen die Striche neu, ohne sie; die Aufnahme wieder hinzuzufügen und erneut auszurichten bringt sie zurück.
tip-layer-visible = Die Striche dieser Ebene ein- oder ausblenden.
tip-layer-active = Striche kommen auf diese Ebene.
retouch-add-layer = Ebene hinzufügen
retouch-remove-layer = Ebene entfernen
retouch-source = Quelle
retouch-standin = Quelle: Vorschau, während die Aufnahme lädt
retouch-source-frame = Aufnahme: { $name }
retouch-source-output = Ergebnis: { $name }
retouch-source-none = Noch keine Quelle: Wählen Sie eine Aufnahme oder ein Ergebnis, oder klicken Sie mit Strg ins Ergebnis.
retouch-source-loading = Quelle wird geladen…
retouch-frame = Aufnahme
retouch-other-output = Anderes Ergebnis
retouch-pick = Wählen…
retouch-follow = Der schärfsten Aufnahme folgen
tip-follow = Solange der Zeiger auf einem Punkt des Ergebnisses ruht, wird die Aufnahme zur Quelle, in der dieser Punkt am schärfsten ist.
retouch-jump-hint = Strg+Klick auf einen Punkt des Ergebnisses verwendet die Aufnahme, in der er am schärfsten ist.
retouch-map = Schärfste Aufnahmen kartieren
tip-map = Misst einmal die Schärfe der Aufnahmen, damit ein Klick auf einen Punkt zur Aufnahme springen kann, in der er am schärfsten ist.
retouch-mapping = Schärfste Aufnahmen werden kartiert…
retouch-brush = Pinsel
brush-details = Details
brush-pixels = Pixel
brush-darken = Abdunkeln
brush-lighten = Aufhellen
brush-eraser = Radierer
tip-brush-details = Malt das Detail der Quelle, Helligkeit und Farbe an das Ergebnis angeglichen, damit sich die Striche einfügen, mit harter Kante, wo feines Detail ist. Der Pinsel für die meisten Retuschen.
tip-brush-pixels = Malt die Quelle genau so, wie sie ist, mit der eingestellten Härte.
tip-brush-darken = Malt die Quelle nur dort, wo sie dunkler als das Ergebnis ist: dunkle Borsten oder Haare vor hellem Hintergrund.
tip-brush-lighten = Malt die Quelle nur dort, wo sie heller als das Ergebnis ist: helle Haare vor dunklem Hintergrund.
tip-brush-eraser = Holt das Ergebnis zurück, wie es gestapelt wurde.
brush-size = Größe
tip-brush-size = Der Durchmesser des Pinsels in Pixeln des Ergebnisses. [ und ] verkleinern und vergrößern ihn.
brush-hardness = Härte
tip-brush-hardness = Wie viel des Pinsels voll malt, bevor seine Kante ausläuft: niedrig für eine weiche Kante, die sich einfügt, hoch für eine scharfe.
brush-opacity = Deckkraft
tip-brush-opacity = Wie stark ein Strich malt.
brush-pressure = Stiftdruck verwenden
tip-brush-pressure = Der Druck eines Stifts verkleinert den Pinsel, wo das System ihn meldet (Windows).
retouch-boost = Aufhellung
tip-boost = Zeigt beide Bilder heller, um in dunklen Bereichen zu arbeiten. Ändert nur, was Sie sehen, nicht das Ergebnis.

## Export tab

export-nothing = Stapeln Sie zuerst die Aufnahmen: Jeder Stapel ist ein Ergebnis zum Exportieren.
export-settings = Exporteinstellungen
export-format = Format
tip-export-format = TIFF zum Bearbeiten; PNG verlustfrei fürs Web; JPEG zum Teilen; DNG, um den Stapel als RAW-Datei zu entwickeln; OpenEXR für Compositing, in 32-Bit-Gleitkomma.
export-depth = Farbtiefe
tip-export-depth = 16 Bit erhalten glatte Verläufe bei späterer Bearbeitung; 8 Bit genügen für ein fertiges Bild; 32-Bit-Gleitkomma behält jeden Wert und den erweiterten Bereich; 16-Bit-Gleitkomma behält den erweiterten Bereich in einer etwa halb so großen Datei, auf etwa drei Stellen genau.
export-depth-8 = 8 Bit
export-depth-16 = 16 Bit
export-depth-32 = 32 Bit Gleitkomma
export-depth-16-float = 16 Bit Gleitkomma
export-compression = Komprimierung
tip-tiff-compression = Deflate und LZW verlieren nichts und erzeugen kleinere Dateien; unkomprimierte Dateien öffnen sich in jedem Programm.
tip-exr-compression = ZIP passt für die meisten Bilder, PIZ für verrauschte; keine verliert etwas.
tip-dng-compression = Verlustfreies JPEG (16-Bit-Dateien) und Deflate (32-Bit-Gleitkomma-Dateien) erzeugen kleinere Dateien, die nichts verlieren.
compression-none = Keine
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP, zeilenweise
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = Verlustfreies JPEG
export-exr-half = Halbe Genauigkeit
tip-exr-half = 16-Bit-Gleitkomma: halb so groß, weniger genau.
export-jpeg-quality = Qualität
tip-jpeg-quality = 90 bis 95 für ein Bild zum Behalten, 75 bis 85 fürs Web.
export-subsampling = Farbdetail
tip-jpeg-subsampling = Volles Farbdetail (4:4:4) erhält feine farbige Kanten; 4:2:0 erzeugt kleinere Dateien.
subsampling-444 = Voll (4:4:4)
subsampling-422 = Halb waagerecht (4:2:2)
subsampling-420 = Viertel (4:2:0)
export-dng-look = Darstellung
tip-dng-look = Gerendert behält die Farben, wie der Stapel sie hat; roh überlässt sie dem RAW-Entwickler.
dng-look-rendered = Gerendert
dng-look-raw = Roh
export-dng-preview = Vorschau einbetten
tip-dng-preview = Ein kleines Bild am Anfang der Datei, das Dateibrowser zeigen, ohne sie zu entwickeln.
export-extended-range = Erweiterten Bereich behalten
tip-extended-range = Behält die Werte des Stapels jenseits von Schwarz und Weiß, bevor sie in den Bereich gebracht wurden, zum Bearbeiten in Gleitkomma. Nur Gleitkomma-Dateien können sie speichern.
export-profile = Farbprofil
export-profile-input = Profil der Aufnahmen behalten
tip-profile-input = Das Profil, in dem die Aufnahmen aufgenommen oder exportiert wurden, in die Datei eingebettet.
export-profile-srgb = sRGB
tip-profile-srgb = Die Farben des Webs und der meisten Bildschirme: die sicherste Wahl zum Teilen.
export-profile-pro-photo = Großer Farbraum (ProPhoto RGB)
export-profile-rec2020 = Großer Farbraum (Rec. 2020)
tip-profile-wide = Behält gesättigte Farben, die sRGB nicht fassen kann, zum Bearbeiten; vor dem Teilen in sRGB umwandeln.
export-metadata = Metadaten kopieren von Aufnahme
tip-export-metadata = Kamera, Objektiv, Belichtung, Datum, Ort und Stichwörter der Aufnahme, in der Datei.
tip-metadata-frame = Die Aufnahme, von 1 an in der Reihenfolge der Aufnahmeliste gezählt, deren Metadaten die Datei erhält.
export-template = Dateiname
tip-export-template = Der Name der Datei ohne Endung. Die Platzhalter unten werden ausgefüllt.
export-tokens = Platzhalter: { $tokens }
export-alongside = Auch exportieren
export-depth-map = Tiefenkarte
tip-export-depth-map = In welcher Aufnahme jeder Punkt am schärfsten ist, als 16-Bit-Graustufen-TIFF neben dem Ergebnis: für Masken und 3D.
export-confidence-map = Konfidenzkarte
tip-export-confidence-map = Wie sicher die Tiefenkarte an jedem Punkt ist, als 16-Bit-Graustufen-TIFF neben dem Ergebnis.
export-maps-none = Nur Tiefenkarten-Ergebnisse haben eine Tiefenkarte und eine Konfidenzkarte.
export-aligned-frames = Ausgerichtete Aufnahmen
tip-export-aligned-frames = Jede Aufnahme so, wie sie auf die Fläche des Ergebnisses ausgerichtet wurde, als 16-Bit-TIFF-Dateien in einem eigenen Ordner: zum Retuschieren in anderen Programmen.
export-aligned-as-output = Im Format des Ergebnisses
tip-export-aligned-as-output = Schreibt die ausgerichteten Aufnahmen in dem Format, der Farbtiefe, der Komprimierung und dem Farbprofil, die oben für das Ergebnis eingestellt sind, statt als 16-Bit-TIFF: zum Beispiel als JPEG für einen schnellen Blick.
export-pick = Wählen Sie ein Ergebnis zum Exportieren.
export-estimate = { $size } in { $files ->
    [one] einer Datei
   *[other] { $files } Dateien
}
export-estimate-about = Etwa { $size } in { $files ->
    [one] einer Datei
   *[other] { $files } Dateien
}
tip-export-estimate = Die Größe komprimierter Dateien hängt vom Bild ab: Die der Hauptdatei wird an einigen Ausschnitten des Ergebnisses gemessen, was einen Moment dauert, und ist daher nahe dran, aber nicht genau; die der begleitenden Dateien ist geschätzt.
export-overwrite = Vorhandene Dateien ersetzen
tip-export-overwrite = Ausgeschaltet hält ein Export, der eine Datei ersetzen würde, an und sagt, welche.
export-run = Exportieren…
tip-export-run = Schreibt das Ergebnis und was dazugehört in einen Ordner Ihrer Wahl.
export-remove = Ergebnis entfernen

## Presets

menu-presets = Vorgaben
presets-built-in = Mitgelieferte Vorgaben
presets-apply-file = Vorgabedatei anwenden…
presets-save = Als Vorgabe speichern…
presets-save-title = Als Vorgabe speichern
preset-apply-title = { $name } anwenden
preset-apply-groups = Die zu übernehmenden Einstellungen:
preset-apply = Anwenden
preset-name = Name
preset-description = Beschreibung
preset-save-groups = Die zu speichernden Einstellungen:
preset-complete = Alle Einstellungen, auch die Standardwerte
tip-preset-complete = Eingeschaltet ergibt das Anwenden der Vorgabe diese Einstellungen, egal was das Projekt hatte. Ausgeschaltet enthält sie nur, was Sie geändert haben, und legt sich über andere Einstellungen.
preset-save = Speichern…
preset-group-develop = RAW-Entwicklung
preset-group-align = Ausrichtung
preset-group-stack = Stapeln
preset-group-output = Ergebnis
notice-preset-applied = { $name } angewendet.
notice-preset-saved = Vorgabe gespeichert als { $path }
notice-preset-empty = { $name } enthält keine Einstellungen.

## Batch tab

batch-intro = Stapelt jeden Stapel in einem Ordner (einem Ordner mit Stapelordnern oder einem einzigen Ordner mit Aufnahmen, der in Stapel aufgeteilt wird) zu Projekten und Dateien, wie es die Exporteinstellungen der Vorgabe sagen, mit einer Zusammenfassung.
batch-input = Stapelordner
batch-output = Ergebnisordner
batch-preset = Vorgabe
batch-preset-file = Eine Vorgabedatei
batch-preset-path = Vorgabedatei
batch-method = Methode: { $method } (wie im Tab „Stapeln“)
batch-run = Serienverarbeitung starten

## Preferences

prefs-title = Einstellungen
prefs-memory = Arbeitsspeicher
prefs-memory-suggested = Empfohlenen Wert verwenden
prefs-memory-installed = Dieser Computer hat { $installed } GB; { $suggested } MiB werden empfohlen.
prefs-memory-unknown = Der installierte Arbeitsspeicher ist nicht bekannt; { $suggested } MiB werden empfohlen.
prefs-memory-help = Das Stapeln hält seine Arbeit bis zu dieser Menge im Arbeitsspeicher. Darüber hinaus kommt die Arbeit in den Cache-Ordner auf der Festplatte: langsamer, aber großen Stapeln geht nie der Speicher aus. Ein Viertel des installierten Speichers lässt den Rest für das System und Ihre anderen Programme.
prefs-compute = Verarbeitung
prefs-device-auto = Die GPU, wenn sie ihren Test besteht, sonst die CPU
tip-device-auto = Die Grafikkarte stapelt, wenn sie dasselbe berechnet wie die CPU; das wird beim Start von FloraStack geprüft.
prefs-device-cpu = Nur die CPU
tip-device-cpu = Nie die Grafikkarte: wenn ihr Treiber Probleme macht.
prefs-device-gpu = Jede GPU, auch Software-Renderer
tip-device-gpu = Software-Renderer rechnen richtig, aber langsamer als die CPU: zum Testen.
prefs-test-gpu = GPU testen
tip-test-gpu = Führt den Selbsttest der GPU jetzt erneut aus: zum Beispiel nach einem Treiberupdate.
prefs-gpu-passed = Die GPU hat bestanden: { $name }
prefs-gpu-unused = Die CPU stapelt: { $reason }
prefs-cache = Cache
prefs-cache-help = Temporäre Projekte und die Arbeit über den obigen Arbeitsspeicher hinaus kommen hierher. Früher angelegte temporäre Projekte bleiben, wo sie sind.
prefs-cache-projects = Temporäre Projekte
prefs-cache-tiles = Arbeit des Stapelns auf der Festplatte
prefs-cache-project = Cache des geöffneten Projekts
prefs-cache-sources = Für die Retusche transformierte Aufnahmen (im Projekt-Cache)
prefs-source-limit = Für die Retusche transformierte Aufnahmen behalten bis
tip-source-limit = Eine als Retuschequelle verwendete Aufnahme bleibt auf das Ergebnis transformiert in voller Genauigkeit gespeichert (etwa 300 MB bei 24 MP), damit sie schnell wieder gewählt werden kann. Darüber hinaus werden die am längsten nicht verwendeten entfernt; bei Bedarf werden sie neu transformiert, und nichts Gemaltes ändert sich.
prefs-cache-clean = Aufräumen
prefs-orphan-days = Unbenannte Projekte zum Papierkorb anbieten nach
prefs-days = {" "}Tagen
tip-orphan-days = Projekte, denen Sie nie einen Namen gegeben haben, bleiben im Cache-Ordner. Wurde eines so lange nicht verwendet, werden Sie beim Start gefragt, ob es in den Papierkorb soll. Nichts geht ohne Ihre Zustimmung.
prefs-temporary-limit = Unbenannte Projekte behalten bis
prefs-no-limit = keine Grenze
tip-temporary-limit = Wenn die Projekte, denen Sie nie einen Namen gegeben haben, mehr als diese Menge belegen, werden die am längsten nicht verwendeten beim Start ebenfalls zum Papierkorb angeboten, unabhängig von ihrem Alter: Das geöffnete und das zuletzt verwendete bleiben immer. Nichts geht ohne Ihre Zustimmung. 0 für keine Grenze.
drive-removable = Der Cache-Ordner liegt auf einem Wechseldatenträger: Was von dort in den Papierkorb verschoben wird, kann endgültig gelöscht werden.
drive-network = Der Cache-Ordner liegt auf einem Netzlaufwerk: Was von dort in den Papierkorb verschoben wird, kann endgültig gelöscht werden.
tip-cache-clean = Entfernt, was abgestürzte Stapelvorgänge auf der Festplatte hinterlassen haben.
prefs-autosave = Automatisch speichern
prefs-minutes = {" "}Min.
prefs-autosave-help = nach der ersten ungespeicherten Änderung; 0 für nie.
prefs-appearance = Darstellung
prefs-theme = Design
prefs-theme-dark = Dunkel
prefs-theme-light = Hell
prefs-language = Sprache
language-system = Systemsprache ({ $name })
language-beta = { $name } (Beta)
prefs-display = Bildschirmprofil
prefs-display-automatic = Automatisch
tip-display-automatic = Das Profil, das Ihr System für den Bildschirm hat, auf dem das Fenster liegt; es wird neu abgefragt, wenn das Fenster auf einen anderen Bildschirm wechselt.
prefs-display-srgb = sRGB
tip-display-srgb = Bilder als sRGB zeigen, unabhängig vom Bildschirm.
prefs-display-file = Profildatei
tip-display-file = Eine ICC-Profildatei, auf jedem Bildschirm verwendet, etwa eine, die Ihre Kalibrierungssoftware erstellt hat.
prefs-display-help = Wie die Farben des Betrachters für Ihren Monitor aufbereitet werden. Wo das System die Farben selbst verwaltet (die automatische Farbverwaltung von Windows oder HDR), sendet der Betrachter sRGB und überlässt dem System die Umwandlung.
display-profile-using = Bilder werden über { $name } angezeigt.
display-srgb-chosen = Bilder werden als sRGB angezeigt.
display-srgb-system = Bilder werden als sRGB angezeigt: Das System wandelt sie für diesen Bildschirm um.
display-srgb-none = Bilder werden als sRGB angezeigt: Dieser Bildschirm hat kein Profil.
display-srgb-unusable = Bilder werden als sRGB angezeigt: Das Bildschirmprofil ist nicht verwendbar ({ $reason }).
prefs-privacy = Datenschutz
prefs-no-telemetry = { $name } sendet nichts irgendwohin: keine Telemetrie, keine Nutzungsstatistiken, keine Absturzberichte, keine Updateprüfungen. Ihre Fotos und Einstellungen bleiben auf diesem Computer.
prefs-ok = OK

## The viewer

view-hint = Ziehen Sie Aufnahmen, einen Ordner oder ein Projekt hierher.
view-hint-web = Ziehen Sie Aufnahmen hierher.
view-loading = Wird geladen…
drop-hint = Ablegen zum Öffnen oder Hinzufügen

## Banners

orphans-found = { $count ->
    [one] Ein temporäres Projekt, das Sie länger nicht verwendet haben, belegt
   *[other] { $count } temporäre Projekte, die Sie länger nicht verwendet haben, belegen
} { $size } MB.
orphans-trash = In den Papierkorb
orphans-keep = Behalten

## Dialogs

cancel = Abbrechen
close = Schließen
browse = Durchsuchen…
unsaved-title = Ungespeicherte Änderungen
unsaved-text = Das Projekt hat Änderungen, die nicht gespeichert sind.
unsaved-save = Speichern
unsaved-discard = Nicht speichern
save-as-name = Name
save-as-folder = Im Ordner
save-as-save = Speichern
about-version = Version { $version }
about-text = Freies, quelloffenes Fokus-Stacking. Lizenziert unter der MIT- oder der Apache-2.0-Lizenz.
stacks-title = Gefundene Stapel
stacks-found = { $count } Stapel in diesem Ordner. Wählen Sie einen zum Hinzufügen:
stacks-found-web = { $count } Stapel unter diesen Dateien. Wählen Sie einen zum Hinzufügen:
stacks-stack = { $first } und folgende, { $count } Aufnahmen

## Command palette

palette-hint = Befehl oder Aktion eingeben…
palette-parameters = Parameter:
palette-json = Als JSON bearbeiten
palette-json-tip = Die Parameter als JSON statt im Formular schreiben, oder zum Formular zurückkehren.
palette-form-invalid = Ein JSON-Feld lässt sich nicht lesen: Korrigieren Sie es zuerst.
palette-run = Ausführen
palette-back = Zurück
palette-nothing = Keine Treffer.

## Scientific export and annotation controls

export-scientific = Wissenschaftliche Ergebnisse und Anmerkungen
export-calibrated-depth = Kalibrierte Tiefe (Gleitkomma-TIFF, µm)
export-known-step = Aufnahmeschritt ist bekannt
export-z-step = Schritt mit Vorzeichen
export-z-origin = Z der ersten Aufnahme
export-z-convention = Z folgt der aufgezeichneten Aufnahmereihenfolge, einschließlich deaktivierter oder verworfener Aufnahmen. Negative Schritte kehren die Richtung um.
export-contribution-maps = Beitragskarten je Aufnahme
export-alignment-csv = CSV der Ausrichtungsparameter
export-sidecar-always = Jeder Export enthält eine JSON-Begleitdatei mit Einstellungen, Version und Prüfsummen der Eingaben.
export-calibration = Kalibrierung von Objektiv oder Abbildungsmaßstab
calibration-none = Keine Kalibrierung
calibration-master = Messen Sie die Pixel pro Mikrometer im Bild der Referenzaufnahme der Ausrichtung. Die Skalierung der Fläche wird automatisch angewendet.
calibration-name = Profilname
calibration-profile = Kalibrierungsprofil
calibration-ppm = Pixel pro Mikrometer
calibration-save = Kalibrierung speichern und verwenden
calibration-delete = Profil löschen
export-annotations = Anmerkungsebenen rendern
annotation-remove = Ebene entfernen
annotation-white = Weiße Schrift
annotation-text-size = Texthöhe (px)
annotation-auto-length = Automatische Maßstabslänge
annotation-position = Position
annotation-top-left = Oben links
annotation-top-right = Oben rechts
annotation-bottom-left = Unten links
annotation-bottom-right = Unten rechts
annotation-style = Balkenstil
annotation-solid = Voll
annotation-bracket = Klammer
annotation-x = Horizontale Position
annotation-y = Vertikale Position
annotation-add-scale = Maßstabsbalken hinzufügen
annotation-scale-name = Maßstabsbalken
annotation-label = Beschriftungstext
annotation-add-label = Textbeschriftung hinzufügen
parallax-title = 3D-Modell und Stereo
parallax-relative = Relative Fokustiefe; umkehren, wenn die erste Aufnahme am weitesten entfernt ist. Verdeckte Flächen bleiben Löcher.
parallax-confidence = Mindestkonfidenz
parallax-smoothing = Tiefenglättung
parallax-reverse = Tiefenrichtung umkehren
parallax-relief = Reliefhöhe
parallax-baseline = Stereobasis
parallax-jump = Größter Tiefensprung
parallax-resolution = Größte Bildgröße
parallax-grid = Größtes Netzraster
parallax-frames = Bilder der Animation
parallax-fps = Bilder pro Sekunde
parallax-view = 3D-Vorschau erstellen
parallax-show = 3D-Relief zeigen
parallax-orbit = Ziehen zum Umkreisen, Scrollen zum Zoomen, Doppelklick zum Zurücksetzen.
parallax-glb = GLB exportieren…
parallax-obj = OBJ exportieren…
parallax-parallel = Parallelblick-Paar exportieren…
parallax-cross = Kreuzblick-Paar exportieren…
parallax-anaglyph = Rot-Cyan-Anaglyphe exportieren…
parallax-animation = Wackel-GIF exportieren…
parallax-exported = Parallaxen-Export abgeschlossen.
relief-gpu-needed = Der 3D-Orbit-Betrachter braucht einen wgpu-Renderer.

## The Adjust tab

adjust-nothing = Stapeln Sie zuerst die Aufnahmen: Anpassungen gelten für ein Ergebnis.
adjust-output = Ergebnis
adjust-pick-output = Ergebnis wählen
adjust-opening = Ergebnis wird zum Anpassen geöffnet…
adjust-hint = Wählen Sie im rechten Bereich ein Ergebnis zum Anpassen.
adjust-before = Vorher
tip-adjust-before = Zeigt das Ergebnis, wie es gestapelt wurde, ohne seine Anpassungen und seinen Zuschnitt, zum Vergleichen.
adjust-show-mask = Maske zeigen
tip-adjust-show-mask = Färbt den Bereich der gewählten Maske rot.
adjust-reset = Alles zurücksetzen
tip-adjust-reset = Entfernt alle Anpassungen und Masken dieses Ergebnisses in einem Schritt, den Rückgängig zurücknimmt.
adjust-geometry = Zuschneiden und drehen
adjust-rotate-left = Nach links drehen
tip-adjust-rotate-left = Dreht das Bild um eine Vierteldrehung gegen den Uhrzeigersinn.
adjust-rotate-right = Nach rechts drehen
tip-adjust-rotate-right = Dreht das Bild um eine Vierteldrehung im Uhrzeigersinn.
adjust-mirror-horizontal = Horizontal spiegeln
tip-adjust-mirror-horizontal = Vertauscht links und rechts.
adjust-mirror-vertical = Vertikal spiegeln
tip-adjust-mirror-vertical = Vertauscht oben und unten.
adjust-straighten = Begradigen
tip-adjust-straighten = Dreht das Bild um einen kleinen Winkel, bei höheren Werten im Uhrzeigersinn, und behält den größten Teil ohne leere Ecken.
adjust-crop = Zuschneiden
tip-adjust-crop = Zeigt das ganze Bild mit einem Rahmen um den Teil, der bleibt.
adjust-ratio = Seitenverhältnis
adjust-ratio-free = Frei
adjust-ratio-original = Original
adjust-crop-done = Fertig
tip-adjust-crop-done = Zeigt das zugeschnittene Bild. Eingabe und Escape ebenso.
adjust-crop-reset = Zuschnitt zurücksetzen
tip-adjust-crop-reset = Behält wieder das ganze Bild, nicht begradigt.
adjust-crop-hint = Ziehen Sie an Ecken und Seiten des Rahmens, um seine Größe zu ändern, oder in seinem Inneren, um ihn zu verschieben.
adjust-light = Licht
adjust-color = Farbe
adjust-detail = Details
adjust-exposure = Belichtung
tip-adjust-exposure = Helligkeit in Blendenstufen: +1 ist doppelt so hell.
adjust-contrast = Kontrast
tip-adjust-contrast = Spreizt die Tonwerte um das mittlere Grau, oder rückt sie zusammen.
adjust-highlights = Lichter
tip-adjust-highlights = Helligkeit der hellen Töne; niedriger holt Detail in ihnen zurück.
adjust-shadows = Tiefen
tip-adjust-shadows = Helligkeit der dunklen Töne; höher hellt sie auf.
adjust-whites = Weiß
tip-adjust-whites = Verschiebt den Weißpunkt.
adjust-blacks = Schwarz
tip-adjust-blacks = Verschiebt den Schwarzpunkt.
adjust-temperature = Temperatur
tip-adjust-temperature = Wärmer (höher) oder kühler (niedriger) als das Ergebnis, wie es gestapelt wurde.
adjust-tint = Tönung
tip-adjust-tint = Magenta (höher) oder Grün (niedriger).
adjust-vibrance = Dynamik
tip-adjust-vibrance = Sättigung, die bereits gesättigte Farben schont. Nur für das ganze Bild.
adjust-saturation = Sättigung
tip-adjust-saturation = Sättigung aller Farben gleichermaßen; ganz unten Schwarzweiß.
adjust-texture = Struktur
tip-adjust-texture = Kontrast feiner Details und der Oberflächenstruktur.
adjust-clarity = Klarheit
tip-adjust-clarity = Kontrast mittelgroßer Details: mehr Biss bei höheren, mehr Weichheit bei niedrigeren Werten.
adjust-dehaze = Dunst entfernen
tip-adjust-dehaze = Entfernt Dunst oder fügt ihn hinzu.
adjust-sharpening = Schärfen
tip-adjust-sharpening = Wie stark das Bild geschärft wird.
adjust-sharpen-radius = Radius
tip-adjust-sharpen-radius = Die Größe des Details, auf das das Schärfen wirkt, in Pixeln.
adjust-sharpen-detail = Details
tip-adjust-sharpen-detail = Wie stark das Schärfen feines Detail gegenüber Kanten bevorzugt.
adjust-sharpen-masking = Maskieren
tip-adjust-sharpen-masking = Beschränkt das Schärfen auf Kanten und schont glatte Flächen.
adjust-noise-reduction = Rauschreduzierung
tip-adjust-noise-reduction = Glättet Luminanzrauschen.
adjust-noise-detail = Details
tip-adjust-noise-detail = Wie viel Detail die Rauschreduzierung behält.
adjust-color-noise = Farbrauschen
tip-adjust-color-noise = Glättet farbige Sprenkel.
adjust-masks = Masken
adjust-no-masks = Keine Masken: Die Regler oben passen das ganze Bild an.
tip-adjust-mask-visible = Blendet die Anpassungen der Maske ein oder aus.
adjust-mask-unnamed = Maske { $id }
adjust-add-mask = Maske hinzufügen
adjust-remove-mask = Maske entfernen
adjust-shape-subject = Scharfe Bereiche
adjust-shape-background = Weiche Bereiche
adjust-shape-object = Motiv (KI)
adjust-shape-described = Beschrieben (KI)
adjust-object-hint = Klicken Sie im Bild auf das Motiv, um es mit dem KI-Modell auszuwählen.
adjust-shape-ai-background = Hintergrund (KI)
adjust-ai = KI-Auswahl
adjust-model-missing = Die KI-Auswahl braucht Metas SAM-3-Modell (3,4 GB), das FloraStack nicht enthält.
adjust-model-download = Downloadseite
adjust-model-license = SAM-Lizenz
adjust-model-steps = Akzeptieren Sie auf der Downloadseite Metas Lizenz, laden Sie dann model.safetensors, vocab.json und merges.txt in einen gemeinsamen Ordner herunter und wählen Sie ihn hier.
adjust-model-choose = Ordner des Modells wählen…
tip-adjust-model-choose = FloraStack prüft die Dateien (was bei 3,4 GB einen Moment dauert) und merkt sich den Ordner.
adjust-model-checking = Dateien des Modells werden geprüft…
adjust-ai-working = Das KI-Modell arbeitet… Die erste Auswahl lädt das Modell und liest das Bild, was eine Minute dauern kann.
adjust-describe-hint = Was ausgewählt werden soll, auf Englisch: zum Beispiel insect
adjust-describe-select = Auswählen
adjust-object-selected = Vom KI-Modell ausgewählt. Erneut klicken, um etwas hinzuzufügen; Alt+Klick, um einen Teil auszulassen.
adjust-described = Alles, was das KI-Modell als „{ $text }“ erkennt.
adjust-shape-depth = Tiefenbereich
adjust-shape-linear = Linearer Verlauf
adjust-shape-radial = Radialer Verlauf
adjust-shape-brush = Pinsel
adjust-shape-luminance = Luminanzbereich
adjust-shape-color = Farbbereich
adjust-shape-whole = Ganzes Bild
adjust-mask-name = Name
adjust-invert = Umkehren
tip-adjust-invert = Wählt stattdessen aus, was die Maske auslässt.
adjust-refine = Kanten verbessern
tip-adjust-refine = Lässt die Kanten der Maske denen des Bildes folgen.
adjust-amount = Stärke
tip-adjust-amount = Wie stark die Maske ihre Anpassungen anwendet.
adjust-components = Formen
adjust-op-add = Hinzufügen
adjust-op-subtract = Abziehen
adjust-op-intersect = Schnittmenge
adjust-remove-component = Entfernen
tip-adjust-remove-component = Entfernt diese Form aus der Maske.
adjust-add-component = Form hinzufügen
adjust-mask-adjustments = Anpassungen der Maske
adjust-sharpness = Schärfe
tip-adjust-sharpness = Schärft (höher) oder macht weicher (niedriger), wo die Maske auswählt.
adjust-noise = Rauschen
tip-adjust-noise = Verringert das Rauschen (höher), wo die Maske auswählt.
adjust-feather = Weiche Kante
tip-adjust-feather = Wie weich die Ellipse an ihrem Rand ausläuft.
adjust-angle = Winkel
tip-adjust-angle = Die Drehung der Ellipse in Grad.
adjust-luminance-low = Dunkelster
tip-adjust-luminance-low = Der dunkelste voll ausgewählte Ton, in Blendenstufen: 0 liegt acht Stufen unter Weiß, 1 ist Weiß.
adjust-luminance-high = Hellster
tip-adjust-luminance-high = Der hellste voll ausgewählte Ton; bei 1 auch alles Hellere.
adjust-low-feather = Übergang darunter
tip-adjust-low-feather = Wie weit unter dem dunkelsten Ton die Auswahl ausläuft.
adjust-high-feather = Übergang darüber
tip-adjust-high-feather = Wie weit über dem hellsten Ton die Auswahl ausläuft.
adjust-depth-from = Von
tip-adjust-depth-from = Wo der Bereich beginnt: 0 ist die erste Aufnahme des Stapels, 1 die letzte.
adjust-depth-to = Bis
tip-adjust-depth-to = Wo der Bereich endet.
tip-adjust-depth-feather = Wie weit jenseits des Bereichs die Auswahl ausläuft.
adjust-refine-color = Toleranz
tip-adjust-refine-color = Höher wählt nur Farben, die den Proben sehr nahe sind.
adjust-color-samples = { $count ->
    [one] Eine Farbprobe
   *[other] { $count } Farbproben
}
adjust-clear-samples = Proben löschen
adjust-brush-strokes = { $count ->
    [one] Ein Strich
   *[other] { $count } Striche
}
adjust-linear-hint = Ziehen Sie die beiden Griffe im Bild: volle Wirkung am ersten, keine am zweiten.
adjust-brush = Pinsel
adjust-brush-size = Größe
tip-adjust-brush-size = Der Radius des Pinsels, als Anteil der langen Bildseite.
tip-adjust-brush-feather = Wie weich der Rand des Pinsels ausläuft.
adjust-brush-flow = Fluss
tip-adjust-brush-flow = Wie viel jeder Tupfer hinzufügt.
adjust-erase = Löschen
tip-adjust-erase = Nimmt weg, was frühere Striche gemalt haben.
adjust-brush-hint = Ziehen Sie im Bild, um die Maske zu malen.
adjust-pick-color = Farbe aufnehmen
adjust-picking = Klicken Sie ins Bild…
tip-adjust-pick-color = Klicken Sie ins Bild, um die Farbe an dieser Stelle zum Farbbereich hinzuzufügen.
adjust-map-depth = Tiefe kartieren
tip-adjust-map-depth = Misst einmal, welche Aufnahme an jedem Punkt scharf war, für den Tiefenbereich.
adjust-mapping-depth = Tiefe des Stapels wird gemessen…

## What the engine says (locales/en-US/engine.ftl): commands' titles and summaries

command-adjust-addMask-title = Maske hinzufügen
command-adjust-addMask-summary = Fügt eine Maske über denen eines Ergebnisses hinzu, als ein Rückgängig-Schritt.
command-adjust-close-title = Anpassen schließen
command-adjust-close-summary = Schließt das zum Anpassen geöffnete Ergebnis.
command-adjust-crop-title = Zuschneiden und begradigen
command-adjust-crop-summary = Schneidet ein Ergebnis zu oder begradigt es um einen Winkel, in einem Rückgängig-Schritt.
command-adjust-describe-title = KI-Beschreibung
command-adjust-describe-summary = Wählt mit dem KI-Modell alles, was eine Beschreibung im zum Anpassen geöffneten Ergebnis benennt, in eine Maske aus, als ein Rückgängig-Schritt.
command-adjust-get-title = Anpassungen
command-adjust-get-summary = Die Anpassungen eines Ergebnisses: die des ganzen Bildes und die seiner Masken.
command-adjust-mapDepth-title = Tiefe des Stapels kartieren
command-adjust-mapDepth-summary = Misst die Tiefe des zum Anpassen geöffneten Ergebnisses aus der Schärfe seiner Aufnahmen, für seine Tiefenmasken.
command-adjust-mirror-title = Spiegeln
command-adjust-mirror-summary = Spiegelt ein Ergebnis von links nach rechts oder von oben nach unten, in einem Rückgängig-Schritt.
command-adjust-model-title = KI-Modell
command-adjust-model-summary = Ob Metas SAM-3-Modell, das KI-Auswahlen brauchen, installiert ist, und wo.
command-adjust-moveMask-title = Maske verschieben
command-adjust-moveMask-summary = Verschiebt eine der Masken eines Ergebnisses an eine andere Stelle ihrer Reihenfolge, in einem Rückgängig-Schritt.
command-adjust-open-title = Zum Anpassen öffnen
command-adjust-open-summary = Öffnet ein Ergebnis zum Anpassen, damit `adjust.preview` seine Anpassungen zeigen kann.
command-adjust-preview-title = Vorschau der Anpassungen
command-adjust-preview-summary = Rendert das zum Anpassen geöffnete Ergebnis mit seinen Anpassungen, verkleinert auf eine Ansicht.
command-adjust-removeMask-title = Maske entfernen
command-adjust-removeMask-summary = Entfernt eine der Masken eines Ergebnisses, in einem Rückgängig-Schritt.
command-adjust-reset-title = Anpassungen zurücksetzen
command-adjust-reset-summary = Entfernt die Anpassungen und Masken eines Ergebnisses, in einem Rückgängig-Schritt.
command-adjust-rotate-title = Drehen
command-adjust-rotate-summary = Dreht ein Ergebnis in Vierteldrehungen, in einem Rückgängig-Schritt.
command-adjust-sampleColor-title = Farbe aufnehmen
command-adjust-sampleColor-summary = Die Farbe des zum Anpassen geöffneten Ergebnisses an einem Punkt, für eine Farbbereichsmaske.
command-adjust-select-title = KI-Auswahl
command-adjust-select-summary = Wählt mit dem KI-Modell ein Objekt des zum Anpassen geöffneten Ergebnisses durch Klicks darauf in eine Maske aus, als ein Rückgängig-Schritt.
command-adjust-set-title = Anpassungen festlegen
command-adjust-set-summary = Ersetzt die Anpassungen eines Ergebnisses, die des ganzen Bildes und die seiner Masken, in einem Rückgängig-Schritt.
command-adjust-setMask-title = Maske festlegen
command-adjust-setMask-summary = Ersetzt eine der Masken eines Ergebnisses, die mit derselben ID, in einem Rückgängig-Schritt.
command-adjust-setModel-title = Ordner des KI-Modells festlegen
command-adjust-setModel-summary = Prüft einen Ordner mit den Dateien von SAM 3 und merkt ihn sich für KI-Auswahlen.
command-adjust-stroke-title = Pinselstrich
command-adjust-stroke-summary = Malt einen Pinselstrich auf eine Maske, als ein Rückgängig-Schritt.
command-align-get-title = Ausrichtungseinstellungen
command-align-get-summary = Die Einstellungen des Stapels für Ausrichtung, Reihenfolge, Bildausschnitt und Schärfe.
command-align-info-title = Ausrichtung
command-align-info-summary = Die Ausrichtung des Stapels, wie das Projekt sie enthält: die jeder Aufnahme, die Verarbeitungsreihenfolge und die Bildausschnitte des Ergebnisses.
command-align-reset-title = Ausrichtungseinstellungen zurücksetzen
command-align-reset-summary = Setzt jede Ausrichtungseinstellung auf ihren Standardwert zurück.
command-align-run-title = Aufnahmen ausrichten
command-align-run-summary = Richtet die aktivierten Aufnahmen aus und ordnet den Stapel von seinem engen Ende her.
command-align-set-title = Ausrichtungseinstellungen festlegen
command-align-set-summary = Ändert einige der Einstellungen des Stapels für Ausrichtung, Reihenfolge, Bildausschnitt und Schärfe.
command-align-setMaster-title = Zur Referenz machen
command-align-setMaster-summary = Macht eine Aufnahme zur Referenz, an der die anderen ausgerichtet werden, oder lässt den Stapel sie wieder wählen.
command-align-sortByScale-title = Aufnahmen nach Skalierung sortieren
command-align-sortByScale-summary = Bringt die aktivierten Aufnahmen in die Reihenfolge ihrer Skalierung und richtet sie dann in dieser Reihenfolge aus.
command-annotation-get-title = Anmerkungsebenen
command-annotation-get-summary = Listet die nicht destruktiven Anmerkungsebenen eines Ergebnisses auf.
command-annotation-set-title = Anmerkungsebenen festlegen
command-annotation-set-summary = Ersetzt die Anmerkungsebenen eines Ergebnisses in einem Rückgängig-Schritt.
command-batch-run-title = Serienverarbeitung
command-batch-run-summary = Reiht Stapel als getrennte Projekte ein, exportiert ihre Ergebnisse und schreibt eine CSV-Zusammenfassung.
command-cache-info-title = Cache-Größen
command-cache-info-summary = Wie viel die Caches belegen: temporäre Projekte, ausgelagerte Kacheln und der Cache des geöffneten Projekts.
command-cache-removeAbandoned-title = Verwaiste Kacheldateien entfernen
command-cache-removeAbandoned-summary = Entfernt die Kachelordner, die abgestürzte Läufe im Kachelordner hinterlassen haben.
command-cache-setFolder-title = Cache-Ordner festlegen
command-cache-setFolder-summary = Legt temporäre Projekte und ausgelagerte Kacheln in einen Ordner Ihrer Wahl.
command-cache-setSourceLimit-title = Grenze für Retuschequellen festlegen
command-cache-setSourceLimit-summary = Begrenzt den Speicherplatz, den die für die Retusche transformierten Aufnahmen im Projekt-Cache belegen.
command-calibration-get-title = Kalibrierungsprofile
command-calibration-get-summary = Listet die Objektiv- und Maßstabskalibrierungen des Benutzers auf.
command-calibration-set-title = Kalibrierungsprofile speichern
command-calibration-set-summary = Ersetzt die Bibliothek der Kalibrierungsprofile des Benutzers.
command-capture-calculate-title = Schienenschritt berechnen
command-capture-calculate-summary = Empfiehlt einen beugungsbasierten physischen Schienenabstand und erklärt die Abtastung des Sensors.
command-capture-camera-title = Kamera steuern
command-capture-camera-summary = Erkennt, verbindet oder bedient eine unterstützte Kamera in einem Geräteprozess.
command-capture-info-title = Aufnahmegeräte
command-capture-info-summary = Meldet verbundene Geräte, ihre Fähigkeiten und die relativen Objektivmarken.
command-capture-rail-title = Schiene steuern
command-capture-rail-summary = Listet serielle Anschlüsse auf, verbindet eine Schiene, bewegt oder stoppt sie.
command-capture-run-title = Aufnehmen und stapeln
command-capture-run-summary = Nimmt eine Objektiv- oder Schienenreihe in den überwachten Ordner auf und stapelt dabei Vorschauen.
command-compute-info-title = Rechengerät
command-compute-info-summary = Welches Gerät stapelt, die GPU oder die CPU, und warum, und wie viel Speicher das Stapeln verwenden darf.
command-compute-set-title = Rechengerät festlegen
command-compute-set-summary = Wählt, welches Gerät stapelt und wie viel Speicher das Stapeln verwenden darf.
command-compute-test-title = GPU testen
command-compute-test-summary = Prüft die GPU erneut und führt jetzt ihren Selbsttest aus.
command-defects-clear-title = Defektmaske entfernen
command-defects-clear-summary = Entfernt die Defektmaske des Stapels, sodass kein Pixel rekonstruiert wird.
command-defects-detect-title = Staub und Hotpixel erkennen
command-defects-detect-summary = Findet Staub und Hotpixel der aktivierten Aufnahmen und macht sie zur Defektmaske des Stapels.
command-defects-export-title = Defektmaske exportieren
command-defects-export-summary = Schreibt die Defektmaske des Stapels als 8-Bit-PNG mit schwarzen Flecken auf Weiß.
command-defects-import-title = Defektmaske importieren
command-defects-import-summary = Macht ein Bild mit schwarzen Flecken auf Weiß zur Defektmaske des Stapels.
command-defects-info-title = Defektmaske
command-defects-info-summary = Ob der Stapel eine Defektmaske hat, woher sie stammt und was sie maskiert.
command-develop-get-title = Entwicklungseinstellungen
command-develop-get-summary = Die Entwicklungseinstellungen der RAW-Aufnahmen des Stapels, und wie sie ermittelt wurden.
command-develop-reset-title = Entwicklungseinstellungen zurücksetzen
command-develop-reset-summary = Setzt jede Entwicklungseinstellung auf ihren Standardwert zurück.
command-develop-set-title = Entwicklungseinstellungen festlegen
command-develop-set-summary = Ändert einige der Entwicklungseinstellungen der RAW-Aufnahmen des Stapels.
command-edit-history-title = Rückgängig-Verlauf
command-edit-history-summary = Listet auf, was Rückgängig und Wiederholen tun würden, und ob das Projekt ungespeicherte Änderungen hat.
command-edit-redo-title = Wiederholen
command-edit-redo-summary = Wiederholt die zuletzt rückgängig gemachte Änderung.
command-edit-undo-title = Rückgängig
command-edit-undo-summary = Macht die letzte Änderung am Projekt rückgängig.
command-export-estimate-title = Exportgröße schätzen
command-export-estimate-summary = Etwa wie viele Bytes der Export eines Ergebnisses schreiben wird, und in wie vielen Dateien.
command-export-get-title = Exporteinstellungen
command-export-get-summary = Die Ausgabeeinstellungen des Projekts: Format, Farbtiefe, Profil, Metadaten, Dateinamen und Extras.
command-export-measure-title = Exportkomprimierung messen
command-export-measure-summary = Misst, wie gut sich ein Ergebnis mit den Exporteinstellungen komprimieren lässt.
command-export-reproduce-title = Export reproduzieren
command-export-reproduce-summary = Berechnet einen Export aus seiner Begleitdatei und den ursprünglichen Eingabedateien neu.
command-export-reset-title = Exporteinstellungen zurücksetzen
command-export-reset-summary = Setzt jede Ausgabeeinstellung auf ihren Standardwert zurück.
command-export-run-title = Ergebnis exportieren
command-export-run-summary = Schreibt ein Ergebnis mit den Ausgabeeinstellungen in einen Ordner, und seine Extras daneben.
command-export-set-title = Exporteinstellungen festlegen
command-export-set-summary = Ändert einige der Ausgabeeinstellungen des Projekts.
command-filmstrip-crop-title = Filmstreifen bei 100 % ausschneiden
command-filmstrip-crop-summary = Erstellt von jeder Aufnahme den ausgerichteten Ausschnitt eines Bereichs in voller Größe, für den Filmstreifen.
command-filmstrip-list-title = Filmstreifen
command-filmstrip-list-summary = Die Vorschauen jeder Aufnahme, wie aufgenommen und ausgerichtet, mit ihren Markierungen und der in ihr gefundenen Bewegung.
command-filmstrip-update-title = Filmstreifen aktualisieren
command-filmstrip-update-summary = Erstellt die Vorschauen der Aufnahmen, die fehlen oder veraltet sind.
command-job-cancel-title = Auftrag abbrechen
command-job-cancel-summary = Bricht einen Auftrag ab.
command-job-list-title = Aufträge auflisten
command-job-list-summary = Listet die wartenden und laufenden Aufträge auf, dann die zuletzt beendeten, mit ihrem Fortschritt und ihren Ergebnissen.
command-output-list-title = Ergebnisse auflisten
command-output-list-summary = Listet die Ergebnisse auf, das älteste zuerst: wie jedes entstand, seine Karten und seine Retuscheebenen.
command-output-remove-title = Ergebnis entfernen
command-output-remove-summary = Entfernt ein Ergebnis aus dem Projekt.
command-output-rename-title = Ergebnis umbenennen
command-output-rename-summary = Benennt ein Ergebnis um.
command-output-render-title = Ergebnis rendern
command-output-render-summary = Rendert ein Ergebnis so, wie es geschrieben wird: mit seinen sichtbaren Retuschestrichen und seinen Anpassungen.
command-output-save-title = Ergebnis speichern
command-output-save-summary = Schreibt ein Ergebnis in eine Bilddatei, im angegebenen Format, in der angegebenen Farbtiefe und im angegebenen Farbprofil.
command-parallax-animate-title = Wackelanimation exportieren
command-parallax-animate-summary = Exportiert eine hin und her schwingende Parallaxen-Animation in Schleife als GIF.
command-parallax-mesh-title = 3D-Netz exportieren
command-parallax-mesh-summary = Exportiert ein texturiertes Relief relativer Tiefe als GLB oder OBJ.
command-parallax-preview-title = 3D-Relief ansehen
command-parallax-preview-summary = Erstellt ein texturiertes Relief für den Orbit-Betrachter.
command-parallax-stereo-title = Synthetisches Stereo exportieren
command-parallax-stereo-summary = Exportiert Parallel- oder Kreuzblick-Stereopaare oder eine Rot-Cyan-Anaglyphe als PNG.
command-preset-apply-title = Vorgabe anwenden
command-preset-apply-summary = Wendet eine Vorgabe, eine Datei oder eine mitgelieferte, auf die Einstellungen des Projekts an.
command-preset-list-title = Mitgelieferte Vorgaben
command-preset-list-summary = Die mit FloraStack gelieferten Vorgaben: ID, Name, Beschreibung und Gruppen jeder einzelnen.
command-preset-read-title = Vorgabe lesen
command-preset-read-summary = Liest eine Vorgabedatei: ihren Namen, ihre Beschreibung und ihre Einstellungen.
command-preset-save-title = Vorgabe speichern
command-preset-save-summary = Speichert die Einstellungen des Projekts, oder einige ihrer Gruppen, als Vorgabedatei.
command-project-addFrames-title = Aufnahmen hinzufügen
command-project-addFrames-summary = Fügt Bild- und Kamera-RAW-Dateien am Ende der Aufnahmeliste hinzu.
command-project-checkFrames-title = Aufnahmen prüfen
command-project-checkFrames-summary = Listet die Aufnahmen auf, deren Dateien fehlen oder sich seit dem Hinzufügen geändert haben.
command-project-close-title = Projekt schließen
command-project-close-summary = Schließt das geöffnete Projekt.
command-project-findOrphans-title = Alte temporäre Projekte finden
command-project-findOrphans-summary = Listet die temporären Projekte auf, die alt genug sind oder über dem Speicherbudget liegen, um in den Papierkorb verschoben zu werden.
command-project-findStacks-title = Stapel finden
command-project-findStacks-summary = Findet, wo jeder Stapel in einer Menge von Dateien mit mehreren, nacheinander aufgenommenen Stapeln beginnt.
command-project-frames-title = Aufnahmen auflisten
command-project-frames-summary = Listet die Aufnahmen der Reihe nach auf, mit ihren Dateien, Prüfsummen und Metadaten-Zusammenfassungen.
command-project-info-title = Projektinformationen
command-project-info-summary = Beschreibt das geöffnete Projekt: Name, Ordner, Aufnahmen, Ergebnisse und Rückgängig-Zustand.
command-project-moveFrames-title = Aufnahmen verschieben
command-project-moveFrames-summary = Verschiebt Aufnahmen an eine andere Stelle der Aufnahmeliste.
command-project-new-title = Neues Projekt
command-project-new-summary = Legt einen Projektordner an und öffnet das neue Projekt; das geöffnete Projekt wird geschlossen.
command-project-open-title = Projekt öffnen
command-project-open-summary = Öffnet einen Projektordner; das geöffnete Projekt wird geschlossen.
command-project-removeFrames-title = Aufnahmen entfernen
command-project-removeFrames-summary = Entfernt Aufnahmen aus der Aufnahmeliste.
command-project-rename-title = Projekt umbenennen
command-project-rename-summary = Gibt dem geöffneten Projekt einen Namen, was ein temporäres Projekt dauerhaft macht.
command-project-save-title = Projekt speichern
command-project-save-summary = Speichert das geöffnete Projekt in seiner project.json.
command-project-saveAs-title = Projekt speichern unter
command-project-saveAs-summary = Speichert das geöffnete Projekt in einem anderen Ordner, wo es geöffnet bleibt.
command-project-setFramesEnabled-title = Aufnahmen aktivieren oder deaktivieren
command-project-setFramesEnabled-summary = Wählt, ob Aufnahmen in Stapel eingehen.
command-project-trashOrphans-title = Alte temporäre Projekte in den Papierkorb
command-project-trashOrphans-summary = Verschiebt verwaiste temporäre Projekte in den Papierkorb.
command-retouch-addLayer-title = Retuscheebene hinzufügen
command-retouch-addLayer-summary = Fügt eine leere Retuscheebene über denen eines Ergebnisses hinzu.
command-retouch-cancelPaint-title = Laufenden Strich abbrechen
command-retouch-cancelPaint-summary = Nimmt den gerade gezeichneten Strich zurück.
command-retouch-close-title = Retusche schließen
command-retouch-close-summary = Schließt das zur Retusche geöffnete Ergebnis und speichert sein Bild im Cache.
command-retouch-mapFocus-title = Schärfste Aufnahmen kartieren
command-retouch-mapFocus-summary = Ordnet jedem Punkt des zur Retusche geöffneten Ergebnisses seine schärfste Aufnahme zu.
command-retouch-open-title = Zur Retusche öffnen
command-retouch-open-summary = Öffnet ein Ergebnis zur Retusche, mit seinen sichtbaren Strichen gemalt.
command-retouch-paint-title = Live malen
command-retouch-paint-summary = Malt einen Teil eines Strichs, während er gezeichnet wird, ohne ihn festzuschreiben.
command-retouch-removeLayer-title = Retuscheebene entfernen
command-retouch-removeLayer-summary = Entfernt eine Retuscheebene und ihre Striche.
command-retouch-repaint-title = Striche neu malen
command-retouch-repaint-summary = Lädt die Quellen, die die sichtbaren Striche brauchen, und malt sie dort neu, wo sie sich geändert haben.
command-retouch-setLayerVisible-title = Retuscheebene zeigen
command-retouch-setLayerVisible-summary = Blendet die Striche einer Retuscheebene ein oder aus.
command-retouch-setSource-title = Retuschequelle festlegen
command-retouch-setSource-summary = Wählt die Aufnahme oder das Ergebnis, aus dem die Striche malen.
command-retouch-sharpest-title = Schärfste Aufnahme
command-retouch-sharpest-summary = Die Aufnahme, in der ein Punkt des Ergebnisses am schärfsten ist.
command-retouch-stroke-title = Retuschestrich
command-retouch-stroke-summary = Malt einen Strich auf das zur Retusche geöffnete Ergebnis, als ein Rückgängig-Schritt.
command-stack-average-title = Mit gewichtetem Mittelwert stapeln
command-stack-average-summary = Stapelt die ausgerichteten Aufnahmen mit gewichtetem Mittelwert zu einem neuen Ergebnis.
command-stack-depthMap-title = Mit Tiefenkarte stapeln
command-stack-depthMap-summary = Stapelt die ausgerichteten Aufnahmen mit der Tiefenkarten-Methode zu einem neuen Ergebnis.
command-stack-get-title = Stapeleinstellungen
command-stack-get-summary = Die Einstellungen der Stapelmethoden.
command-stack-preview-title = Stapelvorschau
command-stack-preview-summary = Stapelt die ausgerichteten Aufnahmen in einem Viertel ihrer Größe, als schnelle Vorschau.
command-stack-pyramid-title = Mit Pyramide stapeln
command-stack-pyramid-summary = Stapelt die ausgerichteten Aufnahmen mit der Pyramidenmethode zu einem neuen Ergebnis.
command-stack-reset-title = Stapeleinstellungen zurücksetzen
command-stack-reset-summary = Setzt jede Stapeleinstellung auf ihren Standardwert zurück.
command-stack-set-title = Stapeleinstellungen festlegen
command-stack-set-summary = Ändert einige der Einstellungen der Stapelmethoden.
command-stack-slabbed-title = In Teilstapeln stapeln
command-stack-slabbed-summary = Stapelt die ausgerichteten Aufnahmen in überlappenden Teilstapeln mit einer Methode, dann die Teilstapel mit einer anderen.
command-stack-threshold-title = Kontrastschwelle zeigen
command-stack-threshold-summary = Zeigt, welche Teile des Stapels unter der Kontrastschwelle der Tiefenkarte liegen.
command-stack-wavelet-title = Mit Wavelets stapeln
command-stack-wavelet-summary = Stapelt die ausgerichteten Aufnahmen mit der Wavelet-Methode zu einem neuen Ergebnis.
command-watch-run-title = Aufnahmeordner überwachen
command-watch-run-summary = Übernimmt fertig geschriebene Aufnahmen, richtet neue aus und aktualisiert eine Vorschau, bis die Aufnahme zur Ruhe kommt.

## The stages of jobs, beside their progress

stage-aligning-arriving-frames = Neue Aufnahmen werden ausgerichtet
stage-aligning-frames = Aufnahmen werden ausgerichtet
stage-capturing-frames-and-updating-preview = Aufnahmen werden gemacht und die Vorschau aktualisiert
stage-checking-frames = Aufnahmen werden geprüft
stage-checking-the-model = Modell wird geprüft
stage-choosing-detail = Detail wird gewählt
stage-choosing-the-master = Referenz wird gewählt
stage-comparing-frames = Aufnahmen werden verglichen
stage-compositing = Zusammensetzen
stage-cropping-frames = Aufnahmen werden ausgeschnitten
stage-encoding = Kodieren
stage-finding-dust-and-hot-pixels = Staub und Hotpixel werden gesucht
stage-finding-files = Dateien werden gesucht
stage-finishing = Abschließen
stage-listing-files = Dateien werden aufgelistet
stage-loading-the-ai-model = KI-Modell wird geladen
stage-loading-the-source = Quelle wird geladen
stage-loading-the-sources = Quellen werden geladen
stage-making-previews = Vorschauen werden erstellt
stage-mapping = Kartieren
stage-measuring-compression = Komprimierung wird gemessen
stage-measuring-focus = Schärfe wird gemessen
stage-measuring-scales = Skalierungen werden gemessen
stage-ordering-the-stack = Stapel wird geordnet
stage-painting-strokes = Striche werden gemalt
stage-preparing-and-publishing-files = Dateien werden vorbereitet und veröffentlicht
stage-processing-stack-queue = Stapelwarteschlange wird verarbeitet
stage-reading = Lesen
stage-reading-frames = Aufnahmen werden gelesen
stage-reading-the-image = Bild wird gelesen
stage-reading-the-mask = Maske wird gelesen
stage-rendering = Rendern
stage-reproducing-export = Export wird reproduziert
stage-selecting = Auswählen
stage-shooting-and-stacking-previews = Aufnehmen und Vorschauen stapeln
stage-showing-the-threshold = Schwelle wird angezeigt
stage-stacking-frames = Aufnahmen werden gestapelt
stage-stacking-slabs = Jeder Teilstapel wird gestapelt
stage-stacking-the-slabs = Die Teilstapel werden gestapelt
stage-testing-the-gpu = GPU wird getestet
stage-writing = Schreiben
stage-writing-the-mask = Maske wird geschrieben

## The built-in presets

built-in-insect-macro-name = Insekten-Makro
built-in-insect-macro-description = Insekten und andere kleine Motive, aus der Hand oder auf einer Schiene: alle Ausrichtungskorrekturen, an der Referenzaufnahme verfeinert, Aufnahmen mit bewegtem Motiv markiert; das feine Detail der Pyramide gegen Halos im Bereich der Aufnahmen gehalten; ein 16-Bit-TIFF in den Farben der Kamera, mit ihren Metadaten.
built-in-product-shot-name = Produktfoto
built-in-product-shot-description = Ruhende Objekte auf dem Stativ unter kontrolliertem Licht: Verschiebung und Skalierung korrigiert (Fokusatmung), keine Drehung, Helligkeit von Blitz zu Blitz angeglichen, beschnitten auf das, was alle Aufnahmen abdecken; das feinste Detail der Pyramide für saubere Oberflächen gemischt (Kornglättung 0.75); ein 16-Bit-TIFF in sRGB, bereit für Kataloge und das Web.
built-in-landscape-name = Landschaft
built-in-landscape-description = Szenen von nah bis fern auf dem Stativ: Fokusatmung und Helligkeit korrigiert, keine Drehung; die Tiefenkarte mit weicherer Mischung und einer Schwelle, die glatten Himmel und glattes Wasser aus der Umgebung füllt; ein 16-Bit-TIFF im großen Farbraum (ProPhoto) zum Bearbeiten.
built-in-microscope-name = Mikroskop
built-in-microscope-description = Stapel durch ein Mikroskop, mit zwischen den Aufnahmen bewegtem Tisch: Verschiebung und Helligkeit korrigiert (Lampenflackern), keine Skalierung oder Drehung, Staub auf dem Sensor erkannt und wegretuschiert, beschnitten auf das, was alle Aufnahmen abdecken; das feinste Detail der Pyramide gegen Rauschen gemischt (Kornglättung 0.75); ein 16-Bit-TIFF.

## What introduces an error, before its details in English; $command is the title of the command it stopped

error-unknown-command = „{ $command }“ ist kein Befehl.
error-params = „{ $command }“ kann mit diesen Einstellungen nicht arbeiten.
error-unavailable = „{ $command }“ kann jetzt nicht ausgeführt werden.
error-conflict = „{ $command }“ muss auf einen laufenden Auftrag warten.
error-not-found = „{ $command }“ braucht etwas, das nicht vorhanden ist.
error-forbidden = „{ $command }“ ist über diese Verbindung nicht erlaubt.
error-cancelled = „{ $command }“ wurde abgebrochen.
error-project = Das Projekt konnte nicht gelesen, geändert oder gespeichert werden.
error-frame = Eine Aufnahme ist nicht verwendbar.
error-codec = Eine Bilddatei konnte nicht gelesen oder geschrieben werden.
error-raw = Eine RAW-Datei konnte nicht gelesen werden.
error-align = Die Aufnahmen konnten nicht ausgerichtet werden.
error-stack = Die Aufnahmen konnten nicht gestapelt werden.
error-retouch = Die Striche konnten nicht gemalt werden.
error-adjust = Die Anpassungen konnten nicht angewendet werden.
error-internal = „{ $command }“ ist wegen eines Fehlers im Programm gescheitert.
error-view = Das Bild kann nicht angezeigt werden.
