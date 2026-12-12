<!-- source: a026345b904e -->
# Dépannage {#troubleshooting}

Chaque problème ci-dessous commence par ce que vous voyez, puis ses causes habituelles et ce qu’il faut faire pour
chacune. Regardez le résultat à 100 % (Ctrl+1) : la plupart n’apparaissent que là. [Choisir une
méthode](methods.md#what-they-look-like) montre des recadrages de ce que les méthodes font bien et mal sur une vraie
pile.

## Halos {#halos}

*Une frange claire ou sombre le long du bord du sujet, le plus souvent sur un arrière-plan flou.*

- **La carte de profondeur à un bord entre proche et lointain.** Chaque pixel vient d’une vue, et près d’un bord la
  vue où l’arrière-plan est le plus net montre le bord flou du sujet étalé dessus. Empilez par **Pyramide**, dont la
  limite de plage maintient chaque pixel dans ce que les vues ont à cet endroit. Ou gardez la carte de profondeur et
  augmentez **Lissage**, ou [retouchez](retouching.md) le bord à partir de la vue où il est le plus net.
- **La pyramide avec une limite de plage abaissée.** Remettez **Limite de plage** (sous **Avancé**) à 1.
- **Le voile de la moyenne pondérée.** Les vues floues laissent une lueur douce autour du sujet. Utilisez la pyramide,
  ou écartez les vues dont la mise au point est loin derrière le sujet.

## Traînées sur les bords {#edge-streaks}

*Des bandes étalées, étirées ou molles le long des bords du résultat.*

- **Cadrage large.** La mise au point change un peu le champ de vision (respiration de la mise au point) : les vues
  d’un bout de la pile voient donc plus que celles de l’autre. Avec le cadrage **Large**, les bords ne viennent que des
  vues qui les voient, qui peuvent toutes y être floues, et les parties qu’aucune vue ne couvre sont transparentes.
  Utilisez le cadrage **Étroit** (par défaut), qui recadre sur le bout étroit, ou **Commun**, qui recadre sur ce que
  couvrent toutes les vues.
- **Des vues qui ont tourné ou bougé sans être corrigées.** Si **Rotation** ou **Décalage** est désactivé et que
  l’appareil a bougé, les bords ne s’alignent pas. Activez ce terme et alignez de nouveau.
- **Une lumière qui baisse vers les coins** et qui change avec la mise au point. Activez **Luminosité**, qui accorde la
  luminosité de chaque vue sur celle de la vue maître.

## Traînées de poussière {#dust-trails}

*Une ligne ou une courbe de petites taches sombres, la même tache répétée, souvent dans une zone lisse comme le ciel ou
l’arrière-plan.*

La poussière sur le capteur est au même endroit dans chaque vue. L’alignement déplace les vues pour aligner le sujet :
les taches de poussière tombent donc à un endroit un peu différent dans chacune, et la pile les montre toutes, en
file. Les pixels chauds font de la même façon des traînées claires.

- **Détecter poussières et pixels chauds**, sous **Avancé** dans l’onglet Empiler, trouve ce qui reste à la même
  position du capteur dans chaque vue (à partir d’au moins 5 vues) et l’efface avant l’alignement. Alignez de nouveau
  après l’avoir activé.
- **Vérifiez le masque** : `defects.export` l’écrit sous forme d’image (taches noires sur blanc). Dessinez le vôtre,
  ou corrigez celui qui a été détecté, et importez-le avec `defects.import` ou
  `florastack-cli stack --dust-mask mask.png`.
- **Nettoyez le capteur** avant la prochaine séance ([Photographier pour l’empilement de mise au
  point](shooting.md#dust-and-hot-pixels)).

## Résultat délavé {#washed-out-output}

*Le résultat paraît plat, voilé ou plus clair que les vues.*

- **Les vues RAW sont développées de façon linéaire.** FloraStack développe les fichiers RAW en couleur linéaire,
  rapportée à la scène, sans la courbe de tons et le « rendu » qu’ajoutent votre appareil ou votre dérawtiseur, qui
  viennent après l’empilement. Le résultat paraît plus plat que le JPEG de l’appareil : appliquez votre courbe ou votre
  préréglage habituels dans un éditeur, ou exportez un **DNG** et développez-le dans votre dérawtiseur.
- **Une visionneuse qui ignore les profils de couleur.** Un fichier dans un gamut large (ProPhoto RGB, Rec. 2020) ou
  dans un profil linéaire paraît pâle dans un programme qui ignore le profil intégré. Exportez avec le profil **sRGB**
  pour le web et pour ces programmes.
- **Un fichier 32 bits à plage étendue.** Les valeurs conservées au-delà du blanc demandent un mappage des tons dans
  l’éditeur ; sans lui, elles paraissent écrêtées ou pâles. Désactivez **Conserver la plage étendue**, ou exportez en
  16 bits.
- **Un voile dû aux vues floues.** La moyenne pondérée mélange un peu chaque vue, et les vues dont la mise au point est
  loin au-delà du sujet ajoutent un voile. Écartez les vues signalées **floue**, ou utilisez la pyramide.

## Dérive des couleurs {#color-shift}

*Les couleurs diffèrent de celles des vues : une dominante sur toute l’image, ou des franges et des taches colorées par
endroits.*

- **Des vues de balances des blancs différentes.** Des JPEG pris en balance des blancs automatique peuvent avoir chacun
  une autre couleur, et la pile les mélange. Activez **Balance des blancs** sous **Alignement** et alignez de nouveau :
  la couleur de chaque vue est accordée sur celle de la vue maître. La prochaine fois, fixez la balance des blancs de
  l’appareil. Les vues RAW sont développées avec une seule balance des blancs pour toute la pile ; choisissez-la avec
  `develop.set` (telle que prise, automatique, ou une température et une teinte).
- **Des décisions par canal.** **Décisions : Par canal**, de la pyramide, choisit le détail de chaque couleur
  séparément, ce qui peut décaler les couleurs. Utilisez **Par luminance**, le réglage par défaut.
- **Un fin moucheté coloré dans les zones sombres et lisses** d’une pile par ondelettes. Là où il ne reste que du
  bruit, comme dans une tache sombre qu’une vue montre nette, les choix de la méthode par ondelettes peuvent changer
  d’une vue à l’autre entre pixels voisins, et le bruit de couleur des vues apparaît en fin moucheté là où la pyramide
  est propre. La méthode compare le détail de chaque vue à son bruit, ce qui en écarte la plus grande partie, et
  **Plancher de bruit** (sous **Avancé**) fixe ce bruit : augmentez-le pour des vues bruitées. Ce qui reste n’apparaît
  que quand l’image est éclaircie ; empilez par la pyramide, ou retouchez ces zones à partir d’un résultat de la
  pyramide, si cela compte.
- **Des franges colorées le long des bords** (aberration chromatique latérale). Pour les vues RAW, l’étape de
  développement les mesure et les corrige par défaut (`"chromatic_aberration": "auto"`), et ne trouve rien à corriger
  sur une vue qui a trop peu de bords marqués : réglez alors la correction à la main avec `develop.set`. Pour les
  autres fichiers, corrigez-les dans le dérawtiseur avant d’empiler.
- **Des couleurs RAW différentes du JPEG de l’appareil.** FloraStack utilise la matrice de couleur de l’appareil, sans
  les styles de couleur du fabricant. Un appareil sans matrice connue est développé avec une solution de repli neutre,
  que signale `develop.get`. Convertissez les fichiers en DNG, ou en TIFF 16 bits dans votre dérawtiseur, pour avoir
  les couleurs de ce dérawtiseur.
- **La pyramide dans les zones lisses** peut décaler légèrement les tons. La **Carte de profondeur** garde la couleur
  de chaque pixel telle qu’une vue l’a.

## Piles dans le désordre {#out-of-order-stacks}

*Beaucoup de vues signalées par un score faible ou une limite, un alignement qui échoue à mi-chemin, ou un résultat
avec des bandes molles et des détails dédoublés.*

Les vues doivent être dans l’ordre de la mise au point, d’un bout de la plage à l’autre. Des fichiers de deux cartes,
des fichiers renommés ou deux bracketings dans un même dossier cassent cet ordre.

- **Trier les vues par échelle** répare cela : la mise au point change le grandissement régulièrement, donc les
  échelles des vues donnent leur ordre. Une fois les vues alignées, l’onglet Empiler indique combien ne sont pas dans
  l’ordre de leur grandissement et propose **Trier par échelle** ; ou lancez-le depuis la palette de commandes
  (Ctrl+K, « Trier les vues par échelle ») ou comme la commande du moteur `align.sortByScale`. Elle trie les vues et
  les aligne de nouveau, en une seule étape d’annulation, en mesurant d’abord leurs échelles quand la pile n’est pas
  encore alignée. Elle échoue, sans rien changer, quand les échelles diffèrent trop peu pour trier selon elles, comme
  sur un rail qui déplace le sujet plutôt que l’appareil.
- **Faites glisser les vues** dans la liste des vues pour les mettre en ordre à la main, puis alignez de nouveau.
- **Plusieurs piles dans un même dossier** doivent être séparées : **Fichier > Importer des piles d’un dossier…**
  trouve où chacune commence ([Lots et dossiers surveillés](batch-and-watch.md#several-stacks-in-one-folder)).
- Une pile traitée depuis le mauvais bout, avec des vues rejetées pour avoir atteint une limite, peut demander
  **Inverser l’ordre** (sous **Avancé**).

## Fichiers RAW non pris en charge {#unsupported-raw-files}

*Un fichier RAW est refusé avec le message du moteur, en anglais : « files of this kind can't be decoded yet: convert
them to DNG (Adobe DNG Converter does) or to a 16-bit TIFF in your raw converter first » (les fichiers de ce type ne
peuvent pas encore être décodés : convertissez-les d’abord en DNG ou en TIFF 16 bits).*

FloraStack lit le DNG, les CR2, CR3 et CRW de Canon, les NEF et NRW de Nikon, l’ARW de Sony, le RAF de Fujifilm, le
RW2 de Panasonic, le PEF de Pentax, l’ORF non compressé d’Olympus, le SRW de Samsung et quelques autres, mais pas
toutes les variantes de tous les formats : les fichiers ORF compressés qu’écrivent la plupart des appareils Olympus et
OM System, et le NEF haute efficacité de Nikon, sont parmi ceux qu’il ne sait pas encore lire.

- **Convertissez en DNG** avec le DNG Converter gratuit d’Adobe, qui garde les données RAW : FloraStack développe les
  DNG comme n’importe quel fichier RAW.
- **Ou exportez des TIFF 16 bits** depuis votre dérawtiseur, avec les mêmes réglages pour chaque vue et sans
  accentuation.
- **Ou empilez les JPEG de l’appareil** pour un résultat rapide.

Un fichier signalé comme « damaged or not a valid » (endommagé ou non valide) est tronqué ou corrompu : copiez-le de
nouveau depuis la carte.

## Autres problèmes {#other-problems}

- **Des vues signalées en mouvement.** Une partie du sujet a bougé entre les vues : la patte d’un insecte, une feuille
  au vent. Faites défiler le [bandeau des vues](stack-tab.md#filmstrip) pour le voir ; décochez les vues, ou retouchez
  l’endroit à partir d’une seule vue.
- **Une vue signalée hors tendance.** Sur une pile qui change par ailleurs régulièrement d’une vue à l’autre, comme sur
  un rail ou avec des pas de mise au point réguliers, le décalage, l’échelle ou la rotation de cette vue s’éloignent
  de ce que prédisent ses voisines. Le plus souvent, elle est hors de l’ordre de mise au point, comme la première vue
  des modes d’empilement de mise au point de certains appareils : **Trier par échelle** la remet à sa place. Sinon,
  l’appareil a été heurté, ou son alignement a glissé : faites défiler le [bandeau des vues](stack-tab.md#filmstrip)
  sur elle en mode **Alignées**, et décochez-la si elle ne s’aligne pas. Les piles prises à main levée, dont chaque
  vue erre, ne sont pas signalées.
- **Des scores de correspondance faibles** sur une pile avec peu de détail (une surface lisse, une lame de
  microscope) : abaissez **Score minimal**, sous **Avancé**.
- **Le GPU n’est pas utilisé.** `compute.info`, ou le `CPU` de la ligne d’état, dit pourquoi : aucun adaptateur, ou un
  adaptateur qui a échoué à l’autotest (dont le message dit ce qui différait). Mettez à jour le pilote graphique et
  cliquez sur **Tester le GPU** dans les préférences.
- **L’empilement est lent ou l’ordinateur rame.** Voir [GPU, mémoire et cache](performance.md) : un budget mémoire
  plus grand sur une machine dédiée, plus petit sur une machine occupée, et un disque rapide pour le cache.
- **Des carrés au lieu de caractères** dans des noms de fichiers ou de projets. FloraStack dessine les écritures
  absentes de ses propres polices avec celles du système, et aucune de celles qui sont installées n’a ces caractères.
  Installez-en une (sous Debian et Ubuntu, `fonts-noto-cjk` pour le chinois, le japonais et le coréen, et `fontconfig`
  s’il manque) et relancez FloraStack.
- **L’application de bureau n’écrit rien dans un terminal Windows.** C’est un programme à fenêtre : redirigez sa
  sortie (`florastack.exe --version | more`), ou utilisez `florastack-cli`.
- **Autre chose.** Lancez avec `FLORASTACK_LOG=debug` défini pour un journal détaillé sur la sortie d’erreur standard,
  et [ouvrez un ticket](https://github.com/gabrielsanchez/florastack/issues/new/choose) avec ce journal, votre système
  et, si vous le pouvez, un échantillon de la pile.
