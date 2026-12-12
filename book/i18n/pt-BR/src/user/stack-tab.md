<!-- source: 15a044813917 -->
# A aba Empilhar {#the-stack-tab}

A aba Empilhar, à direita da janela do aplicativo de desktop, leva uma pilha de fotos dos quadros à imagem pronta em três passos: adicionar os quadros, alinhá-los e empilhá-los. Suas configurações ficam sempre à vista; as que a maioria das pilhas nunca precisa ficam em **Avançado**. Cada configuração tem uma dica, e seu **?** abre a seção dela nesta página em uma janela, a partir da cópia deste guia que vem com o aplicativo, de modo que não precisa de rede e corresponde à versão que você usa.

Mudar uma configuração de empilhamento gera uma prévia a um quarto do tamanho assim que os quadros estão alinhados: a primeira em alguns segundos, enquanto os quadros são lidos, e as seguintes em menos de um segundo, a partir dos quadros reduzidos que o FloraStack guarda. Uma pilha em tamanho real roda em segundo plano: você pode continuar mudando configurações e vendo prévias enquanto isso, e cada pilha que você faz fica guardada na lista de resultados.

## Fluxo de trabalho {#workflow}

1. **Quadros.** Solte fotos ou uma pasta com elas sobre a janela, ou use **Adicionar quadros…**. Funcionam arquivos RAW, DNG, TIFF, JPEG e PNG.
2. **Alinhar.** O alinhamento descobre quanto cada quadro se deslocou, girou e mudou de escala em relação ao vizinho, e corrige isso. Cada quadro da lista passa então a mostrar quão bem correspondeu (de 0 a 1, com uma barra), se é o quadro mestre ao qual os outros são alinhados e se foi rejeitado; a dica dele dá a correção. Vale a pena olhar os quadros sinalizados como fora de foco, movidos ou além de um limite: desmarque um quadro para deixá-lo de fora, e alinhe de novo depois de mudar quais quadros entram. O alinhamento é opcional: desmarque **Alinhar quadros** para empilhar os quadros como foram fotografados ([Dispensar o alinhamento](#skipping-alignment)).
3. **Empilhar.** **Prévia** mostra uma versão a um quarto do tamanho; **Empilhar quadros** gera o resultado em tamanho real. Com o método de mapa de profundidade, o limiar de contraste vem primeiro.

## Método {#method}

- **Pirâmide** escolhe o detalhe mais nítido escala por escala. É o mais versátil, e o melhor onde detalhes próximos e distantes se sobrepõem, como pelos, cerdas e antenas. Pode aumentar um pouco o contraste e o ruído.
- **Mapa de profundidade** pega cada pixel do quadro em que ele está mais nítido. As cores e os fundos suaves ficam exatamente como foram fotografados, mas as bordas entre partes próximas e distantes podem mostrar halos. Ele pede o seu [limiar de contraste](#contrast-threshold) antes de empilhar.
- **Média ponderada** mistura todos os quadros, cada um ponderado pela sua nitidez: rápido e suave, mas menos nítido que os outros.
- **Wavelet** escolhe o detalhe mais nítido escala por escala, como a pirâmide, e mantém um pouco mais do detalhe mais fino, com mais ou menos o mesmo ruído. Empilha só na CPU e leva várias vezes mais tempo que a pirâmide, por isso serve mais para uma pilha final do que para testar configurações.
- **Ambos** gera um resultado de pirâmide e um de mapa de profundidade a partir dos mesmos quadros, para compará-los ou para retocar um a partir do outro mais tarde. Suas prévias mostram os dois métodos comparados, divididos ou lado a lado conforme a comparação dos resultados estiver definida; mudar uma configuração de um método gera de novo a prévia desse método.

## Raio {#radius}

O tamanho da área, em pixels dos quadros em tamanho real, sobre a qual a nitidez é medida (média ponderada e mapa de profundidade). Um raio maior ignora o ruído, mas borra a fronteira entre quadros; um menor acompanha detalhes finos, como pelos delgados. Aumente-o quando o ruído for confundido com detalhe. Os métodos de pirâmide e wavelet não têm raio.

## Suavização {#smoothing}

Quão gradualmente o resultado passa de um quadro para o seguinte, em pixels. Aumente-a para esconder emendas e halos onde o quadro nítido muda; diminua-a quando o detalhe fino parecer borrado. Os métodos de pirâmide e wavelet não têm suavização.

## Dispensar o alinhamento {#skipping-alignment}

**Alinhar quadros**, ativado por padrão, alinha os quadros antes de empilhá-los. Desmarque-o para empilhá-los como foram fotografados, quando não precisam de alinhamento:

- quadros já alinhados por outro software, ou exportados alinhados de uma pilha anterior;
- quadros fotografados com câmera e objeto que não se moveram, através de uma lente que não "respira" (cuja ampliação não muda ao focar), como a platina de foco de um microscópio.

Com o alinhamento desativado, **Alinhar** vira **Verificar quadros**: lê cada quadro, para conferir que todos têm o mesmo tamanho e para gerar as prévias da tira de filme, mas não corrige nada: nem deslocamento, escala, rotação, brilho ou cor, e nenhum quadro é sinalizado ou rejeitado. Você não precisa pressioná-lo: **Prévia** e **Empilhar quadros** verificam os quadros primeiro quando precisam. A ordem de processamento, o quadro mestre, o enquadramento e a máscara de poeira e pixels quentes continuam valendo; as correções e seus limites em **Alinhamento** e **Avançado** não, e ficam esmaecidos.

Quadros que precisavam de alinhamento saem borrados, duplicados ou com franjas nas bordas quando empilhados como foram fotografados: marque **Alinhar quadros** de novo e empilhe de novo. Ativá-lo ou desativá-lo exige um novo alinhamento, o que a aba avisa. Uma predefinição também pode desativar o alinhamento (`[align]` `enabled = false`), para [lotes e pastas monitoradas](batch-and-watch.md).

## Alinhamento {#alignment}

Quais correções o alinhamento faz:

- **Deslocamento**: quadros que se moveram para os lados ou para cima e para baixo. Deixe ativado, a menos que a câmera estivesse travada e nada pudesse se mover.
- **Escala**: a mudança de ampliação conforme o foco se move (respiração do foco) ou conforme um trilho move a câmera. Deixe ativado na maioria das pilhas.
- **Rotação**: quadros que giraram levemente. Desative-a em pilhas feitas num trilho, que não pode girar, para um alinhamento mais rápido e estável.
- **Brilho**: iguala o brilho de cada quadro ao do mestre, para luzes que piscam ou exposição que oscila.
- **Balanço de branco**: iguala a cor de cada quadro à do mestre com um ganho por canal de cor, para JPEGs fotografados com balanço de branco automático ou luz que muda de cor (uma nuvem, luz do dia misturada com lâmpadas). Muda a cor, não o brilho, que é o que **Brilho** iguala. Desativado por padrão; a dica de um quadro na lista de quadros mostra seus ganhos.

Mudar essas opções exige um novo alinhamento: a aba avisa, e **Alinhar** o executa de novo. Ela também avisa quando as configurações de revelação ou a máscara de poeira e pixels quentes mudaram desde que os quadros foram alinhados, ou quando quadros foram adicionados, ativados ou movidos. Uma pilha feita antes de alinhar de novo usa o alinhamento como está.

Quando os quadros não estão na ordem da sua ampliação, a aba diz quantos e oferece **Ordenar por escala**: focar muda a ampliação de forma contínua, então um quadro fora dessa ordem está fora da ordem do foco. Os modos de empilhamento de foco de algumas câmeras fotografam primeiro o quadro no ponto de foco e depois do mais próximo ao mais distante, o que deixa o primeiro quadro fora do lugar. Ordenar coloca os quadros em ordem e os alinha de novo, como um único passo de desfazer; logo após um alinhamento, lê cada quadro uma só vez.

## Enquadramento {#framing}

O campo de visão do resultado, que vale ao empilhar (não precisa de novo alinhamento):

- **Estreito** recorta no campo de visão da extremidade estreita da pilha, para que todos os quadros cubram todos os pixels. O padrão seguro.
- **Amplo** mantém o campo de visão mais amplo; suas bordas vêm de menos quadros, e as partes que nenhum quadro cobre ficam transparentes.
- **Comum** recorta no que todos os quadros cobrem depois de alinhados.

## Limiar de contraste {#contrast-threshold}

O método de mapa de profundidade segue o quadro mais nítido de cada pixel só onde esse quadro se destaca claramente. Em áreas suaves ou borradas, como um fundo fora de foco, nenhum se destaca, e seguir o ruído ali cria manchas. Abaixo do limiar de contraste, a profundidade de um pixel é preenchida a partir dos pixels confiáveis ao redor.

Quando você empilha por mapa de profundidade, a aba mostra primeiro o limiar, sobre uma prévia a um quarto do tamanho da pilha por mapa de profundidade em suas cores: as áreas em **preto** estão abaixo dele. Aumente o limiar até que o ruído e o fundo suave fiquem pretos enquanto o detalhe do objeto continua visível, e então pressione **Continuar**.

- **Automático** escolhe um limiar a partir da imagem.
- **Percentil** preenche pelo menos essa parte da imagem.
- **Nível** define o contraste diretamente, para repetir um limiar entre pilhas.

A primeira imagem leva o mesmo tempo que uma prévia a um quarto do tamanho, já que cada quadro é lido (menos depois de uma prévia por mapa de profundidade); depois disso, a imagem acompanha o controle deslizante na hora. Suas cores continuam sendo as do limiar da primeira imagem, que diferem das da pilha principalmente onde a imagem está preta.

## Redução de grão {#grit}

O detalhe mais fino dos métodos de pirâmide e wavelet pode vir do único quadro mais nítido ou de uma mistura dos mais nítidos. A redução de grão define quanto eles se misturam: aumente-a para reduzir o ruído pontilhado nas áreas suaves; diminua-a para uma textura fina mais nítida. 0 desliga a mistura e escolhe o quadro mais nítido, como fazem os níveis mais grossos.

## Limite de faixa {#range-limit}

Mantém cada pixel de uma pilha por pirâmide ou wavelet dentro do brilho que seus quadros têm ali, o que evita os halos e os excessos que o método pode criar ao redor das bordas. Diminua-o só para deixar o contraste local subir.

## Níveis {#levels}

Quantas escalas de detalhe a pirâmide ou o método wavelet tem; 0 escolhe a partir do tamanho da imagem. Raramente precisa ser mudado.

## Tons {#tone}

O que acontece com os poucos valores que a pirâmide ou o método wavelet empurra além do branco ou do preto: **Comprimir** os traz de volta suavemente, **Cortar** os elimina e **Manter** os deixa como estão, para editar mais tarde num arquivo de 32 bits.

## Decisões {#decisions}

Se a pirâmide escolhe o detalhe mais nítido uma vez para todas as cores (**Por luminância**, o padrão) ou para cada canal de cor separadamente (**Por canal**), o que pode ajudar com franjas de cor, mas pode desviar as cores.

## Piso de ruído {#noise-floor}

Quanto ruído os quadros têm, em porcentagem do branco, para o método wavelet. O método compara o detalhe de cada quadro com esse ruído no brilho do quadro, de modo que, num lugar escuro que só o quadro nítido mostra escuro, o ruído dos quadros mais claros e fora de foco não vence nem aparece como pontilhado colorido. Onde o detalhe mais fino de um quadro não é mais forte que esse ruído, esse lugar mistura os quadros por igual em vez de pegar o mais ruidoso, o que mantém suaves as áreas planas (com **Redução de grão** acima de 0). O padrão, 0.4, serve para JPEGs de câmera em ISO baixo; aumente-o (para 1 ou mais) para quadros de ISO alto cujas áreas planas pareçam granuladas, e diminua-o, ou defina 0 para desligá-lo, quando a textura fina parecer amaciada. A prévia o divide por quatro, já que um quadro a um quarto do tamanho tem cerca de um quarto do ruído.

## Janela {#window}

Quantos pixels de largura o método wavelet usa para medir o detalhe antes de escolher um quadro: **3 px** (o padrão) acompanha o detalhe fino mais de perto, e **5 px** ignora mais ruído, mas pode pegar um pelo fino de um quadro em que ele está um pouco suave.

## Tons gerais {#coarse-tones}

De onde o método wavelet tira os tons amplos, abaixo do detalhe mais fino:

- **Dos quadros nítidos** (o padrão) os tira dos quadros em foco em cada lugar, de modo que uma mancha escura que só os quadros nítidos mostram fica tão escura quanto eles a mostram.
- **Média** tira a média de todos os quadros. Suave, mas objetos escuros que só os quadros nítidos mostram escuros saem mais claros, como a média dos quadros borrados.
- **Quadro mais escolhido** os tira do quadro escolhido com mais frequência em cada lugar. Objetos escuros continuam escuros, mas fundos suaves podem mostrar manchas onde a escolha muda.

## Filtro {#filter}

A wavelet com que o método divide os quadros. **Bior 2.2** (o padrão) é simétrica, então o detalhe fica onde foi medido; **Daubechies 2** está lá para comparar.

## Filtro de coerência {#consistency}

Substitui um quadro escolhido num único lugar, como faz o ruído, pelo quadro escolhido ao redor, em cada escala (método wavelet). Deixe-o ativado; desativado, as áreas suaves ganham pontilhado.

## Potência {#power}

Com que força o quadro mais nítido vence na média ponderada. Aumente-a para um resultado mais nítido, diminua-a para um mais suave.

## Refinar {#refine}

Depois de alinhar cada quadro ao vizinho, alinha-o de novo diretamente com o quadro mestre, para que pequenos erros não se acumulem ao longo de uma pilha longa. Ajuda mais em pilhas rasas de quadros parecidos; pilhas profundas, cujos quadros distantes têm pouco detalhe em comum com o mestre, mantêm o alinhamento encadeado. Um quadro que não corresponde bem o bastante ao vizinho, e seria rejeitado, é alinhado ao mestre se corresponder a ele.

## Limites {#limits}

Quanto o alinhamento pode deslocar (em porcentagem do quadro), mudar de escala (em porcentagem) ou girar (em graus) um quadro em relação ao mestre. Um quadro que ultrapassaria um limite é sinalizado, e rejeitado quando **Rejeitar quadros que falharem** está ativado. Aumente um limite quando quadros bons forem sinalizados por atingi-lo.

## Pontuação mínima {#match-score}

Quão bem um quadro precisa corresponder ao vizinho para contar como alinhado, de 0 a 1. Vizinhos numa boa pilha pontuam acima de 0.9. Diminua-a para pilhas difíceis com pouco detalhe.

## Rejeitar {#reject}

Com **Rejeitar quadros que falharem** ativado, os quadros cujo alinhamento falhou ou atingiu um limite ficam fora da pilha. Desativado, eles são apenas sinalizados.

## Resolução {#resolution}

O lado maior, em pixels, ao qual os quadros são reduzidos para o alinhamento. O alinhamento já é subpixel nesse tamanho, então valores maiores custam tempo para pouco ganho.

## Ordem {#order}

Por padrão, a pilha é processada a partir da extremidade com o campo de visão mais estreito, para que todos os quadros cubram o resultado. **Inverter a ordem** a processa a partir da outra extremidade. Mudar só a ordem não exige novo alinhamento: **Alinhar** então reordena a pilha alinhada, sem ler os quadros.

O quadro a partir do qual a pilha é processada é também o mestre, ao qual os outros são alinhados: eles são igualados ao seu brilho e à sua cor, e os enquadramentos **amplo** e **comum** usam seus pixels. Para escolher o mestre você mesmo, clique com o botão direito num quadro da lista de quadros e escolha **Tornar mestre**; a lista de quadros marca o mestre. Uma pilha alinhada é rebaseada no novo mestre sem ler os quadros, e os alinhamentos seguintes mantêm sua escolha enquanto o quadro estiver ativado e alinhar. Escolha **Deixar a pilha escolher o mestre** nesse quadro para voltar atrás. O enquadramento **estreito** mantém o campo de visão da extremidade estreita, seja qual for o quadro mestre.

## Fora de foco {#out-of-focus}

Os quadros com menos detalhe em foco do que essa proporção são sinalizados como fora de foco: normalmente os quadros borrados do início e do fim de uma pilha, que não acrescentam nada além de borrão. Eles são apenas sinalizados; desmarque-os para deixá-los de fora.

## Movimento {#motion}

Os quadros em que parte do objeto se moveu pelo menos esse número de pixels em relação ao quadro anterior são sinalizados como movidos. Só conta o movimento onde o quadro está em foco: um primeiro plano ou um fundo borrado muda de forma conforme o foco se move, e a pilha tira essas partes de outros quadros de qualquer jeito. Reproduza a [tira de filme](#filmstrip) para ver o que se moveu. Realces borrados (discos redondos de luz) ainda podem passar por movimento, já que crescem e se deslocam com o foco.

## Defeitos {#defects}

**Detectar poeira e pixels quentes** encontra os pontinhos que ficam no mesmo lugar do sensor em todos os quadros e os apaga antes de alinhar. Desativado por padrão: confira uma máscara detectada antes de confiar nela.

## Tira de filme {#filmstrip}

Arraste para cima e para baixo sobre as miniaturas da lista de quadros para reproduzir a pilha quadro a quadro no visualizador, ou pressione **Reproduzir**. Os quadros são reproduzidos alinhados por padrão, para que o que ainda se move seja o objeto: a perna de um inseto, uma folha ao vento. **Como fotografado** os reproduz antes do alinhamento. Pressione Esc para voltar ao visualizador.

As miniaturas são pequenas, então um movimento de poucos pixels não aparece nelas. Aproxime o visualizador do lugar a conferir, num quadro, na prévia ou num resultado, e pressione **Recortar a 100%**: o FloraStack lê cada quadro em tamanho real e recorta essa região, alinhada, e a tira de filme passa a reproduzir os recortes a 100% (**Recorte a 100%**). Leva mais ou menos o tempo de ler os quadros uma vez; os recortes são reproduzidos à medida que chegam. Desmarque **Recorte a 100%** para voltar às miniaturas, e pressione **Recortar a 100%** de novo para outra região.

## Resultados {#outputs}

Cada pilha fica guardada na lista de resultados com seu método e seus parâmetros principais; os parâmetros completos estão na dica. Clique num resultado para vê-lo. Marque **Comparar** em dois resultados para compará-los, seja com uma linha **Dividido** que você arrasta pela vista, seja **Lado a lado**, com zoom e deslocamento compartilhados. Resultados empilhados com enquadramentos diferentes, ou recortados de forma diferente, se alinham pelo que mostram, não pelos pixels; um girado ou espelhado em relação ao outro não se alinha. Resultados com pinceladas de retoque ou ajustes são mostrados, sozinhos ou comparados, como serão gravados: com eles.
