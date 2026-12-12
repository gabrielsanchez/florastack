<!-- source: a1dd6b6e37aa -->
# Empiler les piles profondes par tranches {#slabbing-deep-stacks}

Une pile de centaines de vues, issue d’un microscope ou d’un rail à fort grandissement, peut s’empiler en deux temps :
d’abord par *tranches* de vues consécutives, chaque tranche donnant une image à part, puis les tranches donnant le
résultat. Chaque tranche couvre une épaisseur de la profondeur du sujet, nette là où le sont ses vues, et l’étape finale
fusionne quelques dizaines de tranches plutôt que des centaines de vues.

Pourquoi empiler par tranches :

- **Des piles profondes plus propres.** Chaque vue que lit une méthode ajoute aux décisions un peu de son bruit et de
  son flou. Empiler d’abord par tranches garde cela local : le flou d’une tranche ne vient que de vues proches d’elle
  par la mise au point.
- **Des seconds essais plus rapides.** Chaque tranche devient un résultat du projet, conservé avec ce dont il est
  fait. Empilez de nouveau avec d’autres paramètres finaux, comme un autre seuil de contraste, et seules les tranches
  sont lues, pas les vues.
- **De meilleures sources de retouche.** Une tranche est nette sur toute une épaisseur du sujet, ce qui en fait une
  meilleure source pour [retoucher](retouching.md) que n’importe laquelle de centaines de vues.

Pour des piles de quelques dizaines de vues, l’empilement par tranches gagne peu : empilez-les directement.

## Tranches et chevauchement {#slabs-and-overlap}

Les vues sont réparties, dans l’ordre d’empilement, en tranches de **taille de tranche** vues consécutives, les
tranches voisines partageant au moins **chevauchement** vues, pour que rien ne se perde entre deux tranches. Par
défaut, une tranche contient la racine carrée du nombre de vues, arrondie au-dessus, et les voisines partagent un
cinquième de tranche : 200 vues donnent des tranches de 15 vues, qui en partagent 3. Chaque tranche est empilée par la
**méthode des tranches** et les tranches par la **méthode finale**, la pyramide pour les deux par défaut, chacune avec
les paramètres d’empilement du projet sauf si vous en donnez d’autres.

Les tranches sont conservées en fichiers à virgule flottante 16 bits, qui contiennent ce dont l’étape finale a besoin
(chaque valeur à environ trois chiffres significatifs, et les valeurs au-delà du blanc) dans environ 2,5 fois moins de
place que des fichiers à virgule flottante 32 bits : les 22 tranches d’une pile de 300 vues de 24 mégapixels occupent
2 à 3 Go. Là où les vues ne couvrent pas toutes l’image (cadrage large), chaque tranche s’estompe sur son bord comme
ses vues, si bien que l’étape finale fond le passage sans raccord.

La pyramide fait l’étape finale la plus propre. Une carte de profondeur de tranches peut remplir des zones lisses à
partir de tranches floues situées derrière et laisser des points sombres le long des bords : préférez la pyramide
comme méthode finale, ou retouchez ces endroits à partir d’une tranche.

## Dans l’application de bureau {#in-the-desktop-app}

L’empilement par tranches n’a pas encore de bouton à lui : lancez-le depuis la palette de commandes. Alignez les vues,
appuyez sur Ctrl+K (⌘K sous macOS), tapez « slabs » et choisissez **Empiler par tranches**. Ses paramètres s’ouvrent
sous forme de formulaire ; décochez tous les paramètres pour les valeurs par défaut, ou cochez **Modifier en JSON** et
écrivez-les, par exemple :

```json
{ "slabSize": 12, "overlap": 3, "slabs": { "method": "pyramid" }, "final": { "method": "pyramid", "grit": 0.75 } }
```

Chaque tranche apparaît dans la liste des résultats (« Pyramid slab 3 of 15 »), suivie du résultat final (« Slabbed
pyramid »), tous ajoutés en une seule étape d’annulation.

## En ligne de commande {#from-the-command-line}

`--slab SIZE:OVERLAP` empile par tranches selon la méthode choisie, pour les deux étapes :

```sh
florastack-cli stack photos --slab 15:3 --method pyramid --out result.tif
```

Pour des méthodes différentes pour les tranches et l’étape finale, lancez la commande du moteur sur un projet :

```sh
florastack-cli run Specimen.florastack --cmd stack.slabbed --params '{"slabs":{"method":"pyramid"},"final":{"method":"depth-map","threshold":"percentile","percentile":40}}'
```

[`stack.slabbed`](../reference/commands.md#stackslabbed) (en anglais) en liste tous les paramètres.
