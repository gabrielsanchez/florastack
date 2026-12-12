<!-- source: 2ffe55ab6694 -->
# GPU, mémoire et cache {#gpu-memory-and-the-cache}

## Le GPU {#the-gpu}

FloraStack empile sur la carte graphique quand il en a une qui calcule ce que calcule le CPU, et sur le CPU sinon. La
première fois qu’il commence à empiler, il choisit le meilleur adaptateur (par Vulkan, Metal ou DirectX 12), compile
ses noyaux et lance un autotest contre les résultats du CPU ; une carte qui échoue est laissée de côté. Il n’y a rien à
installer en plus du pilote graphique. La ligne d’état, en bas à droite de la fenêtre, indique le périphérique qui
empile : `GPU:` suivi du nom de la carte, ou `CPU`.

Les résultats du GPU concordent avec ceux du CPU à de petites tolérances testées près, pas au bit près. Un GPU qui
échoue en cours de pile fait recommencer la pile sur le CPU.

**Fichier > Préférences > Traitement** choisit :

- **Le GPU s’il réussit son test, sinon le CPU** (par défaut).
- **Le CPU seulement** : quand un pilote se comporte mal, ou pour des résultats identiques sur toutes les machines.
- **N’importe quel GPU, logiciels compris** : les moteurs de rendu logiciels, comme lavapipe de Mesa et WARP de
  Windows, calculent correctement mais plus lentement que le CPU ; pour les tests.

**Tester le GPU** relance l’autotest, après une mise à jour du pilote par exemple. En ligne de commande,
`--device auto|cpu|gpu` fait de même, et `compute.info` indique le périphérique choisi et pourquoi le CPU empile,
quand c’est lui.

Le même choix s’applique aux aperçus de l’onglet Régler, que le moteur de rendu de LightCraft dessine sur la carte
graphique (une carte matérielle : il n’utilise jamais de moteur de rendu logiciel), sauf si le CPU est choisi ; les
fichiers exportés sont toujours rendus sur le CPU, pour être identiques sur toutes les machines.

Le gain de vitesse du GPU dépend de la carte et de la méthode. Sur une RTX 3060 d’ordinateur portable contre 16 threads
du CPU, 100 vues de 24 mégapixels ont pris 17 s au lieu de 94 s par moyenne pondérée, 19 s au lieu de 238 s par
pyramide, et 31 s au lieu de 112 s par carte de profondeur. La méthode par ondelettes n’a pas de version GPU : elle
empile sur le CPU quel que soit le réglage.

## Mémoire {#memory}

L’empilement lit une vue à la fois et ne garde que les totaux courants de la méthode : une pile de centaines de vues
ne demande donc pas plus de mémoire qu’une pile de dix. Les totaux d’un grand canevas prennent tout de même de la
place : FloraStack les garde en mémoire jusqu’à un budget et déplace le reste sur le disque, tuile par tuile, au-delà.
Les grandes piles ne manquent alors jamais de mémoire ; elles ralentissent seulement.

**Fichier > Préférences > Mémoire** fixe le budget. La suggestion, un quart de la mémoire installée, laisse le reste
au système et à vos autres programmes. Augmentez-le sur une machine dédiée à l’empilement ; baissez-le si l’ordinateur
devient lent pendant qu’une pile tourne. Sur le GPU, les totaux résident dans la mémoire de la carte, dans un budget
qui leur est propre, et passent dans la mémoire de l’ordinateur au-delà.

La retouche garde le résultat, son résultat retouché et jusqu’à trois sources de la même façon, dans la moitié du
budget (au moins 64 Mio), pour qu’un grand résultat puisse être retouché sur une petite machine : peindre ne lit que
les tuiles autour du pinceau.

## Le cache et les fichiers temporaires {#the-cache-and-temporary-files}

- **Les projets temporaires**, créés quand vous déposez des photos sur la fenêtre sans nommer de projet, se trouvent
  dans le dossier de données de l’application (sous Windows, dans `%LOCALAPPDATA%`). Après 30 jours sans usage, ou
  quand ensemble ils dépassent 10 Gio (les moins récemment utilisés au-delà, quel que soit leur âge), FloraStack
  propose au démarrage de les mettre à la corbeille ; les préférences fixent un autre âge et une autre limite, 0 pour
  aucune. Le projet ouvert et le plus récemment utilisé restent toujours. `florastack-cli project clean-orphans` fait
  de même en ligne de commande (`--dry-run` les liste d’abord). L’outil en ligne de commande garde ses propres projets
  temporaires, un par exécution de `stack`, dans le dossier temporaire du système, dans un budget disque de 10 Gio sauf
  si `--temporary-budget` dit autre chose : après chaque exécution, les moins récemment utilisés au-delà vont à la
  corbeille ([The command-line tool](../reference/cli.md#stack), en anglais).
- **Le travail de l’empilement sur le disque**, les tuiles au-delà du budget mémoire, va dans le dossier temporaire du
  système et est supprimé à la fin de la pile. Une pile qui a planté laisse son dossier derrière elle : FloraStack
  supprime ces dossiers au démarrage, l’outil en ligne de commande à chaque exécution, et **Nettoyer**, dans les
  préférences, à tout moment.
- **Le cache d’un projet**, dans ses dossiers `cache/` et `previews/`, garde les vues développées, les aperçus et les
  résultats, pour que rien ne soit calculé deux fois. Il est débarrassé de ce que le projet n’utilise plus à la
  fermeture du projet. Les vues déformées pour la retouche, sa plus grosse part, sont gardées dans la limite de 4 Gio
  ([Retouche](retouching.md#what-is-kept)).

**Fichier > Préférences > Cache** montre la place que prend chacun et peut déplacer les projets temporaires et le
travail de l’empilement vers un autre dossier : un disque local rapide avec de la place en réserve est l’idéal. Sur un
disque amovible ou réseau, le système peut n’avoir aucune corbeille où mettre les anciens projets temporaires, et les
supprime alors définitivement (Windows n’y a pas de Corbeille) ; les préférences et la proposition au démarrage le
signalent quand le dossier du cache se trouve sur un tel disque.
