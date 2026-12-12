<!-- source: 8ff2be255668 -->
# Dans le navigateur {#in-the-browser}

FloraStack fonctionne aussi dans un navigateur web : la même application de bureau, compilée en WebAssembly, sur une
page. Rien n’est installé et rien ne quitte votre ordinateur. Les vues que vous confiez à la page y restent, la page
les empile sur votre propre processeur ou carte graphique, et ce que vous exportez revient sous forme de
téléchargements.

La version navigateur sert à essayer FloraStack, à faire une pile rapide sur une machine où vous ne pouvez pas
l’installer, et aux sites qui veulent la proposer. Pour les grandes piles, les fichiers RAW par centaines, les projets
que vous gardez, les lots et le pilotage de l’appareil photo, utilisez l’[application de bureau](install.md).

## Ce qu’il faut {#what-you-need}

- **Un navigateur récent** qui exécute WebAssembly sur plusieurs threads. Elle est testée dans Chrome et Edge ;
  Firefox et Safari ont ce qu’il faut, mais n’ont pas encore été essayés.
- **Un site qui la sert correctement.** La page a besoin d’en-têtes qui la rendent *isolée entre origines*
  (cross-origin isolated), ce qu’exige la mémoire partagée entre threads. S’ils manquent, la page le dit au lieu de
  démarrer. Vous pouvez héberger la vôtre, voir plus bas.
- **Pour empiler sur le GPU, WebGPU :** Chrome et Edge l’ont, comme Safari 26 et Firefox sous Windows. Sans lui,
  FloraStack empile sur les threads du CPU et dessine sa fenêtre avec WebGL ; il empile aussi sur le CPU quand le GPU
  échoue à son autotest.

## Utilisation {#using-it}

La page ouvre l’application sur l’onglet Empiler, comme l’application de bureau.

1. **Donnez-lui des vues.** Déposez des fichiers image ou RAW sur la page, ou choisissez **Fichier > Ajouter des
   vues…**, qui ouvre le sélecteur de fichiers du navigateur. Un navigateur ne peut pas ouvrir de dossiers :
   choisissez les fichiers eux-mêmes (Ctrl+A dans le sélecteur prend les fichiers d’un dossier). **Fichier > Importer
   des piles de fichiers…** ouvre aussi le sélecteur, et répartit les fichiers choisis en leurs piles.
2. **Alignez et empilez** comme dans [Votre première pile](first-stack.md) : Ctrl+L aligne, Ctrl+Entrée empile.
3. **Retouchez** dans l’onglet Retoucher si la pile en a besoin ([Retouche](retouching.md)).
4. **Exportez.** Dans l’onglet Exporter, **Exporter…** écrit le résultat avec les paramètres au-dessus, et le
   navigateur télécharge les fichiers : regardez dans votre dossier de téléchargements.

La ligne d’état indique où tournent les piles : `GPU : WebGPU` ou `CPU`. Le GPU est testé une fois par page, au
démarrage de l’application : jusqu’à la fin du test, la ligne d’état indique `CPU`, et une pile lancée entre-temps
l’attend.

## Ce qui change {#whats-different}

- **Rien n’est conservé à la fermeture de la page.** Le projet vit dans la mémoire de la page : **Fichier >
  Enregistrer** l’y garde, pour l’annulation et la retouche, mais fermer ou recharger la page le perd. Exportez ce que
  vous voulez garder. Les projets ne peuvent être ni ouverts depuis vos dossiers ni enregistrés dedans, et il n’y a
  pas de projets récents.
- **La mémoire est limitée.** Une page peut occuper au plus 4 Go, la limite de la mémoire 32 bits de WebAssembly, et
  les fichiers qu’on lui confie au plus la moitié. Les fichiers qui ne tiennent pas sont refusés avec un message qui
  indique leur taille, comme une pile qui ne tiendrait pas à l’empilement, et une vue trop grande pour être lue à côté
  des fichiers que garde la page (au-delà d’environ 97 mégapixels dans une page vide), refusée dès son ajout. Une pile
  de 20 JPEG de 24 mégapixels tient ; 100 fichiers RAW, non. Les piles reportent les tuiles au-delà d’un budget de
  512 Mo sur le système de fichiers privé du navigateur, que le site reçoit pour lui seul et qui est vidé à la
  fermeture de la page.
- **Ni lots, ni dossiers surveillés, ni capture.** Les onglets Lot et Capture, qui ont besoin de dossiers et de
  périphériques, sont absents.
- **La visionneuse** dessine sur le GPU, comme celle du bureau, là où le navigateur dessine la page avec WebGPU ou
  WebGL et où les shaders de la visionneuse y fonctionnent ; sinon par egui, les très grandes images étant affichées
  réduites. La vue 3D est dessinée de la même façon.
- **Plus lente.** WebAssembly est plus lent que le code natif de l’application de bureau, et sur WebGPU chaque vue est
  copiée vers le thread qui possède le GPU, ce qui coûte plus que cela ne fait gagner sur les petites piles : 20 vues
  de 480 x 360 s’empilent en 0,5 à 0,7 s sur les threads du CPU et en 0,9 à 4 s sur WebGPU. Un navigateur donne à une
  page moins de mémoire GPU que n’en a l’application de bureau : une pile qui l’épuise recommence sur le CPU, ce qui
  coûte le temps qu’elle avait mis pour en arriver là. Pour empiler sur le CPU, lancez **Choisir le processeur de
  calcul** depuis la palette de commandes (Ctrl+K) avec `{"device": "cpu"}`.

## Héberger la vôtre {#running-your-own}

La version navigateur est un site statique, sans code côté serveur. Construisez-la depuis les sources avec
`cargo xtask web` ([Building and packaging the browser version](../dev/web.md), en anglais), ou construisez l’image
Docker à la racine du dépôt, qui la sert avec nginx :

```sh
docker build -t florastack-web .
docker run --rm -p 8080:8080 florastack-web
```

puis ouvrez <http://localhost:8080/>. N’importe quel serveur web convient s’il envoie les en-têtes d’isolation entre
origines sur chaque fichier :

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

[Les notes d’hébergement](https://github.com/gabrielsanchez/florastack/blob/main/packaging/web/README.md) (en
anglais) donnent la liste complète des en-têtes, avec des exemples pour nginx, Apache, Caddy, Netlify et Cloudflare
Pages, et ce qu’il faut surveiller derrière un proxy ou dans un cadre. Servez-la en HTTPS : les navigateurs ne
donnent des threads qu’aux pages sécurisées (et à `localhost`).

## Options de la page {#page-options}

Les options se placent après l’adresse de la page, comme dans `https://example.org/florastack/?threads=4` :

| Option | Effet |
|---|---|
| `threads=N` | Combien de threads empilent (par défaut, autant que le navigateur annonce de cœurs) |
| `log=debug` | Un journal détaillé dans la console du navigateur (`info`, `debug` ou `trace` ; `warn` par défaut) |

## Scripts {#scripts}

La page a `window.florastack.dispatch(name, params)`, qui exécute n’importe quelle
[commande du moteur](../reference/commands.md) (en anglais) et renvoie une promesse de son résultat ; la promesse
d’une tâche attend sa fin. Un script de la page, comme un test de navigateur, peut piloter l’application ainsi :
`await florastack.dispatch('align.run', {})`. Les fichiers qu’un script écrit sous `/downloads/` (le `folder` d’une
exportation, par exemple) sont téléchargés dès qu’aucune tâche ne tourne.
