<!-- source: 151387197627 -->
# Exportation, préréglages et préférences {#exporting-presets-and-preferences}

## L’onglet Exporter {#the-export-tab}

Chaque pile que vous faites est un *résultat* du projet, conservé jusqu’à ce que vous le retiriez. L’onglet Exporter
écrit un résultat dans un fichier, avec ce qui l’accompagne. Choisissez le résultat dans la liste, vérifiez les
paramètres et cliquez sur **Exporter…** pour choisir un dossier. Les paramètres sont ceux du projet, enregistrés avec
lui, et un [préréglage](#presets) peut les transporter.

![L’onglet Exporter](../images/export.webp)

| Paramètre | Choix |
|---|---|
| **Format** | **TIFF** pour la retouche ; **PNG** pour le web sans perte ; **JPEG** pour le partage ; **DNG** pour développer la pile comme un fichier RAW dans un dérawtiseur ; **OpenEXR** pour la composition, en virgule flottante 32 bits |
| **Profondeur** | 16 bits gardent des dégradés doux lors des retouches ultérieures ; 8 bits suffisent pour une image finale ; la virgule flottante 32 bits garde chaque valeur et la plage étendue ; la virgule flottante 16 bits (TIFF) garde aussi la plage étendue, à environ trois chiffres significatifs, dans un fichier environ 2,5 fois plus petit qu’en virgule flottante 32 bits. Chaque format propose ce qu’il peut contenir |
| **Compression** | TIFF : Deflate ou LZW (plus petits, sans perte) ou aucune (s’ouvre partout). OpenEXR : ZIP, PIZ (images bruitées) et d’autres, tous sans perte, et demi-flottants. DNG : JPEG sans perte pour les fichiers 16 bits et Deflate pour ceux en virgule flottante 32 bits, ou aucune, et **Incorporer un aperçu** (activé par défaut), une petite image en tête de fichier que les navigateurs de fichiers affichent sans le développer. JPEG : qualité (90 à 95 pour garder, 75 à 85 pour le web) et détail des couleurs |
| **Profil colorimétrique** | **Garder le profil des vues** (par défaut : celui dans lequel elles ont été prises ou exportées), **sRGB** (le plus sûr pour le partage), ou un gamut large (**ProPhoto RGB** ou **Rec. 2020**) qui garde les couleurs saturées pour la retouche |
| **Copier les métadonnées de la vue** | L’appareil, l’objectif, l’exposition, la date, le lieu et les mots-clés de cette vue (comptée à partir de 1 dans la liste des vues), dans le fichier |
| **Nom du fichier** | Le nom sans son extension ; `{project}`, `{name}` (celui du résultat), `{method}`, `{frames}`, `{first}`, `{last}` (les noms de fichiers de la première et de la dernière vue), `{date}` et `{id}` sont remplis |
| **Exporter aussi** | La **carte de profondeur** et la **carte de confiance** d’un résultat par carte de profondeur, en TIFF gris 16 bits à côté de lui ; les **vues alignées**, chacune déformée sur le canevas du résultat, en TIFF 16 bits dans un dossier à part, pour la retouche dans d’autres logiciels, ou avec **Au format du résultat** dans le format, la profondeur, la compression et le profil réglés pour le résultat |

Un DNG en virgule flottante 32 bits met le blanc à 1 et demande un dérawtiseur qui lit le DNG 1.4 ou ultérieur. Les
fichiers TIFF et DNG sont écrits par morceaux, si bien qu’exporter prend peu de mémoire au-delà du résultat lui-même ;
un fichier dont les échantillons pourraient dépasser 4 Go est écrit en BigTIFF, que lisent la plupart des logiciels
actuels mais peut-être pas les plus anciens.

**Conserver la plage étendue** (fichiers en virgule flottante seulement) garde les valeurs que la pyramide a poussées
au-delà du noir et du blanc, avant leur retour dans la plage. L’onglet affiche la taille que prendra l’exportation, et
le nom du fichier principal ; une exportation qui remplacerait un fichier s’arrête et dit lequel, sauf si
**Remplacer les fichiers existants** est activé. La taille d’un fichier compressé dépend de l’image : l’onglet affiche
d’abord une taille typique, puis, un instant après, une taille mesurée sur quelques recadrages du résultat écrits avec
les paramètres, en général à moins d’un cinquième près de ce qui est écrit.

Chaque exportation écrit aussi à côté de l’image un *fichier annexe* JSON (`<file>.json`) qui enregistre la version du
logiciel, chaque paramètre et les empreintes des entrées, à partir duquel `florastack-cli reproduce` refait la même
image. [Exports scientifiques et annotations](scientific-exports.md) le décrit, avec la profondeur étalonnée, les
cartes de contribution par vue, le CSV d’alignement et les barres d’échelle et étiquettes de la section **Résultats
scientifiques et annotations** de l’onglet ; [Reliefs 3D et stéréo](3d-stereo.md) décrit la section **Modèle 3D et
stéréo**.

## Préréglages {#presets}

Un préréglage est un fichier TOML qui contient une partie des paramètres d’un projet, en quatre groupes :
**Développement RAW**, **Alignement**, **Empilement** et **Résultat**. Le menu **Préréglages** en applique un et
enregistre les paramètres du projet sous forme de préréglage.

- Les **Préréglages intégrés** vous lancent pour des sujets courants : **Macro d’insectes**, **Photo de produit**,
  **Paysage** et **Microscope**. L’info-bulle de chacun indique ce qu’il règle.
- **Appliquer un fichier de préréglage…** applique un préréglage que vous avez enregistré ou reçu. L’application
  demande quels groupes prendre, si bien que vous pouvez ne prendre que les paramètres de sortie d’un préréglage, par
  exemple.
- **Enregistrer comme préréglage…** enregistre les paramètres du projet. Par défaut, le fichier ne contient que ce que
  vous avez changé par rapport aux valeurs par défaut, pour qu’il se superpose à d’autres paramètres à l’application ;
  **Tous les paramètres, y compris ceux par défaut** les enregistre tous, pour un préréglage qui donne les mêmes
  paramètres quel que soit le projet.

Les préréglages se superposent : en appliquer un ne change que les paramètres qu’il contient. Un préréglage pour le
développement RAW de votre appareil et un autre pour votre format de sortie peuvent s’appliquer l’un après l’autre.
L’outil en ligne de commande prend un préréglage avec `--preset FILE`, ou un préréglage intégré sous la forme
`--preset builtin:insect-macro` (`product-shot`, `landscape`, `microscope`).

Un fichier de préréglage ressemble à ceci ; chaque clé est facultative :

```toml
[preset]
name = "Rail, 5x"
description = "Microscope objective on a rail: shift only, the pyramid with low grit."

[develop]
white_balance = "as-shot"

[align]
shift_x = true
shift_y = true
scale = false
rotation = false
framing = "common"

[stack.pyramid]
grit = 0.25

[output]
format = "tiff"
depth = "u16"
profile = "srgb"
```

Les [commandes du moteur](../reference/commands.md) (en anglais) `develop.set`, `align.set`, `stack.set` et
`export.set` prennent les mêmes clés, et `develop.get`, `align.get`, `stack.get` et `export.get` les affichent toutes
avec leurs valeurs actuelles.

## Préférences {#preferences}

**Fichier > Préférences…** (Ctrl+,) contient ce qui appartient à cet ordinateur plutôt qu’à un projet :

- **Mémoire** : la quantité de mémoire que l’empilement peut utiliser avant de reporter son travail sur le disque ; un
  quart de la mémoire installée est suggéré. [GPU, mémoire et cache](performance.md) l’explique.
- **Traitement** : le GPU quand il réussit son test, le CPU seulement, ou n’importe quel GPU (y compris logiciel, pour
  les tests) ; **Tester le GPU** relance son autotest, après une mise à jour du pilote par exemple.
- **Cache** : où vont les projets temporaires et le travail sur disque de l’empilement, la place que prend chacun,
  après combien de jours d’inutilisation un projet temporaire est proposé pour la corbeille et combien de disque les
  projets temporaires peuvent occuper avant que les moins récemment utilisés le soient (10 Gio par défaut, 0 pour
  aucune limite), combien de disque les vues déformées pour la retouche peuvent occuper dans le cache d’un projet
  (4 Gio par défaut ; au-delà, les moins récemment utilisées partent), et **Nettoyer**, qui retire ce que des piles
  plantées ont laissé derrière elles.
- **Enregistrement automatique** : enregistre le projet quelques minutes après la première modification non
  enregistrée (0 pour jamais).
- **Apparence** : le thème (sombre ou clair, aussi avec Ctrl+Maj+T) et la langue, aussi dans **Affichage > Langue
  (Language)**, qui change aussitôt. **Langue du système** suit la langue de votre système (dans le navigateur, celle du
  navigateur) quand FloraStack l’a, et l’anglais sinon. Outre l’anglais, il y a l’espagnol, le portugais du Brésil, le
  français, l’allemand et le japonais, chacun marqué « bêta » parce que personne qui parle la langue n’a encore relu la
  traduction. L’introduction et le guide de l’utilisateur de ce guide, et les fenêtres d’aide qu’ouvre « ? », existent
  aussi dans toutes ces langues (le menu des langues en haut de chaque page du guide permet d’en changer) ; le reste du
  guide, l’outil en ligne de commande et le détail des erreurs sont en anglais quelle que soit la langue.
  [Translating the app](../dev/translating.md) (en anglais) explique comment corriger une traduction ou en ajouter une.
- **Profil d’écran** : comment les couleurs de la visionneuse sont préparées pour votre moniteur. **Automatique**
  utilise le profil que votre système a pour l’écran où se trouve la fenêtre (les paramètres d’affichage de Windows,
  ColorSync sous macOS, ou un gestionnaire de couleurs comme colord sous Linux avec X11), et vérifie de nouveau quand
  vous déplacez la fenêtre sur un autre écran ; **sRGB** l’ignore ; et **Fichier de profil** utilise un fichier ICC que
  vous choisissez, comme celui qu’a produit votre logiciel d’étalonnage, sur tous les écrans. Un profil absent ou
  inutilisable se replie sur sRGB, et la boîte de dialogue dit pourquoi. Là où le système convertit lui-même les
  couleurs pour l’écran (la gestion automatique des couleurs de Windows, ou le HDR), la visionneuse envoie du sRGB et
  lui laisse la conversion, pour qu’elle n’ait jamais lieu deux fois. Seule la visionneuse est gérée en couleur de
  cette façon : les fichiers exportés ne sont pas concernés.

FloraStack n’envoie rien nulle part : ni télémétrie, ni statistiques d’utilisation, ni rapports de plantage, ni
recherche de mises à jour.
