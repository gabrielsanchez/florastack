<!-- source: f07d17e60651 -->
# Instalar o FloraStack {#installing-florastack}

Cada versão na [página de Releases](https://github.com/gabrielsanchez/florastack/releases) traz pacotes para
Windows, macOS e Linux, a ferramenta de linha de comando sozinha e um pacote Python. Cada um está listado no
`SHA256SUMS.txt` da versão: `sha256sum --check SHA256SUMS.txt --ignore-missing` na pasta de download verifica os que
você baixou (`Get-FileHash <file>` no PowerShell mostra o hash de um arquivo para comparar a olho).

Você não precisa de GPU: o FloraStack empilha na placa de vídeo quando há uma que passe num autoteste, e na CPU caso
contrário. Pilhas de centenas de quadros de 24 megapixels funcionam numa máquina com 8 GB de memória, já que o
empilhamento mantém um quadro na memória por vez e passa o trabalho para o disco além de um
[orçamento de memória](performance.md).

## Windows {#windows}

Windows 10 e 11, em x64 ou Arm (`windows-x64` ou `windows-arm64` nos nomes dos arquivos).

- **O instalador**, `FloraStack-<version>-windows-x64.msi`, coloca o aplicativo de desktop e a ferramenta de linha de
  comando em `C:\Program Files\FloraStack`, adiciona o FloraStack ao menu Iniciar e, se você deixar essa opção
  marcada, a pasta ao `PATH`, para que `florastack-cli` funcione em qualquer terminal. Instalar uma versão mais nova
  substitui a anterior; **Configurações > Aplicativos** o desinstala.
- **O .zip portátil** contém os mesmos arquivos. Descompacte-o em qualquer lugar e execute `florastack.exe`; nada é
  instalado.

Os pacotes ainda não são assinados, então o SmartScreen do Windows pode avisar que o editor é desconhecido: escolha
**Mais informações > Executar assim mesmo**.

O aplicativo de desktop é um programa de janela. Iniciado de um terminal, ele retorna na hora e não imprime nada, a
menos que sua saída seja redirecionada (`florastack.exe --version | more`); a ferramenta de linha de comando,
`florastack-cli.exe`, é a indicada para terminais e scripts.

## macOS {#macos}

macOS 11 ou posterior, tanto em Apple silicon quanto em Intel: `FloraStack-<version>-macos-universal.dmg` contém um
único aplicativo para os dois. Abra o .dmg e arraste o FloraStack para Aplicativos. A ferramenta de linha de comando
fica dentro do aplicativo: `/Applications/FloraStack.app/Contents/MacOS/florastack-cli`, que você pode vincular no
seu `PATH`:

```sh
sudo ln -s /Applications/FloraStack.app/Contents/MacOS/florastack-cli /usr/local/bin/florastack-cli
```

Uma versão cujo aplicativo foi assinado com um Developer ID e autenticado (notarized) abre como qualquer outro
aplicativo. Uma compilação sem essa assinatura abre na primeira vez com o botão direito (ou Control-clique)
**> Abrir**, ou em **Ajustes do Sistema > Privacidade e Segurança > Abrir Mesmo Assim**.

O aplicativo inclui a libgphoto2 para o [controle da câmera](capture.md).

## Linux {#linux}

x86_64 e aarch64, em distribuições com glibc 2.35 ou mais nova (Ubuntu 22.04, Debian 12, Fedora 36 e posteriores).
Escolha o formato que o seu sistema prefere:

| Pacote | Instalação | Observações |
|---|---|---|
| `.deb` | `sudo apt install ./florastack_<version>_amd64.deb` | Debian, Ubuntu e derivados; traz a libgphoto2 para o controle da câmera |
| `.rpm` | `sudo dnf install ./florastack-<version>-1.x86_64.rpm` | Fedora, openSUSE e outras; traz a libgphoto2 |
| `.flatpak` | `flatpak install --user FloraStack-<version>-linux-x86_64.flatpak` | Qualquer distribuição com Flatpak; leva a sua própria libgphoto2; roda no runtime do freedesktop.org do Flathub |
| `.AppImage` | `chmod +x FloraStack-<version>-linux-x86_64.AppImage`, depois execute-o | Um único arquivo, nada instalado; usa a libgphoto2 do sistema, se houver |
| `.tar.gz` | Descompacte e execute `bin/florastack` | Os binários com o atalho de desktop e os ícones, para instalar à mão |

O Flatpak pode ler e gravar na sua pasta pessoal, usar a GPU e dispositivos USB, e nada mais: sem rede. Para que uma
câmera possa ser usada, o sistema precisa das regras de dispositivo da libgphoto2, que o pacote `libgphoto2` da sua
distribuição instala.

Num desktop Wayland, o aplicativo roda pelo XWayland quando há um servidor X disponível, porque soltar arquivos numa
janela Wayland nativa ainda não funciona; defina `FLORASTACK_WAYLAND=1` para usar o próprio Wayland.

## Só a ferramenta de linha de comando {#the-command-line-tool-alone}

`florastack-cli-<version>-<platform>.zip` (Windows) ou `.tar.gz` (macOS, Linux) contém a ferramenta de linha de
comando e os arquivos de licença, para servidores e scripts. [A ferramenta de linha de comando](../reference/cli.md)
(em inglês) a descreve.

## Python {#python}

O pacote Python precisa do Python 3.9 ou mais novo; um wheel por plataforma serve para todas as versões:

```sh
python -m pip install florastack-<version>-cp39-abi3-<platform>.whl
python -c "import florastack"
```

[Automação, MCP e Python](automation.md) mostra como usá-lo.

## Compilar a partir do código-fonte {#building-from-source}

Instale o [rustup](https://rustup.rs) e, no Windows, as ferramentas de build do Visual Studio C++ ("Desenvolvimento
para desktop com C++"). Num clone do repositório:

```sh
cargo run -p florastack --release        # the desktop app
cargo run -p florastack-cli --release -- --help
```

O toolchain está fixado em `rust-toolchain.toml`, e o rustup o instala na primeira compilação, que também baixa os
crates de imagem do LightCraft que o FloraStack usa. No Linux e no macOS, `--features gphoto` acrescenta o controle de
câmera embutido, com a libgphoto2 instalada pelo seu gerenciador de pacotes (`sudo apt install libgphoto2-6`,
`brew install libgphoto2`). [Packaging and releasing](../dev/packaging.md) (em inglês) descreve como os pacotes acima
são gerados.
