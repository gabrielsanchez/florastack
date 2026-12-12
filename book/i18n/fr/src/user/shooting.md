<!-- source: 796dbd38ac05 -->
# Photographier pour l’empilement de mise au point {#shooting-for-focus-stacking}

La plupart des problèmes d’empilement commencent à l’appareil. Une pile dont les vues se chevauchent en mise au point,
ont la même exposition et restent immobiles s’empile proprement par n’importe quelle méthode ; une pile avec des
trous, du scintillement ou un sujet qui bouge laisse des bandes, des taches et des fantômes qu’aucun paramètre ne peut
entièrement réparer. Ce chapitre réunit ce qui fait la différence.

## Couvrir toute la profondeur, avec chevauchement {#cover-the-whole-depth-with-overlap}

Chaque vue est nette sur une fine tranche du sujet. Les tranches consécutives doivent se chevaucher, sinon le résultat
a des bandes floues entre elles : une rayure de flou en travers d’une patte, un anneau autour du cœur d’une fleur.

- **Commencez devant, finissez derrière.** Commencez un peu devant le point le plus proche que vous voulez net et
  finissez un peu derrière le plus lointain. Les vues en trop à chaque bout coûtent peu : l’alignement les signale
  **floue**, et vous pouvez les décocher.
- **Choisissez le pas.** Avec le bracketing de mise au point d’un appareil, prenez un petit pas (un « différentiel de
  mise au point » plus fin) à fort grandissement et un plus grand pour les produits et les paysages ; trop petit ne
  coûte que des vues et du temps, trop grand laisse des bandes. Avec un rail, le **Calcul du pas selon la diffraction**
  de l’[onglet Capture](capture.md#physical-step-calculator) donne un pas avec 50 % de chevauchement à partir du
  grandissement et de l’ouverture : à 1:1 et f/4, environ 70 µm ; à 5:1 et f/2.8, environ 12 µm.
- **Vérifiez la première pile.** Regardez le résultat à 100 % à la recherche de bandes floues, puis réduisez le pas si
  vous en trouvez.

## Ouverture : ne fermez pas le diaphragme pour gagner de la profondeur {#aperture-dont-stop-down-to-gain-depth}

L’empilement vous donne la profondeur de champ ; laissez l’ouverture vous donner la netteté. La plupart des objectifs
sont au plus net deux ou trois diaphragmes en dessous de la pleine ouverture. Aux grandissements macro, l’ouverture
*effective* est plus grande que celle indiquée, du grandissement plus un : f/8 indiqué à 1:1 se comporte comme f/16,
et la diffraction adoucit chaque vue. Plutôt que de fermer le diaphragme pour couvrir le sujet en moins de vues,
prenez plus de vues à une ouverture plus nette. Le calcul du pas indique la taille du flou de diffraction en pixels :
sous deux pixels, le capteur le résout ; au-delà de plusieurs, le détail fin se perd dans la diffraction, quel que soit
l’empilement.

## Garder l’exposition et la couleur constantes {#keep-exposure-and-color-constant}

- **Exposition manuelle.** Fixez l’ouverture, la vitesse d’obturation et l’ISO, pour que chaque vue ait la même
  luminosité. Le terme **Luminosité** de l’alignement corrige de petites différences (une lumière qui scintille, un
  flash qui dérive), pas un appareil qui change son exposition d’une vue à l’autre.
- **Balance des blancs fixe** pour les JPEG : en balance des blancs automatique, chaque vue peut sortir d’une couleur
  différente. Les fichiers RAW sont développés ensemble avec une seule balance des blancs pour toute la pile ; ils
  n’ont donc pas ce problème.
- **Le RAW est l’idéal.** FloraStack développe les vues RAW une fois pour toute la pile en couleur linéaire, avec les
  mêmes paramètres pour chaque vue. Les JPEG d’appareil conviennent, mais portent l’accentuation, la réduction du bruit
  et la courbe de tons de l’appareil. Un TIFF 16 bits issu d’un dérawtiseur convient aussi, si chaque vue a été
  exportée avec les mêmes paramètres.

## Lumière {#light}

- **Constante ou régulière.** La lumière continue est la plus simple. Le flash convient quand chaque vue reçoit la
  même puissance : laissez-lui le temps de se recharger entre les vues, ou baissez sa puissance pour qu’il le puisse
  toujours.
- **Diffusez-la.** Une lumière large et douce réduit les reflets spéculaires, qui bougent quand la mise au point change
  et brouillent le choix de vue des méthodes. Un diffuseur autour d’un petit sujet aide plus que n’importe quel
  paramètre.
- **Méfiez-vous du scintillement.** Les éclairages LED et fluorescents peuvent scintiller aux vitesses rapides ; le
  terme de luminosité en corrige une partie, une vitesse plus lente ou une lumière sans scintillement le reste.

## Rester immobile {#keep-still}

- **Stabilisez l’appareil.** Un trépied ou un statif de reproduction, une télécommande ou le retardateur, et un
  obturateur électronique ou un délai d’obturation évitent que les vues tremblent. L’alignement corrige le décalage,
  l’échelle et la rotation, mais pas le flou à l’intérieur d’une vue.
- **Photographiez vite les sujets vivants.** Le bracketing de mise au point d’un appareil à cadence élevée prend une
  pile en une ou deux secondes, avant qu’un insecte ne bouge. L’alignement signale les vues dans lesquelles une partie
  du sujet a bougé (**mouvement**) ; lisez le [film fixe](stack-tab.md#filmstrip) pour voir ce qui a bougé, puis
  décochez ou retouchez.
- **Attention au vent** en extérieur : abritez le sujet, ou attendez une accalmie.

## Poussières et pixels chauds {#dust-and-hot-pixels}

Une poussière sur le capteur apparaît comme une tache sombre et floue au même endroit dans chaque vue. L’alignement
déplace les vues pour superposer le sujet, si bien que dans la pile ces taches ne coïncident plus entre elles : une
tache devient une traînée de taches. Les pixels chauds (des points clairs, pires en pose longue et avec un appareil
chaud) font de même.

- **Nettoyez le capteur** avant une séance importante, et vérifiez avec une vue d’une surface unie, uniformément
  éclairée, à petite ouverture.
- **Laissez FloraStack les trouver.** **Détecter poussières et pixels chauds**, sous **Avancé** dans l’onglet
  Empiler, cherche les taches à la même position du capteur dans chaque vue (il en faut au moins 5) et les efface
  avant l’alignement. Vérifiez ce qu’il a trouvé : `defects.export` écrit le masque en image, et vous pouvez dessiner
  le vôtre (des taches noires sur blanc, à la taille des vues) et l’importer avec `defects.import`, ou avec
  `--dust-mask` en ligne de commande.
- **Des poses plus courtes** et un appareil à température ambiante font moins de pixels chauds ; beaucoup d’appareils
  savent aussi les cartographier (« pixel mapping »).

## Garder chaque pile groupée {#keep-each-stack-together}

Mettez les vues de chaque pile dans un dossier à part, dans l’ordre de mise au point. Les noms de fichiers de
l’appareil suivent en général l’ordre de prise, qui est l’ordre de mise au point. Un dossier qui contient plusieurs
piles peut être réparti par [**Fichier > Importer des piles d’un dossier…**](batch-and-watch.md#several-stacks-in-one-folder),
qui trouve où une pile finit et où la suivante commence.

## Des réglages pour commencer {#settings-to-start-from}

Les préréglages intégrés (**Préréglages > Préréglages intégrés**) règlent l’alignement et l’empilement pour des types
de sujets courants :

| Préréglage | Pour |
|---|---|
| Macro d’insectes | Insectes et autres petits sujets, à main levée ou sur un rail |
| Photo de produit | Objets immobiles sur trépied sous une lumière maîtrisée |
| Paysage | Scènes du proche au lointain sur trépied |
| Microscope | Piles à travers un microscope, la platine déplacée entre les vues |

[Exportation, préréglages et préférences](export.md#presets) explique ce que règle chacun et comment créer les vôtres.
