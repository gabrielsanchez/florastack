<!-- source: 3bdf8077d354 -->
# Automação {#automation}

Todo o processamento e todas as edições do projeto usam o registro de comandos do motor. `florastack-cli commands`
imprime os nomes dos comandos, a ajuda, os exemplos, os esquemas de entrada e os esquemas de resultado. Os mesmos
comandos funcionam no MCP, no controle e no Python.

## MCP por stdio {#mcp-over-stdio}

Compile com `cargo build -p florastack-cli --release`. Configure um cliente MCP para iniciar:

```json
{"mcpServers":{"florastack":{"command":"/absolute/path/to/florastack-cli","args":["mcp"]}}}
```

No Windows, o executável tem a extensão `.exe`. O servidor usa o [SDK oficial do MCP para Rust](https://github.com/modelcontextprotocol/rust-sdk).
A saída padrão dele contém só mensagens MCP. Cada comando do registro é uma ferramenta com o nome original, o esquema
de parâmetros, o esquema de resultado e a ajuda. Por exemplo, chame `project.new` com `{}`, `project.addFrames` com
`{"paths":["/photos"]}`, `align.run` com `{}` e depois `stack.pyramid` com `{}`. As chamadas de ferramenta esperam as
tarefas e devolvem o resultado final como conteúdo estruturado e texto JSON. Os erros do motor são resultados de
ferramenta com `isError: true`, incluindo códigos de erro estáveis. Um cancelamento do MCP pede que a tarefa do motor
pare no próximo ponto de verificação. O progresso da tarefa é enviado quando o cliente fornece um token de progresso.

`florastack://project` é um recurso JSON com o projeto atual, o caminho, o indicador de alterações não salvas e as
tarefas. Os resultados com prévias em cache acrescentam `florastack://outputs/<id>/thumbnail`, com um JPEG em base64.
As URIs só se resolvem dentro do projeto atual; arquivos arbitrários não podem ser lidos como recursos. Leia o recurso
do projeto de novo depois de um comando para atualizá-lo.

Por padrão, o MCP tem um motor sem interface próprio e isolado. `--device cpu` antes de `mcp` escolhe o processamento
na CPU. Os projetos sem nome ficam na raiz de projetos temporários da CLI; salve um com `project.saveAs` para mantê-lo
em outro lugar.

## Níveis de acesso {#access-levels}

Um servidor MCP e um canal de controle dão aos clientes um de três níveis de acesso, conforme o que cada comando
declara que pode mudar (a coluna *Changes* da [referência de comandos](../reference/commands.md), em inglês):

| Nível | Os clientes podem rodar |
|---|---|
| `read` | Só consultas: nada muda, nem no projeto nem fora dele. |
| `project` | Também os comandos que mudam o projeto aberto ou a sessão (adicionar quadros, alinhar, empilhar, retocar, salvar) e que gravam na própria pasta do projeto. |
| `full` | Todos os comandos, inclusive os que gravam arquivos fora da pasta do projeto: exportações, predefinições, projetos novos, a pasta monitorada, a lixeira. O padrão. |

`florastack-cli mcp --access project` e `florastack --control --control-access project` definem o nível. Um cliente só
recebe as ferramentas do seu nível (`commands.list` deixa as outras de fora), e um comando acima dele é recusado com o
código de erro `forbidden` antes de rodar. Dos pedidos próprios do aplicativo de desktop, `ui.screenshot` exige `full`,
e `ui.close` com `discardChanges` exige `project`. Um servidor MCP ligado a um aplicativo de desktop fica sujeito aos
dois níveis, o seu e o do aplicativo.

Os níveis tratam do que muda, não do que é lido: em todos os níveis, um cliente pode ler o estado do projeto e fazer
ler arquivos que ele indica (`project.findStacks`, `preset.read`), e em `project` pode abrir qualquer pasta de projeto
e adicionar qualquer arquivo de imagem como quadro. O nível é escolha do hospedeiro, feita ao iniciar; um cliente não
pode aumentá-lo.

## Controle do aplicativo de desktop e ponte {#desktop-control-and-bridging}

Gere um arquivo de token com Python (ou um gerador aleatório criptográfico equivalente):

```sh
python -c "import os,secrets; f=open(os.open('control-token',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w'); f.write(secrets.token_hex(32)); f.close()"
florastack --control --control-token-file control-token
```

Mantenha esse arquivo privado. No Windows, use uma pasta/ACL privada do usuário. O aplicativo imprime
`control: 127.0.0.1:PORT` na saída de erro, sem o token. `--control-port PORT` escolhe uma porta fixa; zero escolhe uma
porta disponível. O aplicativo empacotado para Windows é um programa gráfico sem console, então num terminal essa linha
só aparece quando a saída de erro é redirecionada (`florastack.exe --control ... 2> control.txt`, ou um pipe, como
`scripts/readme_screenshots.py` a lê); ou fixe a porta com `--control-port`. O controle fica desativado a menos que
`--control` seja passado. Ele sempre se liga ao loopback IPv4; os clientes só aceitam endereços de loopback numéricos.
Não há servidor HTTP. A autenticação é exigida em todo pedido, antes que ele chegue à thread da interface. O token dá
as mesmas capacidades sobre arquivos locais, projetos e dispositivos que os comandos do motor, dentro do nível de
acesso com que o aplicativo foi iniciado (`--control-access`, acima).

Para ligar o MCP a esse aplicativo, inicie:

```sh
florastack-cli mcp --connect 127.0.0.1:PORT --token-file control-token
```

As ferramentas, os recursos e as tarefas passam então a usar o motor e o histórico de desfazer do aplicativo. O
aplicativo continua respondendo durante as tarefas.

O protocolo de controle é uma linha JSON em UTF-8 e uma resposta por conexão TCP, terminando com LF. Por exemplo:

```json
{"id":1,"token":"<file contents>","method":"command.dispatch","params":{"command":"project.info","params":{}}}
```

A resposta é `{"id":1,"result":...}` ou `{"id":1,"error":{"code":"...","message":"..."}}`.
`command.dispatch` devolve `{"result":...}` imediatamente ou `{"job":ID}` para uma tarefa. Consulte `job.get` com
`{"job":ID}`; leia `state`, `progress`, `result` e `error`. Cancele por `command.dispatch` com o comando `job.cancel`.

| Método | Parâmetros / resultado |
|---|---|
| `commands.list` | `{}` → definições do registro |
| `command.dispatch` | `{"command":"align.run","params":{}}` → resultado ou tarefa |
| `job.get` | `{"job":ID}` → estado atual da tarefa |
| `resources.list` / `resources.read` | `{}` / `{"uri":"florastack://project"}` → recursos/conteúdos no formato do MCP |
| `ui.state` | `{}` → aba, zoom, prontidão do visualizador, número de quadros/resultados |
| `ui.setView` | `tab` opcional (`stack`, `retouch`, `adjust`, `export`, `batch`, `capture`), ID de `frame` ou de `output`, e `zoom` |
| `ui.screenshot` | `{"path":"/absolute/path/ui.png","overwrite":false}` → caminho, largura e altura depois que o PNG está completo |
| `ui.close` | `{"discardChanges":false}`; projetos com alterações exigem salvar ou descartar explicitamente |

Pedidos e respostas são limitados a 24 MiB; as miniaturas, a 4 MiB. Uma conexão tem um prazo de 30 segundos, com no
máximo 16 clientes conectados/pedidos na fila. Os comandos longos devolvem IDs de tarefa para não consumir o prazo. Não
há novas tentativas automáticas de alterações. Trate um tempo esgotado do transporte durante uma alteração como um
resultado incerto e examine o estado do projeto/da tarefa antes de decidir tentar de novo.

## Capturas de tela fora da tela {#offscreen-screenshots}

`florastack --headless --control --control-token-file control-token` roda a mesma interface numa textura wgpu, sem
abrir uma janela nem precisar de um servidor gráfico. `--width 1200 --height 720` define as dimensões (até 4096 por
lado). É preciso um adaptador de hardware ou de software; o WARP do Windows e o lavapipe do Mesa funcionam.
`ui.screenshot` usa essa textura renderizada, incluindo o visualizador de imagens na GPU. Num aplicativo com janela,
ele captura a área renderizada. Espere `ui.state.ready` depois de escolher uma imagem antes de pedir a captura dela. A
interface fora da tela fica em inglês, a menos que `--language` dê a etiqueta de outro idioma (`--language es`).
`--temporary-projects FOLDER` isola os projetos sem nome da pasta de dados normal do aplicativo; o script de capturas
de tela o usa.

As capturas de tela do README e deste guia são feitas por um script pelo controle, que carrega, alinha e empilha os
quadros e captura cada aba:

```sh
cargo build -p florastack
python scripts/readme_screenshots.py --frames photos/*.JPG --name Bee
# Without --frames: an original synthetic flower, generated with NumPy
python scripts/readme_screenshots.py
```

O projeto e o token ficam numa pasta temporária; só as capturas são gravadas, em `book/src/images/`, como arquivos WebP
(pelo Pillow) ou PNG com `--format png`. [Writing the documentation](../dev/docs.md) (em inglês) diz quando refazê-las.

## Pipelines de pesquisa em Python {#python-research-pipelines}

O crate separado `python/florastack` usa [PyO3](https://pyo3.rs/) e [maturin](https://www.maturin.rs/). Para compilar
a partir do código-fonte, instale o Python 3.9+ com a biblioteca de desenvolvimento e o conjunto de ferramentas Rust
fixado, e então:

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

Os arrays são donos dos seus dados, são contíguos em C e mantêm a precisão total, a codificação linear e as primárias
do resultado (RGB, ou RGBA para o enquadramento amplo com pixels não cobertos). Nenhuma curva de exibição, quantização
ou conversão de cor é aplicada. `project.output(ID)` lê um resultado empilhado existente. O desenho de retoques e
anotações usa os comandos de exportação. O processamento usa a CPU por padrão; `project.run("compute.set",
{"device":"gpu"})` pede explicitamente o uso da GPU. O trabalho nativo libera o GIL, e Ctrl+C cancela uma tarefa em
execução. As falhas do motor geram `RuntimeError`; JSON malformado e argumentos Python inválidos geram exceções do
Python. Use `with` ou `close()` para liberar os bloqueios do projeto. `load_frames` devolve os IDs `added` do registro
e os arquivos/motivos `skipped`; confira `skipped` para entradas ilegíveis ou duplicadas.

`cargo xtask python` compila e testa em `target/python-tests`, e faz parte do `cargo xtask ci` e da CI nas três
plataformas. `PYO3_PYTHON` escolhe um interpretador específico para as compilações Rust e a criação do ambiente de
testes. As versões publicadas levam um wheel por plataforma ([Instalar o FloraStack](install.md#python)), e
`cargo xtask dist --formats wheel` compila um.
