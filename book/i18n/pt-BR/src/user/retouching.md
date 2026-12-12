<!-- source: f3789c1a6117 -->
# Retoque {#retouching}

O empilhamento nem sempre consegue saber qual quadro está certo: uma cerda na frente de um fundo borrado, um halo ao
longo de uma borda, um pelo que se moveu entre os quadros. A aba Retocar corrige isso à mão, pintando a partir de um
quadro (ou de outro resultado) sobre o resultado. O retoque é não destrutivo: cada pincelada é um registro guardado no
projeto, camada por camada, e o resultado é o resultado empilhado com suas pinceladas pintadas por cima, então as
pinceladas podem ser desfeitas, as camadas ocultadas e o trabalho retomado numa sessão posterior.

![A aba Retocar: a origem à esquerda, o resultado à direita](../images/retouch.webp)

## Um primeiro retoque, passo a passo {#a-first-retouch-step-by-step}

1. **Abra o resultado.** Empilhe os quadros e então abra a aba **Retocar**: ela abre o resultado selecionado na lista
   de resultados, ou o mais recente. O resultado fica à direita; a origem, a imagem a partir da qual as pinceladas
   pintam, ficará à esquerda. As duas vistas dão zoom e se deslocam juntas.
2. **Encontre um defeito.** Dê zoom no resultado com a roda do mouse e desloque com o botão do meio ou o direito (ou
   Espaço e o botão esquerdo). Olhe ao longo das bordas onde algo próximo cruza algo distante: uma cerda borrada, um
   halo, um pelo duplicado.
3. **Escolha a origem.** Ctrl+clique no defeito (⌘-clique no macOS): a origem passa a ser o quadro em que esse ponto
   está mais nítido, e a vista da esquerda o mostra. Um resultado por mapa de profundidade já conhece seus quadros mais
   nítidos; para um resultado por pirâmide ou média ponderada, pressione antes, uma vez, **Mapear os quadros mais
   nítidos**, que mede o foco dos quadros e guarda o mapa com o resultado. Confira a vista da esquerda: a cerda deve
   estar nítida ali. Se não estiver, escolha um quadro vizinho em **Quadro**.
4. **Escolha o pincel.** **Detalhes**, o padrão, é o pincel para a maioria dos reparos: pinta o detalhe da origem com
   brilho e cor igualados aos do resultado, para que a pincelada se misture. Para uma cerda escura sobre um fundo
   claro, **Escurecer** pinta só onde a origem é mais escura e deixa em paz o fundo entre as cerdas; **Clarear** faz o
   contrário.
5. **Ajuste o tamanho.** `[` e `]` diminuem e aumentam o pincel; seu círculo aparece nas duas vistas, então você vê o
   que uma pincelada vai trazer antes de pintar. Deixe-o um pouco mais largo que o defeito.
6. **Pinte.** Arraste sobre o defeito no resultado. A pincelada aparece enquanto você desenha e vira um passo de
   desfazer quando você solta: Ctrl+Z a desfaz, Ctrl+Shift+Z a refaz.
7. **Agrupe e compare.** A primeira pincelada cria "Layer 1". **Adicionar camada** começa outra, para o próximo grupo
   de reparos; desmarque uma camada para ocultar suas pinceladas e ver o resultado sem elas.
8. **Guarde.** Salve o projeto (Ctrl+S): as pinceladas fazem parte dele. Exportar o resultado (aba Exportar) o grava
   com suas pinceladas visíveis.

### Pintar a partir de outro resultado {#painting-from-another-output}

Uma pilha feita com **Ambos** tem um resultado de pirâmide e um de mapa de profundidade dos mesmos quadros. Onde um
método acerta e o outro erra (as cerdas nítidas da pirâmide, o fundo suave do mapa de profundidade), retoque um a
partir do outro: escolha o outro resultado em **Outro resultado** como origem e pinte, com **Pixels** para copiá-lo
exatamente ou **Detalhes** para misturá-lo. As fatias de uma pilha empilhada em fatias também são resultados, cada uma
próxima em foco à sua parte do objeto. Só resultados com o mesmo enquadramento podem ser origem.

## Como funciona {#how-it-works}

- **Duas vistas.** A origem fica à esquerda e o resultado sendo retocado à direita, com zoom e deslocamento travados
  juntos. O círculo do pincel aparece no mesmo ponto nas duas.
- **A origem.** Escolha um quadro ou outro resultado no painel. Ou dê Ctrl+clique num ponto do resultado, e a origem
  passa a ser o quadro em que esse ponto está mais nítido. Com **Seguir o quadro mais nítido** ativado, deixar o
  ponteiro parado sobre um ponto faz o mesmo. Enquanto um quadro carrega em tamanho real, sua pequena prévia alinhada o
  substitui na vista da esquerda (sem o brilho igualado), para que você veja de imediato qual quadro está vindo.
- **Pintura.** Arraste sobre o resultado para pintar; a pincelada aparece enquanto você a desenha e vira um passo de
  desfazer quando você solta. Desloque com o botão do meio ou o direito, ou com Espaço e o botão esquerdo; dê zoom com
  a roda. `[` e `]` diminuem e aumentam o pincel.
- **Camadas.** As pinceladas vão para a camada escolhida no painel, ou para a de cima; a primeira pincelada cria
  "Layer 1". Oculte uma camada para ver o resultado sem as suas pinceladas.
- **Desfazer e refazer** pintam as pinceladas de novo onde elas mudaram. Quando uma pincelada ali pinta a partir de um
  quadro que não está mais na memória (o FloraStack guarda as três últimas origens), o quadro é carregado primeiro em
  segundo plano, o que leva alguns segundos: a vista do resultado avisa, e o pincel espera até terminar.

## Pincéis {#brushes}

- **Detalhes** (o padrão) pinta o detalhe da origem com brilho e cor igualados aos do resultado, para que um quadro um
  pouco mais claro ou com outro tom que a pilha pinte sem emendas. Sua borda é dura onde há detalhe fino (para que um
  pelo venha inteiro, sem fantasma) e tão suave quanto a sua dureza nos outros lugares (para que se misture).
- **Pixels** pinta a origem exatamente como ela é.
- **Escurecer** e **Clarear** pintam só onde a origem é mais escura (ou mais clara) que o resultado: uma cerda escura
  sobre um fundo claro, sem tocar o fundo entre as cerdas.
- **Borracha** traz de volta o resultado como foi empilhado.

Todo pincel tem um tamanho (seu diâmetro, em pixels do resultado), uma dureza (quanto dele pinta por completo antes de
a borda esmaecer) e uma opacidade. Com **Usar a pressão da caneta** ativado, a pressão de uma caneta diminui o pincel
onde o sistema a informa (Windows). O **Aumento de brilho** mostra as duas vistas mais claras para trabalhar em regiões
escuras; ele só muda o que você vê.

## O que é guardado {#what-is-kept}

- As pinceladas ficam guardadas em `project.json`, cada uma com seu pincel, configurações, origem e o trajeto do
  ponteiro, em pixels do resultado. Pintá-las de novo sobre as mesmas imagens dá os mesmos pixels, bit a bit, e é isso
  que torna o desfazer exato e as sessões posteriores confiáveis.
- Quando o projeto é salvo (e quando outro resultado é aberto para retoque), o resultado retocado é guardado em cache
  com o resultado, para que reabri-lo não exija recalcular. Os quadros usados como origem também ficam em cache,
  deformados sobre a tela do resultado, para que sejam lidos em vez de decodificados de novo. Eles ocupam cerca de
  300 MB cada a 24 MP, então além de 4 GiB (**Preferências > Cache**) os usados há mais tempo são removidos; um que
  volte a ser necessário é deformado de novo, com os mesmos pixels.
- Exportar um resultado retocado (aba Exportar, `output.save`) o grava com suas pinceladas visíveis.
- Uma pincelada cuja origem saiu do projeto (um quadro removido ou que não está mais alinhado; um resultado removido)
  não pode ser pintada de novo. O resultado na tela ainda pode mostrá-la, mas desfazer, ocultar uma camada, exportar e
  reabrir sem o resultado em cache pintam as pinceladas de novo sem ela. A seção Camadas diz quais pinceladas de qual
  camada são afetadas e por quê; adicionar o quadro de volta e alinhar de novo as traz de volta.
- As vistas mostram um resultado em tamanho real até o dobro da maior textura da GPU (16384 pixels na maioria das
  GPUs), dividindo-o em blocos além dessa textura; um resultado maior aparece reduzido.
