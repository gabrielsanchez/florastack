<!-- source: db2d49f6cf55 -->
# Régler l’image {#adjusting-the-image}

Une fois un résultat empilé et retouché, l’onglet Régler le termine : il fait pivoter, retourne, redresse et recadre
l’image, et règle les tons, la couleur et le détail de toute l’image, et de même dans des masques, des régions comme le
sujet, qu’un modèle d’IA détoure à partir d’un clic, l’arrière-plan, une partie du sujet à une certaine profondeur, un
dégradé, une ellipse ou des coups de pinceau. Les réglages sont non destructifs : ce sont des paramètres conservés avec
le résultat dans le projet, le résultat lui-même ne change jamais, et chaque modification est une étape d’annulation.
Les exportations écrivent le résultat avec ses réglages, après ses traits de retouche et avant ses annotations.

## Un premier réglage {#a-first-adjustment}

1. **Ouvrez le résultat.** Ouvrez l’onglet **Régler** : il ouvre le résultat sélectionné dans la liste des résultats,
   ou le plus récent, et l’affiche avec ses réglages. **Résultat** en choisit un autre.
2. **Réglez toute l’image.** Les curseurs sous **Lumière**, **Couleur** et **Détail** règlent toute l’image. La vue
   suit pendant que vous faites glisser, avec un aperçu rapide pendant le mouvement du curseur et un complet quand vous
   relâchez. Tout le glissement d’un curseur est une étape d’annulation. Pour regarder de plus près, zoomez avec la
   molette (ou en pinçant), et déplacez-vous avec le bouton du milieu ou le bouton droit (ou Espace et le bouton
   gauche), comme dans l’onglet Retoucher ; un double clic ajuste de nouveau le résultat à la vue. Zoomé, seule la
   partie visible est rendue, à la taille du zoom, si bien que la netteté et la réduction du bruit s’affichent telles
   qu’elles seront écrites.
3. **Ajoutez un masque.** **Ajouter un masque** ajoute un masque d’une forme (plus bas) et le sélectionne. Le panneau
   affiche alors le masque : ses formes, leurs paramètres, et ses propres curseurs sous **Réglages du masque**, qui ne
   s’appliquent que là où le masque sélectionne. **Afficher le masque** teinte en rouge la région du masque
   sélectionné.
4. **Comparez.** **Avant** montre le résultat tel qu’empilé, sans ses réglages ni son recadrage.
5. **Annulez.** Ctrl+Z (⌘Z sous macOS) annule la dernière modification : le glissement d’un curseur, un masque ajouté
   ou retiré, une poignée déplacée ou un coup de pinceau. **Tout réinitialiser** retire tous les réglages et masques du
   résultat, recadrage et rotation compris, en une seule étape.

## Recadrer et faire pivoter {#crop-and-rotate}

**Recadrage et rotation**, en haut du panneau, change la partie du résultat qui est gardée et son orientation. Comme
tout réglage, cela ne change aucun pixel du résultat lui-même : un recadrage peut être élargi de nouveau à tout moment.

- **Tourner à gauche** et **Tourner à droite** font pivoter l’image d’un quart de tour, et **Miroir horizontal** et
  **Miroir vertical** échangent ses côtés. Ils copient les pixels tels quels, donc rien ne se perd quel que soit le
  nombre de fois où vous les utilisez, et un recadrage tourne avec l’image.
- **Redresser** fait pivoter l’image jusqu’à 45° dans un sens ou dans l’autre, dans le sens horaire quand la valeur est
  plus haute. L’image garde la plus grande partie sans coins vides. Cela rééchantillonne l’image une seule fois,
  quel que soit le nombre de changements d’angle.
- **Recadrer** montre toute l’image avec un cadre dessus. Faites glisser les coins et les côtés du cadre pour le
  dimensionner, ou son intérieur pour le déplacer ; ce qu’il laisse de côté est assombri, et les lignes marquent ses
  tiers. **Proportions** garde la forme du cadre : **Original**, **1 : 1**, **5 : 4**, **4 : 3**, **3 : 2** ou
  **16 : 9** (en portrait quand le recadrage est plus haut que large), ou **Libre**. **Terminé**, Entrée ou Échap
  affiche l’image recadrée, et **Réinitialiser le recadrage** garde de nouveau toute l’image, non redressée.

Les masques restent sur ce qu’ils sélectionnent : peindre, prélever une couleur et faire glisser des poignées
s’appliquent à l’image telle que vous la voyez, tournée et recadrée ou non.

Les exportations sont écrites telles que l’onglet montre le résultat, et ce qui est écrit à côté est tourné et recadré
de la même façon, pour que tout reste aligné : cartes de profondeur, de confiance et de contribution, vues alignées,
reliefs 3D et paires stéréo. Les cartes gardent leurs valeurs mesurées, même redressées. Une barre d’échelle garde son
étalonnage, et va dans un coin de l’image recadrée. L’onglet Retoucher montre tout le résultat, tel qu’empilé.

## Les curseurs {#the-sliders}

| Groupe | Curseur | Effet |
|---|---|---|
| Lumière | **Exposition** | La luminosité en IL : +1 est deux fois plus clair. |
| | **Contraste** | Écarte les tons autour du gris moyen, ou les rapproche. |
| | **Hautes lumières**, **Ombres** | La luminosité des tons clairs et des tons sombres : des hautes lumières plus basses y ramènent du détail, des ombres plus hautes les débouchent. |
| | **Blancs**, **Noirs** | Les points blanc et noir. |
| Couleur | **Température**, **Teinte** | La balance des blancs, à partir du résultat tel qu’empilé : plus chaud ou plus froid, magenta ou vert. |
| | **Vibrance** | Une saturation qui épargne les couleurs déjà saturées. Toute l’image seulement. |
| | **Saturation** | Toutes les couleurs pareillement ; le minimum donne du noir et blanc. |
| Détail | **Texture** | Le contraste du détail fin et de la texture des surfaces. |
| | **Clarté** | Le contraste du détail moyen : du punch, ou de la douceur. |
| | **Correction du voile** | Retire le voile, ou en ajoute. |
| | **Netteté** | Avec son **Rayon**, son **Détail** et son **Masquage**, qui la limite aux bords. |
| | **Réduction du bruit** | Le bruit de luminance, avec son **Détail** ; et le **Bruit de couleur**. |

Les curseurs propres à un masque sont les mêmes, sans la vibrance, avec **Netteté** et **Bruit** pour le détail, et
avec une **Intensité**, la force avec laquelle le masque les applique.

## Les masques et leurs formes {#masks-and-their-shapes}

Un masque est fait d’une ou plusieurs formes. La région de la première est celle du masque ; **Ajouter une forme** en
ajoute une autre, qui lui est ajoutée, soustraite ou intersectée (**Ajouter**, **Soustraire**, **Intersection**).
**Inverser** sélectionne ce qu’une forme, ou tout le masque, laisse de côté. **Affiner les bords** fait suivre aux
bords du masque ceux de l’image, ce dont un masque de sujet ou peint au pinceau a le plus besoin.

- **Sujet (IA)** et **Arrière-plan (IA)** : cliquez sur le sujet dans l’image, et le modèle d’IA (SAM 3 de Meta) le
  détoure ; cliquez de nouveau pour ajouter une partie qu’il a manquée, Alt-clic pour en écarter une qu’il a prise.
  L’arrière-plan est la même sélection, inversée. La sélection est conservée avec le masque, si bien que les aperçus et
  les exportations n’ont plus jamais besoin du modèle. Il faut le modèle (plus bas) ; la première sélection sur un
  résultat charge le modèle et lit l’image, ce qui peut prendre une minute sur un ordinateur sans GPU pris en charge,
  et chacune des suivantes prend environ une seconde.
- **Décrit (IA)** : tapez ce qu’il faut sélectionner, un court groupe nominal comme *insect*, *flower* ou *the red
  berries* (en anglais), et le modèle sélectionne tout ce qu’il nomme.
- **Zones nettes** et **Zones floues** : là où la pile a du détail fin, et là où elle n’en a pas, trouvées sans
  modèle. Une pile de mise au point réunit tout ce que ses vues avaient de net dans une seule image nette et laisse le
  reste aussi flou que les vues l’ont vu ; elles séparent donc bien un sujet d’un arrière-plan flou. Elles n’y arrivent
  pas quand le sujet repose sur une surface qui était nette elle aussi, un sol texturé ou une feuille, qu’elles
  englobent ; et elles laissent de côté une partie lisse du sujet plus large qu’environ un centième de l’image, une
  carapace brillante ou la membrane transparente d’une aile, qui n’a pas de détail fin à trouver. Utilisez alors
  Sujet (IA).
- **Plage de profondeur** : la partie des zones nettes qui est nette dans une plage des vues de la pile, **De** 0, la
  première vue, **À** 1, la dernière (la plus proche et la plus lointaine, ou l’inverse, selon la prise de la pile),
  avec un fondu sur le **Contour progressif**. Il faut la carte de profondeur de la pile : un résultat par carte de
  profondeur a la sienne ; pour les autres méthodes, **Cartographier la profondeur** mesure une fois la mise au point
  des vues, au quart de leur taille, et garde la carte avec le résultat (ajouter une plage de profondeur le fait pour
  vous). Les masques d’un résultat peuvent sélectionner au plus cinq plages de profondeur différentes.
- **Dégradé linéaire** : effet total avant sa première poignée, qui s’estompe jusqu’à rien à la seconde ; faites
  glisser les poignées sur l’image.
- **Dégradé radial** : une ellipse, avec des poignées pour son centre et ses deux rayons, et son **Contour
  progressif** et son **Angle**.
- **Pinceau** : faites glisser sur l’image pour peindre, avec la **Taille**, le **Contour progressif** et le **Flux**
  du pinceau ; **Effacer** retire ce que les coups précédents ont peint. Chaque coup de pinceau est une étape
  d’annulation.
- **Plage de luminance** : les tons du **Le plus sombre** au **Le plus clair**, en IL : 0 est huit IL sous le blanc,
  1 le blanc (à 1, tout ce qui est plus clair aussi).
- **Plage de couleurs** : les couleurs proches de celles prélevées : **Prélever une couleur**, puis cliquez sur
  l’image ; jusqu’à 16 prélèvements, avec une **Tolérance**.
- **Toute l’image** : tout, pour des réglages qui doivent venir après d’autres masques.

## Installer le modèle d’IA {#installing-the-ai-model}

FloraStack n’inclut pas le modèle d’IA et ne peut pas le télécharger pour vous : son auteur, Meta, demande à chaque
personne d’accepter sa licence (la [SAM License](https://github.com/facebookresearch/sam3/blob/main/LICENSE), qui
n’est pas une licence libre) sur Hugging Face avant de le télécharger. Une fois pour toutes :

1. Ouvrez [facebook/sam3 sur Hugging Face](https://huggingface.co/facebook/sam3), connectez-vous et acceptez la
   licence.
2. Depuis son onglet **Files**, téléchargez `model.safetensors` (3,4 Go), `vocab.json` et `merges.txt` dans un même
   dossier.
3. Dans l’onglet Régler, ajoutez un masque Sujet (IA) et cliquez sur **Choisir le dossier du modèle…**. FloraStack
   vérifie les fichiers (que les poids sont les officiels, ce qui prend un moment sur 3,4 Go) et retient le dossier ;
   les fichiers restent où ils sont.

Le modèle occupe environ 3,5 Go de mémoire tant qu’un résultat est ouvert pour le réglage, et la libère quand vous
fermez le projet. Sur Mac, il tourne sur le GPU ; ailleurs, sur le CPU. Les sélections par IA ne sont pas disponibles
dans la version navigateur, mais les sélections faites sur le bureau s’y affichent.

## Scripts {#scripting}

Chaque modification passe par les commandes `adjust.*` du moteur (la [référence des commandes](../reference/commands.md),
en anglais), si bien que les scripts, le canal de contrôle et les clients MCP règlent les résultats comme le fait
l’onglet : `adjust.set` prend tous les paramètres à la fois, `adjust.rotate`, `adjust.mirror` et `adjust.crop` font
pivoter et recadrent, `adjust.addMask`, `adjust.setMask`, `adjust.removeMask`, `adjust.moveMask` et `adjust.stroke`
modifient les masques, `adjust.select` et `adjust.describe` font les sélections par IA (`adjust.setModel` indique le
dossier du modèle), et `output.save` ou `export.run` écrivent le résultat. Les réglages font partie du fichier de
reproductibilité d’une exportation, si bien que `export.reproduce` réécrit le même fichier.
