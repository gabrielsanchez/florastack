<!-- source: 7332d71425e2 -->
# 写真編集ソフトとの連携 {#photo-editor-integrations}

Lightroom Classic のプラグインと darktable のスクリプトは、選んだ写真を編集を反映してレンダリングし、レンダリングした TIFF を CLI で合成して、合成結果を 1 つオリジナルの隣に読み込みます。ほかの編集ソフトでは、デスクトップアプリにファイルを渡すか、下の CLI の手順を使えます。保存したプリセットで位置合わせと合成のパラメーターを設定し、連携機能の方法の選択で、ピラミッド、深度マップ、加重平均、ウェーブレットのどれかを選びます。

## ビルドとインストール {#build-and-install}

リポジトリのルートで、2 つの実行ファイルをビルドし、連携機能を用意します。

```sh
cargo build -p florastack -p florastack-cli --release
python scripts/package_integrations.py
```

パッケージ作成のスクリプトには Python 3.11 以降（標準ライブラリのみ）が必要で、製品の名前などを `branding.toml` から読みます。`FloraStack.lrplugin/`、`darktable/`、デスクトップエントリーを含む `target/integrations/` を作ります。`--out FOLDER` で別の書き出し先を選べます。有効にする前に、作ったパッケージを恒久的な場所にコピーしてください。ソースのフォルダーだけでは、生成される名前の情報と共通の中継モジュールが足りません。以下のパスは `branding.toml` の現在の名前を使っています。

### Lightroom Classic（Windows と macOS） {#lightroom-classic-windows-and-macos}

[プラグインのインストール手順](https://github.com/gabrielsanchez/florastack/blob/main/packaging/lightroom/README.md)（英語）に従ってください。Export ダイアログで **Export To > FloraStack** を選び、Windows なら `florastack-cli.exe`、macOS なら `florastack-cli` の絶対パスを入力して、プリセットと方法を選びます。GUI アプリケーションはターミナルと `PATH` が違うことがあるので、実行ファイルは絶対パスで指定してください。プリセットには `builtin:insect-macro`、`builtin:product-shot`、`builtin:landscape`、`builtin:microscope`、または TOML ファイルの絶対パスを指定できます。再利用するには、これらの欄を Lightroom の書き出しプリセットとして保存してください。

ピントの順に、静止画を 2 枚以上選びます。書き出しでは常に、フルサイズ、16 ビット、ZIP 圧縮の sRGB TIFF を使い、埋め込みメタデータを含め、出力のシャープネスと透かしを無効にします。プラグインはすべてのレンダリングが終わるのを待ってから合成します。完成した TIFF はカタログに追加され、最初のオリジナルの下にスタックされます。複数のフォルダーの写真も使えます。結果のフォルダーとメタデータの元は、最初のオリジナルで決まります。Lightroom のクラウド版は、これらの Lua プラグインに対応していません。

このサービスは、Adobe が文書化している[書き出しプロバイダーのライフサイクル](https://developer.adobe.com/lightroom-classic/)（英語）を使います。SDK 6 以降が必要ですが、実際にホストで動くかどうかは、下の手動の確認がまだ必要です。サードパーティの書き出しフィルターを追加していると、レンダリングされるピクセルやメタデータが変わることがあります。再現できるスタックにするには無効にしてください。

### darktable（Lua 対応のデスクトップ版） {#darktable-lua-enabled-desktop-builds}

生成された `target/integrations/darktable/` の中身を、darktable の設定フォルダーの下の `lua/` フォルダーにコピーします。構成は次のようになります。

```text
lua/
  florastack.lua
  florastack/
    Branding.lua
    Bridge.lua
```

設定フォルダーは通常、Linux では `~/.config/darktable`、macOS では `~/.config/darktable`、Windows では `%LOCALAPPDATA%\darktable` です。読み込みの問題を調べるには `darktable -d lua` で起動し、インストールが報告する設定フォルダーが違う場合はそちらを使ってください。その設定フォルダーの `luarc` に次の行を加えて、darktable を再起動します。

```lua
require "florastack"
```

**Preferences > Lua options** で、CLI の実行ファイル、プリセット、方法を設定します。書き出しパネルでは、保存先に **Stack with FloraStack**、形式に **TIFF**、一貫した出力プロファイル（sRGB は移植性の高い選択です）を選び、メタデータのオプションで EXIF、IPTC、XMP を含めてください。コマを 2 枚以上選んで書き出します。スクリプトはレンダリングの前に、16 ビット出力とサイズ無制限を強制します。選べるのは TIFF だけです。元のパスを辞書順に並べ、同じなら画像の ID で決め、書き出しが終わる順序にかかわらず、その順で用意した TIFF に番号を付けます。ピントの順に並ぶゼロ埋めのファイル名を使い、選択全体で編集とプロファイルを揃えてください。成功した合成結果を読み込み、最初のオリジナルとグループにします。失敗すると darktable にエラーを表示し、診断用の情報を残します。

これは、文書化された [ストレージ API](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.register_storage/)、[TIFF のパラメーター](https://docs.darktable.org/lua/stable/lua.api.manual/types/dt_imageio_module_format_data_tiff/)、[データベースへの読み込み](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.database/)（英語）を使った独自のスクリプトです。darktable の実装や既存の Lua スクリプトのコードは使っていません。サンドボックス化されたビルドでは、CLI を実行でき、選んだ写真のフォルダーを読み書きできる必要があります。

## ファイル、メタデータ、失敗 {#files-metadata-and-failures}

`near.raw` という名前のオリジナルなら、合成結果はその隣の `near-stacked.tif` です。もう一度実行すると `near-stacked-2.tif` のように名前を選びます。既存の合成結果、付属ファイル、入力フォルダーは残ります。隣の `near-stacked-inputs/` には、番号付きのレンダリングした TIFF、`cli.log`（標準エラー出力）、`result.json`（CLI が保存したプロジェクトのパスを含む標準出力）が入ります。CLI に渡すのはその実行で用意した TIFF だけなので、既存の合成結果や無関係な写真が入力のコマに加わることはありません。CLI の失敗、不完全な書き出し、合成結果がない場合は読み込みません。読み込みに失敗しても、完成した TIFF は残るので手動で読み込めます。オリジナルが変更されることはありません。

エンジンは最初の入力から埋め込みの EXIF、IPTC、XMP をコピーし、ソフトウェアとコマ数のメタデータを加えます。カタログにしかないフィールドは、まず編集ソフトの TIFF 書き出しで含める必要があります。CLI は、既定の出力プロファイルの 16 ビット TIFF と、再現性のための付属ファイル `.tif.json` を書き出します。CLI の `stack` コマンドは選んだプリセットの処理設定を使いますが、明示的な出力ビット深度と既定の TIFF 書き出しの指定が、プリセットの `[output]` グループより優先されます。

保存したプロジェクトを開き直したり `florastack-cli reproduce` を実行したりする必要がある間は、`-inputs/` フォルダーを残しておいてください。それらの記録は、レンダリングしたコマを参照しています。完成した TIFF だけが必要になったら、その入力フォルダーは自分で削除してかまいません。失敗した実行や取り消した実行では、不完全な入力フォルダーが残ることがあります。CLI の実行中は入力を削除しないでください。Lightroom は書き出しのあと、自分の一時的なレンダリングを解放します。darktable は一時的な書き出しを、こちらが残すコピーとは別に管理します。Windows では darktable のスクリプトがこのフォルダーに `stack.cmd` も残します。これは、プロセス API の[引用符で囲んだ複数の引数についての文書化された制限](https://docs.darktable.org/lua/stable/lua.scripts.api.manual/dtutils.system/windows_command/)（英語）を、追加の Lua ライブラリなしで回避するためです。

文書化されたプロセス API が CLI を待つ間も、編集ソフトは操作できます。ただし編集ソフトのキャンセルボタンでは、すでに動いている子プロセスを終了できないので、終わるのを待ってください。Lightroom は CLI を呼び出す前と、読み込みの前にもう一度、取り消しを確認します。darktable は不完全な書き出しのセットを拒否します。合成中に対話的に取り消したいときは、単独のアプリを使ってください。

シェルの引数はすべて引用符で囲みます。POSIX のパスには、空白、引用符、ドル記号、シェルの記号を含められます。Windows では、`cmd.exe` が解釈し直すことがあるため、`%`、`!`、`"`、`^` を含む引数は拒否します。別のパスを使うか、CLI を直接使ってください。NUL と改行は、どのプラットフォームでも拒否します。

## digiKam と一般的な「プログラムから開く」 {#digikam-and-generic-open-with}

Linux では、デスクトップの実行ファイルを `PATH` に置き、生成されたエントリーをインストールします。

```sh
mkdir -p ~/.local/share/applications
cp target/integrations/io.github.gabrielsanchez.FloraStack.desktop ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

digiKam やファイルマネージャーで複数のファイルを選び、**プログラムから開く > Open with FloraStack** を使います。エントリーは `%F` を使い、すべてのローカルファイルを 1 つのデスクトッププロセスに渡します。アプリはそれらを 1 つの一時プロジェクトに読み込むので、アプリで位置合わせ、合成、書き出しをしてください。Windows や macOS では、編集ソフトの「プログラムから開く」でデスクトップの実行ファイルやアプリケーションを選ぶか、選んだファイルをそのコマンドラインに渡してください。使えるかどうかや複数選択時の動作は、編集ソフトによります。「プログラムから開く」は既存のファイルを渡すので、まだ書き込まれていない編集ソフトの補正を含めるには、先に TIFF のコピーを書き出してください。

無人で合成するには、1 つの選択を、フルサイズで 16 ビットの TIFF として、共通の ICC プロファイルと埋め込みメタデータ付きで、新しいフォルダーに書き出します。ファイル名はピントの順にしてください。今後の入力があいまいにならないよう、合成結果はそのフォルダーの外に置きます。

```sh
florastack-cli stack "/photos/bee-rendered" --preset builtin:insect-macro --method pyramid --depth 16 --out "/photos/bee-stacked.tif"
```

または、ファイルをピントの順に明示的に渡します。

```sh
florastack-cli stack "/photos/near.tif" "/photos/far.tif" --preset "/presets/macro.toml" --method depthmap --depth 16 --out "/photos/stack.tif"
```

編集ソフトに読み込み直す前に、終了ステータスが 0 であることと、合成結果があることを確認してください。既存の合成結果は拒否されます。PowerShell では、`& 'C:\Program Files\FloraStack\florastack-cli.exe' stack ...` のように絶対パスで実行ファイルを呼び出します。デスクトップエントリーは対話的な作業のためにプロジェクトを開き、これらの手順は完成した TIFF を作ります。

## LightCraft {#lightcraft}

LightCraft は、[リリースノート](https://github.com/storytold/lightcraft/blob/main/docs/whats-new.md)（英語）で **Settings > General > External Editing** と **Photo > Edit In > Edit in Other Editor** を説明しています。現像したコピーを 1 枚ずつ別の編集ソフトに渡すときは、そこで TIFF/16 ビットを設定してください。この写真ごとの流れでは、複数のコマの選択を渡すことも、別の名前の合成結果を自動で読み込むこともできません。深度合成のスタック全体では、選択を番号付きの TIFF として書き出し、「プログラムから開く」か上の CLI の手順を使ってから、合成結果を LightCraft に読み込んでください。

自動化のために、LightCraft は [MCP サーバー](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md)（英語）を提供しています。画面なしのセッションなら `lightcraft-cli mcp /photos/shoot` を起動するか、デスクトップアプリを `lightcraft --control 7980` で起動して `lightcraft-cli mcp --connect 127.0.0.1:7980` で中継します。コントロールチャネルのオプションは、インストールしたリリースのヘルプを参照してください。ライブラリを所有するのは一度に 1 つだけにしてください。開いているアプリがすでにライブラリを所有している場合は、そのアプリに中継します。

ローカルのプロセスを実行できる MCP クライアントなら、往復の流れを取りまとめられます。

1. LightCraft の `query_photos` でコマを特定し、その ID をピントの順に並べて、`export` で 1 枚ずつ書き出します。たとえば `{"id": 42, "path": "/photos/bee-rendered/000001.tif", "format": "tiff", "bitDepth": 16, "colorSpace": "srgb"}` です。すべてのコマをフルサイズで新しいフォルダーに書き出し、それぞれの結果を待ってください。
2. そのフォルダーと選んだプリセットで FloraStack の CLI の手順を実行し、終了ステータス 0 を待ちます。LightCraft の MCP サーバーは写真のコマンドを提供し、ローカルでの CLI の呼び出しは取りまとめ役が行います。
3. LightCraft の `import` を `{"paths": ["/photos/bee-stacked.tif"]}` で呼び出します。メタデータを確認し、LightCraft で合成結果をオリジナルとグループにしてください。

この MCP の手順は、LightCraft が現在文書化している補助パラメーターを使います。自動化する前に、インストールしたリリースでツールとコマンドのヘルプを確認してください。`stack` の起動よりエンジンのコマンドを好むクライアント向けに、FloraStack 自身の [MCP サーバー](automation.md)も使えます。

連携機能の自動チェックと、テスト済みとする前に各編集ソフトで手動で確認することは、[Manual release checks](../dev/manual-checks.md#photo-editor-integrations)（英語）にあります。
