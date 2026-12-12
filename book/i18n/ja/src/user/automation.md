<!-- source: 3bdf8077d354 -->
# 自動化 {#automation}

すべての処理とプロジェクトの編集は、エンジンのコマンドレジストリを通ります。`florastack-cli commands` は、コマンドの名前、ヘルプ、例、入力スキーマ、結果スキーマを表示します。同じコマンドが MCP、コントロールチャネル、Python で使えます。

## stdio での MCP {#mcp-over-stdio}

`cargo build -p florastack-cli --release` でビルドします。MCP クライアントで、次のものを起動するように設定してください。

```json
{"mcpServers":{"florastack":{"command":"/absolute/path/to/florastack-cli","args":["mcp"]}}}
```

Windows では実行ファイルに `.exe` が付きます。サーバーは [公式の Rust 用 MCP SDK](https://github.com/modelcontextprotocol/rust-sdk) を使います。標準出力には MCP のメッセージしか出ません。レジストリの各コマンドは、元の名前、パラメータースキーマ、結果スキーマ、ヘルプを持つツールです。たとえば `project.new` を `{}` で、`project.addFrames` を `{"paths":["/photos"]}` で、`align.run` を `{}` で、そして `stack.pyramid` を `{}` で呼び出します。ツールの呼び出しはジョブの終了を待ち、最終結果を構造化コンテンツと JSON テキストで返します。エンジンのエラーは、安定したエラーコードを含む、`isError: true` のツール結果になります。MCP で取り消すと、エンジンのジョブに次のチェックポイントで止まるよう求めます。クライアントが進行状況のトークンを渡すと、ジョブの進行状況が送られます。

`florastack://project` は、現在のプロジェクト、パス、未保存の変更の有無、ジョブを持つ JSON リソースです。プレビューがキャッシュされた合成結果には、base64 の JPEG を含む `florastack://outputs/<id>/thumbnail` が加わります。URI は現在のプロジェクトの中でしか解決されず、任意のファイルをリソースとして読むことはできません。コマンドのあとでプロジェクトのリソースを読み直すと、最新の状態になります。

既定では、MCP は独立した画面なしのエンジンを持ちます。`mcp` の前に `--device cpu` を付けると、CPU で処理します。名前のないプロジェクトは CLI の一時プロジェクト用のフォルダーに置かれます。別の場所に残すには `project.saveAs` で保存してください。

## アクセスレベル {#access-levels}

MCP サーバーとコントロールチャネルは、各コマンドが変更しうると宣言している内容（[コマンドリファレンス](../reference/commands.md)（英語）の *Changes* の列）によって、クライアントに 3 つのアクセスレベルのいずれかを与えます。

| レベル | クライアントが実行できるもの |
|---|---|
| `read` | クエリのみ。プロジェクトの中でも外でも何も変わりません。 |
| `project` | さらに、開いているプロジェクトやセッションを変更するコマンド（コマの追加、位置合わせ、合成、レタッチ、保存）と、プロジェクト自身のフォルダーに書き込むコマンド。 |
| `full` | すべてのコマンド。プロジェクトのフォルダーの外にファイルを書くもの（書き出し、プリセット、新しいプロジェクト、監視フォルダー、ごみ箱）も含みます。既定です。 |

`florastack-cli mcp --access project` と `florastack --control --control-access project` でレベルを設定します。クライアントには自分のレベルのツールだけが提示され（`commands.list` はほかを省きます）、レベルを超えるコマンドは実行前にエラーコード `forbidden` で拒否されます。デスクトップアプリ独自のリクエストのうち、`ui.screenshot` には `full` が、`discardChanges` 付きの `ui.close` には `project` が必要です。デスクトップアプリに中継する MCP サーバーには、自分のレベルとアプリのレベルの両方が適用されます。

レベルが扱うのは何が変わるかで、何を読むかではありません。どのレベルでも、クライアントはプロジェクトの状態を読み、自分が指定したファイルを読ませることができます（`project.findStacks`、`preset.read`）。`project` では、任意のプロジェクトフォルダーを開き、任意の画像ファイルをコマとして追加できます。レベルはホストが起動時に選ぶもので、クライアントが上げることはできません。

## デスクトップアプリの制御と中継 {#desktop-control-and-bridging}

Python（または同等の暗号論的乱数生成器）でトークンファイルを作ります。

```sh
python -c "import os,secrets; f=open(os.open('control-token',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w'); f.write(secrets.token_hex(32)); f.close()"
florastack --control --control-token-file control-token
```

このファイルは他人に見せないでください。Windows では、ユーザー専用のフォルダーや ACL を使ってください。アプリは標準エラー出力に、トークンを含まない `control: 127.0.0.1:PORT` を表示します。`--control-port PORT` で固定のポートを選び、0 なら空いているポートを選びます。Windows のパッケージ版アプリはコンソールのない GUI プログラムなので、ターミナルでこの行が表示されるのは、標準エラー出力をリダイレクトしたとき（`florastack.exe --control ... 2> control.txt`、または `scripts/readme_screenshots.py` が読むようにパイプで）だけです。あるいは `--control-port` でポートを固定してください。`--control` を指定しない限り、制御は無効です。常に IPv4 のループバックにバインドし、クライアントは数値のループバックアドレスしか受け付けません。HTTP サーバーはありません。すべてのリクエストで、UI スレッドに届く前に認証が必要です。トークンは、アプリを起動したときのアクセスレベル（前述の `--control-access`）の範囲で、エンジンのコマンドと同じ、ローカルのファイル、プロジェクト、デバイスへの権限を与えます。

MCP をそのアプリに中継するには、次のように起動します。

```sh
florastack-cli mcp --connect 127.0.0.1:PORT --token-file control-token
```

すると、ツール、リソース、ジョブはアプリのエンジンと取り消し履歴を使います。ジョブの実行中もアプリは操作できます。

コントロールのプロトコルは、TCP 接続ごとに UTF-8 の JSON 1 行と応答 1 つで、LF で終わります。例です。

```json
{"id":1,"token":"<file contents>","method":"command.dispatch","params":{"command":"project.info","params":{}}}
```

応答は `{"id":1,"result":...}` か `{"id":1,"error":{"code":"...","message":"..."}}` です。`command.dispatch` は、すぐに `{"result":...}` を返すか、ジョブなら `{"job":ID}` を返します。`job.get` を `{"job":ID}` で問い合わせ、その `state`、`progress`、`result`、`error` を読んでください。取り消すには、`command.dispatch` でコマンド `job.cancel` を送ります。

| メソッド | パラメーター／結果 |
|---|---|
| `commands.list` | `{}` → レジストリの定義 |
| `command.dispatch` | `{"command":"align.run","params":{}}` → 結果またはジョブ |
| `job.get` | `{"job":ID}` → ジョブの現在の状態 |
| `resources.list` / `resources.read` | `{}` / `{"uri":"florastack://project"}` → MCP 形式のリソース／内容 |
| `ui.state` | `{}` → タブ、ズーム、ビューアーの準備状態、コマ／合成結果の数 |
| `ui.setView` | 省略可能な `tab`（`stack`、`retouch`、`adjust`、`export`、`batch`、`capture`）、`frame` か `output` の ID、`zoom` |
| `ui.screenshot` | `{"path":"/absolute/path/ui.png","overwrite":false}` → PNG の完成後に、パス、幅、高さ |
| `ui.close` | `{"discardChanges":false}`。未保存の変更があるプロジェクトは、保存するか明示的に破棄する必要があります |

リクエストと応答は 24 MiB、サムネイルのデータは 4 MiB までです。接続の期限は 30 秒で、接続中のクライアントとキューのリクエストは最大 16 です。長いコマンドはジョブの ID を返すので、期限を使い切りません。変更を伴う操作の自動再試行はありません。変更中に通信がタイムアウトしたら結果は不確かなものとして扱い、再試行するかどうかを決める前に、プロジェクトやジョブの状態を確認してください。

## 画面なしでのスクリーンショット {#offscreen-screenshots}

`florastack --headless --control --control-token-file control-token` は、ウィンドウを開かず、ディスプレイサーバーも必要とせずに、同じ UI を wgpu のテクスチャに描きます。`--width 1200 --height 720` でサイズを設定します（各辺 4096 まで）。ハードウェアかソフトウェアのアダプターが必要で、Windows の WARP や Mesa の lavapipe で動きます。`ui.screenshot` は、GPU の画像ビューアーも含め、この描いたテクスチャを使います。ウィンドウのあるアプリでは、描画した表示領域を撮ります。画像を選んだら、スクリーンショットを求める前に `ui.state.ready` を待ってください。画面なしの UI は、`--language` で別の言語のタグを指定しない限り英語です（`--language es`）。`--temporary-projects FOLDER` は、名前のないプロジェクトを通常のアプリのデータフォルダーから切り離します。スクリーンショットのスクリプトはこれを使います。

README とこのガイドのスクリーンショットは、コントロールを通してスクリプトで作っています。スクリプトはコマを読み込み、位置合わせして合成し、各タブを撮ります。

```sh
cargo build -p florastack
python scripts/readme_screenshots.py --frames photos/*.JPG --name Bee
# Without --frames: an original synthetic flower, generated with NumPy
python scripts/readme_screenshots.py
```

プロジェクトとトークンは一時フォルダーに置かれ、書き出されるのはスクリーンショットだけです。`book/src/images/` に、WebP ファイル（Pillow 経由）か、`--format png` なら PNG ファイルで書き出します。撮り直す時期は [Writing the documentation](../dev/docs.md)（英語）に書いてあります。

## Python での研究用パイプライン {#python-research-pipelines}

独立したクレート `python/florastack` は [PyO3](https://pyo3.rs/) と [maturin](https://www.maturin.rs/) を使います。ソースからビルドするには、Python 3.9 以降とその開発用ライブラリ、固定した Rust ツールチェーンをインストールしてから、次のようにします。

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

配列は自分のデータを所有し、C の順で連続していて、最高精度、リニアなエンコード、合成結果の原色（RGB、またはどのコマにも含まれないピクセルがある広い構図では RGBA）を保ちます。表示用のカーブ、量子化、色変換は適用しません。`project.output(ID)` は既存の合成結果を読みます。レタッチと注釈の描画には書き出しのコマンドを使います。処理は既定で CPU で行い、`project.run("compute.set", {"device":"gpu"})` で明示的に GPU を使うよう求めます。ネイティブの処理は GIL を解放し、Ctrl+C で実行中のジョブを取り消せます。エンジンの失敗は `RuntimeError` を発生させ、不正な JSON や無効な Python の引数は Python の例外を発生させます。プロジェクトのロックを解放するには、`with` か `close()` を使ってください。`load_frames` はレジストリの `added` の ID と、`skipped` のファイルと理由を返します。読めない入力や重複した入力は `skipped` で確認してください。

`cargo xtask python` は `target/python-tests` でビルドとテストを行い、`cargo xtask ci` と、3 つのプラットフォームすべての CI に含まれます。`PYO3_PYTHON` で、Rust のビルドとテスト環境の作成に使うインタープリターを指定します。リリースにはプラットフォームごとに wheel があり（[FloraStack のインストール](install.md#python)）、`cargo xtask dist --formats wheel` で作れます。
