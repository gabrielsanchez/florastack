<!-- source: 7332d71425e2 -->
# Integração com editores de fotos {#photo-editor-integrations}

O plugin do Lightroom Classic e o script do darktable renderizam as fotos selecionadas com as suas edições, empilham
os TIFFs renderizados pela CLI e importam um resultado ao lado dos originais. Outros editores podem passar arquivos
para o aplicativo de desktop ou usar a receita da CLI abaixo. Uma predefinição salva controla os parâmetros de
alinhamento e de empilhamento; o seletor de método da integração escolhe pirâmide, mapa de profundidade, média
ponderada ou wavelet.

## Compilar e instalar {#build-and-install}

Compile os dois executáveis e prepare as integrações a partir da raiz do repositório:

```sh
cargo build -p florastack -p florastack-cli --release
python scripts/package_integrations.py
```

O script de empacotamento precisa do Python 3.11+ (só a biblioteca padrão) e lê a identidade do produto em
`branding.toml`. Ele cria `target/integrations/`, com `FloraStack.lrplugin/`, `darktable/` e a entrada de desktop.
`--out FOLDER` escolhe outro destino. Copie os pacotes gerados para um lugar permanente antes de ativá-los; as pastas
de origem sozinhas não têm a identidade gerada nem os módulos de ponte compartilhados. Os caminhos abaixo usam os
nomes atuais de `branding.toml`.

### Lightroom Classic (Windows e macOS) {#lightroom-classic-windows-and-macos}

Siga as [instruções de instalação do plugin](https://github.com/gabrielsanchez/florastack/blob/main/packaging/lightroom/README.md)
(em inglês). No diálogo Export, escolha **Export To > FloraStack**, informe o caminho absoluto de `florastack-cli.exe`
no Windows ou de `florastack-cli` no macOS, e escolha uma predefinição e um método. Os aplicativos gráficos podem ter
um `PATH` diferente do terminal, então use um caminho absoluto para o executável. As predefinições aceitam
`builtin:insect-macro`, `builtin:product-shot`, `builtin:landscape`, `builtin:microscope` ou o nome absoluto de um
arquivo TOML. Salve esses campos como uma predefinição de exportação do Lightroom para reutilizá-los.

Selecione pelo menos duas fotos na ordem do foco. A exportação sempre usa TIFFs sRGB de tamanho total, 16 bits e
compressão ZIP, inclui os metadados embutidos e desativa a nitidez de saída e as marcas d'água. O plugin espera cada
renderização antes de empilhar. O TIFF terminado é adicionado ao catálogo e empilhado abaixo do primeiro original. Fotos
de várias pastas são permitidas; o primeiro original determina a pasta do resultado e a origem dos metadados. O
Lightroom na nuvem não suporta esses plugins Lua.

O serviço usa o [ciclo de vida dos provedores de exportação](https://developer.adobe.com/lightroom-classic/)
documentado pela Adobe (em inglês). Ele exige o SDK 6 ou mais recente; a compatibilidade real com o aplicativo ainda
precisa das verificações manuais abaixo. Filtros de exportação de terceiros adicionais podem mudar os pixels e os
metadados renderizados; desative-os para uma pilha reproduzível.

### darktable (versões de desktop com Lua) {#darktable-lua-enabled-desktop-builds}

Copie o conteúdo de `target/integrations/darktable/`, gerado, para a pasta `lua/` dentro da pasta de configuração do
darktable. A estrutura resultante é:

```text
lua/
  florastack.lua
  florastack/
    Branding.lua
    Bridge.lua
```

A pasta de configuração costuma ser `~/.config/darktable` no Linux, `~/.config/darktable` no macOS ou
`%LOCALAPPDATA%\darktable` no Windows; inicie com `darktable -d lua` para diagnosticar o carregamento, e use a pasta de
configuração que a sua instalação indicar, se for diferente. Acrescente esta linha a `luarc` nessa pasta de
configuração e reinicie o darktable:

```lua
require "florastack"
```

Em **Preferences > Lua options**, defina o executável da CLI, a predefinição e o método. No painel de exportação,
escolha **Stack with FloraStack** como destino de armazenamento, **TIFF** como formato, um perfil de saída consistente
(sRGB é uma escolha portável), e inclua EXIF, IPTC e XMP nas opções de metadados. Selecione pelo menos dois quadros e
exporte. O script força a saída em 16 bits e dimensões ilimitadas antes de renderizar. Só TIFF é oferecido. Ele ordena
os caminhos originais lexicamente, depois os IDs das imagens para desempatar, e numera os TIFFs preparados nessa ordem,
qualquer que seja a ordem em que as exportações terminam. Use nomes de arquivo com zeros à esquerda que sigam a ordem
do foco, e uma edição/um perfil consistentes em toda a seleção. Ele importa o resultado bem-sucedido e o agrupa com o
primeiro original. Em caso de falha, informa um erro no darktable e deixa o diagnóstico.

Este é um script original que usa a [API de armazenamento](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.register_storage/),
os [parâmetros de TIFF](https://docs.darktable.org/lua/stable/lua.api.manual/types/dt_imageio_module_format_data_tiff/)
e a [importação no banco de dados](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.database/)
documentados (em inglês). Nenhuma implementação do darktable nem código de scripts Lua existentes foi usado. As versões
em sandbox precisam poder executar a CLI e ler/gravar as pastas das fotos selecionadas.

## Arquivos, metadados e falhas {#files-metadata-and-failures}

Para um original chamado `near.raw`, o resultado é `near-stacked.tif` ao lado dele. Uma nova execução escolhe
`near-stacked-2.tif`, e assim por diante. Os resultados, arquivos laterais e pastas de entrada existentes são
preservados. A pasta irmã `near-stacked-inputs/` contém os TIFFs renderizados numerados, `cli.log` (a saída de erro) e
`result.json` (a saída padrão, incluindo o caminho do projeto salvo pela CLI). Só os TIFFs preparados nessa execução
são passados para a CLI, então resultados existentes e fotos sem relação não podem virar quadros de entrada extras.
Uma falha da CLI, uma exportação incompleta ou um resultado ausente impedem a importação; uma falha na importação
deixa o TIFF terminado disponível para importar à mão. Os originais nunca são modificados.

O motor copia o EXIF/IPTC/XMP embutido da primeira entrada e acrescenta os seus metadados de software e de número de
quadros. Os campos que existem só no catálogo precisam antes ser incluídos pela exportação TIFF do editor. A CLI grava
um TIFF de 16 bits com o seu perfil de saída padrão e um arquivo lateral de reprodutibilidade `.tif.json`. O comando
`stack` da CLI usa as configurações de processamento da predefinição escolhida; a profundidade de saída explícita e a
especificação padrão de exportação TIFF dele têm precedência sobre o grupo `[output]` da predefinição.

Mantenha a pasta `-inputs/` enquanto precisar reabrir o projeto salvo ou rodar `florastack-cli reproduce`: esses
registros se referem aos quadros renderizados. Quando só precisar do TIFF terminado, você mesmo pode remover a pasta
de entradas dele. Execuções que falharam ou foram canceladas podem manter uma pasta de entradas parcial. Não remova as
entradas enquanto a CLI estiver rodando. O Lightroom libera as suas próprias renderizações temporárias depois da
exportação; o darktable gerencia as suas exportações temporárias separadamente das nossas cópias mantidas. No Windows,
o script do darktable também mantém `stack.cmd` nessa pasta, contornando a
[restrição documentada sobre vários argumentos entre aspas](https://docs.darktable.org/lua/stable/lua.scripts.api.manual/dtutils.system/windows_command/)
(em inglês) da API de processos dele sem uma biblioteca Lua extra.

Os editores continuam respondendo enquanto as suas APIs de processos documentadas esperam a CLI. Os botões Cancelar
deles não conseguem encerrar um processo filho já em execução: espere ele terminar. O Lightroom verifica o
cancelamento antes de chamar a CLI e de novo antes de importar; o darktable recusa conjuntos de exportação
incompletos. Use o aplicativo avulso quando precisar cancelar de forma interativa durante o empilhamento.

Todos os argumentos do shell vão entre aspas. Os caminhos POSIX podem incluir espaços, aspas, cifrões e pontuação do
shell. No Windows, os argumentos que contêm `%`, `!`, `"` ou `^` são rejeitados, porque o `cmd.exe` pode
reinterpretá-los; use outro caminho ou a CLI diretamente. NULs e quebras de linha são recusados em todas as
plataformas.

## digiKam e o Abrir com genérico {#digikam-and-generic-open-with}

No Linux, ponha o executável de desktop no `PATH` e instale a entrada gerada:

```sh
mkdir -p ~/.local/share/applications
cp target/integrations/io.github.gabrielsanchez.FloraStack.desktop ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

Selecione vários arquivos no digiKam ou num gerenciador de arquivos e use **Abrir com > Open with FloraStack**. A
entrada usa `%F`, passando todos os arquivos locais para um único processo de desktop. O aplicativo os carrega num só
projeto temporário; alinhe, empilhe e exporte no aplicativo. No Windows/macOS, escolha o executável/aplicativo de
desktop com a ação Abrir com do editor, ou passe os arquivos selecionados na linha de comando dele. A disponibilidade e
o comportamento com seleção múltipla dependem do editor. O Abrir com passa os arquivos existentes; para incluir ajustes
do editor ainda não gravados, exporte antes cópias em TIFF.

Para empilhar sem supervisão, exporte uma seleção para uma pasta nova de TIFFs de 16 bits em tamanho total, com um
perfil ICC comum e metadados embutidos. Use nomes de arquivo na ordem do foco. Ponha o resultado fora dessa pasta para
que as entradas futuras não fiquem ambíguas:

```sh
florastack-cli stack "/photos/bee-rendered" --preset builtin:insect-macro --method pyramid --depth 16 --out "/photos/bee-stacked.tif"
```

Ou passe arquivos explícitos na ordem do foco:

```sh
florastack-cli stack "/photos/near.tif" "/photos/far.tif" --preset "/presets/macro.toml" --method depthmap --depth 16 --out "/photos/stack.tif"
```

Confira o código de saída 0 e a existência do resultado antes de importá-lo de volta no editor. Resultados existentes
são recusados. No PowerShell, chame um executável absoluto com
`& 'C:\Program Files\FloraStack\florastack-cli.exe' stack ...`. A entrada de desktop abre um projeto para trabalho
interativo; estas receitas produzem o TIFF terminado.

## LightCraft {#lightcraft}

O LightCraft documenta **Settings > General > External Editing** e **Photo > Edit In > Edit in Other Editor** nas suas
[notas de versão](https://github.com/storytold/lightcraft/blob/main/docs/whats-new.md) (em inglês). Escolha ali
TIFF/16 bits ao passar cópias reveladas individuais para outro editor. Esse fluxo por foto não estabelece uma passagem
de seleção de vários quadros nem a importação automática de um resultado de pilha com outro nome. Para uma pilha de
foco inteira, exporte a seleção como TIFFs numerados e use o Abrir com ou a receita da CLI acima, e depois importe o
resultado no LightCraft.

Para a automação, o LightCraft oferece um [servidor MCP](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md)
(em inglês). Inicie `lightcraft-cli mcp /photos/shoot` para uma sessão sem interface, ou inicie o aplicativo de
desktop com `lightcraft --control 7980` e ligue-o com `lightcraft-cli mcp --connect 127.0.0.1:7980`. Consulte a ajuda
da versão instalada para as opções do canal de controle. Use um único dono da biblioteca por vez; ligue-se ao
aplicativo aberto quando ele já for o dono da biblioteca.

Um cliente MCP que pode executar processos locais consegue orquestrar a ida e volta:

1. Use `query_photos` do LightCraft para identificar os quadros, ordene os IDs deles pelo foco e exporte cada um por
   `export`, por exemplo
   `{"id": 42, "path": "/photos/bee-rendered/000001.tif", "format": "tiff", "bitDepth": 16, "colorSpace": "srgb"}`.
   Exporte todos os quadros em tamanho total para uma pasta nova e espere cada resultado.
2. Rode a receita da CLI do FloraStack com essa pasta e a predefinição escolhida; espere o código de saída 0. O
   servidor MCP do LightCraft oferece comandos de fotos; o orquestrador cuida da chamada local à CLI.
3. Chame `import` do LightCraft com `{"paths": ["/photos/bee-stacked.tif"]}`. Revise os metadados e agrupe o
   resultado com os originais no LightCraft.

A receita MCP usa os parâmetros auxiliares documentados atualmente pelo LightCraft. Descubra as ferramentas e a ajuda
dos comandos na versão instalada antes de automatizá-la. O nosso próprio [servidor MCP](automation.md) também está
disponível para clientes que preferem os comandos do motor a iniciar `stack`.

As verificações automáticas das integrações, e o que verificar à mão em cada editor antes de dá-las por testadas,
estão em [Manual release checks](../dev/manual-checks.md#photo-editor-integrations) (em inglês).
