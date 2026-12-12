<!-- source: b62c35c094b4 -->
# Lots et dossiers surveillés {#batch-and-watch-folders}

Deux façons d’empiler sans rester devant l’onglet Empiler : un **lot** empile chaque pile d’un dossier, l’une après
l’autre, et un **dossier surveillé** empile une pile pendant sa prise de vue, à mesure qu’arrive chaque photo. Les deux
prennent leurs paramètres dans un [préréglage](export.md#presets), et les deux existent dans l’application de bureau
(les onglets **Lot** et **Capture**) et dans l’outil en ligne de commande (`batch` et `watch`).

## Plusieurs piles dans un dossier {#several-stacks-in-one-folder}

Une journée de prises de vue laisse souvent plusieurs piles dans un même dossier. **Fichier > Importer des piles d’un
dossier…** trouve où une pile finit et où la suivante commence, et les liste ; choisissez-en une pour ajouter ses
vues. Il regarde ce qui change entre fichiers consécutifs : un écart dans l’heure de prise, une autre scène, un saut de
cadrage ou de grandissement. `project.findStacks` fait de même en commande du moteur.

## Lot {#batch}

L’onglet **Lot** prend un dossier de piles, un dossier de résultats et un préréglage, et **Lancer le lot** empile
chacune :

- **Un dossier de dossiers de piles** : chaque sous-dossier direct est une pile.
- **Un dossier de vues** : il est réparti en piles comme ci-dessus.

Chaque pile devient un projet nommé et un fichier de résultat dans le dossier de résultats, comme le disent les
paramètres de sortie du préréglage (un TIFF 16 bits sauf indication contraire, avec les cartes et vues alignées qu’ils
demandent). La méthode est celle de l’onglet Empiler. `summary.csv`, dans le dossier de résultats, consigne chaque
pile : son nombre de vues, sa méthode, son temps de traitement, ses avertissements d’alignement (dont les vues bougées
ou floues), son projet, son résultat et toute erreur. Une pile qui échoue est consignée et le lot continue.

En ligne de commande :

```sh
florastack-cli batch --in stacks --out results --preset builtin:insect-macro --method depthmap
```

Le dossier de résultats doit être en dehors de l’entrée, et nouveau : les fichiers existants et un `summary.csv`
existant sont refusés, et rien n’y apparaît tant que le lot ne l’a pas publié, si bien qu’un lot annulé ne laisse rien
d’écrit à moitié. `--template` nomme les fichiers de résultat (par défaut `{stack}-{method}-{range}.tif`) : `{stack}`
est le nom de la pile, `{method}` la méthode, `{first}` et `{last}` les noms de fichiers de la première et de la
dernière vue, `{range}` les deux réunis, `{date}` la date du traitement (`YYYY-MM-DD`, UTC) et `{params}` les
paramètres de la méthode. La commande se termine avec le code 1 quand une pile a échoué.

### Un lot interrompu {#an-interrupted-batch}

Jusqu’à sa publication, un lot travaille dans un dossier `.queue` à l’intérieur du dossier de résultats, et y consigne
chaque pile terminée. Quand le lot est interrompu (l’ordinateur a planté ou perdu l’alimentation, le processus a été
tué, ou une erreur l’a arrêté), relancez-le avec les mêmes entrée, dossier de résultats, préréglage, méthode et modèle
de nom : il reprend à la première pile qu’il n’avait pas terminée, et le `resumed` de son résultat indique combien il
en a gardé. Relancé avec d’autres paramètres, il refuse et dit pourquoi ; `--restart` (`restart` pour `batch.run`)
abandonne le travail du lot interrompu et recommence. Annuler un lot abandonne son travail, comme demandé.

## Dossier surveillé {#watch-folder}

Un dossier surveillé empile une pile pendant sa prise de vue : chaque photo qui arrive dans le dossier est lue, alignée
sur les précédentes et empilée dans un aperçu continu, et quand aucune nouvelle photo n’est arrivée depuis un moment,
la pile est terminée en pleine qualité et enregistrée. C’est la façon d’empiler en prise de vue connectée, sur toutes
les plateformes ; [Capture](capture.md) montre comment diriger le logiciel de prise de vue connectée de l’appareil vers
le dossier.

Dans l’onglet **Capture**, choisissez le dossier surveillé, un dossier de résultats distinct et un préréglage, puis
**Surveiller le dossier et empiler**. En ligne de commande :

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Comment il décide qu’une photo est arrivée :

- Un fichier doit garder sa taille et sa date de modification pendant l’intervalle de **stabilisation**
  (`--settle-ms`, une seconde par défaut), se décoder, et rester inchangé pendant sa lecture. Un fichier encore en
  cours d’écriture est réessayé plus tard. Les noms temporaires sont ignorés jusqu’à ce que le fichier soit renommé
  avec une extension d’image.
- Le surveillant se réveille sur les événements de fichiers du système et vérifie aussi le dossier régulièrement, si
  bien que les partages réseau et les dossiers sans événements fonctionnent aussi. Il surveille les fichiers du
  dossier lui-même, pas les sous-dossiers, et inclut les photos déjà présentes.
- La capture attend sa première photo, puis se termine dès qu’aucune photo nouvelle ou modifiée n’est arrivée pendant
  le délai d’**inactivité** (`--idle`, 5 secondes par défaut), compté à partir du moment où l’aperçu de la dernière
  photo est prêt, quel que soit le temps qu’il a pris : réglez-le plus long que le temps entre deux photos, pose et
  transfert compris. Une photo remplacée après sa lecture arrête la capture avec une erreur.

Un préréglage avec l’alignement désactivé (`[align]` `enabled = false`, ou `--no-align` pour `florastack-cli stack`)
empile lots et captures telles que prises : chaque vue est seulement vérifiée pour avoir la taille de la pile
([Se passer de l’alignement](stack-tab.md#skipping-alignment)).

À la fin, les vues sont de nouveau alignées dans leur ensemble, et le projet, le TIFF empilé, un aperçu, `summary.csv`
et `captures.json` (les vues prises par chaque capture) sont enregistrés dans le dossier de résultats (par défaut un
dossier à côté de celui surveillé, nommé `<folder>-stacked`). Avec `--json-progress`, l’événement de chaque mise à jour
porte le chemin et le nombre de vues de l’aperçu continu (`job.preview.path`, `job.preview.frames`), pour que d’autres
programmes l’affichent.

### Plusieurs piles en une séance {#several-stacks-in-one-session}

Chaque surveillance fait une pile. Pour prendre pile après pile dans le même dossier, gardez la surveillance armée :

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --captures 0
```

`--captures N` fait N piles, l’une après l’autre, chacune lancée par la photo suivante une fois la précédente
terminée ; `0` continue de surveiller jusqu’à l’arrêt du processus (Ctrl+C), qui laisse la pile en cours à reprendre
par la surveillance suivante (plus bas). Chaque pile écarte les photos des précédentes, est numérotée à leur suite
(`capture-capture`, `capture-capture-2`, …) et ajoute sa ligne à `summary.csv`. `--append` joint de la même façon une
nouvelle surveillance aux piles déjà présentes dans un dossier de résultats (`append` pour `watch.run`).

### Une capture interrompue {#an-interrupted-capture}

Une capture consigne chaque photo prise dans le dossier `.queue` du dossier de résultats. Quand elle est interrompue
(un plantage, une coupure de courant, un processus arrêté), relancez la surveillance avec les mêmes dossiers,
préréglage, méthode et modèle de nom : elle rouvre la capture là où elle en était, avec les photos dont elle avait fait
l’aperçu, prend celles arrivées depuis, et se termine une fois le délai d’inactivité écoulé. Une photo modifiée ou
retirée depuis l’arrête avec une erreur ; `--restart` recommence plutôt la capture à zéro. Arrêter une surveillance
depuis l’onglet Capture, ce qui l’annule, abandonne la capture en cours.
