<!-- source: f07d17e60651 -->
# FloraStack のインストール {#installing-florastack}

[Releases ページ](https://github.com/gabrielsanchez/florastack/releases)の各リリースには、Windows、macOS、Linux 用のパッケージ、コマンドラインツール単体、Python パッケージがあります。どれもリリースの `SHA256SUMS.txt` に載っています。ダウンロードフォルダーで `sha256sum --check SHA256SUMS.txt --ignore-missing` を実行すると、ダウンロードしたものを検証できます（PowerShell では `Get-FileHash <file>` でファイルのハッシュが表示されるので、目で比べられます）。

GPU は不要です。FloraStack は、自己診断に合格するグラフィックカードがあればそれで合成し、なければ CPU で合成します。合成ではメモリに置くコマを 1 枚ずつにし、[メモリ予算](performance.md)を超える分の処理はディスクに回すので、2400 万画素のコマ数百枚のスタックも 8 GB のメモリのマシンで扱えます。

## Windows {#windows}

Windows 10 と 11、x64 または Arm（ファイル名の `windows-x64` または `windows-arm64`）。

- **インストーラー** `FloraStack-<version>-windows-x64.msi` は、デスクトップアプリとコマンドラインツールを `C:\Program Files\FloraStack` に置き、FloraStack をスタートメニューに追加します。オプションをオンのままにすれば、フォルダーを `PATH` に追加し、どのターミナルでも `florastack-cli` が使えるようになります。新しいバージョンをインストールすると古いバージョンが置き換わります。アンインストールは **設定 > アプリ** から行います。
- **ポータブル版の .zip** には同じファイルが入っています。好きな場所に展開して `florastack.exe` を実行してください。何もインストールされません。

パッケージにはまだ署名がないため、Windows SmartScreen が発行元不明の警告を出すことがあります。その場合は **詳細情報 > 実行** を選んでください。

デスクトップアプリはウィンドウ型のプログラムです。ターミナルから起動するとすぐに戻り、出力をリダイレクトしない限り（`florastack.exe --version | more`）何も表示しません。ターミナルやスクリプトで使うのはコマンドラインツール `florastack-cli.exe` です。

## macOS {#macos}

macOS 11 以降。Apple シリコンでも Intel でも動きます。`FloraStack-<version>-macos-universal.dmg` には両方に対応した 1 つのアプリが入っています。.dmg を開いて FloraStack をアプリケーションフォルダーにドラッグしてください。コマンドラインツールはアプリの中の `/Applications/FloraStack.app/Contents/MacOS/florastack-cli` にあり、`PATH` にリンクできます。

```sh
sudo ln -s /Applications/FloraStack.app/Contents/MacOS/florastack-cli /usr/local/bin/florastack-cli
```

Developer ID で署名され公証されたアプリのリリースは、他のアプリと同じように開けます。この署名のないビルドは、初回は右クリック（または Control キーを押しながらクリック）して **> 開く** を選ぶか、**システム設定 > プライバシーとセキュリティ > このまま開く** で開きます。

アプリには[カメラ制御](capture.md)用の libgphoto2 が含まれています。

## Linux {#linux}

x86_64 と aarch64、glibc 2.35 以降のディストリビューション（Ubuntu 22.04、Debian 12、Fedora 36 以降）。お使いのシステムに合った形式を選んでください。

| パッケージ | インストール | 備考 |
|---|---|---|
| `.deb` | `sudo apt install ./florastack_<version>_amd64.deb` | Debian、Ubuntu とその派生。カメラ制御用の libgphoto2 も入ります |
| `.rpm` | `sudo dnf install ./florastack-<version>-1.x86_64.rpm` | Fedora、openSUSE など。libgphoto2 も入ります |
| `.flatpak` | `flatpak install --user FloraStack-<version>-linux-x86_64.flatpak` | Flatpak のあるすべてのディストリビューション。独自の libgphoto2 を同梱。Flathub の freedesktop.org ランタイムで動きます |
| `.AppImage` | `chmod +x FloraStack-<version>-linux-x86_64.AppImage` のあと実行 | ファイル 1 つで、何もインストールしません。システムに libgphoto2 があればそれを使います |
| `.tar.gz` | 展開して `bin/florastack` を実行 | デスクトップエントリーとアイコン付きのバイナリ。手動でインストールします |

Flatpak に許可されているのは、ホームフォルダーの読み書き、GPU と USB デバイスの使用だけです。ネットワークは使いません。カメラを使えるようにするには、ホストに libgphoto2 のデバイスルールが必要で、これはディストリビューションの `libgphoto2` パッケージがインストールします。

Wayland のデスクトップでは、X サーバーが使えるならアプリは XWayland 経由で動きます。ネイティブの Wayland ウィンドウへのファイルのドロップがまだ動かないためです。Wayland そのものを使うには `FLORASTACK_WAYLAND=1` を設定してください。

## コマンドラインツール単体 {#the-command-line-tool-alone}

`florastack-cli-<version>-<platform>.zip`（Windows）または `.tar.gz`（macOS、Linux）には、サーバーやスクリプト向けに、コマンドラインツールとライセンスファイルが入っています。詳しくは[コマンドラインツール](../reference/cli.md)（英語）を参照してください。

## Python {#python}

Python パッケージには Python 3.9 以降が必要です。プラットフォームごとに 1 つの wheel がすべてのバージョンに対応します。

```sh
python -m pip install florastack-<version>-cp39-abi3-<platform>.whl
python -c "import florastack"
```

使い方は[自動化、MCP、Python](automation.md) にあります。

## ソースからビルドする {#building-from-source}

[rustup](https://rustup.rs) をインストールし、Windows では Visual Studio C++ ビルドツール（「C++ によるデスクトップ開発」）もインストールします。リポジトリのクローンで次を実行します。

```sh
cargo run -p florastack --release        # the desktop app
cargo run -p florastack-cli --release -- --help
```

ツールチェーンは `rust-toolchain.toml` で固定されていて、最初のビルドで rustup がインストールします。このビルドでは、FloraStack が使う LightCraft の画像クレートもダウンロードされます。Linux と macOS では、`--features gphoto` でカメラ制御を組み込めます。libgphoto2 はパッケージマネージャーでインストールします（`sudo apt install libgphoto2-6`、`brew install libgphoto2`）。上のパッケージの作り方は [Packaging and releasing](../dev/packaging.md)（英語）にあります。
