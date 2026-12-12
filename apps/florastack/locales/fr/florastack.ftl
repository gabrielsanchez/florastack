# The desktop app's French strings (Project Fluent: https://projectfluent.org/): one translation for every region. A
# draft that no one who speaks French has reviewed yet, so LANGUAGES marks it beta (book/src/dev/translating.md).
#
# How it is written: buttons, menu items and commands are infinitives ("Aligner les vues"); explanations address the
# user as "vous". Numbers keep the decimal point. « » are the quotation marks, and a no-break space (U+00A0) goes
# inside them and before : ; ? and !. Where English says "one file", the variant is [1] rather than [one], since French
# counts 0 with the singular: "0 fichier" would read oddly in these sentences.
#
# Glossary:
#   frame               vue (f.); an animation's frames are images
#   stack, to stack     pile (f.), empiler; stacking: empilement; focus stacking: empilement de mise au point
#   output, result      résultat
#   master frame        vue de référence
#   alignment           alignement; shift, scale, rotation: décalage, échelle, rotation
#   framing             cadrage
#   pyramid             pyramide
#   depth map           carte de profondeur
#   weighted average    moyenne pondérée
#   wavelet             ondelettes
#   slab                tranche
#   tile                tuile
#   grit                grain (setting-grit, which lessens it when raised: réduction du grain)
#   contrast threshold  seuil de contraste
#   halo                halo
#   focus, in focus     mise au point, net; sharpness: netteté
#   retouch             retouche, retoucher
#   brush, stroke, dab  pinceau, trait, touche
#   source              source
#   layer               calque
#   adjustment          réglage; a setting is a paramètre, so that the two aren't confused
#   mask                masque; feather: contour progressif; subject: sujet; range: plage
#   develop (RAW)       développer, développement
#   preset              préréglage
#   job                 tâche
#   preview             aperçu
#   filmstrip           film fixe
#   focusing rail       rail
#   display             écran
#   trash               corbeille
#   to remove           retirer; to delete for good: supprimer

untitled = Sans titre
title-unsaved = { $name } (non enregistré)

## Menus

menu-file = Fichier
menu-edit = Édition
menu-stack = Pile
menu-view = Affichage
menu-language = Langue (Language)
menu-help = Aide
menu-recent = Projets récents
menu-recent-none = Aucun projet récent
menu-about = À propos de { $name }

## Actions: menu items, the command palette and Help > Shortcuts

action-new = Nouveau projet
action-open = Ouvrir un projet…
action-add-frames = Ajouter des vues…
action-import-stacks = Importer des piles d’un dossier…
action-import-stacks-web = Importer des piles de fichiers…
action-save = Enregistrer
action-save-as = Enregistrer sous…
action-close = Fermer le projet
action-quit = Quitter
action-undo = Annuler
action-undo-named = Annuler : { $what }
action-redo = Rétablir
action-redo-named = Rétablir : { $what }
action-palette = Palette de commandes…
action-align = Aligner les vues
action-preview = Aperçu de la pile
action-stack = Empiler les vues
action-cancel-jobs = Annuler les tâches en cours
action-zoom-fit = Adapter à la fenêtre
action-zoom-100 = Zoom à 100 %
action-zoom-200 = Zoom à 200 %
action-zoom-in = Zoom avant
action-zoom-out = Zoom arrière
action-next-frame = Vue suivante
action-previous-frame = Vue précédente
action-remove-frame = Retirer la vue
action-toggle-theme = Basculer entre sombre et clair
action-shortcuts = Raccourcis clavier
action-preferences = Préférences…
action-brush-smaller = Pinceau plus petit
action-brush-larger = Pinceau plus grand

## Workflow tabs

tab-stack = Empiler
tab-retouch = Retoucher
tab-adjust = Régler
tab-export = Exporter
tab-batch = Lot
tab-capture = Capture
capture-workflow = Utilisez le bracketing de mise au point de l’appareil ou un logiciel de prise de vue connectée qui enregistre chaque photo dans un dossier surveillé. Les piles en cours apparaissent dans la visionneuse.
capture-windows = Le contrôle intégré de l’appareil utilise libgphoto2 sous Linux et macOS ; sous Windows, utilisez le logiciel de prise de vue connectée du fabricant de l’appareil.
capture-help = Déroulement de la capture et configuration des appareils
capture-input = Dossier de capture surveillé
capture-output = Dossier des résultats
capture-preset = Fichier de préréglage ou builtin:id
capture-choose-preset = Choisir un préréglage intégré
capture-watch = Surveiller le dossier et empiler
capture-calculator = Calcul du pas selon la diffraction
capture-magnification = Grandissement (image / objet)
capture-aperture = Ouverture indiquée (nombre f)
capture-pitch = Pas des pixels du capteur (µm)
capture-calculate = Calculer le pas
capture-use-step = Utiliser l’espacement conseillé sur le rail
capture-rail = Rail série
capture-port = Port série
capture-baud = Débit (bauds)
capture-arduino = Protocole ligne Arduino maison
capture-marlin = G-code Marlin (axe X)
capture-zaber = Zaber ASCII (indisponible)
capture-calibration = Micromètres par pas du contrôleur
capture-travel = Course maximale depuis le zéro (µm)
capture-zero = Établissez un zéro physique sûr avant de connecter. Après un arrêt, il faut reconnecter à un zéro connu.
capture-connect-rail = Connecter le rail
capture-disconnect-rail = Déconnecter le rail
capture-jog = Déplacer le rail d’un pas
capture-camera = Appareil et objectif
capture-focus-note = Désactivez l’autofocus continu et ne touchez pas à la bague de mise au point. Réinitialisez les repères après tout mouvement incertain. Les impulsions de l’objectif n’ont pas d’espacement physique étalonné.
capture-connect-camera = Connecter l’appareil
capture-disconnect-camera = Déconnecter l’appareil
capture-live-view = Actualiser la visée en direct
capture-near = Mettre au point une impulsion plus près
capture-far = Mettre au point une impulsion plus loin
capture-mark-near = Repérer le point proche
capture-mark-far = Repérer le point éloigné
capture-invalidate = Réinitialiser les repères de l’objectif
capture-frames = Photos (y compris les deux extrémités de l’objectif)
capture-step = Espacement sur le rail (µm, signé)
capture-settle = Stabilisation après le mouvement (ms)
capture-timeout = Délai d’attente de la vue externe (ms)
capture-lens = Bracketing entre les repères de l’objectif
capture-controller = Déclenchement par le contrôleur et fichier de la prise de vue connectée
capture-external = Attendre une photo externe à chaque position
capture-built-in = Capture par l’appareil intégrée
capture-start = Capturer la séquence et empiler
capture-stop = Arrêter la capture
capture-progress = Vues empilées : { $frames }
capture-preset-insect = Macro d’insectes
capture-preset-product = Photo de produit
capture-preset-landscape = Paysage
capture-preset-microscope = Microscope

## Jobs

job-cancel = Annuler
job-cancelling = Annulation…
job-eta = { $stage }, encore { $time }

## Status line

notice-dismiss = Fermer
notice-saved-as = Enregistré sous { $path }
notice-no-stacks = Aucune pile trouvée dans ce dossier.
notice-no-stacks-web = Aucune pile trouvée parmi ces fichiers.
notice-exported = { $count ->
    [1] Un fichier exporté
   *[other] { $count } fichiers exportés
} vers { $folder }
notice-downloaded = { $count ->
    [1] Un fichier téléchargé
   *[other] { $count } fichiers téléchargés
}
web-files-too-large = Ces fichiers occupent { $size } Go, et la page en contient déjà { $held } Go : une page de navigateur peut contenir { $limit } Go de fichiers. Ajoutez moins de vues ou des vues plus petites (JPEG plutôt que TIFF, par exemple), ou empilez-les dans l’application de bureau.
device-gpu = GPU : { $name }
device-cpu = CPU

## Frame list

frames-heading = Vues
frames-empty = Déposez des vues ou un dossier ici, ou ajoutez-les :
frames-empty-web = Déposez des vues ici, ou ajoutez-les :
frames-enabled = Utiliser cette vue dans les piles
frames-check = { $missing ->
    [0] { $changed ->
        [1] Le fichier d’une vue a changé depuis son ajout.
       *[other] Les fichiers de { $changed } vues ont changé depuis leur ajout.
    }
    [1] Le fichier d’une vue est introuvable{ $changed ->
        [0] .
       *[other] , et { $changed } ont changé.
    }
   *[other] Les fichiers de { $missing } vues sont introuvables{ $changed ->
        [0] .
       *[other] , et { $changed } ont changé.
    }
}

flag-limit = limite
flag-limit-help = L’alignement a atteint une limite (décalage, échelle ou rotation) et l’aurait dépassée.
flag-low-score = score faible
flag-low-score-help = La vue correspond à sa voisine moins bien que le score minimal.
flag-repeating-pattern = motif répété
flag-repeating-pattern-help = Un motif répété correspond à plusieurs endroits : l’alignement peut être décalé d’une période.
flag-no-match = aucune correspondance
flag-no-match-help = La vue n’a aucun détail en commun avec sa voisine.
flag-not-refined = non affiné
flag-not-refined-help = L’affinage sur la vue de référence ne correspondait pas assez bien ; l’estimation en chaîne est conservée.
flag-out-of-focus = floue
flag-out-of-focus-help = La vue n’a aucun détail net. Elle est seulement signalée : écartez-la si elle n’apporte rien.
flag-moved = mouvement
flag-moved-help = Une partie du sujet a bougé par rapport à la vue voisine.
flag-off-trend = hors tendance
flag-off-trend-help = Le décalage, l’échelle ou la rotation de la vue est loin de ce que prédisent ses voisines, dans une pile qui par ailleurs change progressivement d’une vue à l’autre : elle n’est pas dans l’ordre de mise au point (Trier par échelle la remet à sa place), l’appareil a été heurté ou l’alignement a dérapé. Faites défiler le film fixe à cet endroit, et écartez la vue si elle ne s’aligne pas.
frame-master-help = La vue sur laquelle les autres sont alignées, choisie par l’ordre de traitement. Faites un clic droit sur une vue pour en faire la référence à la place.
frame-master-chosen-help = La vue sur laquelle les autres sont alignées, choisie par vous. Faites un clic droit dessus pour laisser la pile choisir à nouveau.
frame-make-master = Prendre comme référence
tip-make-master = Aligne les autres vues sur celle-ci : elles prennent sa luminosité et sa couleur. Une pile déjà alignée est recalée sur elle sans relire les vues.
frame-master-automatic = Laisser la pile choisir la référence
tip-master-automatic = L’ordre de traitement choisit à nouveau la référence : par défaut, la vue de l’extrémité étroite de la pile.

## Stack tab

stack-no-project = Ouvrez un projet ou ajoutez des vues pour commencer.
step-frames = 1. Vues : { $count }
step-align = 2. Aligner
step-stack = 3. Empiler
stack-align = Aligner
tip-align = Aligne les vues les unes sur les autres, en corrigeant les éléments cochés sous Alignement.
stack-check-frames = Vérifier les vues
tip-check-frames = Lit les vues pour vérifier qu’elles ont toutes la même taille, et les utilise telles que prises. Aperçu et Empiler le font d’abord d’eux-mêmes.
align-enabled = Aligner les vues
tip-align-enabled = Désactivez-le pour des vues déjà alignées par un autre logiciel, ou prises sans que rien ne bouge avec un objectif sans pompage : elles sont alors empilées telles que prises, sans le temps ni les signalements de l’alignement.
stack-preview = Aperçu
stack-run = Empiler les vues
stack-show-preview = Afficher l’aperçu
tip-preview = Empile une version au quart de la taille en quelques secondes, pour voir à quoi ressemblera la pile complète. Changer un paramètre le fait de lui-même.
tip-stack = Empile les vues alignées en pleine taille dans un nouveau résultat, en arrière-plan : vous pouvez continuer à changer les paramètres et à voir des aperçus pendant ce temps.
align-none = Pas encore alignées.
align-off = L’alignement est désactivé : les vues seront empilées telles que prises.
align-as-shot = { $count ->
    [1] Une vue vérifiée, empilée telle que prise.
   *[other] { $count } vues vérifiées, empilées telles que prises.
}
align-summary = { $aligned } vues alignées sur { $count }, { $flagged } signalées, { $rejected } rejetées.
align-changed = Les paramètres d’alignement ont changé depuis l’alignement des vues : alignez-les à nouveau.
align-develop-changed = Les paramètres de développement ont changé depuis l’alignement des vues : alignez-les à nouveau.
align-defects-changed = Le masque des poussières et pixels chauds a changé depuis l’alignement des vues : alignez-les à nouveau.
align-moved = L’ordre des vues a changé depuis leur alignement : alignez-les à nouveau.
align-order-changed = L’ordre de traitement a changé : Aligner réordonne la pile, sans relire les vues.
align-out-of-order = { $count ->
    [1] Une vue n’est pas dans l’ordre de son grandissement : la pile n’est pas dans l’ordre de mise au point.
   *[other] { $count } vues ne sont pas dans l’ordre de leur grandissement : la pile n’est pas dans l’ordre de mise au point.
}
align-sort = Trier par échelle
tip-align-sort = Range les vues dans l’ordre de leur grandissement, qui est leur ordre de mise au point, et les aligne à nouveau. D’ici là, chaque vue est alignée sur une voisine qui n’est pas la plus proche en mise au point, et le cadrage étroit peut garder le champ d’une vue qui n’est pas la plus étroite.
align-missing = { $count ->
    [1] Une vue n’est pas encore alignée : alignez à nouveau.
   *[other] { $count } vues ne sont pas encore alignées : alignez à nouveau.
}
learn-more = En savoir plus
help-title = Aide
help-missing = Cette version du guide n’a pas cette section.
help-online = Ouvrir le guide complet en ligne

stack-method = Méthode
method-pyramid = Pyramide
method-depth-map = Carte de profondeur
method-average = Moyenne pondérée
method-wavelet = Ondelettes
method-both = Les deux (pyramide et carte de profondeur)
tip-method-pyramid = Choisit le détail le plus net échelle par échelle. La plus polyvalente, et la meilleure là où détails proches et lointains se chevauchent, comme les poils, les soies et les antennes. Peut augmenter un peu le contraste et le bruit.
tip-method-depth-map = Prend chaque pixel dans la vue où il est le plus net. Garde les couleurs et les fonds lisses exactement tels que pris, et demande un seuil de contraste. Idéale pour les sujets sans détails qui se chevauchent ; elle peut laisser des halos sur les bords.
tip-method-average = Mélange toutes les vues, chacune pondérée par sa netteté. Rapide et douce, mais moins nette que les autres. Pour des résultats rapides ou des sujets simples.
tip-method-wavelet = Choisit le détail le plus net échelle par échelle, comme la pyramide, et garde un peu plus du détail le plus fin, avec à peu près autant de bruit. N’empile que sur le CPU, plusieurs fois plus lentement que la pyramide.
tip-method-both = Fait un résultat par pyramide et un par carte de profondeur à partir des mêmes vues, pour les comparer ou retoucher l’un à partir de l’autre.

setting-radius = Rayon
setting-smoothing = Lissage
tip-radius = La taille de la zone, en pixels, sur laquelle la netteté est mesurée. Augmentez-la quand le bruit est pris pour du détail ; diminuez-la pour garder les détails fins comme les poils minces.
tip-smoothing = La progressivité du passage d’une vue à l’autre dans le résultat, en pixels. Augmentez-la pour cacher les raccords et les halos ; diminuez-la quand le détail fin semble étalé.
tip-radius-pyramid = La méthode pyramide n’a ni rayon ni lissage : elle choisit le détail échelle par échelle. Son paramètre principal, Réduction du grain, est sous Avancé.
tip-radius-wavelet = La méthode des ondelettes n’a ni rayon ni lissage : elle choisit le détail échelle par échelle. Ses paramètres sont sous Avancé.

align-terms = Alignement
align-shift = Décalage
align-scale = Échelle
align-rotation = Rotation
align-brightness = Luminosité
tip-align-shift = Corrige les vues qui se sont déplacées latéralement ou verticalement. Laissez-le activé, sauf si l’appareil était bloqué et que le sujet ne peut pas bouger.
tip-align-scale = Corrige le changement de grandissement quand la mise au point varie (pompage) ou qu’un rail déplace l’appareil. Laissez-le activé pour la plupart des piles.
tip-align-rotation = Corrige les vues qui ont légèrement tourné. Désactivez-le pour les piles sur rail, qui ne peut pas tourner, pour un alignement plus rapide et plus stable.
tip-align-brightness = Égale la luminosité de chaque vue à celle de la référence, pour un éclairage qui scintille ou une exposition qui a dérivé.
align-white-balance = Balance des blancs
tip-align-white-balance = Égale la couleur de chaque vue à celle de la référence, pour des JPEG pris en balance des blancs automatique ou une lumière qui change de couleur. Change la couleur, pas la luminosité.

setting-framing = Cadrage
framing-narrow = Étroit
framing-wide = Large
framing-common = Commun
tip-framing-narrow = Recadre au champ de l’extrémité étroite de la pile : chaque vue couvre chaque pixel. Le choix sûr par défaut.
tip-framing-wide = Garde le champ le plus large : les bords viennent de moins de vues, et les parties qu’aucune vue ne couvre sont transparentes.
tip-framing-common = Recadre à ce que toutes les vues couvrent une fois alignées.

advanced = Avancé
setting-grit = Réduction du grain
tip-grit = Dans quelle mesure le détail le plus fin est mélangé à partir des vues les plus nettes plutôt que pris dans la seule plus nette. Augmentez-la pour réduire le bruit granuleux dans les zones lisses ; diminuez-la pour une texture fine plus piquée.
setting-range-limit = Limite de plage
tip-range-limit = Garde chaque pixel dans la luminosité qu’ont les vues à cet endroit, ce qui évite les halos et les dépassements que peut créer la méthode pyramide. Ne la baissez que pour laisser monter le contraste.
setting-levels = Niveaux
tip-levels = Combien d’échelles de détail compte la pyramide (0 choisit d’après la taille de l’image). Rarement à changer.
setting-tone = Tons
tone-compress = Compresser
tone-clip = Écrêter
tone-keep = Garder (non écrêté)
tip-tone = Ce que deviennent les quelques valeurs que la pyramide pousse au-delà du blanc ou du noir : comprimées en douceur, écrêtées, ou gardées pour être retouchées plus tard dans un fichier 32 bits.
setting-decisions = Décisions
decisions-luminance = Par luminance
decisions-channels = Par canal
tip-decisions = Si le détail le plus net est choisi une fois pour toutes les couleurs, ou pour chaque canal de couleur séparément. Par canal peut aider contre les franges colorées, mais peut décaler les couleurs.
setting-noise-floor = Plancher de bruit
tip-noise-floor = Le niveau de bruit des vues, en pourcentage du blanc (0 le désactive). Le détail fin plus faible que cela est traité comme du bruit et mélangé à partir de plusieurs vues au lieu d’être pris dans la plus bruitée. Augmentez-le pour des vues à ISO élevé ; trop haut, il adoucit le détail fin.
setting-window = Fenêtre
window-small = 3 px
window-large = 5 px
tip-window = Sur combien de pixels de large la méthode des ondelettes mesure le détail. 3 suit le détail fin au plus près ; 5 ignore davantage de bruit.
setting-lowpass = Tons d’ensemble
lowpass-focus = Des vues nettes
lowpass-average = Moyenne
lowpass-select = Vue la plus choisie
tip-lowpass = Où la méthode des ondelettes prend les tons d’ensemble : dans les vues nettes à chaque endroit (par défaut), dans la moyenne de toutes les vues (qui peut éclaircir les objets sombres), ou dans la seule vue la plus souvent choisie (qui peut laisser des taches sur les fonds lisses).
setting-wavelet = Filtre
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = Le filtre d’ondelettes. Bior 2.2, par défaut, est symétrique et garde les bords en place ; Daubechies 2 est une autre option à comparer.
setting-consistency = Filtre de cohérence
tip-consistency = Remplace les choix isolés d’une vue, que fait le bruit, par la vue choisie autour. Laissez-le activé.
setting-power = Puissance
tip-power = À quel point la vue la plus nette l’emporte dans le mélange. Augmentez-la pour un résultat plus net, diminuez-la pour un résultat plus doux.
threshold-when-stacking = Son seuil de contraste se règle à l’empilement.

align-heading = Alignement
align-refine = Affiner sur la référence
tip-align-refine = Aligne à nouveau chaque vue directement sur la vue de référence, pour que les petites erreurs ne s’additionnent pas le long d’une longue pile, et garde une vue qui correspond à la référence même si sa voisine l’aurait rejetée. Aide surtout les piles courtes de vues semblables.
align-max-shift = Décalage maximal (%)
align-max-scale = Changement d’échelle maximal (%)
align-max-rotation = Rotation maximale (°)
tip-align-limits = Jusqu’où l’alignement peut déplacer, agrandir ou tourner une vue par rapport à la référence. Augmentez une limite quand des vues sont signalées pour l’avoir atteinte.
align-min-score = Score minimal
tip-align-min-score = À quel point une vue doit correspondre à sa voisine pour compter comme alignée, de 0 à 1. Baissez-le pour des piles difficiles et peu détaillées.
align-reject = Rejeter les vues en échec
tip-align-reject = Écarte les vues dont l’alignement a échoué ou a atteint une limite. Désactivé, elles sont seulement signalées.
align-resolution = Résolution d’alignement
tip-align-resolution = La taille, en pixels, à laquelle les vues sont réduites pour l’alignement. L’alignement est déjà subpixel ; des valeurs plus grandes coûtent du temps pour peu de gain.
align-automatic-order = Partir de l’extrémité étroite
tip-align-automatic-order = Aligne depuis l’extrémité de la pile au champ le plus étroit, pour que chaque vue couvre le résultat.
align-reverse-order = Inverser l’ordre
tip-align-reverse-order = Traite la pile depuis son autre extrémité.
align-min-sharp = Seuil de flou
tip-align-min-sharp = Signale les vues qui ont moins de détail net que cela, comme les vues floues du début et de la fin d’une pile, pour que vous puissiez les écarter.
align-min-motion = Plus petit mouvement signalé (px)
tip-align-min-motion = Signale les vues dans lesquelles une partie du sujet a bougé d’au moins ce nombre de pixels par rapport à la vue précédente, là où la vue est nette.
align-detect-defects = Détecter poussières et pixels chauds
tip-align-detect-defects = Trouve les poussières et les pixels chauds qui restent au même endroit dans toutes les vues, et les efface avant l’alignement.
stack-reset = Réinitialiser les paramètres d’empilement
align-reset = Réinitialiser les paramètres d’alignement

threshold-title = Seuil de contraste
threshold-text = Les zones en noir sont sous le seuil : trop lisses ou floues pour savoir quelle vue est la plus nette, leur profondeur est donc remplie à partir de leurs alentours. Augmentez-le jusqu’à ce que le bruit et le fond lisse deviennent noirs, tandis que le détail du sujet reste visible.
threshold-auto = Automatique
threshold-percentile = Centile
threshold-level = Niveau
tip-threshold-mode = Automatique choisit un seuil d’après l’image ; Centile remplit au moins cette part de l’image ; Niveau règle directement le contraste.
tip-threshold = Faites glisser pour monter ou baisser le seuil ; l’image suit.
threshold-measuring = Mesure de la netteté…
threshold-below = { $share } % de l’image est sous le seuil.
threshold-continue = Continuer

outputs-heading = Résultats
output-compare = Comparer
tip-compare = Choisissez deux résultats pour les comparer côte à côte ou avec une ligne de séparation.
compare-split = Séparation
compare-side = Côte à côte
compare-hint = Choisissez deux résultats pour les comparer.
made-auto = seuil automatique
made-percentile = remplit { $value } %
made-level = seuil { $value }

## Filmstrip

film-play = Lire
film-stop = Arrêter
film-as-shot = Telles que prises
film-aligned = Alignées
film-crop = Recadrage à 100 %
film-crop-make = Recadrer à 100 %
tip-film-crop = Lit chaque vue en pleine taille et recadre la zone que montre la visionneuse, alignée, pour que le film fixe montre des mouvements de quelques pixels que cachent les petits aperçus. Prend à peu près le temps de lire les vues une fois.
tip-film-crop-play = Lit les recadrages à 100 % plutôt que les petits aperçus.
tip-film = Faites glisser de haut en bas sur les vignettes pour faire défiler la pile vue par vue et repérer ce qui a bougé entre elles. Échap revient à la visionneuse.
film-thumbnail = Aperçu de { $name }
tip-film-as-shot = Lit les vues telles que prises plutôt qu’alignées : les corrections de l’alignement apparaissent alors comme du mouvement.
film-caption = Vue { $index } sur { $count } : { $name } ({ $how })
quality-master = référence
quality-rejected = rejetée
quality-score = correspondance { $score }
quality-tip = Score { $score } · décalage { $x }, { $y } px · échelle { $scale } % · rotation { $rotation }° · luminosité ×{ $gain }
quality-tip-white-balance = Balance des blancs : rouge ×{ $red } · vert ×{ $green } · bleu ×{ $blue }

## Retouch tab

retouch-nothing = Empilez d’abord les vues : la retouche peint sur un résultat.
retouch-output = Résultat
retouch-pick-output = Choisir un résultat
retouch-opening = Ouverture du résultat pour la retouche…
retouch-repainting = Chargement des sources pour repeindre les traits…
retouch-hint = Choisissez un résultat à retoucher dans le panneau de droite.
retouch-layers = Calques
retouch-no-layers = Pas encore de calque : le premier trait en crée un.
retouch-layer = { $name } ({ $strokes ->
    [1] un trait
   *[other] { $strokes } traits
})
retouch-left-out = { $strokes ->
    [1] Un trait de { $layer } peint
   *[other] { $strokes } traits de { $layer } peignent
} depuis { $why ->
    [frame-removed] la vue { $source }, qui a été retirée du projet
    [frame-not-aligned] la vue { $source }, que l’alignement n’a plus
   *[output-removed] le résultat { $source }, qui a été retiré
} : { $strokes ->
    [1] il est laissé
   *[other] ils sont laissés
} de côté quand les traits sont repeints.
tip-left-out = Le résultat affiché peut encore contenir ces traits, peints quand leur source était là. Annuler, masquer un calque et exporter repeignent les traits, sans eux ; rajouter la vue et aligner à nouveau les fait revenir.
tip-layer-visible = Afficher ou masquer les traits de ce calque.
tip-layer-active = Les traits vont dans ce calque.
retouch-add-layer = Ajouter un calque
retouch-remove-layer = Retirer le calque
retouch-source = Source
retouch-standin = Source : aperçu pendant le chargement de la vue
retouch-source-frame = Vue : { $name }
retouch-source-output = Résultat : { $name }
retouch-source-none = Pas encore de source : choisissez une vue ou un résultat, ou faites Ctrl+clic sur le résultat.
retouch-source-loading = Chargement de la source…
retouch-frame = Vue
retouch-other-output = Autre résultat
retouch-pick = Choisir…
retouch-follow = Suivre la vue la plus nette
tip-follow = Quand le pointeur s’arrête sur un point du résultat, la source devient la vue où ce point est le plus net.
retouch-jump-hint = Ctrl+clic sur un point du résultat pour utiliser la vue où il est le plus net.
retouch-map = Cartographier les vues les plus nettes
tip-map = Mesure une fois la netteté des vues, pour qu’un clic sur un point puisse sauter à la vue où il est le plus net.
retouch-mapping = Cartographie des vues les plus nettes…
retouch-brush = Pinceau
brush-details = Détails
brush-pixels = Pixels
brush-darken = Assombrir
brush-lighten = Éclaircir
brush-eraser = Gomme
tip-brush-details = Peint le détail de la source, sa luminosité et sa couleur égalées au résultat pour que les traits se fondent, avec un bord dur là où il y a du détail fin. Le pinceau de la plupart des retouches.
tip-brush-pixels = Peint la source exactement telle qu’elle est, avec la dureté choisie.
tip-brush-darken = Ne peint la source que là où elle est plus sombre que le résultat : soies ou poils sombres sur un fond clair.
tip-brush-lighten = Ne peint la source que là où elle est plus claire que le résultat : poils clairs sur un fond sombre.
tip-brush-eraser = Ramène le résultat tel qu’il a été empilé.
brush-size = Taille
tip-brush-size = Le diamètre du pinceau, en pixels du résultat. [ et ] le réduisent et l’agrandissent.
brush-hardness = Dureté
tip-brush-hardness = Quelle part du pinceau peint pleinement avant que son bord ne s’estompe : faible pour un bord doux qui se fond, élevée pour un bord net.
brush-opacity = Opacité
tip-brush-opacity = La force avec laquelle un trait peint.
brush-pressure = Utiliser la pression du stylet
tip-brush-pressure = La pression d’un stylet réduit le pinceau, là où le système la transmet (Windows).
retouch-boost = Éclaircissement
tip-boost = Affiche les deux images plus claires, pour travailler dans les zones sombres. Ne change que ce que vous voyez, pas le résultat.

## Export tab

export-nothing = Empilez d’abord les vues : chaque pile est un résultat à exporter.
export-settings = Paramètres d’exportation
export-format = Format
tip-export-format = TIFF pour la retouche ; PNG pour le web sans perte ; JPEG pour le partage ; DNG pour développer la pile comme un fichier RAW ; OpenEXR pour la composition, en flottant 32 bits.
export-depth = Profondeur
tip-export-depth = 16 bits gardent des dégradés lisses au fil des retouches ; 8 bits suffisent pour une image finale ; le flottant 32 bits garde toutes les valeurs, et la plage étendue ; le flottant 16 bits garde la plage étendue dans un fichier deux fois plus petit, à environ trois chiffres près.
export-depth-8 = 8 bits
export-depth-16 = 16 bits
export-depth-32 = Flottant 32 bits
export-depth-16-float = Flottant 16 bits
export-compression = Compression
tip-tiff-compression = Deflate et LZW ne perdent rien et donnent des fichiers plus petits ; les fichiers non compressés s’ouvrent dans tous les logiciels.
tip-exr-compression = ZIP convient à la plupart des images ; PIZ aux images bruitées ; aucune ne perd rien.
tip-dng-compression = JPEG sans perte (fichiers 16 bits) et Deflate (fichiers flottants 32 bits) donnent des fichiers plus petits qui ne perdent rien.
compression-none = Aucune
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP, ligne par ligne
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = JPEG sans perte
export-exr-half = Demi-flottants
tip-exr-half = Flottants 16 bits : deux fois plus petits, moins précis.
export-jpeg-quality = Qualité
tip-jpeg-quality = 90 à 95 pour une image à garder, 75 à 85 pour le web.
export-subsampling = Détail des couleurs
tip-jpeg-subsampling = Le détail des couleurs complet (4:4:4) garde les bords colorés fins ; 4:2:0 donne des fichiers plus petits.
subsampling-444 = Complet (4:4:4)
subsampling-422 = Moitié en largeur (4:2:2)
subsampling-420 = Quart (4:2:0)
export-dng-look = Rendu
tip-dng-look = Traité garde les couleurs telles que la pile les a ; brut les laisse au logiciel de développement RAW.
dng-look-rendered = Traité
dng-look-raw = Brut
export-dng-preview = Incorporer un aperçu
tip-dng-preview = Une petite image au début du fichier, que les explorateurs de fichiers affichent sans le développer.
export-extended-range = Conserver la plage étendue
tip-extended-range = Garde les valeurs de la pile au-delà du noir et du blanc, avant leur retour dans la plage normale, pour retoucher en flottant. Seuls les fichiers flottants peuvent les contenir.
export-profile = Profil colorimétrique
export-profile-input = Garder le profil des vues
tip-profile-input = Le profil dans lequel les vues ont été prises ou exportées, incorporé au fichier.
export-profile-srgb = sRGB
tip-profile-srgb = Les couleurs du web et de la plupart des écrans : le choix le plus sûr pour le partage.
export-profile-pro-photo = Gamut étendu (ProPhoto RGB)
export-profile-rec2020 = Gamut étendu (Rec. 2020)
tip-profile-wide = Garde des couleurs saturées que le sRGB ne peut pas contenir, pour la retouche ; convertissez en sRGB avant de partager.
export-metadata = Copier les métadonnées de la vue
tip-export-metadata = L’appareil, l’objectif, l’exposition, la date, le lieu et les mots-clés de la vue, dans le fichier.
tip-metadata-frame = La vue, comptée à partir de 1 dans l’ordre de la liste des vues, dont le fichier reçoit les métadonnées.
export-template = Nom du fichier
tip-export-template = Le nom du fichier sans son extension. Les jetons ci-dessous sont remplacés.
export-tokens = Jetons : { $tokens }
export-alongside = Exporter aussi
export-depth-map = Carte de profondeur
tip-export-depth-map = Dans quelle vue chaque point est le plus net, en TIFF gris 16 bits à côté du résultat : pour les masques et la 3D.
export-confidence-map = Carte de confiance
tip-export-confidence-map = Le degré de certitude de la carte de profondeur en chaque point, en TIFF gris 16 bits à côté du résultat.
export-maps-none = Seuls les résultats par carte de profondeur ont une carte de profondeur et une carte de confiance.
export-aligned-frames = Vues alignées
tip-export-aligned-frames = Chaque vue telle qu’alignée sur le cadre du résultat, en fichiers TIFF 16 bits dans un dossier à part : pour retoucher dans d’autres logiciels.
export-aligned-as-output = Au format du résultat
tip-export-aligned-as-output = Écrit les vues alignées avec le format, la profondeur, la compression et le profil colorimétrique choisis ci-dessus pour le résultat, plutôt qu’en TIFF 16 bits : en JPEG pour un coup d’œil rapide, par exemple.
export-pick = Choisissez un résultat à exporter.
export-estimate = { $size } en { $files ->
    [1] un fichier
   *[other] { $files } fichiers
}
export-estimate-about = Environ { $size } en { $files ->
    [1] un fichier
   *[other] { $files } fichiers
}
tip-export-estimate = La taille des fichiers compressés dépend de l’image : celle du fichier principal est mesurée sur quelques recadrages du résultat, ce qui prend un instant, elle est donc proche mais pas exacte ; celle des fichiers qui l’accompagnent est une estimation.
export-overwrite = Remplacer les fichiers existants
tip-export-overwrite = Désactivé, une exportation qui remplacerait un fichier s’arrête et dit lequel.
export-run = Exporter…
tip-export-run = Écrit le résultat, et ce qui l’accompagne, dans un dossier de votre choix.
export-remove = Retirer le résultat

## Presets

menu-presets = Préréglages
presets-built-in = Préréglages intégrés
presets-apply-file = Appliquer un fichier de préréglage…
presets-save = Enregistrer comme préréglage…
presets-save-title = Enregistrer comme préréglage
preset-apply-title = Appliquer { $name }
preset-apply-groups = Les paramètres à reprendre :
preset-apply = Appliquer
preset-name = Nom
preset-description = Description
preset-save-groups = Les paramètres à enregistrer :
preset-complete = Tous les paramètres, y compris ceux par défaut
tip-preset-complete = Activé, appliquer le préréglage donne ces paramètres, quels que soient ceux du projet. Désactivé, il ne contient que ce que vous avez changé, et s’ajoute aux autres paramètres.
preset-save = Enregistrer…
preset-group-develop = Développement RAW
preset-group-align = Alignement
preset-group-stack = Empilement
preset-group-output = Résultat
notice-preset-applied = { $name } appliqué.
notice-preset-saved = Préréglage enregistré sous { $path }
notice-preset-empty = { $name } ne contient aucun paramètre.

## Batch tab

batch-intro = Empile toutes les piles d’un dossier (un dossier de dossiers de piles, ou un seul dossier de vues à séparer en piles) en projets et en fichiers, selon les paramètres d’exportation du préréglage, avec un résumé.
batch-input = Dossier des piles
batch-output = Dossier des résultats
batch-preset = Préréglage
batch-preset-file = Un fichier de préréglage
batch-preset-path = Fichier de préréglage
batch-method = Méthode : { $method } (comme dans l’onglet Empiler)
batch-run = Lancer le lot

## Preferences

prefs-title = Préférences
prefs-memory = Mémoire
prefs-memory-suggested = Utiliser la valeur conseillée
prefs-memory-installed = Cet ordinateur a { $installed } Go ; { $suggested } Mio sont conseillés.
prefs-memory-unknown = La mémoire installée est inconnue ; { $suggested } Mio sont conseillés.
prefs-memory-help = L’empilement garde son travail en mémoire jusqu’à cette limite. Au-delà, le travail va dans le dossier de cache sur le disque : c’est plus lent, mais les grandes piles ne manquent jamais de mémoire. Un quart de la mémoire installée laisse le reste au système et à vos autres logiciels.
prefs-compute = Traitement
prefs-device-auto = Le GPU s’il réussit son test, sinon le CPU
tip-device-auto = La carte graphique empile si elle calcule la même chose que le CPU, ce qui est vérifié au démarrage de FloraStack.
prefs-device-cpu = Le CPU seulement
tip-device-cpu = Jamais la carte graphique : quand son pilote se comporte mal.
prefs-device-gpu = N’importe quel GPU, logiciels compris
tip-device-gpu = Les moteurs de rendu logiciels calculent correctement, mais plus lentement que le CPU : pour les tests.
prefs-test-gpu = Tester le GPU
tip-test-gpu = Relance l’autotest du GPU, maintenant : après une mise à jour du pilote, par exemple.
prefs-gpu-passed = Le GPU a réussi : { $name }
prefs-gpu-unused = Le CPU empile : { $reason }
prefs-cache = Cache
prefs-cache-help = Les projets temporaires et le travail au-delà de la mémoire ci-dessus vont ici. Les projets temporaires créés avant restent où ils sont.
prefs-cache-projects = Projets temporaires
prefs-cache-tiles = Travail de l’empilement sur le disque
prefs-cache-project = Le cache du projet ouvert
prefs-cache-sources = Vues transformées pour la retouche (dans le cache du projet)
prefs-source-limit = Garder les vues transformées pour la retouche jusqu’à
tip-source-limit = Une vue utilisée comme source de retouche est gardée transformée sur le résultat, en pleine précision (environ 300 Mo pour 24 Mpx), pour la rechoisir rapidement. Au-delà de cette limite, les moins récemment utilisées sont retirées ; elles sont transformées à nouveau au besoin, et rien de ce qui est peint ne change.
prefs-cache-clean = Nettoyer
prefs-orphan-days = Proposer la corbeille pour les projets sans nom après
prefs-days = {" "}jours
tip-orphan-days = Les projets que vous n’avez jamais nommés restent dans le dossier de cache. Quand l’un d’eux est resté inutilisé aussi longtemps, on vous demande au démarrage s’il faut le mettre à la corbeille. Rien ne part sans votre accord.
prefs-temporary-limit = Garder les projets sans nom jusqu’à
prefs-no-limit = sans limite
tip-temporary-limit = Quand les projets que vous n’avez jamais nommés occupent plus que cela, les moins récemment utilisés sont aussi proposés pour la corbeille au démarrage, quel que soit leur âge : le projet ouvert et le plus récemment utilisé restent toujours. Rien ne part sans votre accord. 0 pour aucune limite.
drive-removable = Le dossier de cache est sur un disque amovible : ce qui en est mis à la corbeille peut être supprimé définitivement.
drive-network = Le dossier de cache est sur un lecteur réseau : ce qui en est mis à la corbeille peut être supprimé définitivement.
tip-cache-clean = Retire ce que des empilements interrompus par un plantage ont laissé sur le disque.
prefs-autosave = Enregistrement automatique
prefs-minutes = {" "}min
prefs-autosave-help = après la première modification non enregistrée ; 0 pour jamais.
prefs-appearance = Apparence
prefs-theme = Thème
prefs-theme-dark = Sombre
prefs-theme-light = Clair
prefs-language = Langue
language-system = Langue du système ({ $name })
language-beta = { $name } (bêta)
prefs-display = Profil d’écran
prefs-display-automatic = Automatique
tip-display-automatic = Le profil que votre système a pour l’écran où se trouve la fenêtre, recherché à nouveau quand la fenêtre passe sur un autre écran.
prefs-display-srgb = sRGB
tip-display-srgb = Afficher les images en sRGB, quel que soit l’écran.
prefs-display-file = Fichier de profil
tip-display-file = Un fichier de profil ICC, utilisé sur tous les écrans, comme celui qu’a créé votre logiciel d’étalonnage.
prefs-display-help = Comment les couleurs de la visionneuse sont préparées pour votre moniteur. Là où le système gère lui-même les couleurs (la gestion automatique des couleurs de Windows ou le HDR), la visionneuse envoie du sRGB et laisse le système le convertir.
display-profile-using = Affichage des images avec { $name }.
display-srgb-chosen = Affichage des images en sRGB.
display-srgb-system = Affichage des images en sRGB : le système les convertit pour cet écran.
display-srgb-none = Affichage des images en sRGB : cet écran n’a pas de profil.
display-srgb-unusable = Affichage des images en sRGB : le profil d’écran est inutilisable ({ $reason }).
prefs-privacy = Confidentialité
prefs-no-telemetry = { $name } n’envoie rien nulle part : ni télémétrie, ni statistiques d’utilisation, ni rapports de plantage, ni recherche de mises à jour. Vos photos et vos paramètres restent sur cet ordinateur.
prefs-ok = OK

## The viewer

view-hint = Déposez des vues, un dossier ou un projet ici.
view-hint-web = Déposez des vues ici.
view-loading = Chargement…
drop-hint = Déposer pour ouvrir ou ajouter

## Banners

orphans-found = { $count ->
    [1] Un projet temporaire que vous n’avez pas utilisé récemment occupe
   *[other] { $count } projets temporaires que vous n’avez pas utilisés récemment occupent
} { $size } Mo.
orphans-trash = Mettre à la corbeille
orphans-keep = Garder

## Dialogs

cancel = Annuler
close = Fermer
browse = Parcourir…
unsaved-title = Modifications non enregistrées
unsaved-text = Le projet a des modifications qui ne sont pas enregistrées.
unsaved-save = Enregistrer
unsaved-discard = Ne pas enregistrer
save-as-name = Nom
save-as-folder = Dans le dossier
save-as-save = Enregistrer
about-version = Version { $version }
about-text = Empilement de mise au point libre et open source. Sous licence MIT ou Apache 2.0.
stacks-title = Piles trouvées
stacks-found = { $count } piles dans ce dossier. Choisissez celle à ajouter :
stacks-found-web = { $count } piles parmi ces fichiers. Choisissez celle à ajouter :
stacks-stack = { $first } et les suivantes, { $count } vues

## Command palette

palette-hint = Tapez une commande ou une action…
palette-parameters = Paramètres :
palette-json = Modifier en JSON
palette-json-tip = Écrire les paramètres en JSON au lieu du formulaire, ou revenir au formulaire.
palette-form-invalid = Un champ JSON est illisible : corrigez-le d’abord.
palette-run = Exécuter
palette-back = Retour
palette-nothing = Aucune correspondance.

## Scientific export and annotation controls

export-scientific = Résultats scientifiques et annotations
export-calibrated-depth = Profondeur étalonnée (TIFF flottant, µm)
export-known-step = Le pas de capture est connu
export-z-step = Pas signé
export-z-origin = Z de la première capture
export-z-convention = Z suit l’ordre de capture enregistré, vues désactivées ou rejetées comprises. Un pas négatif inverse le sens.
export-contribution-maps = Cartes de contribution par vue
export-alignment-csv = CSV des paramètres d’alignement
export-sidecar-always = Chaque exportation comprend un fichier JSON annexe avec les paramètres, la version et les empreintes des entrées.
export-calibration = Étalonnage de l’objectif ou du grandissement
calibration-none = Pas d’étalonnage
calibration-master = Mesurez les pixels par micromètre sur l’image de la vue de référence de l’alignement. La mise à l’échelle du cadre est appliquée automatiquement.
calibration-name = Nom du profil
calibration-profile = Profil d’étalonnage
calibration-ppm = Pixels par micromètre
calibration-save = Enregistrer et utiliser l’étalonnage
calibration-delete = Supprimer le profil
export-annotations = Rendre les calques d’annotation
annotation-remove = Retirer le calque
annotation-white = Encre blanche
annotation-text-size = Hauteur du texte (px)
annotation-auto-length = Longueur d’échelle automatique
annotation-position = Position
annotation-top-left = En haut à gauche
annotation-top-right = En haut à droite
annotation-bottom-left = En bas à gauche
annotation-bottom-right = En bas à droite
annotation-style = Style de barre
annotation-solid = Pleine
annotation-bracket = Crochet
annotation-x = Position horizontale
annotation-y = Position verticale
annotation-add-scale = Ajouter une barre d’échelle
annotation-scale-name = Barre d’échelle
annotation-label = Texte de l’étiquette
annotation-add-label = Ajouter une étiquette
parallax-title = Modèle 3D et stéréo
parallax-relative = Profondeur de mise au point relative ; inversez si la première vue est la plus éloignée. Les surfaces cachées restent des trous.
parallax-confidence = Confiance minimale
parallax-smoothing = Lissage de la profondeur
parallax-reverse = Inverser le sens de la profondeur
parallax-relief = Hauteur du relief
parallax-baseline = Base stéréo
parallax-jump = Saut de profondeur maximal
parallax-resolution = Taille d’image maximale
parallax-grid = Taille de maillage maximale
parallax-frames = Images de l’animation
parallax-fps = Images par seconde
parallax-view = Construire l’aperçu 3D
parallax-show = Afficher le relief 3D
parallax-orbit = Faites glisser pour tourner autour, la molette pour zoomer, double-cliquez pour réinitialiser.
parallax-glb = Exporter en GLB…
parallax-obj = Exporter en OBJ…
parallax-parallel = Exporter une paire parallèle…
parallax-cross = Exporter une paire croisée…
parallax-anaglyph = Exporter un anaglyphe rouge-cyan…
parallax-animation = Exporter un GIF oscillant…
parallax-exported = Exportation de parallaxe terminée.
relief-gpu-needed = La visionneuse 3D en orbite demande un moteur de rendu wgpu.

## The Adjust tab

adjust-nothing = Empilez d’abord les vues : les réglages s’appliquent à un résultat.
adjust-output = Résultat
adjust-pick-output = Choisir un résultat
adjust-opening = Ouverture du résultat pour les réglages…
adjust-hint = Choisissez un résultat à régler dans le panneau de droite.
adjust-before = Avant
tip-adjust-before = Affiche le résultat tel qu’il a été empilé, sans ses réglages ni son recadrage, pour comparer.
adjust-show-mask = Afficher le masque
tip-adjust-show-mask = Teinte en rouge la zone du masque sélectionné.
adjust-reset = Tout réinitialiser
tip-adjust-reset = Retire tous les réglages et masques de ce résultat, en une étape qu’Annuler défait.
adjust-geometry = Recadrage et rotation
adjust-rotate-left = Tourner à gauche
tip-adjust-rotate-left = Tourne l’image d’un quart de tour dans le sens inverse des aiguilles d’une montre.
adjust-rotate-right = Tourner à droite
tip-adjust-rotate-right = Tourne l’image d’un quart de tour dans le sens des aiguilles d’une montre.
adjust-mirror-horizontal = Miroir horizontal
tip-adjust-mirror-horizontal = Inverse la gauche et la droite.
adjust-mirror-vertical = Miroir vertical
tip-adjust-mirror-vertical = Inverse le haut et le bas.
adjust-straighten = Redresser
tip-adjust-straighten = Tourne l’image d’un petit angle, dans le sens des aiguilles d’une montre quand la valeur monte, et garde la plus grande partie sans coins vides.
adjust-crop = Recadrer
tip-adjust-crop = Affiche toute l’image avec un cadre autour de la partie à garder.
adjust-ratio = Proportions
adjust-ratio-free = Libre
adjust-ratio-original = Original
adjust-crop-done = Terminé
tip-adjust-crop-done = Affiche l’image recadrée. Entrée et Échap aussi.
adjust-crop-reset = Réinitialiser le recadrage
tip-adjust-crop-reset = Garde à nouveau toute l’image, non redressée.
adjust-crop-hint = Faites glisser les coins et les côtés du cadre pour le dimensionner, ou son intérieur pour le déplacer.
adjust-light = Lumière
adjust-color = Couleur
adjust-detail = Détail
adjust-exposure = Exposition
tip-adjust-exposure = La luminosité en IL : +1 est deux fois plus clair.
adjust-contrast = Contraste
tip-adjust-contrast = Écarte les tons autour du gris moyen, ou les rapproche.
adjust-highlights = Hautes lumières
tip-adjust-highlights = La luminosité des tons clairs ; baisser récupère leur détail.
adjust-shadows = Ombres
tip-adjust-shadows = La luminosité des tons sombres ; monter les déboucher.
adjust-whites = Blancs
tip-adjust-whites = Déplace le point blanc.
adjust-blacks = Noirs
tip-adjust-blacks = Déplace le point noir.
adjust-temperature = Température
tip-adjust-temperature = Plus chaud (vers le haut) ou plus froid (vers le bas) que le résultat tel qu’empilé.
adjust-tint = Teinte
tip-adjust-tint = Magenta (vers le haut) ou vert (vers le bas).
adjust-vibrance = Vibrance
tip-adjust-vibrance = Une saturation qui épargne les couleurs déjà saturées. Sur toute l’image seulement.
adjust-saturation = Saturation
tip-adjust-saturation = La saturation de toutes les couleurs également ; au minimum, noir et blanc.
adjust-texture = Texture
tip-adjust-texture = Le contraste du détail fin et de la texture des surfaces.
adjust-clarity = Clarté
tip-adjust-clarity = Le contraste du détail moyen : du punch vers le haut, de la douceur vers le bas.
adjust-dehaze = Correction du voile
tip-adjust-dehaze = Retire le voile, ou en ajoute.
adjust-sharpening = Netteté
tip-adjust-sharpening = Le renforcement de la netteté de l’image.
adjust-sharpen-radius = Rayon
tip-adjust-sharpen-radius = La taille du détail sur lequel agit la netteté, en pixels.
adjust-sharpen-detail = Détail
tip-adjust-sharpen-detail = À quel point la netteté favorise le détail fin plutôt que les bords.
adjust-sharpen-masking = Masquage
tip-adjust-sharpen-masking = Limite la netteté aux bords, en épargnant les zones lisses.
adjust-noise-reduction = Réduction du bruit
tip-adjust-noise-reduction = Lisse le bruit de luminance.
adjust-noise-detail = Détail
tip-adjust-noise-detail = Combien de détail garde la réduction du bruit.
adjust-color-noise = Bruit de couleur
tip-adjust-color-noise = Lisse les taches colorées.
adjust-masks = Masques
adjust-no-masks = Aucun masque : les curseurs ci-dessus règlent toute l’image.
tip-adjust-mask-visible = Affiche ou masque les réglages du masque.
adjust-mask-unnamed = Masque { $id }
adjust-add-mask = Ajouter un masque
adjust-remove-mask = Retirer le masque
adjust-shape-subject = Zones nettes
adjust-shape-background = Zones floues
adjust-shape-object = Sujet (IA)
adjust-shape-described = Décrit (IA)
adjust-object-hint = Cliquez sur le sujet dans l’image pour le sélectionner avec le modèle d’IA.
adjust-shape-ai-background = Arrière-plan (IA)
adjust-ai = Sélection par IA
adjust-model-missing = La sélection par IA demande le modèle SAM 3 de Meta (3,4 Go), que FloraStack n’inclut pas.
adjust-model-download = Page de téléchargement
adjust-model-license = Licence SAM
adjust-model-steps = Sur la page de téléchargement, acceptez la licence de Meta, puis téléchargez model.safetensors, vocab.json et merges.txt dans un même dossier, et choisissez-le ici.
adjust-model-choose = Choisir le dossier du modèle…
tip-adjust-model-choose = FloraStack vérifie les fichiers (ce qui prend un moment pour 3,4 Go) et retient le dossier.
adjust-model-checking = Vérification des fichiers du modèle…
adjust-ai-working = Le modèle d’IA travaille… La première sélection charge le modèle et lit l’image, ce qui peut prendre une minute.
adjust-describe-hint = Quoi sélectionner, en anglais : insect, par exemple
adjust-describe-select = Sélectionner
adjust-object-selected = Sélectionné par le modèle d’IA. Cliquez à nouveau pour ajouter ; Alt+clic pour exclure une partie.
adjust-described = Tout ce que le modèle d’IA voit comme « { $text } ».
adjust-shape-depth = Plage de profondeur
adjust-shape-linear = Dégradé linéaire
adjust-shape-radial = Dégradé radial
adjust-shape-brush = Pinceau
adjust-shape-luminance = Plage de luminance
adjust-shape-color = Plage de couleurs
adjust-shape-whole = Toute l’image
adjust-mask-name = Nom
adjust-invert = Inverser
tip-adjust-invert = Sélectionne plutôt ce que le masque laisse de côté.
adjust-refine = Affiner les bords
tip-adjust-refine = Fait suivre aux bords du masque ceux de l’image.
adjust-amount = Intensité
tip-adjust-amount = La force avec laquelle le masque applique ses réglages.
adjust-components = Formes
adjust-op-add = Ajouter
adjust-op-subtract = Soustraire
adjust-op-intersect = Intersection
adjust-remove-component = Retirer
tip-adjust-remove-component = Retire cette forme du masque.
adjust-add-component = Ajouter une forme
adjust-mask-adjustments = Réglages du masque
adjust-sharpness = Netteté
tip-adjust-sharpness = Accentue (vers le haut) ou adoucit (vers le bas) là où le masque sélectionne.
adjust-noise = Bruit
tip-adjust-noise = Réduit le bruit (vers le haut) là où le masque sélectionne.
adjust-feather = Contour progressif
tip-adjust-feather = La douceur avec laquelle l’ellipse s’estompe sur son bord.
adjust-angle = Angle
tip-adjust-angle = La rotation de l’ellipse, en degrés.
adjust-luminance-low = Le plus sombre
tip-adjust-luminance-low = Le ton le plus sombre entièrement sélectionné, en IL : 0 est huit IL sous le blanc, 1 le blanc.
adjust-luminance-high = Le plus clair
tip-adjust-luminance-high = Le ton le plus clair entièrement sélectionné ; à 1, tout ce qui est plus clair aussi.
adjust-low-feather = Fondu en dessous
tip-adjust-low-feather = Jusqu’où, sous le ton le plus sombre, la sélection s’estompe.
adjust-high-feather = Fondu au-dessus
tip-adjust-high-feather = Jusqu’où, au-dessus du ton le plus clair, la sélection s’estompe.
adjust-depth-from = De
tip-adjust-depth-from = Où commence la plage : 0 est la première vue de la pile, 1 la dernière.
adjust-depth-to = À
tip-adjust-depth-to = Où finit la plage.
tip-adjust-depth-feather = Jusqu’où, au-delà de la plage, la sélection s’estompe.
adjust-refine-color = Tolérance
tip-adjust-refine-color = Plus haute, elle ne sélectionne que les couleurs très proches des échantillons.
adjust-color-samples = { $count ->
    [1] Une couleur prélevée
   *[other] { $count } couleurs prélevées
}
adjust-clear-samples = Effacer les échantillons
adjust-brush-strokes = { $count ->
    [1] Un trait
   *[other] { $count } traits
}
adjust-linear-hint = Faites glisser les deux poignées sur l’image : plein effet à la première, aucun à la seconde.
adjust-brush = Pinceau
adjust-brush-size = Taille
tip-adjust-brush-size = Le rayon du pinceau, en part du grand côté de l’image.
tip-adjust-brush-feather = La douceur avec laquelle le bord du pinceau s’estompe.
adjust-brush-flow = Flux
tip-adjust-brush-flow = Ce que chaque touche ajoute.
adjust-erase = Effacer
tip-adjust-erase = Enlève ce que les traits précédents ont peint.
adjust-brush-hint = Faites glisser sur l’image pour peindre le masque.
adjust-pick-color = Prélever une couleur
adjust-picking = Cliquez sur l’image…
tip-adjust-pick-color = Cliquez sur l’image pour ajouter la couleur de ce point à la plage de couleurs.
adjust-map-depth = Cartographier la profondeur
tip-adjust-map-depth = Mesure une fois quelle vue était nette en chaque point, pour la plage de profondeur.
adjust-mapping-depth = Mesure de la profondeur de la pile…

## What the engine says (locales/en-US/engine.ftl): commands' titles and summaries

command-adjust-addMask-title = Ajouter un masque
command-adjust-addMask-summary = Ajoute un masque par-dessus ceux d’un résultat, en une étape d’annulation.
command-adjust-close-title = Fermer les réglages
command-adjust-close-summary = Ferme le résultat ouvert pour les réglages.
command-adjust-crop-title = Recadrer et redresser
command-adjust-crop-summary = Recadre un résultat, ou le redresse d’un angle, en une étape d’annulation.
command-adjust-describe-title = Description (IA)
command-adjust-describe-summary = Sélectionne dans un masque, avec le modèle d’IA, tout ce que nomme une description dans le résultat ouvert pour les réglages, en une étape d’annulation.
command-adjust-get-title = Réglages
command-adjust-get-summary = Les réglages d’un résultat : ceux de toute l’image et ceux de ses masques.
command-adjust-mapDepth-title = Cartographier la profondeur de la pile
command-adjust-mapDepth-summary = Mesure la profondeur du résultat ouvert pour les réglages d’après la netteté de ses vues, pour ses masques de profondeur.
command-adjust-mirror-title = Miroir
command-adjust-mirror-summary = Inverse un résultat de gauche à droite ou de haut en bas, en une étape d’annulation.
command-adjust-model-title = Modèle d’IA
command-adjust-model-summary = Si le modèle SAM 3 de Meta, dont les sélections par IA ont besoin, est installé, et où.
command-adjust-moveMask-title = Déplacer un masque
command-adjust-moveMask-summary = Déplace l’un des masques d’un résultat à une autre place dans leur ordre, en une étape d’annulation.
command-adjust-open-title = Ouvrir pour les réglages
command-adjust-open-summary = Ouvre un résultat pour les réglages, pour que `adjust.preview` puisse montrer ses réglages.
command-adjust-preview-title = Aperçu des réglages
command-adjust-preview-summary = Rend le résultat ouvert pour les réglages avec ses réglages, réduit à la taille d’une vue.
command-adjust-removeMask-title = Retirer un masque
command-adjust-removeMask-summary = Retire l’un des masques d’un résultat, en une étape d’annulation.
command-adjust-reset-title = Réinitialiser les réglages
command-adjust-reset-summary = Retire les réglages et les masques d’un résultat, en une étape d’annulation.
command-adjust-rotate-title = Tourner
command-adjust-rotate-summary = Tourne un résultat par quarts de tour, en une étape d’annulation.
command-adjust-sampleColor-title = Prélever une couleur
command-adjust-sampleColor-summary = La couleur du résultat ouvert pour les réglages en un point, pour un masque de plage de couleurs.
command-adjust-select-title = Sélection (IA)
command-adjust-select-summary = Sélectionne dans un masque, avec le modèle d’IA, un objet du résultat ouvert pour les réglages à partir de clics dessus, en une étape d’annulation.
command-adjust-set-title = Définir les réglages
command-adjust-set-summary = Remplace les réglages d’un résultat, ceux de toute l’image et ceux de ses masques, en une étape d’annulation.
command-adjust-setMask-title = Définir un masque
command-adjust-setMask-summary = Remplace l’un des masques d’un résultat, celui qui a le même identifiant, en une étape d’annulation.
command-adjust-setModel-title = Définir le dossier du modèle d’IA
command-adjust-setModel-summary = Vérifie un dossier de fichiers de SAM 3 et le retient pour les sélections par IA.
command-adjust-stroke-title = Coup de pinceau
command-adjust-stroke-summary = Peint un coup de pinceau sur un masque, en une étape d’annulation.
command-align-get-title = Paramètres d’alignement
command-align-get-summary = Les paramètres d’alignement, d’ordre, de cadrage et de netteté de la pile.
command-align-info-title = Alignement
command-align-info-summary = L’alignement de la pile tel que le projet le contient : celui de chaque vue, l’ordre de traitement et les cadrages du résultat.
command-align-reset-title = Réinitialiser les paramètres d’alignement
command-align-reset-summary = Remet chaque paramètre d’alignement à sa valeur par défaut.
command-align-run-title = Aligner les vues
command-align-run-summary = Aligne les vues activées et ordonne la pile depuis son extrémité étroite.
command-align-set-title = Définir les paramètres d’alignement
command-align-set-summary = Change certains des paramètres d’alignement, d’ordre, de cadrage et de netteté de la pile.
command-align-setMaster-title = Prendre comme référence
command-align-setMaster-summary = Fait d’une vue la référence sur laquelle les autres sont alignées, ou laisse la pile la choisir à nouveau.
command-align-sortByScale-title = Trier les vues par échelle
command-align-sortByScale-summary = Range les vues activées dans l’ordre de leur échelle, puis les aligne dans cet ordre.
command-annotation-get-title = Calques d’annotation
command-annotation-get-summary = Liste les calques d’annotation non destructifs d’un résultat.
command-annotation-set-title = Définir les calques d’annotation
command-annotation-set-summary = Remplace les calques d’annotation d’un résultat en une étape d’annulation.
command-batch-run-title = Traiter un lot
command-batch-run-summary = Met en file des piles comme projets distincts, exporte leurs résultats et écrit un résumé CSV.
command-cache-info-title = Taille des caches
command-cache-info-summary = La place que prennent les caches : projets temporaires, tuiles déchargées sur le disque et cache du projet ouvert.
command-cache-removeAbandoned-title = Retirer les fichiers de tuiles abandonnés
command-cache-removeAbandoned-summary = Retire les dossiers de tuiles que des exécutions interrompues par un plantage ont laissés dans le dossier des tuiles.
command-cache-setFolder-title = Définir le dossier de cache
command-cache-setFolder-summary = Place les projets temporaires et les tuiles déchargées dans un dossier de votre choix.
command-cache-setSourceLimit-title = Définir la limite des sources de retouche
command-cache-setSourceLimit-summary = Limite la place que prennent sur le disque les vues transformées pour la retouche dans le cache du projet.
command-calibration-get-title = Profils d’étalonnage
command-calibration-get-summary = Liste les étalonnages d’objectif et de grandissement de l’utilisateur.
command-calibration-set-title = Enregistrer les profils d’étalonnage
command-calibration-set-summary = Remplace la bibliothèque de profils d’étalonnage de l’utilisateur.
command-capture-calculate-title = Calculer le pas du rail
command-capture-calculate-summary = Conseille un espacement physique sur le rail fondé sur la diffraction et explique l’échantillonnage du capteur.
command-capture-camera-title = Contrôler l’appareil
command-capture-camera-summary = Détecte, connecte ou pilote un appareil photo pris en charge dans un processus dédié.
command-capture-info-title = Appareils de capture
command-capture-info-summary = Indique les appareils connectés, leurs capacités et les repères relatifs de l’objectif.
command-capture-rail-title = Contrôler le rail
command-capture-rail-summary = Liste les ports série, connecte un rail, le déplace ou l’arrête.
command-capture-run-title = Capturer et empiler
command-capture-run-summary = Prend une séquence d’objectif ou de rail dans le dossier surveillé tout en empilant des aperçus.
command-compute-info-title = Processeur de calcul
command-compute-info-summary = Quel processeur empile, le GPU ou le CPU, et pourquoi, et combien de mémoire l’empilement peut utiliser.
command-compute-set-title = Choisir le processeur de calcul
command-compute-set-summary = Choisit quel processeur empile, et combien de mémoire l’empilement peut utiliser.
command-compute-test-title = Tester le GPU
command-compute-test-summary = Sonde à nouveau le GPU et lance son autotest, maintenant.
command-defects-clear-title = Retirer le masque des défauts
command-defects-clear-summary = Retire le masque des défauts de la pile, pour qu’aucun pixel ne soit reconstitué.
command-defects-detect-title = Détecter poussières et pixels chauds
command-defects-detect-summary = Trouve les poussières et les pixels chauds des vues activées et en fait le masque des défauts de la pile.
command-defects-export-title = Exporter le masque des défauts
command-defects-export-summary = Écrit le masque des défauts de la pile en PNG 8 bits, taches noires sur blanc.
command-defects-import-title = Importer un masque des défauts
command-defects-import-summary = Fait d’une image de taches noires sur blanc le masque des défauts de la pile.
command-defects-info-title = Masque des défauts
command-defects-info-summary = Si la pile a un masque des défauts, d’où il vient et ce qu’il masque.
command-develop-get-title = Paramètres de développement
command-develop-get-summary = Les paramètres de développement des vues RAW de la pile, et comment ils ont été déterminés.
command-develop-reset-title = Réinitialiser les paramètres de développement
command-develop-reset-summary = Remet chaque paramètre de développement à sa valeur par défaut.
command-develop-set-title = Définir les paramètres de développement
command-develop-set-summary = Change certains des paramètres de développement des vues RAW de la pile.
command-edit-history-title = Historique des annulations
command-edit-history-summary = Liste ce que feraient Annuler et Rétablir, et si le projet a des modifications non enregistrées.
command-edit-redo-title = Rétablir
command-edit-redo-summary = Rétablit la dernière modification annulée.
command-edit-undo-title = Annuler
command-edit-undo-summary = Annule la dernière modification du projet.
command-export-estimate-title = Estimer la taille de l’exportation
command-export-estimate-summary = Environ combien d’octets l’exportation d’un résultat écrira, et en combien de fichiers.
command-export-get-title = Paramètres d’exportation
command-export-get-summary = Les paramètres de sortie du projet : format, profondeur, profil, métadonnées, noms de fichier et extras.
command-export-measure-title = Mesurer la compression de l’exportation
command-export-measure-summary = Mesure à quel point un résultat se compresse avec les paramètres d’exportation.
command-export-reproduce-title = Reproduire une exportation
command-export-reproduce-summary = Recalcule une exportation à partir de son fichier annexe et des fichiers d’entrée d’origine.
command-export-reset-title = Réinitialiser les paramètres d’exportation
command-export-reset-summary = Remet chaque paramètre de sortie à sa valeur par défaut.
command-export-run-title = Exporter le résultat
command-export-run-summary = Écrit un résultat dans un dossier avec les paramètres de sortie, et ses extras à côté.
command-export-set-title = Définir les paramètres d’exportation
command-export-set-summary = Change certains des paramètres de sortie du projet.
command-filmstrip-crop-title = Recadrer le film fixe à 100 %
command-filmstrip-crop-summary = Fait le recadrage aligné d’une même zone de chaque vue en pleine taille, pour le film fixe.
command-filmstrip-list-title = Film fixe
command-filmstrip-list-summary = Les aperçus de chaque vue, telle que prise et alignée, avec ses signalements et le mouvement qui y a été trouvé.
command-filmstrip-update-title = Mettre à jour le film fixe
command-filmstrip-update-summary = Fait les aperçus des vues qui manquent ou ne sont plus à jour.
command-job-cancel-title = Annuler une tâche
command-job-cancel-summary = Annule une tâche.
command-job-list-title = Lister les tâches
command-job-list-summary = Liste les tâches en attente et en cours, puis les dernières terminées, avec leur progression et leurs résultats.
command-output-list-title = Lister les résultats
command-output-list-summary = Liste les résultats, du plus ancien au plus récent : comment chacun a été fait, ses cartes et ses calques de retouche.
command-output-remove-title = Retirer le résultat
command-output-remove-summary = Retire un résultat du projet.
command-output-rename-title = Renommer le résultat
command-output-rename-summary = Renomme un résultat.
command-output-render-title = Rendre le résultat
command-output-render-summary = Rend un résultat tel qu’il est écrit : avec ses traits de retouche visibles et ses réglages.
command-output-save-title = Enregistrer le résultat
command-output-save-summary = Écrit un résultat dans un fichier image, au format, à la profondeur et dans le profil colorimétrique donnés.
command-parallax-animate-title = Exporter une animation oscillante
command-parallax-animate-summary = Exporte une animation de parallaxe en va-et-vient, en boucle, au format GIF.
command-parallax-mesh-title = Exporter un maillage 3D
command-parallax-mesh-summary = Exporte un relief texturé de profondeur relative en GLB ou OBJ.
command-parallax-preview-title = Voir le relief 3D
command-parallax-preview-summary = Construit un relief texturé pour la visionneuse en orbite.
command-parallax-stereo-title = Exporter une stéréo synthétique
command-parallax-stereo-summary = Exporte des paires stéréo parallèles ou croisées, ou un anaglyphe rouge-cyan en PNG.
command-preset-apply-title = Appliquer un préréglage
command-preset-apply-summary = Applique un préréglage, un fichier ou un intégré, par-dessus les préférences du projet.
command-preset-list-title = Préréglages intégrés
command-preset-list-summary = Les préréglages fournis avec FloraStack : l’identifiant, le nom, la description et les groupes de chacun.
command-preset-read-title = Lire un préréglage
command-preset-read-summary = Lit un fichier de préréglage : son nom, sa description et ses préférences.
command-preset-save-title = Enregistrer un préréglage
command-preset-save-summary = Enregistre les préférences du projet, ou certains de leurs groupes, comme fichier de préréglage.
command-project-addFrames-title = Ajouter des vues
command-project-addFrames-summary = Ajoute des fichiers image et RAW à la fin de la liste des vues.
command-project-checkFrames-title = Vérifier les vues
command-project-checkFrames-summary = Liste les vues dont les fichiers sont introuvables ou ont changé depuis leur ajout.
command-project-close-title = Fermer le projet
command-project-close-summary = Ferme le projet ouvert.
command-project-findOrphans-title = Trouver les anciens projets temporaires
command-project-findOrphans-summary = Liste les projets temporaires assez anciens, ou au-delà du budget disque, pour être mis à la corbeille.
command-project-findStacks-title = Trouver les piles
command-project-findStacks-summary = Trouve où commence chaque pile dans un lot de fichiers qui en contient plusieurs, prises l’une après l’autre.
command-project-frames-title = Lister les vues
command-project-frames-summary = Liste les vues dans l’ordre, avec leurs fichiers, leurs empreintes et le résumé de leurs métadonnées.
command-project-info-title = Informations sur le projet
command-project-info-summary = Décrit le projet ouvert : son nom, son dossier, ses vues, ses résultats et son état d’annulation.
command-project-moveFrames-title = Déplacer des vues
command-project-moveFrames-summary = Déplace des vues à un autre endroit de la liste des vues.
command-project-new-title = Nouveau projet
command-project-new-summary = Crée un dossier de projet et ouvre le nouveau projet, en fermant le projet ouvert.
command-project-open-title = Ouvrir un projet
command-project-open-summary = Ouvre un dossier de projet, en fermant le projet ouvert.
command-project-removeFrames-title = Retirer des vues
command-project-removeFrames-summary = Retire des vues de la liste des vues.
command-project-rename-title = Renommer le projet
command-project-rename-summary = Donne un nom au projet ouvert, ce qui rend permanent un projet temporaire.
command-project-save-title = Enregistrer le projet
command-project-save-summary = Enregistre le projet ouvert dans son project.json.
command-project-saveAs-title = Enregistrer le projet sous
command-project-saveAs-summary = Enregistre le projet ouvert dans un autre dossier, où il reste ouvert.
command-project-setFramesEnabled-title = Activer ou désactiver des vues
command-project-setFramesEnabled-summary = Choisit si des vues entrent dans les piles.
command-project-trashOrphans-title = Mettre les anciens projets temporaires à la corbeille
command-project-trashOrphans-summary = Met les projets temporaires orphelins à la corbeille.
command-retouch-addLayer-title = Ajouter un calque de retouche
command-retouch-addLayer-summary = Ajoute un calque de retouche vide par-dessus ceux d’un résultat.
command-retouch-cancelPaint-title = Annuler le trait en cours
command-retouch-cancelPaint-summary = Reprend le trait en train d’être tracé.
command-retouch-close-title = Fermer la retouche
command-retouch-close-summary = Ferme le résultat ouvert pour la retouche, en mettant son rendu en cache.
command-retouch-mapFocus-title = Cartographier les vues les plus nettes
command-retouch-mapFocus-summary = Associe chaque point du résultat ouvert pour la retouche à sa vue la plus nette.
command-retouch-open-title = Ouvrir pour la retouche
command-retouch-open-summary = Ouvre un résultat pour la retouche, avec ses traits visibles peints.
command-retouch-paint-title = Peindre en direct
command-retouch-paint-summary = Peint une partie d’un trait pendant qu’il est tracé, sans le valider.
command-retouch-removeLayer-title = Retirer un calque de retouche
command-retouch-removeLayer-summary = Retire un calque de retouche et ses traits.
command-retouch-repaint-title = Repeindre les traits
command-retouch-repaint-summary = Charge les sources dont les traits visibles ont besoin et les repeint là où ils ont changé.
command-retouch-setLayerVisible-title = Afficher un calque de retouche
command-retouch-setLayerVisible-summary = Affiche ou masque les traits d’un calque de retouche.
command-retouch-setSource-title = Définir la source de retouche
command-retouch-setSource-summary = Choisit la vue ou le résultat depuis lequel les traits peignent.
command-retouch-sharpest-title = Vue la plus nette
command-retouch-sharpest-summary = La vue où un point du résultat est le plus net.
command-retouch-stroke-title = Trait de retouche
command-retouch-stroke-summary = Peint un trait sur le résultat ouvert pour la retouche, en une étape d’annulation.
command-stack-average-title = Empiler par moyenne pondérée
command-stack-average-summary = Empile les vues alignées par moyenne pondérée dans un nouveau résultat.
command-stack-depthMap-title = Empiler par carte de profondeur
command-stack-depthMap-summary = Empile les vues alignées par la méthode de la carte de profondeur dans un nouveau résultat.
command-stack-get-title = Paramètres d’empilement
command-stack-get-summary = Les paramètres des méthodes d’empilement.
command-stack-preview-title = Aperçu de la pile
command-stack-preview-summary = Empile les vues alignées au quart de leur taille, comme aperçu rapide.
command-stack-pyramid-title = Empiler par pyramide
command-stack-pyramid-summary = Empile les vues alignées par la méthode pyramide dans un nouveau résultat.
command-stack-reset-title = Réinitialiser les paramètres d’empilement
command-stack-reset-summary = Remet chaque paramètre d’empilement à sa valeur par défaut.
command-stack-set-title = Définir les paramètres d’empilement
command-stack-set-summary = Change certains des paramètres des méthodes d’empilement.
command-stack-slabbed-title = Empiler par tranches
command-stack-slabbed-summary = Empile les vues alignées en tranches qui se chevauchent par une méthode, puis les tranches par une autre.
command-stack-threshold-title = Afficher le seuil de contraste
command-stack-threshold-summary = Montre quelles parties de la pile tombent sous le seuil de contraste de la carte de profondeur.
command-stack-wavelet-title = Empiler par ondelettes
command-stack-wavelet-summary = Empile les vues alignées par la méthode des ondelettes dans un nouveau résultat.
command-watch-run-title = Surveiller le dossier de capture
command-watch-run-summary = Intègre les vues stabilisées, aligne les arrivées et met à jour un aperçu jusqu’à ce que la capture se calme.

## The stages of jobs, beside their progress

stage-aligning-arriving-frames = Alignement des vues qui arrivent
stage-aligning-frames = Alignement des vues
stage-capturing-frames-and-updating-preview = Capture des vues et mise à jour de l’aperçu
stage-checking-frames = Vérification des vues
stage-checking-the-model = Vérification du modèle
stage-choosing-detail = Choix du détail
stage-choosing-the-master = Choix de la référence
stage-comparing-frames = Comparaison des vues
stage-compositing = Composition
stage-cropping-frames = Recadrage des vues
stage-encoding = Encodage
stage-finding-dust-and-hot-pixels = Recherche des poussières et pixels chauds
stage-finding-files = Recherche des fichiers
stage-finishing = Finalisation
stage-listing-files = Liste des fichiers
stage-loading-the-ai-model = Chargement du modèle d’IA
stage-loading-the-source = Chargement de la source
stage-loading-the-sources = Chargement des sources
stage-making-previews = Création des aperçus
stage-mapping = Cartographie
stage-measuring-compression = Mesure de la compression
stage-measuring-focus = Mesure de la netteté
stage-measuring-scales = Mesure des échelles
stage-ordering-the-stack = Mise en ordre de la pile
stage-painting-strokes = Peinture des traits
stage-preparing-and-publishing-files = Préparation et publication des fichiers
stage-processing-stack-queue = Traitement de la file de piles
stage-reading = Lecture
stage-reading-frames = Lecture des vues
stage-reading-the-image = Lecture de l’image
stage-reading-the-mask = Lecture du masque
stage-rendering = Rendu
stage-reproducing-export = Reproduction de l’exportation
stage-selecting = Sélection
stage-shooting-and-stacking-previews = Prise de vue et empilement des aperçus
stage-showing-the-threshold = Affichage du seuil
stage-stacking-frames = Empilement des vues
stage-stacking-slabs = Empilement de chaque tranche
stage-stacking-the-slabs = Empilement des tranches entre elles
stage-testing-the-gpu = Test du GPU
stage-writing = Écriture
stage-writing-the-mask = Écriture du masque

## The built-in presets

built-in-insect-macro-name = Macro d’insectes
built-in-insect-macro-description = Insectes et autres petits sujets, à main levée ou sur rail : toutes les corrections d’alignement, affinées sur la vue de référence, avec les vues où le sujet a bougé signalées ; le détail fin de la pyramide maintenu dans la plage des vues contre les halos ; un TIFF 16 bits dans les couleurs de l’appareil, avec ses métadonnées.
built-in-product-shot-name = Photo de produit
built-in-product-shot-description = Objets immobiles sur trépied sous une lumière contrôlée : décalage et échelle corrigés (pompage), sans rotation, luminosité égalée d’un flash à l’autre, recadrage à ce que toutes les vues couvrent ; le détail le plus fin de la pyramide mélangé pour des surfaces propres (réduction du grain 0.75) ; un TIFF 16 bits en sRGB, prêt pour les catalogues et le web.
built-in-landscape-name = Paysage
built-in-landscape-description = Scènes du proche au lointain sur trépied : pompage et luminosité corrigés, sans rotation ; la carte de profondeur avec un mélange plus doux et un seuil qui remplit les ciels et l’eau lisses à partir de leurs alentours ; un TIFF 16 bits en gamut étendu (ProPhoto) pour la retouche.
built-in-microscope-name = Microscope
built-in-microscope-description = Piles prises au microscope, en déplaçant la platine entre les vues : décalage et luminosité corrigés (scintillement de la lampe), sans échelle ni rotation, poussières du capteur détectées et effacées, recadrage à ce que toutes les vues couvrent ; le détail le plus fin de la pyramide mélangé contre le bruit (réduction du grain 0.75) ; un TIFF 16 bits.

## What introduces an error, before its details in English; $command is the title of the command it stopped

error-unknown-command = « { $command } » n’est pas une commande.
error-params = « { $command } » ne peut pas fonctionner avec ces paramètres.
error-unavailable = « { $command } » ne peut pas s’exécuter maintenant.
error-conflict = « { $command } » doit attendre une tâche en cours.
error-not-found = « { $command } » a besoin de quelque chose qui n’existe pas.
error-forbidden = « { $command } » n’est pas autorisé sur cette connexion.
error-cancelled = « { $command } » a été annulé.
error-project = Le projet n’a pas pu être lu, modifié ou enregistré.
error-frame = Une vue est inutilisable.
error-codec = Un fichier image n’a pas pu être lu ou écrit.
error-raw = Un fichier RAW n’a pas pu être lu.
error-align = Les vues n’ont pas pu être alignées.
error-stack = Les vues n’ont pas pu être empilées.
error-retouch = Les traits n’ont pas pu être peints.
error-adjust = Les réglages n’ont pas pu être appliqués.
error-internal = « { $command } » a échoué à cause d’une erreur dans le logiciel.
error-view = L’image ne peut pas être affichée.
