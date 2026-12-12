<!-- source: 9be8eb1afdcc -->
# Exports scientifiques et annotations {#scientific-exports-and-annotations}

La section **Résultats scientifiques et annotations** de l’onglet Exporter utilise les mêmes commandes du registre que
les scripts et la CLI. `export.set` enregistre les réglages d’export du projet ; `export.run` peut les remplacer pour
un export. `output.save` et les exports par lots et par surveillance écrivent aussi des manifestes de
reproductibilité.

| Option | Fichier et valeurs |
|---|---|
| `depth_map` | TIFF gris 16 bits sans profil : `sample / 65535 * (N - 1)` est l’indice fractionnaire dans les entrées directes du résultat, dans l’ordre de composition. |
| `calibrated_depth` | TIFF gris en virgule flottante 32 bits sans profil, `-depth-um.tif`, avec des échantillons en micromètres. Exige `z_step_micrometers`. |
| `confidence_map` | TIFF gris 16 bits sans profil : confiance normalisée, valant 0.5 au seuil de contraste de la méthode. Ce n’est ni une probabilité ni une incertitude de profondeur. |
| `aligned_frames` | TIFF 16 bits dans un dossier `aligned`, développés, corrigés des défauts, alignés et multipliés par le gain de luminosité enregistré. |
| `contribution_maps` | Un TIFF gris 16 bits sans profil par vue d’entrée, dans un dossier `contributions` : le poids normalisé du compositeur de profondeur, y compris la couverture adoucie, le mélange plus large là où la profondeur a été comblée, et son repli sur la vue couvrante la plus proche. Les poids font 1 au total, à l’arrondi entier près, sauf aux pixels non couverts, où tous sont nuls. |
| `alignment_csv` | Indices de capture et d’empilement de chaque vue, chemin d’entrée, translation de la vue maître vers l’entrée en pixels, échelle isotrope, rotation en radians, gain, score d’alignement, et les gains de la balance des blancs par canal de couleur (`wb_red`, `wb_green`, `wb_blue` ; 1 quand elle n’a pas été corrigée). Les champs CSV contenant des chemins sont entre guillemets. |

La profondeur étalonnée utilise la profondeur en pleine précision conservée lors de l’empilement, sans la quantification
de la carte 16 bits. Z vaut `z_origin_micrometers + capture_index * z_step_micrometers`, interpolé entre les vues de
part et d’autre de la profondeur. Les indices de capture comptent à partir de zéro dans l’ordre des vues enregistré à
la création du résultat, vues désactivées ou rejetées comprises. Un pas négatif inverse la course. Mettez les vues dans
l’ordre de capture avant d’empiler si les fichiers ont été ajoutés dans le désordre. Les incréments du moteur de mise
au point de l’objectif ne sont pas un étalonnage physique de la course. La profondeur d’une pile finale de tranches
indexe des tranches : la profondeur étalonnée et les contributions par vue exigent donc un résultat de carte de
profondeur fait directement à partir des vues.

Les résultats conservent leurs réglages de développement, le développement RAW résolu, l’alignement, l’ordre des vues
et le masque des défauts. Les changements ultérieurs de ces réglages ou de l’ordre des vues du projet ne modifient pas
leurs exports scientifiques. Les résultats de projets plus anciens n’ont pas cet enregistrement : empilez-les de
nouveau pour conserver la précision scientifique et un état de traitement immuable.

`calibration.get` et `calibration.set` gèrent une bibliothèque de profils objectif/grandissement nommés. Chacun mesure
des pixels par micromètre dans l’image d’entrée de la vue maître de l’alignement. Le moteur tient compte de l’échelle
d’un canevas étroit en dessinant la barre. La bibliothèque se trouve dans `calibrations.json`, à côté du dossier des
projets temporaires de démarrage de l’application, indépendamment des projets et des préréglages. Choisir un profil
copie son nom et sa valeur dans `calibration_name` et `pixels_per_micrometer` dans les réglages de sortie du projet. Les
changements ultérieurs de la bibliothèque laissent cette mesure intacte. Utilisez un `null` JSON pour effacer un pas ou
un étalonnage latéral facultatifs avec `export.set`.

`annotation.get` liste les calques d’un résultat ; `annotation.set` remplace la liste en une seule étape d’annulation.
Les calques sont enregistrés avec le projet et peuvent être affichés, masqués ou supprimés. Les étiquettes de texte
utilisent des coordonnées fractionnaires de l’image, une taille entière de police bitmap et une encre noire ou blanche.
La police fournie couvre le latin et le grec ; les caractères non pris en charge sont refusés. Les barres d’échelle
acceptent les quatre coins, les styles plein ou crochet, une longueur fixe ou une longueur automatique en 1/2/5 tenant
dans au plus un quart de la largeur de l’image. Une barre visible exige un étalonnage latéral. Les barres et étiquettes
qui ne tiennent pas renvoient une erreur qui dit quoi faire. `annotations: false` exporte le résultat sans dessiner ses
calques. Le dessin ne modifie que la copie exportée du résultat ; la profondeur, la confiance, les cartes de
contribution et l’image enregistrée restent inchangées.

Chaque export a, à côté de lui, un fichier `<image filename>.json`, avec un format versionné, la version du logiciel,
tous les réglages de traitement et d’export, les empreintes SHA-256 d’origine des entrées, l’état immuable des entrées
de chaque résultat, les dépendances du résultat, les calques de retouche et d’annotation, les conventions de
coordonnées et les empreintes des fichiers produits. Les masques non régénérables y sont intégrés ; les pixels du
résultat et les entrées RAW ne le sont pas. La préparation de l’export peut être annulée ; le fichier annexe complet est
publié en dernier. Les fichiers image ou annexes existants sont refusés, sauf si l’écrasement est demandé.

La reproduction exige les entrées d’origine à leurs chemins absolus enregistrés et la version du logiciel que nomme le
fichier annexe :

```sh
florastack-cli reproduce 'exports/specimen.tif.json' --out reproduced
```

Cela distribue `export.reproduce`. La commande vérifie les empreintes des entrées et des masques intégrés, recalcule le
graphe de dépendances de l’empilement avec l’alignement et le développement enregistrés, rejoue les calques visibles de
retouche et d’annotation, et écrit les mêmes options d’export dans une destination choisie à part. Elle n’a besoin ni
du projet d’origine ni du cache des résultats, et n’écrit jamais dans les chemins de destination du manifeste. La
reproduction utilise le CPU pour une vérification déterministe. Les exports par le CPU reproduisent les mêmes
échantillons décodés avec la même version du logiciel ; l’arithmétique en virgule flottante du GPU et les codecs de la
plateforme peuvent différer légèrement. Les empreintes des octets des fichiers incluent les métadonnées et les détails
du conteneur : comparez les échantillons décodés lorsque ceux-ci varient.
