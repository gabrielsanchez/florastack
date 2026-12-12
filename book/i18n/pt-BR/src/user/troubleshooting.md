<!-- source: a026345b904e -->
# Solução de problemas {#troubleshooting}

Cada problema abaixo começa pelo que você vê, depois as causas habituais e o que fazer em cada caso. Olhe o resultado
a 100% (Ctrl+1): a maioria deles só aparece assim. [Escolher um método](methods.md#what-they-look-like) tem recortes do
que os métodos fazem bem e mal numa pilha real.

## Halos {#halos}

*Uma franja clara ou escura ao longo da borda do motivo, quase sempre contra um fundo desfocado.*

- **O mapa de profundidade numa borda entre perto e longe.** Cada pixel vem de um quadro, e perto de uma borda o
  quadro em que o fundo está mais nítido mostra a borda desfocada do motivo espalhada sobre ele. Empilhe por
  **Pirâmide**, cujo limite de faixa mantém cada pixel dentro do que os quadros têm ali. Ou mantenha o mapa de
  profundidade e aumente **Suavização**, ou [retoque](retouching.md) a borda a partir do quadro em que ela está mais
  nítida.
- **A pirâmide com o limite de faixa reduzido.** Volte **Limite de faixa** (em **Avançado**) para 1.
- **O véu da média ponderada.** Quadros fora de foco deixam um brilho suave em volta do motivo. Use a pirâmide, ou
  deixe de fora os quadros focados muito atrás do motivo.

## Faixas nas bordas {#edge-streaks}

*Faixas borradas, esticadas ou suaves ao longo das bordas do resultado.*

- **Enquadramento amplo.** Focar muda um pouco o campo de visão (respiração do foco), então os quadros de uma ponta da
  pilha veem mais que os da outra. Com o enquadramento **Amplo**, as bordas vêm só dos quadros que as veem, que podem
  estar todos fora de foco ali, e as partes que nenhum quadro cobre ficam transparentes. Use o enquadramento
  **Estreito** (o padrão), que recorta pela ponta mais estreita, ou **Comum**, que recorta pelo que todos os quadros
  cobrem.
- **Quadros que giraram ou se deslocaram sem ser corrigidos.** Se **Rotação** ou **Deslocamento** estiver desligado e
  a câmera se moveu, as bordas não se alinham. Ligue o termo e alinhe de novo.
- **Luz que cai em direção aos cantos** e muda com o foco. Ligue **Brilho**, que iguala o brilho de cada quadro ao do
  quadro mestre.

## Rastros de poeira {#dust-trails}

*Uma linha ou curva de pequenas manchas escuras, a mesma mancha repetida, muitas vezes numa área lisa como o céu ou o
fundo.*

A poeira no sensor está no mesmo lugar em todos os quadros. O alinhamento move os quadros para alinhar o motivo, então
as manchas de poeira caem num lugar um pouco diferente em cada um, e a pilha mostra todas elas, em fila. Os pixels
quentes fazem rastros claros do mesmo jeito.

- **Detectar poeira e pixels quentes**, em **Avançado** na aba Empilhar, encontra o que fica na mesma posição do
  sensor em todos os quadros (a partir de pelo menos 5 quadros) e o apaga antes de alinhar. Alinhe de novo depois de
  ligá-lo.
- **Confira a máscara**: `defects.export` a grava como imagem (manchas pretas sobre branco). Desenhe a sua, ou corrija
  a detectada, e importe-a com `defects.import` ou `florastack-cli stack --dust-mask mask.png`.
- **Limpe o sensor** antes da próxima sessão ([Fotografar para o empilhamento de
  foco](shooting.md#dust-and-hot-pixels)).

## Resultado desbotado {#washed-out-output}

*O resultado parece chapado, enevoado ou mais claro que os quadros.*

- **Os quadros RAW são revelados de forma linear.** O FloraStack revela os arquivos RAW em cor linear, referida à
  cena, sem a curva de tons e o "visual" que a câmera ou o revelador RAW acrescentam, que vêm depois do empilhamento.
  O resultado parece mais chapado que o JPEG da câmera: aplique a sua curva ou predefinição habitual num editor, ou
  exporte um **DNG** e revele-o no seu revelador RAW.
- **Um visualizador que ignora perfis de cor.** Um arquivo num gamut amplo (ProPhoto RGB, Rec. 2020) ou num perfil
  linear parece pálido num programa que ignora o perfil embutido. Exporte com o perfil **sRGB** para a web e para
  esses programas.
- **Um arquivo de 32 bits com faixa estendida.** Os valores guardados além do branco precisam de mapeamento de tons no
  editor; sem ele, parecem cortados ou pálidos. Desligue **Manter a faixa estendida**, ou exporte em 16 bits.
- **Névoa de quadros fora de foco.** A média ponderada mistura um pouco de cada quadro, e os quadros focados muito além
  do motivo acrescentam um véu. Deixe de fora os quadros marcados como **fora de foco**, ou use a pirâmide.

## Desvio de cor {#color-shift}

*As cores diferem das dos quadros: um tom sobre a imagem inteira, ou franjas e manchas coloridas em alguns lugares.*

- **Quadros com balanço de branco diferente.** JPEGs feitos com balanço de branco automático podem ter cada um outra
  cor, e a pilha os mistura. Ligue **Balanço de branco** em **Alinhamento** e alinhe de novo: a cor de cada quadro é
  igualada à do mestre. Da próxima vez, fixe o balanço de branco da câmera. Os quadros RAW são revelados com um só
  balanço de branco para a pilha inteira; escolha-o com `develop.set` (como fotografado, automático, ou uma
  temperatura e um matiz).
- **Decisões por canal.** **Decisões: Por canal**, da pirâmide, escolhe o detalhe de cada cor separadamente, o que
  pode desviar as cores. Use **Por luminância**, o padrão.
- **Pontinhos coloridos em áreas escuras e lisas** de uma pilha wavelet. Onde só resta ruído, como numa mancha escura
  que um quadro mostra nítida, as escolhas do método wavelet podem mudar de quadro para quadro entre pixels vizinhos,
  e o ruído de cor dos quadros aparece como pontinhos finos onde a pirâmide fica limpa. O método compara o detalhe de
  cada quadro com o seu ruído, o que afasta a maior parte disso, e **Piso de ruído** (em **Avançado**) define esse
  ruído: aumente-o para quadros ruidosos. O que sobra só aparece quando a imagem é clareada; empilhe pela pirâmide, ou
  retoque essas áreas a partir de um resultado da pirâmide, se isso importar.
- **Franjas coloridas ao longo das bordas** (aberração cromática lateral). Para quadros RAW, a etapa de revelação as
  mede e corrige por padrão (`"chromatic_aberration": "auto"`), e não encontra nada a corrigir num quadro com poucas
  bordas fortes: nesse caso, defina a correção à mão com `develop.set`. Para outros arquivos, corrija-as no revelador
  RAW antes de empilhar.
- **Cores RAW diferentes das do JPEG da câmera.** O FloraStack usa a matriz de cor da câmera, sem os estilos de cor do
  fabricante. Uma câmera sem matriz conhecida é revelada com uma alternativa neutra, que `develop.get` informa.
  Converta os arquivos para DNG, ou para TIFFs de 16 bits no seu revelador RAW, para ter as cores desse revelador.
- **A pirâmide em áreas lisas** pode mudar um pouco os tons. O **Mapa de profundidade** mantém a cor de cada pixel tal
  como um quadro a tem.

## Pilhas fora de ordem {#out-of-order-stacks}

*Muitos quadros marcados com pontuação baixa ou um limite, um alinhamento que falha no meio do caminho, ou um
resultado com faixas suaves e detalhes duplicados.*

Os quadros precisam estar na ordem do foco, de uma ponta à outra da faixa. Arquivos de dois cartões, arquivos
renomeados ou dois bracketings numa só pasta quebram essa ordem.

- **Ordenar os quadros por escala** conserta isso: focar muda a ampliação de forma constante, então as escalas dos
  quadros dão a ordem deles. Depois que os quadros estão alinhados, a aba Empilhar diz quantos não estão na ordem da
  sua ampliação e oferece **Ordenar por escala**; ou rode-o pela paleta de comandos (Ctrl+K, "Ordenar os quadros por
  escala") ou como o comando do motor `align.sortByScale`. Ele ordena os quadros e os alinha de novo, num só passo de
  desfazer, medindo antes as escalas quando a pilha ainda não está alinhada. Ele falha, sem mudar nada, quando as
  escalas diferem pouco demais para ordenar por elas, como num trilho que move o motivo em vez da câmera.
- **Arraste os quadros** na lista de quadros para pô-los em ordem à mão, depois alinhe de novo.
- **Várias pilhas numa só pasta** devem ficar separadas: **Arquivo > Importar pilhas de uma pasta…** encontra onde
  cada uma começa ([Lotes e pastas monitoradas](batch-and-watch.md#several-stacks-in-one-folder)).
- Uma pilha processada a partir da ponta errada, com quadros rejeitados por atingir um limite, pode precisar de
  **Inverter a ordem** (em **Avançado**).

## Arquivos RAW não suportados {#unsupported-raw-files}

*Um arquivo RAW é recusado com a mensagem do motor, em inglês: "files of this kind can't be decoded yet: convert them to
DNG (Adobe DNG Converter does) or to a 16-bit TIFF in your raw converter first" (ainda não é possível decodificar
arquivos deste tipo: converta-os antes para DNG ou para um TIFF de 16 bits).*

O FloraStack lê DNG, Canon CR2, CR3 e CRW, Nikon NEF e NRW, Sony ARW, Fujifilm RAF, Panasonic RW2, Pentax PEF, Olympus
ORF sem compressão, Samsung SRW e alguns outros, mas não todas as variantes de todos os formatos: os arquivos ORF
comprimidos que a maioria das câmeras Olympus e OM System grava, e o NEF de alta eficiência da Nikon, estão entre os
que ele ainda não consegue ler.

- **Converta para DNG** com o DNG Converter gratuito da Adobe, que mantém os dados RAW: o FloraStack revela DNGs como
  qualquer arquivo RAW.
- **Ou exporte TIFFs de 16 bits** do seu revelador RAW, com as mesmas configurações para todos os quadros e sem
  nitidez.
- **Ou empilhe os JPEGs da câmera** para um resultado rápido.

Um arquivo de que se diz "damaged or not a valid" (danificado ou não válido) está truncado ou corrompido: copie-o do
cartão de novo.

## Outros problemas {#other-problems}

- **Quadros marcados com movimento.** Parte do motivo se moveu entre os quadros: a perna de um inseto, uma folha ao
  vento. Reproduza a [tira de quadros](stack-tab.md#filmstrip) para ver; desmarque os quadros, ou retoque o lugar a
  partir de um quadro.
- **Um quadro marcado fora da tendência.** Numa pilha que fora isso muda suavemente de um quadro para o outro, como num
  trilho ou com passos de foco constantes, o deslocamento, a escala ou a rotação deste quadro estão longe do que os
  vizinhos preveem. Quase sempre ele está fora da ordem do foco, como o primeiro quadro dos modos de empilhamento de
  foco de algumas câmeras: **Ordenar por escala** o põe no lugar. Senão, a câmera levou uma batida, ou o alinhamento
  dele escorregou: reproduza a [tira de quadros](stack-tab.md#filmstrip) por cima dele no modo **Alinhado**, e
  desmarque-o se não se alinhar. Pilhas feitas à mão, em que todos os quadros variam, não são marcadas.
- **Pontuações baixas de correspondência** numa pilha com pouco detalhe (uma superfície lisa, uma lâmina de
  microscópio): diminua **Pontuação mínima**, em **Avançado**.
- **A GPU não é usada.** `compute.info`, ou o `CPU` da linha de status, diz por quê: nenhum adaptador, ou um que falhou
  no autoteste (cuja mensagem diz o que diferiu). Atualize o driver de vídeo e pressione **Testar a GPU** nas
  preferências.
- **O empilhamento está lento ou o computador, lento.** Veja [GPU, memória e cache](performance.md): um orçamento de
  memória maior numa máquina dedicada, menor numa ocupada, e um disco rápido para o cache.
- **Quadrados no lugar de caracteres** em nomes de arquivos ou de projetos. O FloraStack desenha as escritas que as
  suas próprias fontes não têm com as do sistema, e nenhuma das instaladas tem esses caracteres. Instale uma (no Debian
  e no Ubuntu, `fonts-noto-cjk` para chinês, japonês e coreano, e `fontconfig` se estiver faltando) e inicie o
  FloraStack de novo.
- **O aplicativo de desktop não escreve nada num terminal do Windows.** É um programa de janela: redirecione a saída
  dele (`florastack.exe --version | more`), ou use o `florastack-cli`.
- **Outra coisa.** Rode com `FLORASTACK_LOG=debug` definido para um registro detalhado na saída de erro padrão, e
  [abra uma issue](https://github.com/gabrielsanchez/florastack/issues/new/choose) com ele, o seu sistema e, se puder,
  uma amostra da pilha.
