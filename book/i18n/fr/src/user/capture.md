<!-- source: 9eed1000f77e -->
# Capture {#capture}

La voie principale de l’onglet Capture, sur toutes les plateformes, est un dossier surveillé. Choisissez un dossier d’entrée, un dossier de résultats distinct et un préréglage (`builtin:insect-macro`, par exemple), puis **Surveiller le dossier et empiler**. Le chemin d’un fichier de préréglage peut être collé dans le champ du préréglage. Les photos dont l’écriture est terminée sont décodées, alignées et empilées dans un aperçu continu. Le projet final, le résultat, l’aperçu et le CSV sont enregistrés une fois la capture devenue silencieuse. La commande de surveillance autonome traite une pile et se termine ; réglez son délai d’inactivité plus long que l’intervalle entre deux photos, pose et transfert compris.

Beaucoup d’appareils récents proposent le bracketing de mise au point intégré. Réglez sur l’appareil la plage de mise au point, le nombre d’images et l’incrément, et utilisez son logiciel de prise de vue connectée pris en charge pour transférer chaque original vers le dossier surveillé. Un appareil qui ne fait le bracketing que vers sa carte peut aussi servir : copiez le bracketing terminé dans le dossier, ou ouvrez-le directement dans l’onglet Empiler. Le calculateur ci-dessous ne peut pas traduire un espacement physique en l’incrément de mise au point arbitraire d’un fabricant.

Sous Windows, configurez l’application de prise de vue connectée du fabricant de l’appareil pour enregistrer dans le dossier surveillé : [Canon EOS Utility](https://www.usa.canon.com/support/eos-utilities), [Nikon NX Tether](https://downloadcenter.nikonimglib.com/en/products/578/NX_Tether.html), [Sony Imaging Edge Desktop Remote](https://support.d-imaging.sony.co.jp/app/imagingedge/en/instruction/4_5_remote.php) ou [Fujifilm X Acquire](https://fujifilm-x.com/global/products/software/x-acquire/). La disponibilité de la prise de vue connectée et du transfert automatique dépend du modèle, de la connexion, du micrologiciel et de l’application. Consultez la liste de compatibilité du fabricant. Le pilotage intégré de l’appareil utilise libgphoto2 sous Linux/macOS ; Windows utilise cette voie du dossier surveillé et a les mêmes commandes de rail série.

## Prise de vue connectée sous Windows, pas à pas {#tethered-capture-on-windows-step-by-step}

Les versions Windows n’ont pas de pilotage intégré de l’appareil : l’application de prise de vue connectée du fabricant
prend les photos et les enregistre, et FloraStack les empile à mesure qu’elles arrivent. Les mêmes étapes fonctionnent
sous macOS et Linux avec n’importe quelle application de prise de vue connectée.

1. **Créez deux dossiers vides**, par exemple `C:\Capture\Bee` pour les photos et `C:\Capture\Bee-results` pour ce que
   produit FloraStack. Gardez le dossier de résultats en dehors du dossier des photos.
2. **Configurez l’application de prise de vue connectée** (EOS Utility, NX Tether, Imaging Edge Desktop, X Acquire ou
   une autre) pour enregistrer chaque photo dans `C:\Capture\Bee`, avec un fichier par photo et son nom définitif. RAW
   ou JPEG conviennent ; le RAW est l’idéal.
3. **Réglez l’appareil** comme pour n’importe quelle pile (voir [Photographier pour l’empilement de mise au
   point](shooting.md)) : exposition manuelle, balance des blancs fixe, autofocus désactivé. Utilisez son bracketing de
   mise au point s’il en a un, ou un rail.
4. **Lancez la surveillance.** Dans l’onglet **Capture** de FloraStack, choisissez `C:\Capture\Bee` comme dossier
   surveillé, `C:\Capture\Bee-results` comme dossier de résultats et un préréglage (**Macro d’insectes**, par exemple),
   puis cliquez sur **Surveiller le dossier et empiler**.
5. **Photographiez.** Chaque photo apparaît dans une pile continue dans la visionneuse peu après son arrivée, et
   l’onglet Capture compte les vues empilées jusque-là.
6. **Arrêtez de photographier.** Une fois qu’aucune nouvelle photo n’est arrivée pendant le délai d’inactivité,
   FloraStack aligne de nouveau toute la pile, l’empile en pleine qualité et enregistre le projet, le TIFF empilé et
   un récapitulatif dans le dossier de résultats. Ouvrez le projet depuis ce dossier pour le retoucher ou l’exporter
   autrement.

Si l’appareil ne fait le bracketing que vers sa carte, copiez plutôt le bracketing terminé dans le dossier surveillé,
ou déposez-le sur l’onglet Empiler. Avec un rail série, l’onglet Capture peut aussi déplacer le rail entre les photos
et attendre chacune ([Rails série](#serial-rails), plus bas).

## Le surveillant autonome {#the-standalone-watcher}

Pour un surveillant autonome, la CLI fournit :

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Utilisez un dossier de résultats neuf. Les fichiers doivent garder leur taille et leur date de modification pendant l’intervalle de stabilisation (une seconde par défaut), se décoder sans erreur et rester inchangés pendant la lecture. Utilisez un nom de fichier définitif par photo. Les fichiers écrits à moitié sont réessayés ; remplacer un fichier déjà ingéré arrête l’exécution. Ne placez pas les résultats dans l’entrée. Le TIFF continu s’affiche dans la visionneuse et est exposé par les événements de la tâche avec le nombre de vues ingérées. La barre du haut montre la progression et l’annulation.

## Pilotage de l’appareil sous Linux et macOS {#camera-control-on-linux-and-macos}

La version par défaut n’a pas de pilotage intégré de l’appareil. Activez la fonctionnalité optionnelle sous Linux ou macOS :

```sh
cargo build -p florastack --features gphoto
cargo build -p florastack-cli --features gphoto
```

Les versions Windows doivent omettre `gphoto` ; l’y activer donne une erreur de compilation explicite. Le module FFI optionnel est exclu des versions Windows et des versions par défaut. Il n’y a ni liaison statique, ni crate Rust LGPL, ni dépendance aux en-têtes de libgphoto2 à la compilation. Installez une bibliothèque partagée libgphoto2 récente avec le gestionnaire de paquets du système (`sudo apt install libgphoto2-6` sous Debian/Ubuntu, `brew install libgphoto2` sous macOS). Fermez les importateurs de photos et les applications de prise de vue connectée concurrents, branchez exactement un appareil pris en charge, puis **Connecter l’appareil**. La découverte est aussi possible par `capture.camera` avec `action=discover` ; les connexions ambiguës sont refusées.

La bibliothèque est sous LGPL-2.1. FloraStack charge `libgphoto2.so.6` sous Linux ou `libgphoto2.6.dylib` sous macOS à l’exécution : sous macOS, d’abord la copie à l’intérieur du paquet de l’application, puis les chemins absolus habituels de Homebrew. Les paquets de version ([guide d’empaquetage](../dev/packaging.md#camera-control-and-libgphoto2), en anglais) la transportent dans l’application macOS et le Flatpak, sous forme de bibliothèques partagées distinctes construites à partir de sources figées que joint chaque version ; le .deb et le .rpm dépendent du paquet de la distribution, et l’archive tar, l’AppImage et les archives de la CLI utilisent celle qui est installée. Les paquets Windows ne l’incluent jamais. Pour utiliser une autre compilation compatible, définissez `FLORASTACK_GPHOTO_LIBRARY` avec le chemin **absolu** de sa bibliothèque partagée avant de lancer l’application (et `CAMLIBS` et `IOLIBS` avec les dossiers de ses pilotes, s’ils ne sont pas là où elle a été compilée pour les trouver). Ses pilotes, l’accès USB et les bibliothèques qui l’accompagnent restent de la responsabilité de la bibliothèque installée. Des bibliothèques, symboles ou permissions manquants, ou des opérations non prises en charge, produisent des erreurs. [API publique](https://gphoto.sourceforge.io/doc/api/) et [prise en charge des appareils et commandes de mise au point](https://gphoto.sourceforge.io/doc/remote/) (en anglais).

**Actualiser la visée en direct** récupère une image fixe de la visée en direct ; actualisez de nouveau après la mise au point. Avec un `manualfocusdrive` pris en charge, déplacez-vous par impulsions unitaires proche/lointain et marquez les deux extrémités à partir de cette vue. Désactivez l’autofocus continu, évitez l’autofocus déclenché par l’obturateur, et ne touchez ni à la bague de mise au point ni aux réglages de mise au point de l’appareil. Les repères comptent des commandes relatives du moteur au sein de la connexion ; ce ne sont pas des positions mesurées de l’objectif et ils ne peuvent corriger ni le jeu, ni le glissement, ni un mouvement optique irrégulier. Les reconnexions, les erreurs de mise au point et **Réinitialiser les repères de l’objectif** invalident les deux repères. Réinitialisez-les après tout mouvement incertain. Les capacités d’appareil/pilote non prises en charge produisent une erreur au lieu de faire comme si un déplacement avait réussi.

Sélectionnez **Bracketing entre les repères de l’objectif** et la capture par l’appareil intégrée. Le nombre de photos inclut les deux extrémités : 21 photos signifient 20 intervalles. Les positions sont des impulsions entières du moteur réparties sur l’intervalle repéré ; il faut au moins une impulsion par intervalle. La séquence revient au repère proche, puis avance vers le lointain. Testez la plage et le chevauchement sur l’objectif réel avant un long bracketing.

Les téléchargements gardent leur format encodé d’origine et n’apparaissent sous des noms uniques `capture-00000-<random>.<extension>` qu’une fois le fichier temporaire `.part` vidé sur le disque et publié sans remplacer un fichier existant. Le surveillant traite ces fichiers exactement comme des photos de prise de vue connectée. La capture pilotée signale explicitement sa fin, si bien que l’inactivité pendant les poses longues ne peut pas la terminer. L’annulation arrête les opérations futures, attend le retour d’un appel bloquant en cours à l’appareil et préserve tout original terminé ; elle ne peut pas interrompre chaque transaction USB ou pose de tous les appareils. Une séquence en échec garde les originaux mais ne publie pas de pile finale partielle. Les originaux sont des effets externes incrémentaux et ne sont pas des modifications du projet annulables.

## Rails série {#serial-rails}

Réglez le périphérique série (`COM3`, `/dev/ttyACM0`, etc.), le débit, le dialecte du micrologiciel, l’étalonnage et la limite de course sûre. Les paramètres de ligne sont 8N1 sans contrôle de flux. Établissez un zéro physique sûr **avant de vous connecter**. La limite de course est le déplacement absolu permis dans chaque sens à partir de ce zéro, ni un retour automatique à l’origine ni une butée matérielle. Il n’y a pas de retour automatique à l’origine ; utilisez la procédure propre au contrôleur et les limites matérielles. Le mouvement est refusé hors de l’enveloppe configurée. La commande `capture.rail` avec `action=ports` liste les ports disponibles.

Les dialectes pris en charge sont explicites, sans détection de protocole :

| Adaptateur | Initialisation | Mouvement relatif et achèvement | Obturateur | Arrêt |
|---|---|---|---|---|
| G-code Marlin, axe X | `G21` puis `G91`, chacun `ok` | `G1 X<mm> F<mm/min>`, puis `M400` ; chacun doit répondre `ok` | Photo externe de prise de vue connectée | Arrêt d’urgence `M112` ; réinitialisez le contrôleur avant de vous reconnecter |
| Protocole en lignes FloraStack DIY Arduino | `HELLO` → `DONE` | `MOVE <signed integer steps>` → `DONE` **après le mouvement physique** | `SHUTTER` → `DONE` après le cycle de pose/déclenchement du contrôleur | `STOP`, traité immédiatement même pendant le mouvement |
| Zaber ASCII | Ébauche indisponible ; connexion refusée | Protocole public réservé à une validation matérielle future | — | — |

Le contrat DIY est une interface de micrologiciel à implémenter sur un Arduino, non l’affirmation que tout rail Arduino l’utilise déjà. Commandes et réponses sont de l’ASCII terminé par un saut de ligne, au plus 256 octets de réponse par ligne. `MOVE` utilise des micromètres étalonnés par pas du contrôleur et arrondit au pas entier le plus proche ; une demande non nulle inférieure à un pas représentable est refusée. Gardez l’espacement demandé multiple entier de l’étalonnage pour éviter l’erreur d’arrondi. Le micrologiciel doit signaler un échec par `ERROR <reason>` et ne doit jamais acquitter l’achèvement simplement parce que le mouvement a été mis en file. `STOP` n’exige aucun acquittement et doit arrêter le mouvement sans attendre les mouvements en file ; toute réponse est écartée en se reconnectant. Le transport série vérifie l’annulation au plus toutes les 100 ms pendant la lecture, avec une échéance globale par opération ; les délais dépassés, les réponses mal formées et la déconnexion invalident la position du rail et envoient un arrêt au mieux. Un arrêt exige de se reconnecter à un zéro connu. Les lignes d’occupation/d’écho acceptées de Marlin ne comptent pas comme achèvement. Références (en anglais) : [Marlin M400](https://marlinfw.org/docs/gcode/M400.html), [M112](https://marlinfw.org/docs/gcode/M112.html) et [le manuel ASCII public de Zaber](https://www.zaber.com/protocol-manual?protocol=ascii). Les protocoles commerciaux propriétaires ne font l’objet d’aucune rétro-ingénierie.

Pour une séquence de rail pilotée, utilisez un dossier d’entrée vide, choisissez le nombre de photos, l’espacement signé du rail, le temps de stabilisation et la source de déclenchement. La première photo est prise à la position actuelle du rail ; il y a `photos-1` mouvements. Le contrôleur doit finir chaque mouvement avant que la stabilisation commence. Choisissez :

- **Capture par l’appareil intégrée** sur les versions Linux/macOS prises en charge, pour la capture et le téléchargement automatiques.
- **Déclenchement par le contrôleur et fichier de la prise de vue connectée** pour la sortie obturateur du contrôleur DIY, l’application de prise de vue connectée du fabricant transférant la photo. Réglez le délai par vue pour inclure la pose complète, le transfert et le traitement de l’aperçu.
- **Attendre une photo externe à chaque position**, y compris sous Windows, pour déclencher chaque photo depuis l’appareil ou l’application de prise de vue connectée. Attendez que le rail ait fini de bouger et de se stabiliser avant de déclencher. Ce déroulement demande une photo par position ; ne lancez pas de capture répétée indépendante ni de rafale. Le mouvement suivant attend que le nouveau fichier soit décodé, aligné et affiché en aperçu.

**Arrêter la capture** envoie l’annulation de la tâche même quand les périphériques sont occupés ; il arrête les prises/mouvements suivants et envoie un arrêt du rail au mieux. L’arrêt d’urgence du contrôleur physique reste l’arrêt immédiat pour un périphérique qui ne répond pas. Un arrêt `capture.rail` en file ne peut pas préempter une tâche de périphérique active ; utilisez `job.cancel` pour cette tâche. L’empilement et les tâches lourdes ordinaires peuvent tourner à côté de la voie des périphériques. Une seule opération de périphérique tourne à la fois.

## Calcul du pas physique {#physical-step-calculator}

Le calculateur utilise le terme de diffraction (optique ondulatoire) de [l’équation de profondeur de champ de Nikon MicroscopyU](https://www.microscopyu.com/microscopy-basics/depth-of-field-and-depth-of-focus) (en anglais). Il omet délibérément le terme géométrique du détecteur/cercle de confusion :

```text
λ = 0.55 µm (green light), refractive index n = 1 (air)
m = image size / object size
N = marked f-number at infinity, pupil magnification assumed 1
N_eff = N (1 + m)
NA ≈ m / (2 N_eff)                 [paraxial object-space numerical aperture]
diffraction depth = λ / NA² = 4 λ (N_eff / m)²  [µm, object space]
recommended step = diffraction depth / 2       [50% overlap]
sensor Airy diameter = 2.44 λ N_eff / pixel_pitch [pixels]
```

À 1:1, f/4 indiqué et des pixels de 4 µm : f/8 effectif, profondeur de diffraction 140.8 µm, espacement recommandé **70.4 µm**, diamètre d’Airy 2.684 pixels. À 5:1, f/2.8 indiqué et des pixels de 4 µm : f/16.8 effectif, profondeur 24.83712 µm et espacement **12.41856 µm**. Changer le pas des pixels change le rapport d’échantillonnage, pas l’espacement de l’optique ondulatoire. Un diamètre d’Airy inférieur à deux pixels signale un sous-échantillonnage ; une diffraction sur plusieurs pixels limite le détail fin. Fermer le diaphragme augmente le chevauchement axial mais réduit la résolution latérale.

C’est un modèle paraxial, à pupille unitaire, dans l’air, avec un chevauchement fixe prudent, non une garantie pour tout objectif, longueur d’onde, ouverture, objectif de microscope à forte ON ou sujet occultant. Un grandissement pupillaire différent de un, l’immersion, les aberrations, la respiration de la mise au point et le mouvement physique modifient le résultat. Validez une pile d’essai et réduisez l’espacement si nécessaire. Le résultat est la translation du rail le long de l’axe optique, jamais des impulsions du moteur de l’objectif ni l’incrément de bracketing arbitraire d’un appareil. Utilisez une ouverture indiquée, pas un nombre f effectif déjà compensé.

## Commandes du moteur et vérification {#engine-commands-and-verification}

`capture.info` lit l’état de connexion en cache ; `capture.calculate` est une pure requête. `capture.camera`, `capture.rail` et `capture.run` sont des tâches de la voie des périphériques avec des schémas JSON typés et une validation. Elles ne modifient pas le projet en cours ; l’ingestion pilotée possède un projet séparé, tout comme `watch.run`. Un exemple de demande de rail pilotée :

```json
{"watch":{"input":"C:/Capture","output":"C:/Results","preset":"builtin:insect-macro"},"frames":20,"mode":"rail","trigger":"external","stepMicrometers":50,"settleMs":300,"frameTimeoutMs":120000}
```

Les compilations/tests par défaut tournent sous Windows, Linux et macOS ; Linux et macOS passent en plus le lint sur toutes les cibles et testent les crates de capture/moteur avec `--features gphoto`. Les tests d’appareil et de rail simulés utilisent le dispatch JSON, de vrais fichiers TIFF surveillés, un aperçu continu avant la fin de la prise de vue et une pile finale, ainsi que des poses longues, l’annulation, la déconnexion, les acquittements de vues externes et les repères de l’objectif. Les tests de l’analyseur série et de référence optique ne demandent aucun matériel. La compatibilité physique appareil/rail demande encore de tester l’appareil et le micrologiciel réels.
