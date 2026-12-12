<!-- source: b62c35c094b4 -->
# Lotes e pastas monitoradas {#batch-and-watch-folders}

Duas maneiras de empilhar sem ficar na aba Empilhar: um **lote** empilha cada pilha de uma pasta, uma depois da outra,
e uma **pasta monitorada** empilha uma pilha enquanto ela é fotografada, à medida que cada foto chega. Os dois tiram as
configurações de uma [predefinição](export.md#presets), e os dois estão no aplicativo de desktop (as abas **Lote** e
**Captura**) e na ferramenta de linha de comando (`batch` e `watch`).

## Várias pilhas numa pasta {#several-stacks-in-one-folder}

Um dia de fotos costuma deixar várias pilhas numa só pasta. **Arquivo > Importar pilhas de uma pasta…** encontra onde
uma pilha termina e a seguinte começa, e as lista; escolha uma para adicionar seus quadros. Ele observa o que muda
entre arquivos consecutivos: um intervalo no horário de captura, outra cena, um salto no enquadramento ou na
ampliação. `project.findStacks` faz o mesmo como comando do motor.

## Lote {#batch}

A aba **Lote** recebe uma pasta de pilhas, uma pasta de resultados e uma predefinição, e **Executar o lote** empilha
cada uma:

- **Uma pasta de pastas de pilhas**: cada subpasta imediata é uma pilha.
- **Uma pasta de quadros**: ela é dividida em pilhas como acima.

Cada pilha vira um projeto com nome e um arquivo de resultado na pasta de resultados, conforme as configurações de
saída da predefinição (um TIFF de 16 bits, a menos que digam outra coisa, com os mapas e quadros alinhados que
pedirem). O método é o da aba Empilhar. O `summary.csv` na pasta de resultados registra cada pilha: o número de
quadros, o método, o tempo de processamento, os avisos de alinhamento (entre eles, quadros que se moveram ou estavam
fora de foco), o projeto, o resultado e qualquer erro. Uma pilha que falha é registrada e o lote continua.

Pela linha de comando:

```sh
florastack-cli batch --in stacks --out results --preset builtin:insect-macro --method depthmap
```

A pasta de resultados precisa estar fora da entrada e ser nova: arquivos existentes e um `summary.csv` existente são
recusados, e nada aparece ali até o lote publicá-lo, então um lote cancelado não deixa nada gravado pela metade.
`--template` dá nome aos arquivos de resultado (padrão `{stack}-{method}-{range}.tif`): `{stack}` é o nome da pilha,
`{method}` o método, `{first}` e `{last}` os nomes de arquivo do primeiro e do último quadro, `{range}` os dois
juntos, `{date}` a data de processamento (`YYYY-MM-DD`, UTC) e `{params}` as configurações do método. O comando sai
com o código 1 quando alguma pilha falhou.

### Um lote interrompido {#an-interrupted-batch}

Até publicar, um lote trabalha numa pasta `.queue` dentro da pasta de resultados, e registra ali cada pilha que
terminou. Quando o lote é interrompido (o computador travou ou ficou sem energia, o processo foi encerrado ou um erro o
parou), execute-o de novo com a mesma entrada, pasta de resultados, predefinição, método e modelo de nome: ele continua
a partir da primeira pilha que não tinha terminado, e o `resumed` do resultado diz quantas ele manteve. Executado com
outras configurações, ele recusa e diz por quê; `--restart` (`restart` em `batch.run`) descarta o trabalho do lote
interrompido e começa de novo. Cancelar um lote descarta o trabalho dele, como pedido.

## Pasta monitorada {#watch-folder}

Uma pasta monitorada empilha uma pilha enquanto ela é fotografada: cada foto que chega à pasta é lida, alinhada às
anteriores e empilhada numa prévia contínua, e quando nenhuma foto nova chega por um tempo, a pilha é finalizada com
qualidade total e salva. É a maneira de empilhar com a câmera conectada ao computador, em todas as plataformas;
[Captura](capture.md) mostra como apontar o software de tethering da câmera para a pasta.

Na aba **Captura**, escolha a pasta monitorada, uma pasta de resultados separada e uma predefinição, e depois
**Monitorar a pasta e empilhar**. Pela linha de comando:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Como ele decide que uma foto chegou:

- Um arquivo precisa manter o tamanho e a data de modificação durante o intervalo de **estabilização**
  (`--settle-ms`, um segundo por padrão), ser decodificado e continuar inalterado enquanto é lido. Um arquivo que
  ainda está sendo gravado é tentado de novo mais tarde. Nomes temporários são ignorados até o arquivo ser renomeado
  com uma extensão de imagem.
- O monitor desperta com os eventos de arquivo do sistema e também verifica a pasta regularmente, então
  compartilhamentos de rede e pastas sem eventos também funcionam. Ele monitora os arquivos da própria pasta, não as
  subpastas, e inclui as fotos que já estão lá.
- A captura espera a primeira foto e termina quando nenhuma foto nova ou alterada chegou durante o tempo de
  **inatividade** (`--idle`, 5 segundos por padrão), contado a partir do momento em que a prévia da última foto fica
  pronta, por mais que tenha demorado: defina-o maior que o tempo entre as fotos, contando exposição e transferência.
  Uma foto substituída depois de lida para a captura com um erro.

Uma predefinição com o alinhamento desativado (`[align]` `enabled = false`, ou `--no-align` para
`florastack-cli stack`) empilha lotes e capturas como foram fotografados: cada quadro só é verificado para ter o
tamanho da pilha ([Dispensar o alinhamento](stack-tab.md#skipping-alignment)).

Ao terminar, os quadros são alinhados de novo como um todo, e o projeto, o TIFF empilhado, uma prévia, o
`summary.csv` e o `captures.json` (quais quadros cada captura tomou) são salvos na pasta de resultados (por padrão,
uma pasta ao lado da monitorada, chamada `<folder>-stacked`). Com `--json-progress`, o evento de cada atualização
traz o caminho e o número de quadros da prévia contínua (`job.preview.path`, `job.preview.frames`), para que outros
programas a mostrem.

### Várias pilhas numa sessão {#several-stacks-in-one-session}

Cada monitoramento faz uma pilha. Para fotografar uma pilha atrás da outra na mesma pasta, mantenha o monitoramento
armado:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --captures 0
```

`--captures N` faz N pilhas, uma depois da outra, cada uma iniciada pela próxima foto depois que a anterior terminou;
`0` continua monitorando até o processo ser parado (Ctrl+C), o que deixa a pilha em andamento para o próximo
monitoramento retomar (abaixo). Cada pilha deixa de fora as fotos das anteriores, é numerada depois delas
(`capture-capture`, `capture-capture-2`, …) e acrescenta sua linha ao `summary.csv`. `--append` junta um novo
monitoramento às pilhas que já estão numa pasta de resultados da mesma forma (`append` em `watch.run`).

### Uma captura interrompida {#an-interrupted-capture}

Uma captura registra cada foto que toma na pasta `.queue` da pasta de resultados. Quando ela é interrompida (uma
falha, uma queda de energia, um processo parado), execute o monitoramento de novo com as mesmas pastas, predefinição,
método e modelo de nome: ele abre a captura onde estava, com as fotos de que já tinha feito prévia, toma as que
chegaram desde então e termina quando passa o tempo de inatividade. Uma foto alterada ou removida desde então o para
com um erro; `--restart` começa a captura do zero. Parar um monitoramento pela aba Captura, o que o cancela, descarta a
captura em andamento.
