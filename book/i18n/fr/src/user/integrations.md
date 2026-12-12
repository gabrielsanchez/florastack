<!-- source: 7332d71425e2 -->
# Intégration aux éditeurs photo {#photo-editor-integrations}

Le plugin Lightroom Classic et le script darktable rendent les photos sélectionnées avec leurs modifications, empilent
les TIFF rendus par la CLI et importent un résultat à côté des originaux. Les autres éditeurs peuvent passer des
fichiers à l’application de bureau ou utiliser la recette CLI ci-dessous. Un préréglage enregistré règle les
paramètres d’alignement et d’empilement ; le sélecteur de méthode de l’intégration choisit pyramide, carte de
profondeur, moyenne pondérée ou ondelettes.

## Compiler et installer {#build-and-install}

Compilez les deux exécutables et préparez les intégrations depuis la racine du dépôt :

```sh
cargo build -p florastack -p florastack-cli --release
python scripts/package_integrations.py
```

Le script d’empaquetage demande Python 3.11+ (bibliothèque standard seulement) et lit l’identité du produit dans
`branding.toml`. Il crée `target/integrations/`, qui contient `FloraStack.lrplugin/`, `darktable/` et l’entrée de
bureau. `--out FOLDER` choisit une autre destination. Copiez les paquets produits dans un endroit permanent avant de
les activer ; les dossiers sources seuls n’ont ni l’identité produite ni les modules de passerelle partagés. Les
chemins ci-dessous utilisent les noms actuels de `branding.toml`.

### Lightroom Classic (Windows et macOS) {#lightroom-classic-windows-and-macos}

Suivez les [instructions d’installation du plugin](https://github.com/gabrielsanchez/florastack/blob/main/packaging/lightroom/README.md)
(en anglais). Dans la boîte de dialogue Export, choisissez **Export To > FloraStack**, saisissez le chemin absolu de
`florastack-cli.exe` sous Windows ou de `florastack-cli` sous macOS, et choisissez un préréglage et une méthode. Les
applications graphiques peuvent avoir un `PATH` différent de celui de votre terminal : utilisez donc un chemin absolu
vers l’exécutable. Les préréglages acceptent `builtin:insect-macro`, `builtin:product-shot`, `builtin:landscape`,
`builtin:microscope` ou le nom absolu d’un fichier TOML. Enregistrez ces champs comme préréglage d’export Lightroom
pour les réutiliser.

Sélectionnez au moins deux photos dans l’ordre de mise au point. L’export utilise toujours des TIFF sRGB en pleine
taille, 16 bits, compressés en ZIP, inclut les métadonnées intégrées et désactive l’accentuation de sortie et les
filigranes. Le plugin attend chaque rendu avant d’empiler. Le TIFF terminé est ajouté au catalogue et empilé sous le
premier original. Les photos de plusieurs dossiers sont permises ; le premier original détermine le dossier du
résultat et la source des métadonnées. Lightroom dans le cloud ne prend pas en charge ces plugins Lua.

Le service utilise le [cycle de vie des fournisseurs d’export](https://developer.adobe.com/lightroom-classic/)
documenté par Adobe (en anglais). Il demande le SDK 6 ou plus récent ; la compatibilité réelle avec l’hôte demande
encore les vérifications manuelles ci-dessous. Des filtres d’export tiers supplémentaires peuvent modifier les pixels
et les métadonnées rendus ; désactivez-les pour une pile reproductible.

### darktable (versions de bureau avec Lua) {#darktable-lua-enabled-desktop-builds}

Copiez le contenu de `target/integrations/darktable/`, produit, dans le dossier `lua/` du dossier de configuration de
darktable. L’arborescence obtenue est :

```text
lua/
  florastack.lua
  florastack/
    Branding.lua
    Bridge.lua
```

Le dossier de configuration est normalement `~/.config/darktable` sous Linux, `~/.config/darktable` sous macOS, ou
`%LOCALAPPDATA%\darktable` sous Windows ; lancez avec `darktable -d lua` pour diagnostiquer le chargement, et utilisez
le dossier de configuration qu’indique votre installation s’il diffère. Ajoutez cette ligne à `luarc` dans ce dossier
de configuration, puis relancez darktable :

```lua
require "florastack"
```

Dans **Preferences > Lua options**, indiquez l’exécutable de la CLI, le préréglage et la méthode. Dans le panneau
d’export, choisissez **Stack with FloraStack** comme cible de stockage, **TIFF** comme format, un profil de sortie
constant (sRGB est un choix portable), et incluez EXIF, IPTC et XMP dans les options de métadonnées. Sélectionnez au
moins deux vues et exportez. Le script impose une sortie 16 bits et des dimensions illimitées avant le rendu. Seul le
TIFF est proposé. Il trie les chemins d’origine dans l’ordre lexical, puis les ID des images pour départager, et
numérote les TIFF préparés dans cet ordre, quel que soit l’ordre dans lequel les exports se terminent. Utilisez des
noms de fichiers complétés par des zéros qui suivent l’ordre de mise au point, et une même retouche/un même profil sur
toute la sélection. Il importe le résultat réussi et le groupe avec le premier original. En cas d’échec, il signale
une erreur dans darktable et laisse les éléments de diagnostic.

C’est un script original qui utilise l’[API de stockage](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.register_storage/),
les [paramètres TIFF](https://docs.darktable.org/lua/stable/lua.api.manual/types/dt_imageio_module_format_data_tiff/)
et l’[import dans la base de données](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.database/)
documentés (en anglais). Aucune implémentation de darktable ni aucun code de script Lua existant n’a été utilisé. Les
versions en bac à sable doivent pouvoir exécuter la CLI et lire/écrire dans les dossiers des photos sélectionnées.

## Fichiers, métadonnées et échecs {#files-metadata-and-failures}

Pour un original nommé `near.raw`, le résultat est `near-stacked.tif` à côté de lui. Une nouvelle exécution choisit
`near-stacked-2.tif`, et ainsi de suite. Les résultats, fichiers annexes et dossiers d’entrée existants sont
préservés. Le dossier voisin `near-stacked-inputs/` contient les TIFF rendus numérotés, `cli.log` (la sortie
d’erreur) et `result.json` (la sortie standard, avec le chemin du projet enregistré par la CLI). Seuls les TIFF
préparés par cette exécution sont passés à la CLI : des résultats existants et des photos sans rapport ne peuvent donc
pas devenir des vues d’entrée supplémentaires. Un échec de la CLI, un export incomplet ou un résultat manquant
empêchent l’import ; un échec de l’import laisse le TIFF terminé disponible pour un import manuel. Les originaux ne
sont jamais modifiés.

Le moteur copie les EXIF/IPTC/XMP intégrés de la première entrée et ajoute ses métadonnées de logiciel et de nombre de
vues. Les champs propres au catalogue doivent d’abord être inclus par l’export TIFF de l’éditeur. La CLI écrit un
TIFF 16 bits avec son profil de sortie par défaut et un fichier annexe de reproductibilité `.tif.json`. La commande
`stack` de la CLI utilise les réglages de traitement du préréglage choisi ; sa profondeur de sortie explicite et sa
spécification d’export TIFF par défaut l’emportent sur le groupe `[output]` du préréglage.

Gardez le dossier `-inputs/` tant que vous avez besoin de rouvrir le projet enregistré ou de lancer
`florastack-cli reproduce` : ces enregistrements renvoient aux vues rendues. Quand vous n’avez plus besoin que du TIFF
terminé, vous pouvez supprimer vous-même son dossier d’entrées. Les exécutions échouées ou annulées peuvent garder un
dossier d’entrées partiel. Ne supprimez pas les entrées pendant que la CLI tourne. Lightroom libère ses propres rendus
temporaires après l’export ; darktable gère ses exports temporaires séparément de nos copies conservées. Sous
Windows, le script darktable garde aussi `stack.cmd` dans ce dossier, pour contourner la
[restriction documentée sur les arguments multiples entre guillemets](https://docs.darktable.org/lua/stable/lua.scripts.api.manual/dtutils.system/windows_command/)
(en anglais) de son API de processus sans bibliothèque Lua supplémentaire.

Les éditeurs restent réactifs pendant que leurs API de processus documentées attendent la CLI. Leurs boutons Annuler
ne peuvent pas terminer un processus enfant déjà lancé : attendez qu’il se termine. Lightroom vérifie l’annulation
avant d’appeler la CLI et de nouveau avant l’import ; darktable refuse les ensembles d’export incomplets. Utilisez
l’application autonome quand vous avez besoin d’annuler de façon interactive pendant l’empilement.

Tous les arguments du shell sont entre guillemets. Les chemins POSIX peuvent contenir des espaces, des guillemets, des
signes dollar et de la ponctuation du shell. Sous Windows, les arguments contenant `%`, `!`, `"` ou `^` sont rejetés
parce que `cmd.exe` peut les réinterpréter ; utilisez un autre chemin ou la CLI directement. Les NUL et les sauts de
ligne sont refusés sur toutes les plateformes.

## digiKam et l’« Ouvrir avec » générique {#digikam-and-generic-open-with}

Sous Linux, mettez l’exécutable de bureau dans le `PATH` et installez l’entrée produite :

```sh
mkdir -p ~/.local/share/applications
cp target/integrations/io.github.gabrielsanchez.FloraStack.desktop ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

Sélectionnez plusieurs fichiers dans digiKam ou un gestionnaire de fichiers et utilisez **Ouvrir avec > Open with
FloraStack**. L’entrée utilise `%F`, qui passe tous les fichiers locaux à un seul processus de bureau. L’application
les charge dans un même projet temporaire ; alignez, empilez et exportez dans l’application. Sous Windows/macOS,
choisissez l’exécutable/l’application de bureau avec l’action Ouvrir avec de l’éditeur, ou passez les fichiers
sélectionnés sur sa ligne de commande. La disponibilité et le comportement avec une sélection multiple dépendent de
l’éditeur. Ouvrir avec passe les fichiers existants ; pour inclure des réglages de l’éditeur non encore écrits,
exportez d’abord des copies TIFF.

Pour un empilement sans surveillance, exportez une sélection vers un dossier neuf de TIFF 16 bits en pleine taille,
avec un profil ICC commun et des métadonnées intégrées. Utilisez des noms de fichiers dans l’ordre de mise au point.
Placez le résultat hors de ce dossier pour que les futures entrées restent sans ambiguïté :

```sh
florastack-cli stack "/photos/bee-rendered" --preset builtin:insect-macro --method pyramid --depth 16 --out "/photos/bee-stacked.tif"
```

Ou passez des fichiers explicites dans l’ordre de mise au point :

```sh
florastack-cli stack "/photos/near.tif" "/photos/far.tif" --preset "/presets/macro.toml" --method depthmap --depth 16 --out "/photos/stack.tif"
```

Vérifiez le code de sortie 0 et l’existence du résultat avant de le réimporter dans l’éditeur. Les résultats
existants sont refusés. Dans PowerShell, appelez un exécutable absolu avec
`& 'C:\Program Files\FloraStack\florastack-cli.exe' stack ...`. L’entrée de bureau ouvre un projet pour un travail
interactif ; ces recettes produisent le TIFF terminé.

## LightCraft {#lightcraft}

LightCraft documente **Settings > General > External Editing** et **Photo > Edit In > Edit in Other Editor** dans ses
[notes de version](https://github.com/storytold/lightcraft/blob/main/docs/whats-new.md) (en anglais). Choisissez-y
TIFF/16 bits pour confier des copies développées une à une à un autre éditeur. Ce déroulement photo par photo ne
permet ni de passer une sélection de plusieurs vues ni d’importer automatiquement un résultat de pile au nom
différent. Pour une pile de mise au point entière, exportez la sélection en TIFF numérotés et utilisez Ouvrir avec ou
la recette CLI ci-dessus, puis importez le résultat dans LightCraft.

Pour l’automatisation, LightCraft fournit un [serveur MCP](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md)
(en anglais). Lancez `lightcraft-cli mcp /photos/shoot` pour une session sans interface, ou lancez l’application de
bureau avec `lightcraft --control 7980` et reliez-la avec `lightcraft-cli mcp --connect 127.0.0.1:7980`. Consultez
l’aide de la version installée pour les options du canal de contrôle. N’ayez qu’un seul propriétaire de la
bibliothèque à la fois ; reliez-vous à l’application ouverte quand c’est déjà elle qui possède la bibliothèque.

Un client MCP capable d’exécuter des processus locaux peut orchestrer l’aller-retour :

1. Utilisez `query_photos` de LightCraft pour identifier les vues, ordonnez leurs ID selon la mise au point et
   exportez chacune par `export`, par exemple
   `{"id": 42, "path": "/photos/bee-rendered/000001.tif", "format": "tiff", "bitDepth": 16, "colorSpace": "srgb"}`.
   Exportez chaque vue en pleine taille dans un dossier neuf et attendez chaque résultat.
2. Lancez la recette CLI de FloraStack avec ce dossier et le préréglage choisi ; attendez le code de sortie 0. Le
   serveur MCP de LightCraft fournit des commandes de photos ; l’orchestrateur se charge de l’appel local à la CLI.
3. Appelez `import` de LightCraft avec `{"paths": ["/photos/bee-stacked.tif"]}`. Relisez les métadonnées et groupez
   le résultat avec ses originaux dans LightCraft.

La recette MCP utilise les paramètres d’aide actuellement documentés par LightCraft. Découvrez les outils et l’aide
des commandes sur la version installée avant de l’automatiser. Notre propre [serveur MCP](automation.md) est aussi
disponible pour les clients qui préfèrent les commandes du moteur au lancement de `stack`.

Les vérifications automatiques des intégrations, et ce qu’il faut vérifier à la main dans chaque éditeur avant de les
considérer comme testées, se trouvent dans [Manual release checks](../dev/manual-checks.md#photo-editor-integrations)
(en anglais).
