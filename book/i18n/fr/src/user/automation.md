<!-- source: 3bdf8077d354 -->
# Automatisation {#automation}

Tout le traitement et toutes les modifications du projet passent par le registre des commandes du moteur.
`florastack-cli commands` affiche les noms des commandes, leur aide, leurs exemples, leurs schémas d’entrée et leurs
schémas de résultat. Les mêmes commandes fonctionnent dans MCP, le canal de contrôle et Python.

## MCP par stdio {#mcp-over-stdio}

Compilez avec `cargo build -p florastack-cli --release`. Configurez un client MCP pour lancer :

```json
{"mcpServers":{"florastack":{"command":"/absolute/path/to/florastack-cli","args":["mcp"]}}}
```

Sous Windows, l’exécutable a l’extension `.exe`. Le serveur utilise le [SDK MCP officiel pour Rust](https://github.com/modelcontextprotocol/rust-sdk).
Sa sortie standard ne contient que des messages MCP. Chaque commande du registre est un outil avec son nom d’origine,
son schéma de paramètres, son schéma de résultat et son aide. Par exemple, appelez `project.new` avec `{}`,
`project.addFrames` avec `{"paths":["/photos"]}`, `align.run` avec `{}`, puis `stack.pyramid` avec `{}`. Les appels
d’outils attendent les tâches et renvoient leur résultat final en contenu structuré et en texte JSON. Les erreurs du
moteur sont des résultats d’outil avec `isError: true`, codes d’erreur stables compris. Une annulation MCP demande à
la tâche du moteur de s’arrêter à son prochain point de contrôle. La progression de la tâche est envoyée quand le
client fournit un jeton de progression.

`florastack://project` est une ressource JSON avec le projet en cours, son chemin, l’indicateur de modifications non
enregistrées et les tâches. Les résultats qui ont des aperçus en cache ajoutent `florastack://outputs/<id>/thumbnail`,
qui contient un JPEG en base64. Les URI ne se résolvent qu’à l’intérieur du projet en cours ; des fichiers quelconques
ne peuvent pas être lus comme ressources. Relisez la ressource du projet après une commande pour l’actualiser.

Par défaut, MCP possède un moteur sans interface isolé. `--device cpu` avant `mcp` choisit le traitement sur le CPU.
Les projets sans nom sont gardés dans la racine des projets temporaires de la CLI ; enregistrez-en un avec
`project.saveAs` pour le garder ailleurs.

## Niveaux d’accès {#access-levels}

Un serveur MCP et un canal de contrôle donnent à leurs clients l’un de trois niveaux d’accès, selon ce que chaque
commande déclare pouvoir modifier (la colonne *Changes* de la [référence des commandes](../reference/commands.md), en
anglais) :

| Niveau | Les clients peuvent lancer |
|---|---|
| `read` | Les requêtes seulement : rien ne change, ni dans le projet ni en dehors. |
| `project` | Aussi les commandes qui modifient le projet ouvert ou la session (ajouter des vues, aligner, empiler, retoucher, enregistrer), et qui écrivent dans le dossier propre au projet. |
| `full` | Toutes les commandes, y compris celles qui écrivent des fichiers hors du dossier du projet : exports, préréglages, nouveaux projets, dossier surveillé, corbeille. Par défaut. |

`florastack-cli mcp --access project` et `florastack --control --control-access project` fixent le niveau. Un client
ne se voit proposer que les outils de son niveau (`commands.list` omet les autres), et une commande au-delà est
refusée avec le code d’erreur `forbidden` avant de s’exécuter. Parmi les requêtes propres à l’application de bureau,
`ui.screenshot` exige `full`, et `ui.close` avec `discardChanges` exige `project`. Un serveur MCP relié à une
application de bureau est soumis aux deux niveaux, le sien et celui de l’application.

Les niveaux portent sur ce qui change, pas sur ce qui est lu : à tous les niveaux, un client peut lire l’état du
projet et faire lire des fichiers qu’il nomme (`project.findStacks`, `preset.read`), et au niveau `project` il peut
ouvrir n’importe quel dossier de projet et ajouter n’importe quel fichier image comme vue. Le niveau est le choix de
l’hôte, fait à son démarrage ; un client ne peut pas l’élever.

## Pilotage de l’application et passerelle {#desktop-control-and-bridging}

Générez un fichier de jeton avec Python (ou un générateur aléatoire cryptographique équivalent) :

```sh
python -c "import os,secrets; f=open(os.open('control-token',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w'); f.write(secrets.token_hex(32)); f.close()"
florastack --control --control-token-file control-token
```

Gardez ce fichier privé. Sous Windows, utilisez un dossier/une ACL réservés à l’utilisateur. L’application affiche
`control: 127.0.0.1:PORT` sur la sortie d’erreur, sans le jeton. `--control-port PORT` choisit un port fixe ; zéro
choisit un port disponible. L’application Windows empaquetée est un programme graphique sans console : dans un
terminal, cette ligne n’apparaît donc que si la sortie d’erreur est redirigée
(`florastack.exe --control ... 2> control.txt`, ou un tube, comme la lit `scripts/readme_screenshots.py`) ; ou fixez
le port avec `--control-port`. Le contrôle est désactivé sauf si `--control` est fourni. Il se lie toujours au
loopback IPv4 ; les clients n’acceptent que des adresses de loopback numériques. Il n’y a pas de serveur HTTP.
L’authentification est exigée à chaque requête, avant qu’elle n’atteigne le thread de l’interface. Le jeton donne les
mêmes capacités sur les fichiers locaux, les projets et les périphériques que les commandes du moteur, dans le niveau
d’accès avec lequel l’application a été lancée (`--control-access`, plus haut).

Pour relier MCP à cette application, lancez :

```sh
florastack-cli mcp --connect 127.0.0.1:PORT --token-file control-token
```

Les outils, les ressources et les tâches utilisent alors le moteur et l’historique d’annulation de l’application.
L’application reste réactive pendant les tâches.

Le protocole de contrôle est une ligne JSON en UTF-8 et une réponse par connexion TCP, terminée par LF. Par exemple :

```json
{"id":1,"token":"<file contents>","method":"command.dispatch","params":{"command":"project.info","params":{}}}
```

La réponse est `{"id":1,"result":...}` ou `{"id":1,"error":{"code":"...","message":"..."}}`.
`command.dispatch` renvoie `{"result":...}` immédiatement ou `{"job":ID}` pour une tâche. Interrogez `job.get` avec
`{"job":ID}` ; lisez son `state`, son `progress`, son `result` et son `error`. Annulez par `command.dispatch` avec la
commande `job.cancel`.

| Méthode | Paramètres / résultat |
|---|---|
| `commands.list` | `{}` → définitions du registre |
| `command.dispatch` | `{"command":"align.run","params":{}}` → résultat ou tâche |
| `job.get` | `{"job":ID}` → état actuel de la tâche |
| `resources.list` / `resources.read` | `{}` / `{"uri":"florastack://project"}` → ressources/contenus au format MCP |
| `ui.state` | `{}` → onglet, zoom, disponibilité de la visionneuse, nombres de vues/résultats |
| `ui.setView` | `tab` facultatif (`stack`, `retouch`, `adjust`, `export`, `batch`, `capture`), ID de `frame` ou d’`output`, et `zoom` |
| `ui.screenshot` | `{"path":"/absolute/path/ui.png","overwrite":false}` → chemin, largeur, hauteur une fois le PNG terminé |
| `ui.close` | `{"discardChanges":false}` ; les projets modifiés exigent d’enregistrer ou d’abandonner explicitement |

Les requêtes et les réponses sont limitées à 24 Mio ; les miniatures à 4 Mio. Une connexion a une échéance de 30
secondes, avec au plus 16 clients connectés/requêtes en file. Les commandes longues renvoient des ID de tâche pour ne
pas consommer l’échéance. Il n’y a aucune nouvelle tentative automatique des modifications. Traitez un délai dépassé
du transport pendant une modification comme une issue incertaine, et examinez l’état du projet/de la tâche avant de
décider de réessayer.

## Captures d’écran hors écran {#offscreen-screenshots}

`florastack --headless --control --control-token-file control-token` fait tourner la même interface dans une texture
wgpu, sans ouvrir de fenêtre ni avoir besoin d’un serveur d’affichage. `--width 1200 --height 720` fixe ses
dimensions (jusqu’à 4096 par côté). Un adaptateur matériel ou logiciel est nécessaire ; WARP de Windows et lavapipe de
Mesa fonctionnent. `ui.screenshot` utilise cette texture rendue, visionneuse d’images sur le GPU comprise. Dans une
application avec fenêtre, il capture la zone rendue. Attendez `ui.state.ready` après avoir choisi une image avant de
demander sa capture. L’interface hors écran est en anglais, sauf si `--language` donne l’étiquette d’une autre langue
(`--language es`). `--temporary-projects FOLDER` isole les projets sans nom du dossier de données normal de
l’application ; le script de captures d’écran l’utilise.

Les captures d’écran du README et de ce guide sont faites par un script, par le canal de contrôle, qui charge, aligne
et empile les vues et capture chaque onglet :

```sh
cargo build -p florastack
python scripts/readme_screenshots.py --frames photos/*.JPG --name Bee
# Without --frames: an original synthetic flower, generated with NumPy
python scripts/readme_screenshots.py
```

Le projet et le jeton se trouvent dans un dossier temporaire ; seules les captures sont écrites, dans
`book/src/images/`, en fichiers WebP (par Pillow) ou PNG avec `--format png`. [Writing the documentation](../dev/docs.md)
(en anglais) dit quand les refaire.

## Chaînes de traitement de recherche en Python {#python-research-pipelines}

La crate séparée `python/florastack` utilise [PyO3](https://pyo3.rs/) et [maturin](https://www.maturin.rs/). Pour
compiler depuis les sources, installez Python 3.9+ avec sa bibliothèque de développement et la chaîne d’outils Rust
figée, puis :

```sh
python -m venv .venv
# Activate .venv (on Windows: .venv\Scripts\activate; on Unix: source .venv/bin/activate)
python -m pip install 'maturin>=1.12,<2' numpy pytest
python -m maturin develop --manifest-path python/florastack/Cargo.toml --locked
python -m pytest python/florastack/tests
```

```python
import florastack

with florastack.Project() as project:
    project.load_frames(["near.tif", "middle.tif", "far.tif"])
    project.align(rotation=False)
    image = project.stack("pyramid")  # also "average", "depth-map" or "wavelet"
    print(image.shape, image.dtype)   # (height, width, channels), float32
    settings = project.run("stack.get")
# image remains valid here and can be passed to NumPy/SciPy routines.
```

Les tableaux possèdent leurs données, sont contigus au sens C et conservent la pleine précision, l’encodage linéaire
et les primaires du résultat (RGB, ou RGBA pour le cadrage large avec des pixels non couverts). Aucune courbe
d’affichage, quantification ou conversion de couleur n’est appliquée. `project.output(ID)` lit un résultat empilé
existant. Le rendu des retouches et des annotations passe par les commandes d’export. Le traitement se fait par défaut
sur le CPU ; `project.run("compute.set", {"device":"gpu"})` demande explicitement le GPU. Le travail natif libère le
GIL, et Ctrl+C annule une tâche en cours. Les échecs du moteur lèvent `RuntimeError` ; un JSON mal formé et des
arguments Python invalides lèvent des exceptions Python. Utilisez `with` ou `close()` pour libérer les verrous du
projet. `load_frames` renvoie les ID `added` du registre et les fichiers/raisons `skipped` ; consultez `skipped` pour
les entrées illisibles ou en double.

`cargo xtask python` compile et teste dans `target/python-tests`, et fait partie de `cargo xtask ci` et de la CI sur
les trois plateformes. `PYO3_PYTHON` choisit un interpréteur précis pour les compilations Rust et la création de
l’environnement de test. Les versions publiées portent un wheel par plateforme ([Installer
FloraStack](install.md#python)), et `cargo xtask dist --formats wheel` en construit un.
