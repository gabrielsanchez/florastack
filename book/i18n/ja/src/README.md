<!-- source: d27585e046de -->
# FloraStack {#florastack}

FloraStack は、無料でオープンソースの深度合成アプリケーションです。ピント位置を少しずつ変えて撮った一連の写真を位置合わせし、それぞれのピントが合った部分を 1 枚の画像にまとめて、1 回の露光では得られない深い被写界深度を実現します。マクロ撮影、顕微鏡撮影、商品撮影、風景撮影に使えます。

![合成した蚊を表示した「合成」タブ](images/stack.webp)

デスクトップアプリ、コマンドラインツール、Python パッケージの 3 つの形で提供され、どれも同じエンジンの上で動くので、1 つでできることは他の 2 つでもできます。Windows、macOS、Linux で動作し、GPU が自己診断に合格すればその GPU で、そうでなければ CPU で処理します。どこにも何も送信しません。テレメトリーも、利用統計も、クラッシュレポートも、アップデートの確認もありません。

## このガイドについて {#this-guide}

- **ユーザーガイド**は [FloraStack のインストール](user/install.md)と[はじめての合成](user/first-stack.md)から始まり、[合成方法](user/methods.md)とアプリの各部分、うまく合成できる[スタックの撮り方](user/shooting.md)、結果が[思わしくないとき](user/troubleshooting.md)の対処を説明します。
- **リファレンス**（英語）には、[コマンドラインツールのオプション](reference/cli.md)と、スクリプト、コマンドパレット、MCP クライアントが呼び出す[エンジンコマンド](reference/commands.md)がすべて載っています。
- **開発者ガイド**（英語）は貢献者向けです。[コードの構成](dev/architecture.md)、コードが従うルール、[合成方法の追加](dev/new-method.md)、品質の確認、[リリース](dev/packaging.md)の方法を説明します。

ソースコード、Issue トラッカー、リリースは [GitHub](https://github.com/gabrielsanchez/florastack) にあります。FloraStack のライセンスは MIT ライセンスまたは Apache License, Version 2.0 で、どちらかを選べます。

このガイドの写真は、プロジェクトのメンテナー（gabrielsanchez）が OM System OM-1 Mark II と M.Zuiko 60mm f/2.8 Macro で撮影したスタックの切り抜きとスクリーンショットで、[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/) でライセンスされています。
