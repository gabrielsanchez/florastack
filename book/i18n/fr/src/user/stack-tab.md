<!-- source: 15a044813917 -->
# L’onglet Empiler {#the-stack-tab}

L’onglet Empiler, à droite de la fenêtre de l’application de bureau, mène une pile de photos des vues à l’image finie en trois étapes : ajouter les vues, les aligner, puis les empiler. Ses paramètres restent toujours à l’écran ; ceux dont la plupart des piles n’ont jamais besoin sont sous **Avancé**. Chaque paramètre a une info-bulle, et son **?** ouvre sa section de cette page dans une fenêtre, à partir de la copie de ce guide fournie avec l’application : elle ne demande aucun réseau et correspond à la version que vous utilisez.

Changer un paramètre d’empilement produit un aperçu au quart de la taille dès que les vues sont alignées : le premier en quelques secondes, pendant la lecture des vues, et les suivants en moins d’une seconde, à partir des vues réduites que FloraStack conserve. Une pile en pleine taille tourne en arrière-plan : vous pouvez continuer à changer les paramètres et à afficher des aperçus pendant ce temps, et chaque pile que vous faites est conservée dans la liste des résultats.

## Déroulement {#workflow}

1. **Vues.** Déposez des photos ou un dossier qui en contient sur la fenêtre, ou utilisez **Ajouter des vues…**. Les fichiers RAW, DNG, TIFF, JPEG et PNG conviennent.
2. **Aligner.** L’alignement mesure de combien chaque vue s’est déplacée, a tourné et a changé d’échelle par rapport à sa voisine, et le corrige. Chaque vue de la liste indique ensuite à quel point elle a correspondu (de 0 à 1, avec une barre), si elle est la vue de référence sur laquelle les autres s’alignent et si elle a été rejetée ; son info-bulle donne la correction. Les vues signalées comme floues, bougées ou hors d’une limite méritent un coup d’œil : décochez une vue pour l’écarter, et alignez de nouveau après avoir changé les vues retenues. L’alignement est facultatif : décochez **Aligner les vues** pour empiler les vues telles que prises ([Se passer de l’alignement](#skipping-alignment)).
3. **Empiler.** **Aperçu** montre une version au quart de la taille ; **Empiler les vues** produit le résultat en pleine taille. Avec la méthode de la carte de profondeur, le seuil de contraste vient d’abord.

## Méthode {#method}

- **Pyramide** choisit le détail le plus net échelle par échelle. C’est la plus polyvalente, et la meilleure là où des détails proches et lointains se superposent, comme les poils, les soies et les antennes. Elle peut augmenter un peu le contraste et le bruit.
- **Carte de profondeur** prend chaque pixel dans la vue où il est le plus net. Les couleurs et les fonds lisses restent exactement tels que photographiés, mais les bords entre parties proches et lointaines peuvent montrer des halos. Elle demande son [seuil de contraste](#contrast-threshold) avant d’empiler.
- **Moyenne pondérée** mélange toutes les vues, chacune pondérée par sa netteté : rapide et douce, mais moins nette que les autres.
- **Ondelettes** choisit le détail le plus net échelle par échelle, comme la pyramide, et garde un peu plus du détail le plus fin, avec à peu près autant de bruit. Elle n’empile que sur le CPU et prend plusieurs fois plus de temps que la pyramide : elle convient mieux à une pile finale qu’à l’essai de paramètres.
- **Les deux** produit un résultat par pyramide et un par carte de profondeur à partir des mêmes vues, pour les comparer, ou pour retoucher plus tard l’un à partir de l’autre. Ses aperçus montrent les deux méthodes comparées, en séparation ou côte à côte selon le réglage de la comparaison des résultats ; changer un paramètre d’une méthode refait l’aperçu de cette méthode.

## Rayon {#radius}

La taille de la zone, en pixels des vues en pleine taille, sur laquelle la netteté est mesurée (moyenne pondérée et carte de profondeur). Un rayon plus grand ignore le bruit mais adoucit la frontière entre les vues ; un plus petit suit les détails fins comme les poils minces. Augmentez-le quand le bruit est pris pour du détail. Les méthodes pyramide et ondelettes n’ont pas de rayon.

## Lissage {#smoothing}

La progressivité avec laquelle le résultat passe d’une vue à la suivante, en pixels. Augmentez-le pour cacher les raccords et les halos là où la vue nette change ; diminuez-le quand le détail fin semble étalé. Les méthodes pyramide et ondelettes n’ont pas de lissage.

## Se passer de l’alignement {#skipping-alignment}

**Aligner les vues**, activé par défaut, aligne les vues avant de les empiler. Décochez-le pour les empiler telles que prises, quand elles n’ont pas besoin d’alignement :

- des vues déjà alignées par un autre logiciel, ou exportées alignées d’une pile précédente ;
- des vues prises avec un appareil et un sujet immobiles, à travers un objectif qui ne « respire » pas (dont le grandissement ne change pas pendant la mise au point), comme la platine de mise au point d’un microscope.

Alignement désactivé, **Aligner** devient **Vérifier les vues** : il lit chaque vue, pour vérifier qu’elles ont toutes la même taille et pour produire les aperçus du film fixe, mais ne corrige rien : ni décalage, ni échelle, ni rotation, ni luminosité, ni couleur, et aucune vue n’est signalée ni rejetée. Vous n’êtes pas obligé de cliquer dessus : **Aperçu** et **Empiler les vues** vérifient d’abord les vues quand il le faut. L’ordre de traitement, la vue de référence, le cadrage et le masque des poussières et pixels chauds s’appliquent toujours ; les corrections et leurs limites sous **Alignement** et **Avancé**, non, et elles sont grisées.

Des vues qui avaient besoin d’alignement ressortent floues, dédoublées ou frangées sur les bords quand elles sont empilées telles que prises : cochez de nouveau **Aligner les vues** et empilez de nouveau. L’activer ou le désactiver demande un nouvel alignement, ce que l’onglet indique. Un préréglage peut aussi désactiver l’alignement (`[align]` `enabled = false`), pour les [lots et dossiers surveillés](batch-and-watch.md).

## Alignement {#alignment}

Les corrections que fait l’alignement :

- **Décalage** : des vues qui ont bougé latéralement ou verticalement. Laissez-le activé, sauf si l’appareil était bloqué et que rien ne pouvait bouger.
- **Échelle** : le changement de grandissement quand la mise au point se déplace (respiration de la mise au point) ou quand un rail déplace l’appareil. Laissez-le activé pour la plupart des piles.
- **Rotation** : des vues qui ont légèrement tourné. Désactivez-la pour les piles prises sur un rail, qui ne peut pas tourner, afin d’aligner plus vite et de façon plus stable.
- **Luminosité** : égale la luminosité de chaque vue à celle de la référence, pour les éclairages qui scintillent ou une exposition qui dérive.
- **Balance des blancs** : égale la couleur de chaque vue à celle de la référence avec un gain par canal de couleur, pour les JPEG pris en balance des blancs automatique ou sous une lumière qui change de couleur (un nuage, lumière du jour mêlée à des lampes). Elle change la couleur, pas la luminosité, que **Luminosité** égale. Désactivée par défaut ; l’info-bulle d’une vue dans la liste des vues indique ses gains.

Changer ces options demande un nouvel alignement : l’onglet l’indique, et **Aligner** le relance. Il l’indique aussi quand les paramètres de développement ou le masque des poussières et pixels chauds ont changé depuis l’alignement des vues, ou quand des vues ont été ajoutées, activées ou déplacées. Une pile faite avant d’aligner de nouveau utilise l’alignement tel quel.

Quand les vues ne sont pas dans l’ordre de leur grandissement, l’onglet indique combien et propose **Trier par échelle** : la mise au point change le grandissement de façon régulière, donc une vue hors de cet ordre est hors de l’ordre de mise au point. Les modes d’empilement de mise au point de certains appareils prennent d’abord la vue au point de mise au point, puis de la plus proche à la plus lointaine, ce qui laisse la première vue mal placée. Le tri remet les vues dans l’ordre et les aligne de nouveau, en une seule étape d’annulation ; juste après un alignement, il ne lit chaque vue qu’une fois.

## Cadrage {#framing}

Le champ de vision du résultat, qui s’applique à l’empilement (sans nouvel alignement) :

- **Étroit** recadre sur le champ de vision de l’extrémité étroite de la pile, afin que chaque vue couvre chaque pixel. Le choix sûr par défaut.
- **Large** garde le champ de vision le plus large ; ses bords viennent de moins de vues, et les parties qu’aucune vue ne couvre sont transparentes.
- **Commun** recadre sur ce que toutes les vues couvrent une fois alignées.

## Seuil de contraste {#contrast-threshold}

La méthode de la carte de profondeur ne suit la vue la plus nette de chaque pixel que là où cette vue se distingue clairement. Dans les zones lisses ou floues, comme un arrière-plan flou, aucune ne se distingue, et y suivre le bruit fait des taches. Sous le seuil de contraste, la profondeur d’un pixel est remplie à partir des pixels fiables qui l’entourent.

Quand vous empilez par carte de profondeur, l’onglet montre d’abord le seuil, sur un aperçu au quart de la taille de la pile par carte de profondeur dans ses couleurs : les zones en **noir** sont en dessous. Augmentez le seuil jusqu’à ce que le bruit et le fond lisse deviennent noirs tandis que le détail du sujet reste visible, puis cliquez sur **Continuer**.

- **Automatique** choisit un seuil d’après l’image.
- **Centile** remplit au moins cette part de l’image.
- **Niveau** règle directement le contraste, pour reprendre un seuil d’une pile à l’autre.

La première image prend autant de temps qu’un aperçu au quart de la taille, puisque chaque vue est lue (moins après un aperçu par carte de profondeur) ; ensuite l’image suit le curseur instantanément. Ses couleurs restent celles du seuil de la première image, qui diffèrent de celles de la pile surtout là où l’image est noire.

## Réduction du grain {#grit}

Le détail le plus fin des méthodes pyramide et ondelettes peut venir de la seule vue la plus nette ou d’un mélange des plus nettes. La réduction du grain règle à quel point elles se mélangent : augmentez-la pour réduire le bruit moucheté des zones lisses ; diminuez-la pour une texture fine plus nette. 0 désactive le mélange et choisit la vue la plus nette, comme le font les niveaux plus grossiers.

## Limite de plage {#range-limit}

Maintient chaque pixel d’une pile par pyramide ou par ondelettes dans la luminosité qu’ont ses vues à cet endroit, ce qui évite les halos et les dépassements que la méthode peut sinon créer autour des bords. Ne la baissez que pour laisser monter le contraste local.

## Niveaux {#levels}

Le nombre d’échelles de détail de la pyramide ou de la méthode par ondelettes ; 0 le choisit d’après la taille de l’image. Il est rarement utile de le changer.

## Tons {#tone}

Ce que deviennent les quelques valeurs que la pyramide ou la méthode par ondelettes pousse au-delà du blanc ou du noir : **Compresser** les ramène en douceur, **Écrêter** les coupe, et **Garder** les laisse, pour une retouche ultérieure dans un fichier 32 bits.

## Décisions {#decisions}

Si la pyramide choisit le détail le plus net une fois pour toutes les couleurs (**Par luminance**, par défaut) ou pour chaque canal de couleur séparément (**Par canal**), ce qui peut aider contre les franges colorées mais peut décaler les couleurs.

## Plancher de bruit {#noise-floor}

Le bruit des vues, en pourcentage du blanc, pour la méthode par ondelettes. La méthode compare le détail de chaque vue à ce bruit à la luminosité de la vue, de sorte que dans un endroit sombre que seule la vue nette montre sombre, le bruit des vues plus claires et floues ne l’emporte pas et n’apparaît pas en mouchetures colorées. Là où le détail le plus fin d’une vue n’est pas plus fort que ce bruit, cet endroit mélange les vues à parts égales au lieu de prendre la plus bruitée, ce qui garde les zones unies lisses (avec **Réduction du grain** au-dessus de 0). La valeur par défaut, 0.4, convient aux JPEG d’appareil à bas ISO ; augmentez-la (à 1 ou plus) pour des vues à ISO élevé dont les zones unies semblent granuleuses, et diminuez-la, ou mettez 0 pour la désactiver, quand la texture fine semble adoucie. L’aperçu la divise par quatre, une vue au quart de la taille ayant environ un quart du bruit.

## Fenêtre {#window}

Sur combien de pixels de large la méthode par ondelettes mesure le détail avant de choisir une vue : **3 px** (par défaut) suit au plus près le détail fin, et **5 px** ignore davantage de bruit mais peut prendre un poil fin dans une vue où il est un peu doux.

## Tons d’ensemble {#coarse-tones}

D’où la méthode par ondelettes tire les tons larges, sous le détail le plus fin :

- **Des vues nettes** (par défaut) les prend dans les vues nettes à chaque endroit, de sorte qu’une tache sombre que seules les vues nettes montrent reste aussi sombre qu’elles la montrent.
- **Moyenne** prend la moyenne de toutes les vues. Doux, mais les objets sombres que seules les vues nettes montrent sombres ressortent plus clairs, comme la moyenne des vues floues.
- **Vue la plus choisie** les prend dans la vue choisie le plus souvent à chaque endroit. Les objets sombres restent sombres, mais les fonds lisses peuvent montrer des taches là où le choix change.

## Filtre {#filter}

L’ondelette avec laquelle la méthode décompose les vues. **Bior 2.2** (par défaut) est symétrique, donc le détail reste là où il a été mesuré ; **Daubechies 2** est là pour comparer.

## Filtre de cohérence {#consistency}

Remplace une vue choisie en un seul endroit, comme le fait le bruit, par la vue choisie autour, à chaque échelle (méthode par ondelettes). Laissez-le activé ; désactivé, les zones lisses se couvrent de mouchetures.

## Puissance {#power}

La force avec laquelle la vue la plus nette l’emporte dans la moyenne pondérée. Augmentez-la pour un résultat plus net, diminuez-la pour un résultat plus doux.

## Affiner {#refine}

Après avoir aligné chaque vue sur sa voisine, l’aligne de nouveau directement sur la vue de référence, pour que les petites erreurs ne s’additionnent pas le long d’une longue pile. Cela aide surtout les piles peu profondes de vues semblables ; les piles profondes, dont les vues lointaines partagent peu de détail avec la référence, gardent leur alignement en chaîne. Une vue qui ne correspond pas assez à sa voisine, et serait rejetée, est alignée sur la référence si elle correspond à celle-ci.

## Limites {#limits}

De combien l’alignement peut décaler (en pourcentage de la vue), changer l’échelle (en pourcentage) ou faire tourner (en degrés) une vue par rapport à la référence. Une vue qui dépasserait une limite est signalée, et rejetée quand **Rejeter les vues en échec** est activé. Augmentez une limite quand de bonnes vues sont signalées pour l’avoir atteinte.

## Score minimal {#match-score}

À quel point une vue doit correspondre à sa voisine pour compter comme alignée, de 0 à 1. Les voisines d’une bonne pile obtiennent plus de 0.9. Baissez-le pour les piles difficiles, avec peu de détail.

## Rejeter {#reject}

Avec **Rejeter les vues en échec** activé, les vues dont l’alignement a échoué ou a atteint une limite sont écartées de la pile. Désactivé, elles sont seulement signalées.

## Résolution {#resolution}

Le grand côté, en pixels, auquel les vues sont réduites pour l’alignement. L’alignement est déjà sous-pixel à cette taille, donc des valeurs plus élevées coûtent du temps pour peu de gain.

## Ordre {#order}

Par défaut, la pile est traitée à partir de son extrémité au champ de vision le plus étroit, afin que chaque vue couvre le résultat. **Inverser l’ordre** la traite à partir de l’autre extrémité. Changer seulement l’ordre ne demande pas de nouvel alignement : **Aligner** réordonne alors la pile alignée, sans lire les vues.

La vue à partir de laquelle la pile est traitée est aussi la référence, sur laquelle les autres s’alignent : leur luminosité et leur couleur sont égalées aux siennes, et les cadrages **large** et **commun** utilisent ses pixels. Pour choisir vous-même la référence, faites un clic droit sur une vue de la liste des vues et choisissez **Prendre comme référence** ; la liste des vues marque la référence. Une pile alignée est recalée sur la nouvelle référence sans lire les vues, et les alignements suivants gardent votre choix tant que la vue est activée et s’aligne. Choisissez **Laisser la pile choisir la référence** sur cette vue pour revenir en arrière. Le cadrage **étroit** garde le champ de vision de l’extrémité étroite, quelle que soit la vue de référence.

## Flou {#out-of-focus}

Les vues ayant moins de détail net que cette proportion sont signalées comme floues : en général les vues floues du début et de la fin d’une pile, qui n’ajoutent que du flou. Elles sont seulement signalées ; décochez-les pour les écarter.

## Mouvement {#motion}

Les vues dans lesquelles une partie du sujet a bougé d’au moins ce nombre de pixels par rapport à la vue précédente sont signalées comme bougées. Seul compte le mouvement là où la vue est nette : un premier plan ou un arrière-plan flou change de forme quand la mise au point se déplace, et la pile prend de toute façon ces parties dans d’autres vues. Lisez le [film fixe](#filmstrip) pour voir ce qui a bougé. Des hautes lumières floues (des disques de lumière ronds) peuvent encore passer pour du mouvement, puisqu’elles grossissent et se déplacent avec la mise au point.

## Défauts {#defects}

**Détecter poussières et pixels chauds** trouve les points qui restent au même endroit du capteur dans chaque vue et les efface avant l’alignement. Désactivé par défaut : vérifiez un masque détecté avant de vous y fier.

## Film fixe {#filmstrip}

Faites glisser vers le haut et vers le bas sur les vignettes de la liste des vues pour lire la pile vue par vue dans la visionneuse, ou cliquez sur **Lire**. Les vues sont lues alignées par défaut, de sorte que ce qui bouge encore est le sujet : la patte d’un insecte, une feuille dans le vent. **Telles que prises** les lit avant l’alignement. Appuyez sur Échap pour revenir à la visionneuse.

Les vignettes sont petites, si bien qu’un mouvement de quelques pixels n’y apparaît pas. Zoomez la visionneuse sur l’endroit à vérifier, sur une vue, l’aperçu ou un résultat, et cliquez sur **Recadrer à 100 %** : FloraStack lit chaque vue en pleine taille et en recadre cette région, alignée, et le film fixe lit alors les recadrages à 100 % (**Recadrage à 100 %**). Cela prend à peu près le temps d’une lecture des vues ; les recadrages sont lus au fur et à mesure qu’ils arrivent. Décochez **Recadrage à 100 %** pour revenir aux vignettes, et cliquez de nouveau sur **Recadrer à 100 %** pour une autre région.

## Résultats {#outputs}

Chaque pile est conservée dans la liste des résultats avec sa méthode et ses principaux paramètres ; les paramètres complets sont dans son info-bulle. Cliquez sur un résultat pour l’afficher. Cochez **Comparer** sur deux résultats pour les comparer, soit avec une ligne de **Séparation** que vous faites glisser sur la vue, soit **Côte à côte**, avec zoom et déplacement partagés. Des résultats empilés avec des cadrages différents, ou recadrés différemment, se superposent selon ce qu’ils montrent, pas selon leurs pixels ; l’un tourné ou retourné par rapport à l’autre ne se superpose pas. Les résultats avec des traits de retouche ou des réglages sont affichés, seuls ou comparés, tels qu’ils seront écrits : avec eux.
