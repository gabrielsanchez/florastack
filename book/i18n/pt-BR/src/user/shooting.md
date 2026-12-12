<!-- source: 796dbd38ac05 -->
# Fotografar para o empilhamento de foco {#shooting-for-focus-stacking}

A maioria dos problemas de empilhamento começa na câmera. Uma pilha cujos quadros se sobrepõem em foco, têm a mesma
exposição e ficam parados empilha limpa por qualquer método; uma com lacunas, oscilação de luz ou um objeto que se
move deixa faixas, manchas e fantasmas que nenhuma configuração consegue reparar de todo. Este capítulo reúne o que faz
a diferença.

## Cubra toda a profundidade, com sobreposição {#cover-the-whole-depth-with-overlap}

Cada quadro é nítido numa fatia fina do objeto. Fatias consecutivas precisam se sobrepor, ou o resultado terá faixas
suaves entre elas: uma listra de borrão atravessando uma perna, um anel ao redor do centro de uma flor.

- **Comece na frente, termine atrás.** Comece um pouco à frente do ponto mais próximo que você quer nítido e termine
  um pouco atrás do mais distante. Os quadros extras em cada ponta custam pouco: o alinhamento os sinaliza como
  **fora de foco**, e você pode desmarcá-los.
- **Escolha o passo.** Com o bracketing de foco de uma câmera, use um passo pequeno (um "diferencial de foco" mais fino)
  em alta ampliação e um maior para produtos e paisagens; pequeno demais só custa quadros e tempo, grande demais deixa
  faixas. Com um trilho, a **Calculadora de passo por difração** na [aba Captura](capture.md#physical-step-calculator)
  dá um passo com 50% de sobreposição a partir da ampliação e da abertura: a 1:1 e f/4, cerca de 70 µm; a 5:1 e
  f/2.8, cerca de 12 µm.
- **Confira a primeira pilha.** Olhe o resultado a 100% em busca de faixas suaves e diminua o passo se encontrar
  alguma.

## Abertura: não feche o diafragma para ganhar profundidade {#aperture-dont-stop-down-to-gain-depth}

O empilhamento dá a profundidade de campo; deixe a abertura dar a nitidez. A maioria das lentes é mais nítida dois ou
três pontos abaixo da abertura máxima. Em ampliações macro, a abertura *efetiva* é maior que a marcada, pela ampliação
mais um: f/8 marcado a 1:1 se comporta como f/16, e a difração amolece todos os quadros. Em vez de fechar a abertura
para cobrir o objeto em menos quadros, fotografe mais quadros numa abertura mais nítida. A calculadora de passo
informa o tamanho do borrão de difração em pixels: abaixo de dois pixels, o sensor o resolve; acima de vários, o
detalhe fino se perde na difração, seja qual for o empilhamento.

## Mantenha a exposição e a cor constantes {#keep-exposure-and-color-constant}

- **Exposição manual.** Fixe a abertura, a velocidade do obturador e o ISO, para que todos os quadros tenham o mesmo
  brilho. O termo **Brilho** do alinhamento corrige pequenas diferenças (uma luz que pisca, um flash que varia), não
  uma câmera que muda a exposição entre quadros.
- **Balanço de branco fixo** para JPEGs: com o balanço de branco automático, cada quadro pode sair de uma cor
  diferente. Os arquivos RAW são revelados juntos com um único balanço de branco para a pilha toda, então não têm esse
  problema.
- **RAW é o melhor.** O FloraStack revela os quadros RAW uma vez para a pilha toda em cor linear, com as mesmas
  configurações para cada quadro. JPEGs de câmera funcionam, mas trazem a nitidez, a redução de ruído e a curva de
  tons da câmera. Um TIFF de 16 bits de um conversor RAW também funciona, se todos os quadros foram exportados com as
  mesmas configurações.

## Luz {#light}

- **Constante ou consistente.** A luz contínua é a mais simples. O flash funciona quando cada quadro recebe a mesma
  potência: dê tempo para ele recarregar entre os quadros, ou baixe a potência para que sempre consiga.
- **Difunda-a.** Uma luz grande e suave reduz os reflexos especulares, que se movem conforme o foco muda e confundem a
  escolha de quadro dos métodos. Um difusor ao redor de um objeto pequeno ajuda mais do que qualquer configuração.
- **Cuidado com a oscilação.** Luzes LED e fluorescentes podem oscilar em velocidades de obturador altas; o termo de
  brilho corrige parte disso, uma velocidade mais lenta ou uma luz sem oscilação corrige o resto.

## Mantenha tudo parado {#keep-still}

- **Estabilize a câmera.** Um tripé ou uma coluna de reprodução, um disparador remoto ou o temporizador, e um
  obturador eletrônico ou um atraso do obturador evitam que os quadros tremam. O alinhamento corrige deslocamento,
  escala e rotação, mas não o borrão dentro de um quadro.
- **Fotografe objetos vivos depressa.** O bracketing de foco de uma câmera a uma alta taxa de quadros faz uma pilha
  em um ou dois segundos, antes que um inseto se mova. O alinhamento sinaliza os quadros em que parte do objeto teve
  **movimento**; reproduza a [tira de filme](stack-tab.md#filmstrip) para ver o que se moveu, e desmarque ou retoque.
- **Atenção ao vento** ao ar livre: proteja o objeto, ou espere uma calmaria.

## Poeira e pixels quentes {#dust-and-hot-pixels}

A poeira no sensor aparece como uma mancha escura e suave no mesmo lugar em todos os quadros. O alinhamento move os
quadros para alinhar o objeto, então na pilha essas manchas deixam de coincidir entre si: uma mancha vira um rastro de
manchas. Os pixels quentes (pontos claros, piores em exposições longas e câmeras quentes) fazem o mesmo.

- **Limpe o sensor** antes de uma sessão importante, e confira com um quadro de uma superfície lisa, iluminada por
  igual, numa abertura pequena.
- **Deixe o FloraStack encontrá-los.** **Detectar poeira e pixels quentes**, em **Avançado** na aba Empilhar, procura
  manchas na mesma posição do sensor em todos os quadros (precisa de pelo menos 5) e as apaga antes de alinhar. Confira
  o que ele encontrou: `defects.export` grava a máscara como imagem, e você pode desenhar a sua (manchas pretas sobre
  branco, no tamanho dos quadros) e importá-la com `defects.import`, ou com `--dust-mask` pela linha de comando.
- **Exposições mais curtas** e uma câmera à temperatura ambiente geram menos pixels quentes; muitas câmeras também
  conseguem mapeá-los ("mapeamento de pixels").

## Mantenha cada pilha junta {#keep-each-stack-together}

Coloque os quadros de cada pilha numa pasta própria, na ordem do foco. Os nomes de arquivo da câmera costumam estar na
ordem de captura, que é a ordem do foco. Uma pasta que contém várias pilhas pode ser dividida por
[**Arquivo > Importar pilhas de uma pasta…**](batch-and-watch.md#several-stacks-in-one-folder), que encontra onde uma
pilha termina e a seguinte começa.

## Configurações para começar {#settings-to-start-from}

As predefinições integradas (**Predefinições > Predefinições integradas**) definem alinhamento e empilhamento para
tipos comuns de objeto:

| Predefinição | Para |
|---|---|
| Macro de insetos | Insetos e outros objetos pequenos, com a câmera na mão ou num trilho |
| Foto de produto | Objetos parados num tripé sob luz controlada |
| Paisagem | Cenas do próximo ao distante num tripé |
| Microscópio | Pilhas através de um microscópio, com a platina movida entre os quadros |

[Exportação, predefinições e preferências](export.md#presets) explica o que cada uma define e como criar as suas.
