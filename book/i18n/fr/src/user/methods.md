<!-- source: 18da0363c776 -->
# Choisir une méthode {#choosing-a-method}

FloraStack fusionne une pile par l’une de quatre méthodes. Elles diffèrent par la façon dont elles décident de quelle
vue vient chaque partie du résultat, et donc par ce qu’elles réussissent et ratent. La **Méthode** de l’onglet Empiler
fait le choix ; **Les deux** produit un résultat par pyramide et un par carte de profondeur à partir des mêmes vues,
pour les comparer, ou pour [retoucher](retouching.md) l’un à partir de l’autre.

| | Pyramide | Carte de profondeur | Moyenne pondérée | Ondelettes |
|---|---|---|---|---|
| Principe | Le détail le plus net à chaque échelle, du plus fin au plus grossier | Chaque pixel pris dans la vue où il est le plus net | Toutes les vues mélangées, chacune pondérée par sa netteté | Comme la pyramide, sur un détail qui ne se décale pas avec l’image |
| Idéale pour | Poils, soies, antennes : des détails proches et lointains qui se superposent | Sujets et fonds lisses ; couleurs et tons exacts | Résultats rapides ; sujets simples sans détails fins superposés | Les sujets de la pyramide, pour le dernier soupçon de détail fin |
| Points faibles | Peut augmenter un peu le contraste et le bruit | Halos et traînées là où se rencontrent détails proches et lointains | Plus douce ; voiles autour des bords flous | Lente ; de fines mouchetures colorées dans les zones sombres |
| Paramètres | Réduction du grain, limite de plage, tons, niveaux, décisions | Rayon, lissage, seuil de contraste | Rayon, lissage, puissance | Réduction du grain, plancher de bruit, limite de plage, tons, niveaux, fenêtre, tons d’ensemble, filtre, cohérence |
| Vitesse | La plus lente sur le CPU, rapide sur un GPU | Lit les vues deux fois | La plus rapide | Plusieurs fois le temps de la pyramide, sur le CPU seulement, et lit les vues deux fois |

**Commencez par la pyramide.** C’est la méthode par défaut, et la plus polyvalente. Essayez la carte de profondeur
quand la pyramide rend les zones lisses bruitées ou décale leurs tons, ou quand vous avez besoin de la carte de
profondeur elle-même (pour la [3D](3d-stereo.md) ou les [exports scientifiques](scientific-exports.md)). Utilisez la
moyenne pondérée pour un coup d’œil rapide, ou pour des sujets sans détails fins superposés. Utilisez la méthode par
ondelettes pour une pile finale dont le détail le plus fin compte plus que le temps qu’elle prend.

## À quoi elles ressemblent {#what-they-look-like}

Voici des recadrages à 100 %, de 320 pixels de côté et non redimensionnés, des mêmes endroits de quatre résultats de 20
mégapixels d’une même pile : 8 vues de la tête d’un insecte, prises en une seconde avec un OM System OM-1 Mark II et un
objectif macro de 60 mm à f/8, en JPEG de l’appareil. À côté de chacun figure la seule vue la plus nette à cet endroit :
ce qu’une photo peut montrer. Les endroits sont ceux où le détail fin de la pyramide, de la carte de profondeur et de
la moyenne pondérée diffère le plus, choisis par [le script qui a produit les recadrages](../dev/docs.md#the-method-crops)
(en anglais).

### Soies sur fond sombre {#bristles-over-a-dark-background}

| Vue la plus nette (5 sur 8) | Pyramide |
|---|---|
| ![Des soies sur fond sombre dans la seule vue la plus nette](../images/methods/r1-frame.jpg) | ![Les mêmes soies empilées par la méthode pyramide](../images/methods/r1-pyramid.jpg) |
| **Carte de profondeur** | **Moyenne pondérée** |
| ![Les mêmes soies empilées par la méthode de la carte de profondeur](../images/methods/r1-depth-map.jpg) | ![Les mêmes soies empilées par moyenne pondérée](../images/methods/r1-average.jpg) |
| **Ondelettes** | |
| ![Les mêmes soies empilées par la méthode par ondelettes](../images/methods/r1-wavelet.jpg) | |

Dans la vue seule, seules quelques soies sont nettes. La pyramide les a toutes, nettes, avec le fond sombre propre
entre elles. La carte de profondeur les a aussi, mais là où une soie proche croise une soie lointaine, elle prend chaque
pixel dans l’une ou l’autre vue, et des traînées apparaissent le long de certaines. La moyenne pondérée est plus douce,
et un léger voile de soies floues recouvre le fond. La méthode par ondelettes ressemble à la pyramide à cette taille ;
agrandies, les pointes de ses soies les plus fines sont un peu plus nettes, et le fond sombre très légèrement plus
granuleux.

### Soies croisées {#crossing-bristles}

| Vue la plus nette (3 sur 8) | Pyramide |
|---|---|
| ![Des soies croisées dans la seule vue la plus nette](../images/methods/r2-frame.jpg) | ![Des soies croisées empilées par la méthode pyramide](../images/methods/r2-pyramid.jpg) |
| **Carte de profondeur** | **Moyenne pondérée** |
| ![Des soies croisées empilées par la méthode de la carte de profondeur](../images/methods/r2-depth-map.jpg) | ![Des soies croisées empilées par moyenne pondérée](../images/methods/r2-average.jpg) |
| **Ondelettes** | |
| ![Des soies croisées empilées par la méthode par ondelettes](../images/methods/r2-wavelet.jpg) | |

La même chose, en plus marqué : les bavures de la carte de profondeur se logent entre les soies à gauche, là où les
vues ne s’accordent pas sur la plus nette.

### L’œil composé {#the-compound-eye}

| Vue la plus nette (3 sur 8) | Pyramide |
|---|---|
| ![L’œil composé dans la seule vue la plus nette](../images/methods/r3-frame.jpg) | ![L’œil composé empilé par la méthode pyramide](../images/methods/r3-pyramid.jpg) |
| **Carte de profondeur** | **Moyenne pondérée** |
| ![L’œil composé empilé par la méthode de la carte de profondeur](../images/methods/r3-depth-map.jpg) | ![L’œil composé empilé par moyenne pondérée](../images/methods/r3-average.jpg) |
| **Ondelettes** | |
| ![L’œil composé empilé par la méthode par ondelettes](../images/methods/r3-wavelet.jpg) | |

Une surface courbe à la texture régulière : la vue seule n’est nette que sur une bande, et chaque méthode la rend
nette partout. La carte de profondeur montre de légères plages là où son choix de vue change ; la pyramide, la moyenne
et la méthode par ondelettes sont régulières.

Sur cette pile, c’est la pyramide qu’il faut garder. Sur un sujet lisse, comme les pétales d’une fleur ou les surfaces
d’un produit, les tons intacts et le bruit plus faible de la carte de profondeur peuvent l’emporter : essayez
**Les deux** et comparez.

## Pyramide {#pyramid}

La méthode pyramide décompose chaque vue en couches de détail, de la plus fine (des pixels isolés) à la plus grossière
(les tons larges), et à chaque couche et à chaque endroit garde le détail de la vue qui en a le plus à cet endroit.
Recomposées, les couches donnent une image dont chaque détail vient de là où il était le plus net, à toutes les
échelles à la fois, ce qui explique que des structures fines devant d’autres structures fines ressortent correctement.

Ses paramètres, sous **Avancé** :

- **Réduction du grain** décide si le détail le plus fin vient de la seule vue la plus nette (plus bas : texture plus
  nette) ou d’un mélange des plus nettes (plus haut : moins de bruit moucheté dans les zones lisses).
- **Limite de plage** maintient chaque pixel dans la luminosité qu’ont les vues à cet endroit, ce qui évite halos et
  dépassements autour des bords. Laissez-la à 1, sauf si vous voulez que le contraste local monte.
- **Tons** indique ce que deviennent les quelques valeurs que la méthode pousse au-delà du blanc ou du noir :
  ramenées en douceur (par défaut), écrêtées, ou gardées pour un fichier 32 bits.
- **Décisions** par luminance (par défaut) ou par canal ; par canal peut réduire les franges colorées, mais peut
  décaler les couleurs.

## Carte de profondeur {#depth-map}

La méthode de la carte de profondeur détermine, pour chaque pixel, dans quelle vue il est le plus net (sa
*profondeur*), lisse cette carte pour que les voisins s’accordent, et prend chaque pixel dans les vues à sa
profondeur. Les couleurs et les tons doux restent exactement tels que les vues les ont, et la carte de profondeur peut
être exportée ou transformée en relief 3D.

Là où aucune vue ne se distingue, comme sur un arrière-plan flou ou une surface lisse, la vue la plus nette est une
supposition, et y suivre le bruit fait des taches. Le **seuil de contraste**, que l’onglet demande avant d’empiler,
marque ces zones, dont la profondeur est ensuite remplie à partir des pixels fiables qui les entourent : augmentez-le
jusqu’à ce que le bruit et le fond lisse deviennent noirs dans son image, tandis que le détail du sujet reste visible.
Là où la profondeur a été remplie, chaque pixel est mélangé à partir de quelques vues autour de sa profondeur plutôt
que de la ou des deux qui s’y trouvent, ce qui moyenne leur bruit et les légers anneaux que des vues de luminosité un
peu différente laisseraient sur un fond lisse.

**Rayon** (la largeur de la zone sur laquelle la netteté est mesurée) et **lissage** (la progressivité du passage d’une
vue à la suivante) arbitrent entre détail fin d’un côté, raccords et bruit de l’autre. [L’onglet Empiler](stack-tab.md)
explique chacun.

## Moyenne pondérée {#weighted-average}

La moyenne pondérée mélange toutes les vues en chaque pixel, en pondérant chacune par sa netteté à cet endroit. C’est
la méthode la plus rapide et elle ne crée pas de halos par elle-même, mais les vues floues contribuent toujours un peu,
ce qui adoucit le résultat et laisse des voiles autour des bords d’un sujet. **Puissance** règle la force avec laquelle
la vue la plus nette l’emporte.

## Ondelettes {#wavelet}

La méthode par ondelettes décompose aussi chaque vue en couches de détail et garde, à chaque couche et à chaque
endroit, le détail de la vue qui en a le plus à cet endroit. Ses couches les plus fines ne sont pas réduites comme
celles de la pyramide, si bien que le détail qu’elle compare ne change pas quand l’image se décale d’un pixel, et elle
décide en une fois pour le détail horizontal, vertical et diagonal de la couche. Elle lit les vues deux fois : une
fois pour décider quelle vue chaque endroit prend à chaque couche, les choix isolés étant remplacés par le choix
alentour, et une fois pour construire le résultat.

Choisir la vue la plus riche en détail fin choisit aussi la vue la plus bruitée là où il n’y a pas de détail : la
méthode compare donc le détail de chaque vue à son bruit (le **Plancher de bruit**) à la luminosité de la vue ; dans un
endroit sombre que seule la vue nette montre sombre, le bruit des vues plus claires ne l’emporte pas. Là où le détail
le plus fin d’une vue n’est pas plus fort que son bruit, les vues y sont mélangées à parts égales. Sur quatre vraies
piles de JPEG d’appareil, elle a gardé de 2 à 4,5 % de détail fin en plus sur les sujets par rapport à la pyramide, et
ses zones unies allaient de 14 % moins bruitées à 7 % plus bruitées. Elle n’empile que sur le CPU, même quand
FloraStack utilise le GPU, et a pris de 3,1 à 3,5 fois le temps de la pyramide sur le CPU, avec environ deux fois sa
mémoire (3,5 Go pour des vues de 20 mégapixels). Ses aperçus au quart de la taille sont assez rapides pour suivre un
réglage.

Ses paramètres, sous **Avancé** : **Réduction du grain**, **Limite de plage**, **Tons** et **Niveaux** fonctionnent
comme ceux de la pyramide ; **Plancher de bruit**, **Fenêtre**, **Tons d’ensemble**, **Filtre** et **Filtre de
cohérence** lui sont propres, et [l’onglet Empiler](stack-tab.md#noise-floor) les explique. Les valeurs par défaut
conviennent à la plupart des piles.

## Aperçus et résultats {#previews-and-outputs}

Chaque méthode peut produire un aperçu au quart de la taille en quelques secondes, et chaque pile complète est
conservée comme résultat avec les paramètres qui l’ont produite, si bien qu’essayer une autre méthode ou un autre
paramètre ne fait jamais perdre un résultat. Pour les piles très profondes, de centaines de vues, l’[empilement par
tranches](slabbing.md) empile d’abord des groupes de vues, puis les groupes.
