<!-- source: 317bebeba0c5 -->
# Votre première pile en cinq minutes {#your-first-stack-in-five-minutes}

Il vous faut une pile : une série de photos d’un même sujet, chacune mise au point un peu plus loin que la précédente,
du point le plus proche que vous voulez net jusqu’au plus lointain. Le bracketing de mise au point d’un appareil en
produit une, un rail de mise au point aussi, et tourner un peu la bague de mise au point entre les prises sur un
trépied aussi. [Photographier pour l’empilement de mise au point](shooting.md) explique comment en faire une bonne ;
pour un premier essai, n’importe quelles 5 à 30 photos d’un petit sujet feront l’affaire. Les fichiers RAW, DNG, TIFF,
JPEG, PNG, WebP et OpenEXR conviennent tous.

Ce chapitre existe aussi en [vidéo de cinq minutes](https://www.youtube.com/watch?v=RiN_XMd93IQ "Votre première pile en cinq minutes")
(en anglais), qui empile un grillon du début à la fin.

## 1. Ajoutez les vues {#1-add-the-frames}

Lancez FloraStack et déposez les photos, ou le dossier qui les contient, sur sa fenêtre, ou copiez-les dans
l’Explorateur ou le Finder et collez-les dans la fenêtre avec Ctrl+V (Cmd+V sur Mac). (Ou **Fichier > Ajouter des
vues…**.) Elles deviennent les vues d’un nouveau projet temporaire et apparaissent dans la liste des vues à gauche,
dans l’ordre de leurs noms de fichiers ; la visionneuse, au milieu, montre celle qui est sélectionnée.

L’ordre compte : les vues sont empilées d’un bout à l’autre de la plage de mise au point, et les noms de fichiers d’un
appareil ou d’un rail sont déjà dans cet ordre. Si les vôtres ne le sont pas, voyez
[les piles dans le désordre](troubleshooting.md#out-of-order-stacks).

## 2. Alignez {#2-align}

Cliquez sur **Aligner** dans l’onglet Empiler, à droite (ou **Pile > Aligner les vues**, ou Ctrl+L ; ⌘L sous macOS).
L’alignement mesure de combien chaque vue s’est déplacée, a tourné et a changé d’échelle par rapport à sa voisine, et
le corrige ; la mise au point change un peu le grandissement d’un objectif, et même un trépied bouge. Cela prend
quelques secondes pour une poignée de vues.

Chaque vue de la liste indique ensuite à quel point elle correspond à sa voisine, de 0 à 1. Une bonne pile obtient
plus de 0.9 partout. Les vues signalées **floue** (les vues floues des extrémités), **mouvement** ou **score faible**
méritent un coup d’œil ; décochez une vue pour l’écarter, et alignez de nouveau.

Des vues déjà alignées, par un autre logiciel ou parce que rien n’a bougé pendant les prises, peuvent sauter cette
étape : décochez **Aligner les vues** et elles sont empilées telles que prises
([Se passer de l’alignement](stack-tab.md#skipping-alignment)).

## 3. Empilez {#3-stack}

La méthode de l’onglet Empiler est **Pyramide** par défaut, la plus polyvalente. Dès que les vues sont alignées, un
aperçu au quart de la taille s’affiche dans la visionneuse : le premier prend quelques secondes, pendant la lecture des
vues, et il est refait, en moins d’une seconde, chaque fois que vous changez un paramètre.

Cliquez sur **Empiler les vues** pour le résultat en pleine taille. Il tourne en arrière-plan, avec sa progression et
le temps restant dans la barre du haut ; vous pouvez continuer à changer les paramètres et à afficher des aperçus
pendant ce temps. Le résultat apparaît dans la liste **Résultats**, sous les paramètres, et dans la visionneuse.

![L’onglet Empiler, avec la liste des vues à gauche et le résultat dans la visionneuse](../images/stack.webp)

Zoomez à 100 % (Ctrl+1, ou **Affichage > Zoom à 100 %**) et regardez le détail fin. Les images jusqu’à 16 384 pixels
sur leur grand côté montrent chaque pixel à 100 % ; les plus grandes s’affichent réduites à cette taille. Si vous voyez
des halos le long des bords, des poils étalés ou des taches, [Choisir une méthode](methods.md) explique ce que chaque
méthode fait bien, et **Les deux** produit un résultat par pyramide et un par carte de profondeur à comparer : cochez
**Comparer** sur deux résultats pour les voir côte à côte ou avec une ligne de séparation.

## 4. Exportez {#4-export}

Ouvrez l’onglet **Exporter**, choisissez le résultat et cliquez sur **Exporter…** : choisissez un dossier, et l’image
empilée y est écrite, en TIFF 16 bits avec les métadonnées de la première vue, sauf si vous changez les paramètres
d’exportation. Le TIFF garde tout pour la retouche ; le JPEG sert au partage.
[Exportation, préréglages et préférences](export.md) explique les choix.

![L’onglet Exporter](../images/export.webp)

## 5. Garder le projet, ou non {#5-keep-the-project-or-not}

Le projet contient l’alignement des vues, chaque résultat et sa retouche. Tant que vous ne l’avez pas nommé, il est
temporaire : **Fichier > Enregistrer sous…** le nomme et le place dans un dossier de votre choix, sous la forme
`<name>.florastack/`, que **Fichier > Ouvrir un projet…** rouvre. Les projets temporaires inutilisés depuis 30 jours
sont proposés pour la corbeille au démarrage suivant de FloraStack.

Un projet renvoie à vos photos là où elles sont ; il n’en garde aucune copie. Gardez le dossier du projet avec les
photos, dans le même dossier ou un dossier voisin, et vous pourrez déplacer les deux ensemble, sur un autre disque ou
un autre ordinateur : le projet retrouve ses vues d’après leur position par rapport à lui. À l’ouverture d’un projet,
FloraStack vous indique quelles vues manquent ou ont changé depuis que vous les avez ajoutées.

## La même chose en ligne de commande {#the-same-from-the-command-line}

```sh
florastack-cli stack path/to/photos --out result.tif
```

aligne et empile les photos de ce dossier par la méthode pyramide et écrit un TIFF 16 bits. Sous Windows, vous pouvez
aussi faire glisser les photos sur `florastack-cli.exe` dans l’Explorateur : il les empile avec les paramètres par
défaut dans `<first photo>-stacked.tif`, à côté d’elles. [L’outil en ligne de commande](../reference/cli.md)
(en anglais) en liste toutes les options.

## Ensuite {#next}

- **Aide > Raccourcis clavier** (F1) liste les raccourcis, et Ctrl+K (⌘K sous macOS) ouvre la palette de commandes,
  qui exécute n’importe laquelle des [commandes](../reference/commands.md) (en anglais) de FloraStack par son nom. Une
  commande avec des paramètres les ouvre sous forme de formulaire, rempli à partir d’un exemple : cochez un paramètre
  pour le changer de sa valeur par défaut, ou cochez **Modifier en JSON** pour les écrire en JSON.
- [Retouche](retouching.md) répare ce qu’aucune méthode ne réussit seule, en peignant à partir des vues.
- [Régler l’image](adjusting.md) la termine : tons, couleur et détail, pour toute l’image et dans des masques comme le
  sujet ou une plage de sa profondeur.
- [L’onglet Empiler](stack-tab.md) explique chaque paramètre.
- [Photographier pour l’empilement de mise au point](shooting.md) rend la pile suivante plus facile à empiler.
