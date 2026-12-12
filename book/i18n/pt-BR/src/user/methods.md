<!-- source: 18da0363c776 -->
# Escolher um método {#choosing-a-method}

O FloraStack junta uma pilha por um de quatro métodos. Eles diferem em como decidem de qual quadro vem cada parte do
resultado, e portanto no que acertam e no que erram. O **Método** da aba Empilhar escolhe; **Ambos** gera um resultado
de pirâmide e um de mapa de profundidade a partir dos mesmos quadros, para compará-los ou para
[retocar](retouching.md) um a partir do outro.

| | Pirâmide | Mapa de profundidade | Média ponderada | Wavelet |
|---|---|---|---|---|
| Como | O detalhe mais nítido em cada escala, da fina à grossa | Cada pixel do quadro em que ele está mais nítido | Todos os quadros misturados, cada um ponderado pela sua nitidez | Como a pirâmide, sobre um detalhe que não se desloca com a imagem |
| Melhor para | Pelos, cerdas, antenas: detalhes próximos e distantes que se sobrepõem | Objetos e fundos suaves; cores e tons exatos | Resultados rápidos; objetos simples sem detalhes finos sobrepostos | Os objetos da pirâmide, pelo último pouco de detalhe fino |
| Pontos fracos | Pode aumentar um pouco o contraste e o ruído | Halos e borrões onde detalhes próximos e distantes se encontram | Mais suave; véus ao redor das bordas fora de foco | Lento; um leve pontilhado colorido fino nas áreas escuras |
| Configurações | Redução de grão, limite de faixa, tons, níveis, decisões | Raio, suavização, limiar de contraste | Raio, suavização, potência | Redução de grão, piso de ruído, limite de faixa, tons, níveis, janela, tons gerais, filtro, coerência |
| Velocidade | O mais lento na CPU, rápido numa GPU | Lê os quadros duas vezes | O mais rápido | Várias vezes o tempo da pirâmide, só na CPU, e lê os quadros duas vezes |

**Comece pela pirâmide.** É o padrão e o mais versátil. Experimente o mapa de profundidade quando a pirâmide deixar as
áreas suaves ruidosas ou desviar seus tons, ou quando você precisar do próprio mapa de profundidade (para
[3D](3d-stereo.md) ou [exportações científicas](scientific-exports.md)). Use a média ponderada para uma olhada rápida,
ou para objetos sem detalhes finos sobrepostos. Use o método wavelet para uma pilha final cujo detalhe mais fino
importe mais do que o tempo que leva.

## Como eles ficam {#what-they-look-like}

Estes são recortes a 100%, de 320 pixels de lado e sem redimensionar, dos mesmos lugares em quatro resultados de 20
megapixels de uma mesma pilha: 8 quadros da cabeça de um inseto, fotografados em um segundo numa OM System OM-1 Mark
II com uma lente macro de 60 mm a f/8, como JPEGs da câmera. Ao lado de cada um está o único quadro mais nítido naquele
lugar: o que uma foto sozinha consegue mostrar. Os lugares são aqueles onde o detalhe fino da pirâmide, do mapa de
profundidade e da média ponderada mais difere, escolhidos pelo
[script que gerou os recortes](../dev/docs.md#the-method-crops) (em inglês).

### Cerdas sobre um fundo escuro {#bristles-over-a-dark-background}

| Quadro mais nítido (5 de 8) | Pirâmide |
|---|---|
| ![Cerdas sobre um fundo escuro no quadro mais nítido](../images/methods/r1-frame.jpg) | ![As mesmas cerdas empilhadas pelo método de pirâmide](../images/methods/r1-pyramid.jpg) |
| **Mapa de profundidade** | **Média ponderada** |
| ![As mesmas cerdas empilhadas pelo método de mapa de profundidade](../images/methods/r1-depth-map.jpg) | ![As mesmas cerdas empilhadas por média ponderada](../images/methods/r1-average.jpg) |
| **Wavelet** | |
| ![As mesmas cerdas empilhadas pelo método wavelet](../images/methods/r1-wavelet.jpg) | |

No quadro único, só algumas cerdas estão nítidas. A pirâmide tem todas, bem definidas, com o fundo escuro limpo entre
elas. O mapa de profundidade também as tem, mas onde uma cerda próxima cruza uma distante ele pega cada pixel de um
quadro ou do outro, e aparecem borrões ao longo de algumas delas. A média ponderada é mais suave, e um leve véu de
cerdas fora de foco fica sobre o fundo. O método wavelet parece a pirâmide neste tamanho; ampliadas, as pontas das suas
cerdas mais finas são um pouco mais nítidas, e o fundo escuro um pouquinho mais granulado.

### Cerdas cruzadas {#crossing-bristles}

| Quadro mais nítido (3 de 8) | Pirâmide |
|---|---|
| ![Cerdas cruzadas no quadro mais nítido](../images/methods/r2-frame.jpg) | ![Cerdas cruzadas empilhadas pelo método de pirâmide](../images/methods/r2-pyramid.jpg) |
| **Mapa de profundidade** | **Média ponderada** |
| ![Cerdas cruzadas empilhadas pelo método de mapa de profundidade](../images/methods/r2-depth-map.jpg) | ![Cerdas cruzadas empilhadas por média ponderada](../images/methods/r2-average.jpg) |
| **Wavelet** | |
| ![Cerdas cruzadas empilhadas pelo método wavelet](../images/methods/r2-wavelet.jpg) | |

O mesmo, em maior grau: as manchas do mapa de profundidade ficam entre as cerdas à esquerda, onde os quadros discordam
sobre qual é o mais nítido.

### O olho composto {#the-compound-eye}

| Quadro mais nítido (3 de 8) | Pirâmide |
|---|---|
| ![O olho composto no quadro mais nítido](../images/methods/r3-frame.jpg) | ![O olho composto empilhado pelo método de pirâmide](../images/methods/r3-pyramid.jpg) |
| **Mapa de profundidade** | **Média ponderada** |
| ![O olho composto empilhado pelo método de mapa de profundidade](../images/methods/r3-depth-map.jpg) | ![O olho composto empilhado por média ponderada](../images/methods/r3-average.jpg) |
| **Wavelet** | |
| ![O olho composto empilhado pelo método wavelet](../images/methods/r3-wavelet.jpg) | |

Uma superfície curva de textura uniforme: o quadro único só está nítido numa faixa, e todos os métodos a deixam nítida
por inteiro. O mapa de profundidade mostra manchas leves onde a escolha de quadro muda; a pirâmide, a média e o método
wavelet são uniformes.

Nesta pilha, a pirâmide é a que vale guardar. Num objeto suave, como as pétalas de uma flor ou as superfícies de um
produto, os tons intocados e o menor ruído do mapa de profundidade podem levar a melhor: experimente **Ambos** e
compare.

## Pirâmide {#pyramid}

O método de pirâmide divide cada quadro em camadas de detalhe, da mais fina (pixels isolados) à mais grossa (os tons
amplos), e em cada camada e cada lugar mantém o detalhe do quadro que tem mais dele ali. Reconstruídas, as camadas dão
uma imagem em que cada detalhe vem de onde estava mais nítido, em todas as escalas ao mesmo tempo, e é por isso que
estruturas finas na frente de outras estruturas finas saem certas.

Suas configurações, em **Avançado**:

- **Redução de grão** decide se o detalhe mais fino vem do único quadro mais nítido (menor: textura mais nítida) ou de
  uma mistura dos mais nítidos (maior: menos ruído pontilhado nas áreas suaves).
- **Limite de faixa** mantém cada pixel dentro do brilho que os quadros têm ali, o que evita halos e excessos ao redor
  das bordas. Deixe-o em 1, a menos que queira que o contraste local suba.
- **Tons** diz o que acontece com os poucos valores que o método empurra além do branco ou do preto: comprimidos de
  volta suavemente (o padrão), cortados ou mantidos para um arquivo de 32 bits.
- **Decisões** por luminância (o padrão) ou por canal; por canal pode reduzir franjas de cor, mas pode desviar as
  cores.

## Mapa de profundidade {#depth-map}

O método de mapa de profundidade descobre, para cada pixel, em qual quadro ele está mais nítido (sua *profundidade*),
suaviza esse mapa para que os vizinhos concordem e pega cada pixel dos quadros na sua profundidade. As cores e os tons
suaves ficam exatamente como os quadros os têm, e o mapa de profundidade pode ser exportado ou transformado num relevo
3D.

Onde nenhum quadro se destaca, como num fundo borrado ou numa superfície suave, o quadro mais nítido é um palpite, e
seguir o ruído ali cria manchas. O **limiar de contraste**, que a aba pede antes de empilhar, marca essas áreas, cuja
profundidade é então preenchida a partir dos pixels confiáveis ao redor: aumente-o até que o ruído e o fundo suave
fiquem pretos na imagem dele, enquanto o detalhe do objeto continua visível. Onde a profundidade foi preenchida, cada
pixel é misturado a partir de alguns quadros ao redor da sua profundidade em vez de um ou dois nela, o que dilui o
ruído deles e os anéis leves que quadros de brilho um pouco diferente deixariam num fundo suave.

**Raio** (a largura da área sobre a qual a nitidez é medida) e **suavização** (quão gradualmente se passa de um quadro
ao seguinte) trocam detalhe fino por emendas e ruído. [A aba Empilhar](stack-tab.md) explica cada um.

## Média ponderada {#weighted-average}

A média ponderada mistura todos os quadros em cada pixel, ponderando cada um por quão nítido ele está ali. É o método
mais rápido e não cria halos próprios, mas os quadros fora de foco sempre contribuem um pouco, o que suaviza o
resultado e deixa véus ao redor das bordas de um objeto. **Potência** define com que força o quadro mais nítido vence.

## Wavelet {#wavelet}

O método wavelet também divide cada quadro em camadas de detalhe e mantém, em cada camada e cada lugar, o detalhe do
quadro que tem mais dele ali. Suas camadas mais finas não são reduzidas como as da pirâmide, de modo que o detalhe que
ele compara não muda quando a imagem se desloca um pixel, e ele decide de uma vez pelo detalhe horizontal, vertical e
diagonal da camada. Ele lê os quadros duas vezes: uma para decidir qual quadro cada lugar pega em cada camada, com as
escolhas isoladas substituídas pela escolha ao redor, e outra para construir o resultado.

Escolher o quadro com mais detalhe fino também escolhe o quadro mais ruidoso onde não há detalhe, então o método
compara o detalhe de cada quadro com o seu ruído (o **Piso de ruído**) no brilho do quadro: num lugar escuro que só o
quadro nítido mostra escuro, o ruído dos quadros mais claros não vence. Onde o detalhe mais fino de um quadro não é
mais forte que o seu ruído, os quadros são misturados por igual ali. Em quatro pilhas reais de JPEGs de câmera, ele
manteve de 2 a 4,5% mais detalhe fino nos objetos do que a pirâmide, e suas áreas planas variaram de 14% menos
ruidosas a 7% mais ruidosas. Ele empilha só na CPU, mesmo quando o FloraStack usa a GPU, e levou de 3,1 a 3,5 vezes o
tempo da pirâmide na CPU, com cerca do dobro da memória (3,5 GB para quadros de 20 megapixels). Suas prévias a um
quarto do tamanho são rápidas o bastante para acompanhar uma configuração.

Suas configurações, em **Avançado**: **Redução de grão**, **Limite de faixa**, **Tons** e **Níveis** funcionam como as
da pirâmide; **Piso de ruído**, **Janela**, **Tons gerais**, **Filtro** e **Filtro de coerência** são só dele, e
[a aba Empilhar](stack-tab.md#noise-floor) os explica. Os padrões servem para a maioria das pilhas.

## Prévias e resultados {#previews-and-outputs}

Todo método pode gerar uma prévia a um quarto do tamanho em alguns segundos, e cada pilha completa é guardada como um
resultado com as configurações com que foi feita, de modo que experimentar outro método ou configuração nunca perde um
resultado. Para pilhas muito profundas, de centenas de quadros, o [empilhamento em fatias](slabbing.md) empilha
primeiro grupos de quadros e depois os grupos.
