<!-- source: db2d49f6cf55 -->
# Ajustar a imagem {#adjusting-the-image}

Depois que um resultado é empilhado e retocado, a aba Ajustar o finaliza: gira, espelha, endireita e recorta a imagem,
e define tons, cor e detalhe para a imagem inteira, e o mesmo dentro de máscaras, regiões como o objeto principal, que
um modelo de IA contorna a partir de um clique, o fundo, uma parte do objeto a certa profundidade, um gradiente, uma
elipse ou pinceladas. Os ajustes são não destrutivos: são configurações guardadas com o resultado no projeto, o próprio
resultado nunca muda, e cada mudança é um passo de desfazer. As exportações gravam o resultado com os seus ajustes,
depois das pinceladas de retoque e antes das anotações.

## Um primeiro ajuste {#a-first-adjustment}

1. **Abra o resultado.** Abra a aba **Ajustar**: ela abre o resultado selecionado na lista de resultados, ou o mais
   recente, e o mostra com os seus ajustes. **Resultado** escolhe outro.
2. **Ajuste a imagem inteira.** Os controles deslizantes em **Luz**, **Cor** e **Detalhe** ajustam a imagem inteira. A
   vista acompanha enquanto você arrasta, com uma prévia rápida enquanto o controle se move e uma completa quando você
   solta. Todo o arrasto de um controle é um passo de desfazer. Para olhar mais de perto, dê zoom com a roda do mouse
   (ou com pinça) e desloque com o botão do meio ou o direito (ou Espaço e o botão esquerdo), como na aba Retocar; um
   clique duplo ajusta o resultado à vista de novo. Com zoom, só a parte visível é gerada, no tamanho do zoom, então a
   nitidez e a redução de ruído aparecem como serão gravadas.
3. **Adicione uma máscara.** **Adicionar máscara** adiciona uma máscara de uma forma (abaixo) e a seleciona. O painel
   então mostra a máscara: suas formas, as configurações delas e os seus próprios controles em **Ajustes da máscara**,
   que só se aplicam onde a máscara seleciona. **Mostrar a máscara** tinge de vermelho a região da máscara selecionada.
4. **Compare.** **Antes** mostra o resultado como foi empilhado, sem os seus ajustes nem o recorte.
5. **Desfaça.** Ctrl+Z (⌘Z no macOS) desfaz a última mudança: o arrasto de um controle, uma máscara adicionada ou
   removida, uma alça movida ou uma pincelada. **Redefinir tudo** remove todos os ajustes e máscaras do resultado,
   incluindo recorte e rotação, num só passo.

## Recortar e girar {#crop-and-rotate}

**Recortar e girar**, no topo do painel, muda qual parte do resultado é mantida e em que posição ele fica. Como todo
ajuste, não muda nenhum pixel do próprio resultado: um recorte pode ser ampliado de novo a qualquer momento.

- **Girar para a esquerda** e **Girar para a direita** giram a imagem um quarto de volta, e **Espelhar na horizontal**
  e **Espelhar na vertical** trocam os seus lados. Eles copiam os pixels como estão, então nada se perde, por mais que
  você os use, e um recorte gira junto com a imagem.
- **Endireitar** gira a imagem até 45° para qualquer lado, no sentido horário quando o valor é maior. A imagem mantém
  a maior parte que não tem cantos vazios. Isso reamostra a imagem uma só vez, por mais que você mude o ângulo.
- **Recortar** mostra a imagem inteira com uma moldura sobre ela. Arraste os cantos e os lados da moldura para
  dimensioná-la, ou o interior para movê-la; o que ela deixa de fora fica escurecido, e as linhas marcam os terços.
  **Proporção** mantém a forma da moldura: **Original**, **1 : 1**, **5 : 4**, **4 : 3**, **3 : 2** ou **16 : 9** (em
  pé quando o recorte é mais alto que largo), ou **Livre**. **Concluído**, Enter ou Esc mostra a imagem recortada, e
  **Redefinir o recorte** volta a manter a imagem inteira, sem endireitar.

As máscaras continuam sobre o que selecionam: pintar, amostrar uma cor e arrastar alças funcionam sobre a imagem como
você a vê, girada e recortada ou não.

As exportações são gravadas como a aba mostra o resultado, e o que é gravado ao lado dele é girado e recortado da
mesma forma, para que tudo continue alinhado: mapas de profundidade, de confiança e de contribuição, quadros alinhados,
relevos 3D e pares estéreo. Os mapas mantêm os valores medidos, mesmo endireitados. Uma barra de escala mantém a sua
calibração e vai para um canto da imagem recortada. A aba Retocar mostra o resultado inteiro, como foi empilhado.

## Os controles deslizantes {#the-sliders}

| Grupo | Controle | O que faz |
|---|---|---|
| Luz | **Exposição** | Brilho em pontos (stops): +1 é duas vezes mais claro. |
| | **Contraste** | Afasta os tons em torno do cinza médio, ou os aproxima. |
| | **Realces**, **Sombras** | O brilho dos tons claros e dos escuros: realces mais baixos recuperam detalhe neles, sombras mais altas os abrem. |
| | **Brancos**, **Pretos** | Os pontos de branco e de preto. |
| Cor | **Temperatura**, **Matiz** | Balanço de branco, a partir do resultado como foi empilhado: mais quente ou mais frio, magenta ou verde. |
| | **Vibração** | Saturação que poupa as cores já saturadas. Só na imagem inteira. |
| | **Saturação** | Todas as cores por igual; o mínimo é preto e branco. |
| Detalhe | **Textura** | Contraste do detalhe fino e da textura das superfícies. |
| | **Claridade** | Contraste do detalhe médio: impacto, ou suavidade. |
| | **Remover névoa** | Remove a névoa, ou a acrescenta. |
| | **Nitidez** | Com o seu **Raio**, **Detalhe** e **Mascaramento**, que a limita às bordas. |
| | **Redução de ruído** | Ruído de luminância, com o seu **Detalhe**; e **Ruído de cor**. |

Os controles próprios de uma máscara são os mesmos, sem vibração, com **Nitidez** e **Ruído** para o detalhe, e com
uma **Intensidade**, a força com que a máscara os aplica.

## As máscaras e suas formas {#masks-and-their-shapes}

Uma máscara é feita de uma ou mais formas. A região da primeira é a da máscara; **Adicionar forma** adiciona outra,
que é somada a ela, subtraída dela ou intersectada com ela (**Adicionar**, **Subtrair**, **Interseção**). **Inverter**
seleciona o que uma forma, ou a máscara inteira, deixa de fora. **Refinar as bordas** faz as bordas da máscara seguirem
as da imagem, o que uma máscara de objeto ou pintada a pincel mais precisa.

- **Objeto principal (IA)** e **Fundo (IA)**: clique no objeto na imagem, e o modelo de IA (o SAM 3 da Meta) o
  contorna; clique de novo para adicionar uma parte que ele perdeu, Alt-clique para tirar uma que ele pegou. O fundo é
  a mesma seleção, invertida. A seleção fica guardada com a máscara, então prévias e exportações nunca precisam do
  modelo de novo. Precisa do modelo (abaixo); a primeira seleção num resultado carrega o modelo e lê a imagem, o que
  pode levar um minuto num computador sem GPU compatível, e cada uma das seguintes leva cerca de um segundo.
- **Descrito (IA)**: digite o que selecionar, um sintagma nominal curto como *insect*, *flower* ou *the red berries*
  (em inglês), e o modelo seleciona tudo o que ele nomeia.
- **Áreas nítidas** e **Áreas suaves**: onde a pilha tem detalhe fino e onde não tem, encontradas sem modelo. Uma
  pilha de foco traz tudo o que os seus quadros tinham em foco para uma única imagem nítida e deixa o resto tão suave
  quanto os quadros o viram, então elas separam bem um objeto de um fundo borrado. Não conseguem quando o objeto está
  sobre uma superfície que também estava em foco, um chão com textura ou uma folha, que elas incluem; e deixam de fora
  uma parte lisa do objeto mais larga que cerca de um centésimo da imagem, uma carapaça brilhante ou a membrana
  transparente de uma asa, que não tem detalhe fino a encontrar. Use Objeto principal (IA) nesses casos.
- **Intervalo de profundidade**: a parte das áreas nítidas em foco numa faixa dos quadros da pilha, **De** 0, o
  primeiro quadro, **Até** 1, o último (o mais próximo e o mais distante, ou o contrário, conforme a pilha foi
  fotografada), esmaecendo ao longo da **Difusão**. Precisa do mapa de profundidade da pilha: um resultado por mapa de
  profundidade tem o seu; para os outros métodos, **Mapear a profundidade** mede o foco dos quadros uma vez, a um quarto
  do tamanho, e guarda o mapa com o resultado (adicionar um intervalo de profundidade faz isso por você). As máscaras
  de um resultado podem selecionar no máximo cinco intervalos de profundidade diferentes.
- **Gradiente linear**: efeito total antes da primeira alça, esmaecendo até nenhum na segunda; arraste as alças sobre
  a imagem.
- **Gradiente radial**: uma elipse, com alças para o centro e os dois raios, e a sua **Difusão** e o seu **Ângulo**.
- **Pincel**: arraste sobre a imagem para pintar, com o **Tamanho**, a **Difusão** e o **Fluxo** do pincel; **Apagar**
  tira o que as pinceladas anteriores pintaram. Cada pincelada é um passo de desfazer.
- **Intervalo de luminância**: os tons de **Mais escuro** a **Mais claro**, em pontos: 0 fica oito pontos abaixo do
  branco, 1 é o branco (em 1, tudo o que é mais claro também).
- **Intervalo de cores**: as cores próximas das amostradas: **Escolher uma cor** e depois clique na imagem; até 16
  amostras, com uma **Tolerância**.
- **Imagem inteira**: tudo, para ajustes que devem vir depois de outras máscaras.

## Instalar o modelo de IA {#installing-the-ai-model}

O FloraStack não inclui o modelo de IA e não pode baixá-lo por você: quem o criou, a Meta, pede que cada pessoa aceite
a licença dele (a [SAM License](https://github.com/facebookresearch/sam3/blob/main/LICENSE), que não é de código
aberto) no Hugging Face antes de baixá-lo. Uma única vez:

1. Abra [facebook/sam3 no Hugging Face](https://huggingface.co/facebook/sam3), entre na sua conta e aceite a licença.
2. Na aba **Files**, baixe `model.safetensors` (3,4 GB), `vocab.json` e `merges.txt` para uma mesma pasta.
3. Na aba Ajustar, adicione uma máscara Objeto principal (IA) e pressione **Escolher a pasta do modelo…**. O FloraStack
   verifica os arquivos (que os pesos são os oficiais, o que leva um momento com 3,4 GB) e lembra a pasta; os arquivos
   ficam onde estão.

O modelo ocupa cerca de 3,5 GB de memória enquanto um resultado está aberto para ajuste, e a libera quando você fecha
o projeto. Num Mac ele roda na GPU; nos outros sistemas, na CPU. As seleções por IA não estão disponíveis na versão
para navegador, embora as seleções feitas no desktop apareçam lá.

## Scripts {#scripting}

Toda mudança passa pelos comandos `adjust.*` do motor (a [referência de comandos](../reference/commands.md), em
inglês), então scripts, o canal de controle e clientes MCP ajustam resultados como a aba faz: `adjust.set` recebe todas
as configurações de uma vez, `adjust.rotate`, `adjust.mirror` e `adjust.crop` giram e recortam, `adjust.addMask`,
`adjust.setMask`, `adjust.removeMask`, `adjust.moveMask` e `adjust.stroke` mudam máscaras, `adjust.select` e
`adjust.describe` fazem seleções por IA (`adjust.setModel` indica a pasta do modelo), e `output.save` ou `export.run`
gravam o resultado. Os ajustes fazem parte do arquivo de reprodutibilidade de uma exportação, então `export.reproduce`
grava o mesmo arquivo de novo.
