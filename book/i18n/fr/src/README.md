<!-- source: d27585e046de -->
# FloraStack {#florastack}

FloraStack est une application libre et open source d’empilement de mise au point. Elle aligne une série de photos
mises au point à des distances différentes et réunit les parties nettes de chacune en une seule image, avec plus de
profondeur de champ qu’aucune exposition seule ne le permet : pour la macrophotographie, la microscopie, la
photographie de produit et de paysage.

![L’onglet Empiler avec un moustique empilé](images/stack.webp)

Elle existe en application de bureau, en outil en ligne de commande et en paquet Python, tous trois sur le même moteur,
si bien que ce que fait l’un, les autres le font aussi. Elle fonctionne sous Windows, macOS et Linux, sur le GPU quand
il réussit son autotest et sur le CPU sinon. Elle n’envoie rien nulle part : ni télémétrie, ni statistiques
d’utilisation, ni rapports de plantage, ni recherche de mises à jour.

## Ce guide {#this-guide}

- Le **guide de l’utilisateur** commence par [installer FloraStack](user/install.md) et [une première
  pile](user/first-stack.md), puis explique [les méthodes d’empilement](user/methods.md) et chaque partie de
  l’application, comment [photographier une pile](user/shooting.md) qui s’empile bien, et que faire quand un résultat
  [ne semble pas correct](user/troubleshooting.md).
- La **référence** (en anglais) présente [les options de l’outil en ligne de commande](reference/cli.md) et chaque
  [commande du moteur](reference/commands.md), les opérations qu’appellent les scripts, la palette de commandes et les
  clients MCP.
- Le **guide du développeur** (en anglais) s’adresse aux contributeurs : [l’organisation du
  code](dev/architecture.md), les règles qu’il suit, et comment [ajouter une méthode d’empilement](dev/new-method.md),
  vérifier la qualité et [publier une version](dev/packaging.md).

Le code source, le suivi des problèmes et les versions publiées sont sur
[GitHub](https://github.com/gabrielsanchez/florastack). FloraStack est distribué sous la licence MIT ou l’Apache
License, version 2.0, au choix.

Les photos de ce guide sont des recadrages et des captures d’écran de piles photographiées par le mainteneur du projet
(gabrielsanchez) avec un OM System OM-1 Mark II et le M.Zuiko 60mm f/2.8 Macro, sous licence
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
