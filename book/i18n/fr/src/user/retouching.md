<!-- source: f3789c1a6117 -->
# Retouche {#retouching}

L’empilement ne peut pas toujours savoir quelle vue est la bonne : une soie devant un arrière-plan flou, un halo le
long d’un bord, un poil qui a bougé entre deux vues. L’onglet Retoucher corrige cela à la main, en peignant à partir
d’une vue (ou d’un autre résultat) sur le résultat. La retouche est non destructive : chaque trait est un
enregistrement conservé dans le projet, calque par calque, et le résultat est le résultat empilé avec ses traits peints
par-dessus ; les traits peuvent donc être annulés, les calques masqués, et le travail repris lors d’une séance
ultérieure.

![L’onglet Retoucher : la source à gauche, le résultat à droite](../images/retouch.webp)

## Une première retouche, pas à pas {#a-first-retouch-step-by-step}

1. **Ouvrez le résultat.** Empilez les vues, puis ouvrez l’onglet **Retoucher** : il ouvre le résultat sélectionné
   dans la liste des résultats, ou le plus récent. Le résultat est à droite ; la source, l’image à partir de laquelle
   peignent les traits, sera à gauche. Les deux vues zooment et se déplacent ensemble.
2. **Trouvez un défaut.** Zoomez sur le résultat avec la molette, et déplacez-vous avec le bouton du milieu ou le
   bouton droit (ou Espace et le bouton gauche). Regardez le long des bords où quelque chose de proche croise quelque
   chose de lointain : une soie étalée, un halo, un poil dédoublé.
3. **Choisissez la source.** Ctrl+clic sur le défaut (⌘-clic sous macOS) : la source devient la vue où ce point est le
   plus net, et la vue de gauche l’affiche. Un résultat par carte de profondeur connaît déjà ses vues les plus nettes ;
   pour un résultat par pyramide ou par moyenne pondérée, cliquez d’abord une fois sur **Cartographier les vues les plus
   nettes**, qui mesure la mise au point des vues et garde la carte avec le résultat. Vérifiez la vue de gauche : la
   soie doit y être nette. Sinon, choisissez une vue voisine dans **Vue**.
4. **Choisissez le pinceau.** **Détails**, par défaut, est le pinceau de la plupart des réparations : il peint le
   détail de la source en égalant sa luminosité et sa couleur à celles du résultat, pour que le trait se fonde. Pour une
   soie sombre sur un fond clair, **Assombrir** ne peint que là où la source est plus sombre et laisse tranquille le fond
   entre les soies ; **Éclaircir** fait l’inverse.
5. **Réglez la taille.** `[` et `]` réduisent et agrandissent le pinceau ; son cercle s’affiche dans les deux vues, si
   bien que vous voyez ce qu’un trait apportera avant de peindre. Faites-le un peu plus large que le défaut.
6. **Peignez.** Faites glisser sur le défaut dans le résultat. Le trait s’affiche pendant que vous dessinez, et devient
   une étape d’annulation quand vous relâchez : Ctrl+Z l’annule, Ctrl+Maj+Z le rétablit.
7. **Regroupez et comparez.** Le premier trait crée « Layer 1 ». **Ajouter un calque** en commence un autre, pour le
   groupe de réparations suivant ; décochez un calque pour masquer ses traits et voir le résultat sans eux.
8. **Gardez-le.** Enregistrez le projet (Ctrl+S) : les traits en font partie. Exporter le résultat (onglet Exporter)
   l’écrit avec ses traits visibles.

### Peindre à partir d’un autre résultat {#painting-from-another-output}

Une pile faite avec **Les deux** a un résultat par pyramide et un par carte de profondeur des mêmes vues. Là où une
méthode a raison et l’autre tort (les soies nettes de la pyramide, le fond lisse de la carte de profondeur), retouchez
l’un à partir de l’autre : choisissez l’autre résultat sous **Autre résultat** comme source et peignez, avec
**Pixels** pour le copier exactement ou **Détails** pour le fondre. Les tranches d’une pile empilée par tranches sont
aussi des résultats, chacune proche par sa mise au point de sa partie du sujet. Seuls des résultats au même cadrage
peuvent servir de source.

## Fonctionnement {#how-it-works}

- **Deux vues.** La source est à gauche et le résultat en cours de retouche à droite, zoom et déplacement liés. Le
  cercle du pinceau s’affiche au même point dans les deux.
- **La source.** Choisissez une vue ou un autre résultat dans le panneau. Ou faites Ctrl+clic sur un point du
  résultat, et la source devient la vue où ce point est le plus net. Avec **Suivre la vue la plus nette** activé,
  laisser le pointeur immobile sur un point fait de même. Pendant qu’une vue se charge en pleine taille, son petit
  aperçu aligné la remplace dans la vue de gauche (sans luminosité égalée), pour que vous voyiez aussitôt quelle vue
  arrive.
- **Peinture.** Faites glisser sur le résultat pour peindre ; le trait s’affiche pendant que vous le dessinez et
  devient une étape d’annulation quand vous relâchez. Déplacez-vous avec le bouton du milieu ou le bouton droit, ou
  avec Espace et le bouton gauche ; zoomez avec la molette. `[` et `]` réduisent et agrandissent le pinceau.
- **Calques.** Les traits vont dans le calque choisi dans le panneau, ou celui du dessus ; le premier trait crée
  « Layer 1 ». Masquez un calque pour voir le résultat sans ses traits.
- **Annuler et rétablir** repeignent les traits là où ils ont changé. Quand un trait à cet endroit peint à partir d’une
  vue qui n’est plus en mémoire (FloraStack garde les trois dernières sources), la vue est d’abord chargée en
  arrière-plan, ce qui prend quelques secondes : la vue du résultat l’indique, et le pinceau attend que ce soit fini.

## Pinceaux {#brushes}

- **Détails** (par défaut) peint le détail de la source en égalant sa luminosité et sa couleur à celles du résultat,
  pour qu’une vue un peu plus claire ou teintée que la pile peigne sans raccord. Son bord est dur là où il y a du
  détail fin (pour qu’un poil passe entier, sans fantôme) et aussi doux que sa dureté le veut ailleurs (pour qu’il se
  fonde).
- **Pixels** peint la source exactement telle qu’elle est.
- **Assombrir** et **Éclaircir** ne peignent que là où la source est plus sombre (ou plus claire) que le résultat : une
  soie sombre sur un fond clair, sans toucher le fond entre les soies.
- **Gomme** rétablit le résultat tel qu’il a été empilé.

Chaque pinceau a une taille (son diamètre, en pixels du résultat), une dureté (la part qui peint pleinement avant que
son bord ne s’estompe) et une opacité. Avec **Utiliser la pression du stylet** activé, la pression d’un stylet réduit
le pinceau là où le système la transmet (Windows). L’**Éclaircissement** affiche les deux vues plus claires pour
travailler dans les zones sombres ; il ne change que ce que vous voyez.

## Ce qui est conservé {#what-is-kept}

- Les traits sont conservés dans `project.json`, chacun avec son pinceau, ses paramètres, sa source et le trajet du
  pointeur, en pixels du résultat. Les repeindre sur les mêmes images donne les mêmes pixels, bit pour bit, ce qui rend
  l’annulation exacte et les séances ultérieures fiables.
- Quand le projet est enregistré (et quand un autre résultat est ouvert pour la retouche), le résultat retouché est
  mis en cache avec le résultat, pour que le rouvrir ne demande aucun recalcul. Les vues utilisées comme sources sont
  aussi mises en cache, déformées sur le canevas du résultat, pour être lues plutôt que décodées de nouveau. Elles
  occupent environ 300 Mo chacune à 24 MP, donc au-delà de 4 Gio (**Préférences > Cache**) les moins récemment
  utilisées sont retirées ; une vue de nouveau nécessaire est de nouveau déformée, avec les mêmes pixels.
- Exporter un résultat retouché (onglet Exporter, `output.save`) l’écrit avec ses traits visibles.
- Un trait dont la source a quitté le projet (une vue retirée ou qui n’est plus alignée ; un résultat retiré) ne peut
  pas être repeint. Le résultat à l’écran peut encore le montrer, mais annuler, masquer un calque, exporter et rouvrir
  sans le résultat en cache repeignent les traits sans lui. La section Calques indique quels traits de quel calque sont
  touchés et pourquoi ; rajouter la vue et aligner de nouveau les rétablit.
- Les vues affichent un résultat en pleine taille jusqu’à deux fois la plus grande texture du GPU (16384 pixels sur la
  plupart des GPU), en le découpant en tuiles au-delà de cette texture ; un résultat plus grand s’affiche réduit.
