<!-- source: 3ed632614099 -->
# Reliefs 3D et stéréo synthétique {#3d-reliefs-and-synthetic-stereo}

Choisissez un résultat **Carte de profondeur** dans l’onglet Exporter et ouvrez **Modèle 3D et stéréo**. Cliquez sur
**Construire l’aperçu 3D**, puis faites glisser pour tourner autour, utilisez la molette pour zoomer, ou double-cliquez
pour réinitialiser. La visionneuse utilise wgpu avec un tampon de profondeur. Changer les réglages de la surface
demande de reconstruire l’aperçu. Les boutons d’export utilisent les réglages actuels.

La coordonnée de profondeur est l’ordre d’entrée enregistré du résultat : zéro est le plus proche par défaut. Activez
**Inverser le sens de la profondeur** pour les prises de vue du lointain vers le proche. L’ordre de mise au point seul
ne détermine ni la distance physique ni l’étalonnage de l’appareil ; ces résultats sont des illustrations de
profondeur relative, ni de la métrologie ni une reconstruction 3D complète. Les instantanés des résultats, ordre des
tranches compris, restent indépendants des modifications ultérieures de l’ordre des vues du projet. La retouche
visible est incluse.

**Confiance minimale** retire les pixels incertains. Le lissage par boîte pondéré par la confiance réduit le bruit de
profondeur sans rétablir les pixels masqués. Un maillage grossier omet aussi les cellules qui recouvrent un pixel
masqué. **Saut de profondeur maximal** retire les triangles qui enjambent de grandes discontinuités de profondeur.
**Hauteur du relief** est une fraction du plus long côté de l’image, qui vaut une unité du modèle ; Z positif pointe
vers l’observateur, X vers la droite, Y vers le haut. Les limites de taille d’image et de maillage bornent la mémoire
et la taille des fichiers ; l’image d’entrée et les cartes sont malgré tout décodées à leur taille d’origine. Le
maillage est un relief ouvert.

- **GLB** écrit `model.glb`, un conteneur glTF 2.0 avec un PNG sRGB intégré, des coordonnées UV et un matériau
  double face non éclairé, qui préserve l’aspect du composite.
- **OBJ** écrit `model.obj`, `material.mtl` et `texture.png`. Gardez les trois fichiers ensemble. Le V de texture OBJ
  est inversé selon sa convention, depuis le coin inférieur gauche ; le GLB et la visionneuse utilisent des UV depuis
  le coin supérieur gauche.
- **Parallèle** écrit `parallel.png` avec l’œil gauche en premier. **Croisée** écrit `cross-eyed.png` avec l’œil
  droit en premier. **Rouge-cyan** écrit `anaglyph.png`, en prenant le rouge à gauche et le vert et le bleu à droite.
- **GIF oscillant** écrit `rocking.gif`, un mouvement de caméra sinusoïdal et doux qui boucle sans fin. Dans
  l’application, la valeur par défaut est de 32 images à 16 images par seconde. Le GIF a une palette de 256 couleurs
  par image et une durée en centièmes de seconde.

La base est une fraction de la largeur de l’image du résultat, de 0 à 0.25. Les vues convergent à la profondeur
relative 0.5 : `x_view = x - camera_offset * baseline * width * (0.5 - depth)`, avec des décalages de caméra de -0.5
(gauche) et +0.5 (droite). Les points proches se déplacent vers la droite dans l’œil gauche et vers la gauche dans
l’œil droit ; les points lointains font l’inverse. Le premier plan l’emporte quand des points projetés se recouvrent.
La reprojection ne peut pas révéler des surfaces cachées : les désoccultations et les échantillons masqués restent
transparents en PNG et noirs en GIF. Gardez la base petite pour limiter les trous et l’inconfort stéréo.

Tout ce travail est disponible par des tâches du moteur annulables, y compris par la commande générique `run` de la
CLI :

```sh
florastack-cli run specimen.florastack --cmd parallax.mesh --params '{"output":3,"folder":"model","format":"glb","settings":{"confidence":0.5,"smoothing":2}}'
florastack-cli run specimen.florastack --cmd parallax.stereo --params '{"output":3,"folder":"stereo","mode":"cross-eyed","settings":{"baseline":0.04}}'
florastack-cli run specimen.florastack --cmd parallax.animate --params '{"output":3,"folder":"animation","frames":48,"fps":24}'
```

`parallax.preview` renvoie le chemin d’un maillage texturé en cache pour l’application. Toutes les commandes d’export
refusent les fichiers existants, sauf si `overwrite` est vrai. Les fichiers sont préparés avant la publication, après
le dernier point d’annulation. Choisissez un dossier de destination distinct pour chaque résultat. Ces exports dérivés
ne portent pas encore le fichier annexe de reproduction scientifique ; gardez le projet ou un export par `export.run`
pour conserver l’enregistrement du traitement.

Le test d’intégration du GLB utilise le validateur officiel de Khronos, figé à `gltf-validator@2.0.0-dev.3.10`.
Installez Node.js/npm, puis lancez une fois `cargo xtask gltf-validator` pour le récupérer hors du dépôt.
`cargo xtask ci` et la CI préparent ce fichier de test avant les tests. Lancer les tests directement sans lui
enregistre un test ignoré faute de fichier. Le test du validateur rejette à la fois les erreurs et les avertissements.
D’autres tests vérifient le sens de la parallaxe sur des piles synthétiques, les trous de confiance, l’orientation des
triangles, l’assemblage stéréo, le décodage et la durée du GIF, l’annulation et les paramètres hostiles.
