<!-- source: f07d17e60651 -->
# Installer FloraStack {#installing-florastack}

Chaque version de la [page des Releases](https://github.com/gabrielsanchez/florastack/releases) contient des paquets
pour Windows, macOS et Linux, l’outil en ligne de commande seul et un paquet Python. Chacun figure dans le
`SHA256SUMS.txt` de la version : `sha256sum --check SHA256SUMS.txt --ignore-missing` dans le dossier de téléchargement
vérifie ceux que vous avez pris (`Get-FileHash <file>` dans PowerShell affiche l’empreinte d’un fichier pour la
comparer à l’œil).

Aucun GPU n’est nécessaire : FloraStack empile sur la carte graphique quand elle réussit un autotest, et sur le CPU
sinon. Des piles de centaines de vues de 24 mégapixels passent sur une machine avec 8 Go de mémoire, puisque
l’empilement ne garde qu’une vue en mémoire à la fois et reporte son travail sur le disque au-delà d’un
[budget mémoire](performance.md).

## Windows {#windows}

Windows 10 et 11, sur x64 ou Arm (`windows-x64` ou `windows-arm64` dans les noms de fichiers).

- **Le programme d’installation**, `FloraStack-<version>-windows-x64.msi`, place l’application de bureau et l’outil
  en ligne de commande dans `C:\Program Files\FloraStack`, ajoute FloraStack au menu Démarrer et, si vous laissez
  cette option cochée, le dossier au `PATH`, pour que `florastack-cli` fonctionne dans n’importe quel terminal.
  Installer une version plus récente remplace l’ancienne ; **Paramètres > Applications** la désinstalle.
- **Le .zip portable** contient les mêmes fichiers. Décompressez-le n’importe où et lancez `florastack.exe` ; rien
  n’est installé.

Les paquets ne sont pas encore signés, si bien que Windows SmartScreen peut avertir que l’éditeur est inconnu :
choisissez **Informations complémentaires > Exécuter quand même**.

L’application de bureau est un programme fenêtré. Lancée depuis un terminal, elle rend la main aussitôt et n’affiche
rien, sauf si sa sortie est redirigée (`florastack.exe --version | more`) ; l’outil en ligne de commande,
`florastack-cli.exe`, est celui des terminaux et des scripts.

## macOS {#macos}

macOS 11 ou ultérieur, sur Apple silicon comme sur Intel : `FloraStack-<version>-macos-universal.dmg` contient une
seule application pour les deux. Ouvrez le .dmg et faites glisser FloraStack dans Applications. L’outil en ligne de
commande est dans l’application : `/Applications/FloraStack.app/Contents/MacOS/florastack-cli`, que vous pouvez lier
dans votre `PATH` :

```sh
sudo ln -s /Applications/FloraStack.app/Contents/MacOS/florastack-cli /usr/local/bin/florastack-cli
```

Une version dont l’application a été signée avec un Developer ID et notariée s’ouvre comme n’importe quelle autre
application. Une compilation sans cette signature s’ouvre la première fois par clic droit (ou Contrôle-clic)
**> Ouvrir**, ou par **Réglages Système > Confidentialité et sécurité > Ouvrir quand même**.

L’application inclut libgphoto2 pour le [pilotage de l’appareil photo](capture.md).

## Linux {#linux}

x86_64 et aarch64, sur les distributions avec glibc 2.35 ou plus récente (Ubuntu 22.04, Debian 12, Fedora 36 et
ultérieures). Choisissez le format que préfère votre système :

| Paquet | Installation | Remarques |
|---|---|---|
| `.deb` | `sudo apt install ./florastack_<version>_amd64.deb` | Debian, Ubuntu et leurs dérivées ; apporte libgphoto2 pour le pilotage de l’appareil |
| `.rpm` | `sudo dnf install ./florastack-<version>-1.x86_64.rpm` | Fedora, openSUSE et d’autres ; apporte libgphoto2 |
| `.flatpak` | `flatpak install --user FloraStack-<version>-linux-x86_64.flatpak` | Toute distribution avec Flatpak ; embarque sa propre libgphoto2 ; tourne sur le runtime freedesktop.org de Flathub |
| `.AppImage` | `chmod +x FloraStack-<version>-linux-x86_64.AppImage`, puis lancez-le | Un seul fichier, rien d’installé ; utilise la libgphoto2 du système s’il y en a une |
| `.tar.gz` | Décompressez, puis lancez `bin/florastack` | Les binaires avec l’entrée de bureau et les icônes, à installer à la main |

Le Flatpak peut lire et écrire dans votre dossier personnel, utiliser le GPU et les périphériques USB, et rien
d’autre : pas de réseau. Pour qu’un appareil photo soit utilisable, l’hôte a besoin des règles de périphériques de
libgphoto2, qu’installe le paquet `libgphoto2` de votre distribution.

Sur un bureau Wayland, l’application passe par XWayland quand un serveur X est disponible, car déposer des fichiers
sur une fenêtre Wayland native ne fonctionne pas encore ; définissez `FLORASTACK_WAYLAND=1` pour utiliser Wayland
lui-même.

## L’outil en ligne de commande seul {#the-command-line-tool-alone}

`florastack-cli-<version>-<platform>.zip` (Windows) ou `.tar.gz` (macOS, Linux) contient l’outil en ligne de commande
et les fichiers de licence, pour les serveurs et les scripts. [L’outil en ligne de commande](../reference/cli.md)
(en anglais) le décrit.

## Python {#python}

Le paquet Python demande Python 3.9 ou plus récent ; un seul wheel par plateforme sert toutes les versions :

```sh
python -m pip install florastack-<version>-cp39-abi3-<platform>.whl
python -c "import florastack"
```

[Automatisation, MCP et Python](automation.md) montre comment l’utiliser.

## Compiler depuis les sources {#building-from-source}

Installez [rustup](https://rustup.rs) et, sous Windows, les outils de compilation Visual Studio C++
(« Développement Desktop en C++ »). Dans un clone du dépôt :

```sh
cargo run -p florastack --release        # the desktop app
cargo run -p florastack-cli --release -- --help
```

La chaîne d’outils est fixée dans `rust-toolchain.toml`, et rustup l’installe à la première compilation, qui
télécharge aussi les crates d’image de LightCraft qu’utilise FloraStack. Sous Linux et macOS, `--features gphoto`
ajoute le pilotage intégré de l’appareil photo, avec libgphoto2 installée par votre gestionnaire de paquets
(`sudo apt install libgphoto2-6`, `brew install libgphoto2`). [Packaging and releasing](../dev/packaging.md)
(en anglais) décrit comment sont construits les paquets ci-dessus.
