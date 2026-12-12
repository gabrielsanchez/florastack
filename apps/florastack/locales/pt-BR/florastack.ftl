# The desktop app's Brazilian Portuguese strings (Project Fluent: https://projectfluent.org/). A draft that no one who
# speaks Portuguese has reviewed yet, so LANGUAGES marks it beta (book/src/dev/translating.md).
#
# How it is written: buttons, menu items and commands are infinitives ("Alinhar quadros"); explanations are impersonal or
# address the user as "você". Numbers keep the decimal point. “ ” are the quotation marks. Where English says "one
# file", the variant is [1] rather than [one], since Portuguese counts 0 with the singular: "0 arquivos" reads better.
#
# Glossary:
#   frame               quadro; an animation's frames are quadros too
#   stack, to stack     pilha, empilhar; stacking: empilhamento; focus stacking: empilhamento de foco
#   output, result      resultado
#   master frame        quadro mestre
#   alignment           alinhamento; shift, scale, rotation: deslocamento, escala, rotação
#   framing             enquadramento
#   pyramid             pirâmide
#   depth map           mapa de profundidade
#   weighted average    média ponderada
#   wavelet             wavelet
#   slab                fatia
#   tile                bloco
#   grit                grão (setting-grit, which lessens it when raised: redução de grão)
#   contrast threshold  limiar de contraste
#   halo                halo
#   focus, in focus     foco, em foco; sharp: nítido; sharpening: nitidez
#   retouch             retoque, retocar
#   brush, stroke, dab  pincel, pincelada, toque
#   source              origem
#   layer               camada
#   adjustment          ajuste; a setting is a configuração, so that the two aren't confused
#   mask                máscara; feather: difusão; subject: objeto principal; range: intervalo
#   develop (RAW)       revelar, revelação
#   preset              predefinição
#   job                 tarefa
#   preview             prévia
#   filmstrip           tira de filme
#   focusing rail       trilho
#   display             tela
#   trash               lixeira
#   to remove           remover; to delete for good: excluir

untitled = Sem título
title-unsaved = { $name } (não salvo)

## Menus

menu-file = Arquivo
menu-edit = Editar
menu-stack = Pilha
menu-view = Exibir
menu-language = Idioma (Language)
menu-help = Ajuda
menu-recent = Projetos recentes
menu-recent-none = Nenhum projeto recente
menu-about = Sobre o { $name }

## Actions: menu items, the command palette and Help > Shortcuts

action-new = Novo projeto
action-open = Abrir projeto…
action-add-frames = Adicionar quadros…
action-import-stacks = Importar pilhas de uma pasta…
action-import-stacks-web = Importar pilhas de arquivos…
action-save = Salvar
action-save-as = Salvar como…
action-close = Fechar projeto
action-quit = Sair
action-undo = Desfazer
action-undo-named = Desfazer: { $what }
action-redo = Refazer
action-redo-named = Refazer: { $what }
action-palette = Paleta de comandos…
action-align = Alinhar quadros
action-preview = Prévia da pilha
action-stack = Empilhar quadros
action-cancel-jobs = Cancelar as tarefas em andamento
action-zoom-fit = Ajustar à janela
action-zoom-100 = Zoom de 100%
action-zoom-200 = Zoom de 200%
action-zoom-in = Aumentar zoom
action-zoom-out = Diminuir zoom
action-next-frame = Próximo quadro
action-previous-frame = Quadro anterior
action-remove-frame = Remover quadro
action-toggle-theme = Alternar entre escuro e claro
action-shortcuts = Atalhos de teclado
action-preferences = Preferências…
action-brush-smaller = Pincel menor
action-brush-larger = Pincel maior

## Workflow tabs

tab-stack = Empilhar
tab-retouch = Retocar
tab-adjust = Ajustar
tab-export = Exportar
tab-batch = Lote
tab-capture = Captura
capture-workflow = Use o bracketing de foco da câmera ou um programa de captura conectada que salve cada foto numa pasta monitorada. As pilhas em andamento aparecem no visualizador.
capture-windows = O controle de câmera integrado usa a libgphoto2 no Linux e no macOS; no Windows, use o programa de captura do fabricante da câmera.
capture-help = Fluxo de captura e configuração dos dispositivos
capture-input = Pasta de captura monitorada
capture-output = Pasta de resultados
capture-preset = Arquivo de predefinição ou builtin:id
capture-choose-preset = Escolher uma predefinição integrada
capture-watch = Monitorar a pasta e empilhar
capture-calculator = Calculadora de passo por difração
capture-magnification = Ampliação (imagem / objeto)
capture-aperture = Abertura marcada (número f)
capture-pitch = Tamanho do pixel do sensor (µm)
capture-calculate = Calcular o passo
capture-use-step = Usar o espaçamento recomendado no trilho
capture-rail = Trilho serial
capture-port = Porta serial
capture-baud = Velocidade (baud)
capture-arduino = Protocolo de linha Arduino caseiro
capture-marlin = G-code Marlin (eixo X)
capture-zaber = Zaber ASCII (indisponível)
capture-calibration = Micrômetros por passo do controlador
capture-travel = Limite de curso a partir do zero (µm)
capture-zero = Estabeleça um zero físico seguro antes de conectar. Depois de uma parada, é preciso reconectar num zero conhecido.
capture-connect-rail = Conectar trilho
capture-disconnect-rail = Desconectar trilho
capture-jog = Mover o trilho um passo
capture-camera = Câmera e lente
capture-focus-note = Desative o foco automático contínuo e não toque no anel de foco. Redefina as marcas depois de qualquer movimento incerto. Os pulsos da lente não têm um espaçamento físico calibrado.
capture-connect-camera = Conectar câmera
capture-disconnect-camera = Desconectar câmera
capture-live-view = Atualizar a visualização ao vivo
capture-near = Focar um pulso mais perto
capture-far = Focar um pulso mais longe
capture-mark-near = Marcar ponto próximo
capture-mark-far = Marcar ponto distante
capture-invalidate = Redefinir as marcas da lente
capture-frames = Fotos (incluindo os dois extremos da lente)
capture-step = Espaçamento no trilho (µm, com sinal)
capture-settle = Estabilização após o movimento (ms)
capture-timeout = Tempo limite para o quadro externo (ms)
capture-lens = Bracketing entre as marcas da lente
capture-controller = Disparo pelo controlador e arquivo da captura conectada
capture-external = Esperar uma foto externa em cada posição
capture-built-in = Captura com a câmera integrada
capture-start = Capturar a sequência e empilhar
capture-stop = Parar a captura
capture-progress = Quadros empilhados: { $frames }
capture-preset-insect = Macro de insetos
capture-preset-product = Foto de produto
capture-preset-landscape = Paisagem
capture-preset-microscope = Microscópio

## Jobs

job-cancel = Cancelar
job-cancelling = Cancelando…
job-eta = { $stage }, faltam { $time }

## Status line

notice-dismiss = Dispensar
notice-saved-as = Salvo como { $path }
notice-no-stacks = Nenhuma pilha encontrada nessa pasta.
notice-no-stacks-web = Nenhuma pilha encontrada entre esses arquivos.
notice-exported = { $count ->
    [1] Um arquivo exportado
   *[other] { $count } arquivos exportados
} para { $folder }
notice-downloaded = { $count ->
    [1] Um arquivo baixado
   *[other] { $count } arquivos baixados
}
web-files-too-large = Esses arquivos ocupam { $size } GB, e a página já tem { $held } GB: uma página do navegador comporta { $limit } GB de arquivos. Adicione menos quadros ou quadros menores (JPEG em vez de TIFF, por exemplo), ou empilhe-os no aplicativo para computador.
device-gpu = GPU: { $name }
device-cpu = CPU

## Frame list

frames-heading = Quadros
frames-empty = Solte quadros ou uma pasta aqui, ou adicione-os:
frames-empty-web = Solte quadros aqui, ou adicione-os:
frames-enabled = Usar este quadro nas pilhas
frames-check = { $missing ->
    [0] { $changed ->
        [1] O arquivo de um quadro mudou desde que foi adicionado.
       *[other] Os arquivos de { $changed } quadros mudaram desde que foram adicionados.
    }
    [1] O arquivo de um quadro está faltando{ $changed ->
        [0] .
       *[other] , e { $changed } mudaram.
    }
   *[other] Os arquivos de { $missing } quadros estão faltando{ $changed ->
        [0] .
       *[other] , e { $changed } mudaram.
    }
}

flag-limit = limite
flag-limit-help = O alinhamento chegou a um limite (deslocamento, escala ou rotação) e o teria ultrapassado.
flag-low-score = pontuação baixa
flag-low-score-help = O quadro coincidiu com o vizinho menos do que a pontuação mínima.
flag-repeating-pattern = padrão repetido
flag-repeating-pattern-help = Um padrão repetido coincide em vários lugares: o alinhamento pode estar errado em um período.
flag-no-match = sem correspondência
flag-no-match-help = O quadro não tem nenhum detalhe em comum com o vizinho.
flag-not-refined = não refinado
flag-not-refined-help = O refinamento com o quadro mestre não coincidiu o bastante; fica a estimativa encadeada.
flag-out-of-focus = fora de foco
flag-out-of-focus-help = O quadro não tem nenhum detalhe em foco. Ele só é sinalizado: deixe-o de fora se não acrescentar nada.
flag-moved = movimento
flag-moved-help = Uma parte do objeto se moveu em relação ao quadro vizinho.
flag-off-trend = fora da tendência
flag-off-trend-help = O deslocamento, a escala ou a rotação do quadro está longe do que os vizinhos preveem, numa pilha que, fora isso, muda de forma gradual de um quadro para o outro: ele está fora da ordem de foco (Ordenar por escala o coloca no lugar), a câmera levou um esbarrão ou o alinhamento escorregou. Reproduza a tira de filme nesse ponto e deixe o quadro de fora se ele não se encaixar.
frame-master-help = O quadro com o qual os outros são alinhados, escolhido pela ordem de processamento. Clique com o botão direito em um quadro para torná-lo o mestre.
frame-master-chosen-help = O quadro com o qual os outros são alinhados, escolhido por você. Clique com o botão direito nele para que a pilha volte a escolher.
frame-make-master = Tornar mestre
tip-make-master = Alinha os outros quadros com este: eles são igualados ao brilho e à cor dele. Uma pilha já alinhada se ajusta a ele sem ler os quadros.
frame-master-automatic = Deixar a pilha escolher o mestre
tip-master-automatic = A ordem de processamento volta a escolher o mestre: por padrão, o quadro da extremidade estreita da pilha.

## Stack tab

stack-no-project = Abra um projeto ou adicione quadros para começar.
step-frames = 1. Quadros: { $count }
step-align = 2. Alinhar
step-stack = 3. Empilhar
stack-align = Alinhar
tip-align = Alinha os quadros entre si, corrigindo os itens marcados em Alinhamento.
stack-check-frames = Verificar quadros
tip-check-frames = Lê os quadros para verificar se todos têm o mesmo tamanho e os usa como foram fotografados. Prévia e Empilhar fazem isso antes, por conta própria.
align-enabled = Alinhar quadros
tip-align-enabled = Desative para quadros já alinhados por outro programa, ou fotografados sem que nada se movesse e com uma lente sem respiração de foco: eles são empilhados como foram fotografados, sem o tempo nem os avisos do alinhamento.
stack-preview = Prévia
stack-run = Empilhar quadros
stack-show-preview = Mostrar a prévia
tip-preview = Empilha uma versão com um quarto do tamanho em poucos segundos, para ver como ficará a pilha completa. Mudar uma configuração faz isso por conta própria.
tip-stack = Empilha os quadros alinhados em tamanho real num novo resultado, em segundo plano: enquanto isso, você pode continuar mudando configurações e vendo prévias.
align-none = Ainda não alinhados.
align-off = O alinhamento está desativado: os quadros serão empilhados como foram fotografados.
align-as-shot = { $count ->
    [1] Um quadro verificado, empilhado como foi fotografado.
   *[other] { $count } quadros verificados, empilhados como foram fotografados.
}
align-summary = { $aligned } de { $count } quadros alinhados, { $flagged } sinalizados, { $rejected } rejeitados.
align-changed = As configurações de alinhamento mudaram desde que os quadros foram alinhados: alinhe-os de novo.
align-develop-changed = As configurações de revelação mudaram desde que os quadros foram alinhados: alinhe-os de novo.
align-defects-changed = A máscara de poeira e pixels quentes mudou desde que os quadros foram alinhados: alinhe-os de novo.
align-moved = A ordem dos quadros mudou desde que foram alinhados: alinhe-os de novo.
align-order-changed = A ordem de processamento mudou: Alinhar reordena a pilha, sem ler os quadros.
align-out-of-order = { $count ->
    [1] Um quadro não está na ordem da sua ampliação: a pilha não está na ordem de foco.
   *[other] { $count } quadros não estão na ordem da sua ampliação: a pilha não está na ordem de foco.
}
align-sort = Ordenar por escala
tip-align-sort = Coloca os quadros na ordem da sua ampliação, que é a ordem de foco, e os alinha de novo. Até lá, cada quadro é alinhado com um vizinho que não é o mais próximo em foco, e o enquadramento estreito pode manter o campo de visão de um quadro que não é o mais estreito.
align-missing = { $count ->
    [1] Um quadro ainda não está alinhado: alinhe de novo.
   *[other] { $count } quadros ainda não estão alinhados: alinhe de novo.
}
learn-more = Saiba mais
help-title = Ajuda
help-missing = Esta versão do guia não tem essa seção.
help-online = Abrir o guia completo on-line

stack-method = Método
method-pyramid = Pirâmide
method-depth-map = Mapa de profundidade
method-average = Média ponderada
method-wavelet = Wavelet
method-both = Ambos (pirâmide e mapa de profundidade)
tip-method-pyramid = Escolhe o detalhe mais nítido escala por escala. O mais versátil, e o melhor onde detalhes próximos e distantes se sobrepõem, como pelos, cerdas e antenas. Pode aumentar um pouco o contraste e o ruído.
tip-method-depth-map = Pega cada pixel do quadro em que ele está mais nítido. Mantém as cores e os fundos suaves exatamente como foram fotografados, e precisa de um limiar de contraste. O melhor para objetos sem detalhes sobrepostos; pode deixar halos nas bordas.
tip-method-average = Mistura todos os quadros, cada um com peso pela sua nitidez. Rápido e suave, mas menos nítido que os outros. Use para resultados rápidos ou objetos simples.
tip-method-wavelet = Escolhe o detalhe mais nítido escala por escala, como a pirâmide, e mantém um pouco mais do detalhe mais fino, com um ruído parecido. Empilha só na CPU, várias vezes mais devagar que a pirâmide.
tip-method-both = Faz um resultado por pirâmide e outro por mapa de profundidade com os mesmos quadros, para compará-los ou retocar um a partir do outro.

setting-radius = Raio
setting-smoothing = Suavização
tip-radius = O tamanho da área, em pixels, sobre a qual a nitidez é medida. Aumente quando o ruído for confundido com detalhe; diminua para manter detalhes finos, como pelos finos.
tip-smoothing = Quão gradualmente o resultado passa de um quadro para o outro, em pixels. Aumente para esconder emendas e halos; diminua quando o detalhe fino parecer borrado.
tip-radius-pyramid = O método de pirâmide não tem raio nem suavização: escolhe o detalhe escala por escala. Sua configuração principal, Grão, fica em Avançado.
tip-radius-wavelet = O método wavelet não tem raio nem suavização: escolhe o detalhe escala por escala. Suas configurações ficam em Avançado.

align-terms = Alinhamento
align-shift = Deslocamento
align-scale = Escala
align-rotation = Rotação
align-brightness = Brilho
tip-align-shift = Corrige quadros que se moveram para os lados ou para cima e para baixo. Deixe ativado, a não ser que a câmera estivesse travada e o objeto não pudesse se mover.
tip-align-scale = Corrige a mudança de ampliação quando o foco se move (respiração de foco) ou quando um trilho move a câmera. Deixe ativado para a maioria das pilhas.
tip-align-rotation = Corrige quadros que giraram um pouco. Desative para pilhas feitas num trilho, que não pode girar, para que o alinhamento seja mais rápido e estável.
tip-align-brightness = Iguala o brilho de cada quadro ao do mestre, para luzes que piscam ou exposição que variou.
align-white-balance = Balanço de branco
tip-align-white-balance = Iguala a cor de cada quadro à do mestre, para JPEGs fotografados com balanço de branco automático ou luz que muda de cor. Muda a cor, não o brilho.

setting-framing = Enquadramento
framing-narrow = Estreito
framing-wide = Amplo
framing-common = Comum
tip-framing-narrow = Recorta para o campo de visão da extremidade estreita da pilha: todos os quadros cobrem todos os pixels. A opção segura padrão.
tip-framing-wide = Mantém o campo de visão mais amplo: as bordas vêm de menos quadros, e as partes que nenhum quadro cobre ficam transparentes.
tip-framing-common = Recorta para o que todos os quadros cobrem depois de alinhados.

advanced = Avançado
setting-grit = Redução de grão
tip-grit = Quanto do detalhe mais fino é misturado a partir dos quadros mais nítidos, em vez de vir só do mais nítido. Aumente para reduzir o ruído granulado nas áreas suaves; diminua para uma textura fina mais definida.
setting-range-limit = Limite de faixa
tip-range-limit = Mantém cada pixel dentro do brilho que os quadros têm naquele ponto, o que evita os halos e excessos que o método de pirâmide pode criar. Diminua só para deixar o contraste subir.
setting-levels = Níveis
tip-levels = Quantas escalas de detalhe a pirâmide tem (0 escolhe pelo tamanho da imagem). Raramente precisa mudar.
setting-tone = Tons
tone-compress = Comprimir
tone-clip = Cortar
tone-keep = Manter (sem cortar)
tip-tone = O que acontece com os poucos valores que a pirâmide empurra além do branco ou do preto: comprimidos de volta suavemente, cortados ou mantidos para editar depois num arquivo de 32 bits.
setting-decisions = Decisões
decisions-luminance = Por luminância
decisions-channels = Por canal
tip-decisions = Se o detalhe mais nítido é escolhido uma vez para todas as cores ou para cada canal de cor separadamente. Por canal pode ajudar com franjas de cor, mas pode alterar as cores.
setting-noise-floor = Piso de ruído
tip-noise-floor = Quão ruidosos são os quadros, em porcentagem do branco (0 desativa). O detalhe fino mais fraco que isso é tratado como ruído e misturado a partir de vários quadros, em vez de vir do mais ruidoso. Aumente para quadros de ISO alto; alto demais, suaviza o detalhe fino.
setting-window = Janela
window-small = 3 px
window-large = 5 px
tip-window = Sobre quantos pixels de largura o método wavelet mede o detalhe. 3 segue o detalhe fino mais de perto; 5 ignora mais ruído.
setting-lowpass = Tons gerais
lowpass-focus = Dos quadros nítidos
lowpass-average = Média
lowpass-select = Quadro mais escolhido
tip-lowpass = De onde o método wavelet tira os tons gerais: dos quadros em foco em cada lugar (o padrão), da média de todos os quadros (que pode clarear objetos escuros) ou do quadro escolhido mais vezes (que pode mostrar manchas em fundos suaves).
setting-wavelet = Filtro
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = O filtro wavelet. Bior 2.2, o padrão, é simétrico e mantém as bordas no lugar; Daubechies 2 é uma alternativa para comparar.
setting-consistency = Filtro de coerência
tip-consistency = Substitui as escolhas isoladas de um quadro, que o ruído produz, pelo quadro escolhido ao redor. Deixe ativado.
setting-power = Potência
tip-power = Com que força o quadro mais nítido predomina na mistura. Aumente para um resultado mais nítido, diminua para um mais suave.
threshold-when-stacking = O limiar de contraste é definido ao empilhar.

align-heading = Alinhamento
align-refine = Refinar com o mestre
tip-align-refine = Alinha de novo cada quadro diretamente com o quadro mestre, para que pequenos erros não se acumulem numa pilha longa, e mantém um quadro que coincide com o mestre mesmo que o vizinho o tivesse rejeitado. Ajuda sobretudo em pilhas rasas de quadros parecidos.
align-max-shift = Maior deslocamento (%)
align-max-scale = Maior mudança de escala (%)
align-max-rotation = Maior rotação (°)
tip-align-limits = Quanto o alinhamento pode mover, escalar ou girar um quadro em relação ao mestre. Aumente um limite quando quadros forem sinalizados por chegar a ele.
align-min-score = Pontuação mínima
tip-align-min-score = Quanto um quadro precisa coincidir com o vizinho para ser considerado alinhado, de 0 a 1. Diminua para pilhas difíceis, com pouco detalhe.
align-reject = Rejeitar quadros que falharem
tip-align-reject = Deixa de fora os quadros cujo alinhamento falhou ou chegou a um limite. Desativado, eles só são sinalizados.
align-resolution = Resolução do alinhamento
tip-align-resolution = O tamanho, em pixels, a que os quadros são reduzidos para o alinhamento. O alinhamento já tem precisão subpixel; valores maiores custam tempo com pouco ganho.
align-automatic-order = Começar pela extremidade estreita
tip-align-automatic-order = Alinha a partir da extremidade da pilha com o campo de visão mais estreito, para que todos os quadros cubram o resultado.
align-reverse-order = Inverter a ordem
tip-align-reverse-order = Processa a pilha a partir da outra extremidade.
align-min-sharp = Limite de fora de foco
tip-align-min-sharp = Sinaliza os quadros com menos detalhe em foco que isso, como os borrados do começo e do fim de uma pilha, para que você possa deixá-los de fora.
align-min-motion = Menor movimento sinalizado (px)
tip-align-min-motion = Sinaliza os quadros em que uma parte do objeto se moveu pelo menos esse número de pixels em relação ao quadro anterior, onde o quadro está em foco.
align-detect-defects = Detectar poeira e pixels quentes
tip-align-detect-defects = Encontra a poeira e os pixels quentes que ficam no mesmo lugar em todos os quadros e os apaga antes de alinhar.
stack-reset = Redefinir as configurações de empilhamento
align-reset = Redefinir as configurações de alinhamento

threshold-title = Limiar de contraste
threshold-text = As áreas em preto estão abaixo do limiar: suaves ou borradas demais para saber qual quadro é o mais nítido, por isso sua profundidade é preenchida a partir do entorno. Aumente até que o ruído e o fundo suave fiquem pretos, enquanto o detalhe do objeto continua visível.
threshold-auto = Automático
threshold-percentile = Percentil
threshold-level = Nível
tip-threshold-mode = Automático escolhe um limiar a partir da imagem; Percentil preenche pelo menos essa parte da imagem; Nível define o contraste diretamente.
tip-threshold = Arraste para aumentar ou diminuir o limiar; a imagem acompanha.
threshold-measuring = Medindo o foco…
threshold-below = { $share }% da imagem está abaixo do limiar.
threshold-continue = Continuar

outputs-heading = Resultados
output-compare = Comparar
tip-compare = Escolha dois resultados para compará-los lado a lado ou com uma linha divisória.
compare-split = Dividido
compare-side = Lado a lado
compare-hint = Escolha dois resultados para compará-los.
made-auto = limiar automático
made-percentile = preenche { $value }%
made-level = limiar { $value }

## Filmstrip

film-play = Reproduzir
film-stop = Parar
film-as-shot = Como fotografado
film-aligned = Alinhado
film-crop = Recorte a 100%
film-crop-make = Recortar a 100%
tip-film-crop = Lê todos os quadros em tamanho real e recorta a região que o visualizador mostra, alinhada, para que a tira de filme mostre movimentos de poucos pixels que as prévias pequenas escondem. Leva mais ou menos o tempo de ler os quadros uma vez.
tip-film-crop-play = Reproduz os recortes a 100% em vez das prévias pequenas.
tip-film = Arraste para cima e para baixo sobre as miniaturas para reproduzir a pilha quadro a quadro e ver o que se moveu entre eles. Esc volta ao visualizador.
film-thumbnail = Prévia de { $name }
tip-film-as-shot = Reproduz os quadros como foram fotografados, e não alinhados: as próprias correções do alinhamento aparecem então como movimento.
film-caption = Quadro { $index } de { $count }: { $name } ({ $how })
quality-master = mestre
quality-rejected = rejeitado
quality-score = correspondência { $score }
quality-tip = Pontuação { $score } · deslocamento { $x }, { $y } px · escala { $scale }% · rotação { $rotation }° · brilho ×{ $gain }
quality-tip-white-balance = Balanço de branco: vermelho ×{ $red } · verde ×{ $green } · azul ×{ $blue }

## Retouch tab

retouch-nothing = Primeiro empilhe os quadros: o retoque pinta sobre um resultado.
retouch-output = Resultado
retouch-pick-output = Escolher um resultado
retouch-opening = Abrindo o resultado para retoque…
retouch-repainting = Carregando as origens para pintar as pinceladas de novo…
retouch-hint = Escolha um resultado para retocar no painel à direita.
retouch-layers = Camadas
retouch-no-layers = Nenhuma camada ainda: a primeira pincelada cria uma.
retouch-layer = { $name } ({ $strokes ->
    [1] uma pincelada
   *[other] { $strokes } pinceladas
})
retouch-left-out = { $strokes ->
    [1] Uma pincelada de { $layer } pinta
   *[other] { $strokes } pinceladas de { $layer } pintam
} a partir { $why ->
    [frame-removed] do quadro { $source }, que foi removido do projeto
    [frame-not-aligned] do quadro { $source }, que o alinhamento já não tem
   *[output-removed] do resultado { $source }, que foi removido
}: { $strokes ->
    [1] ela fica de fora
   *[other] elas ficam de fora
} quando as pinceladas são pintadas de novo.
tip-left-out = O resultado mostrado ainda pode conter essas pinceladas, pintadas quando a origem existia. Desfazer, ocultar uma camada e exportar pintam as pinceladas de novo, sem elas; adicionar o quadro de volta e alinhar de novo as traz de volta.
tip-layer-visible = Mostrar ou ocultar as pinceladas desta camada.
tip-layer-active = As pinceladas vão para esta camada.
retouch-add-layer = Adicionar camada
retouch-remove-layer = Remover camada
retouch-source = Origem
retouch-standin = Origem: prévia enquanto o quadro carrega
retouch-source-frame = Quadro: { $name }
retouch-source-output = Resultado: { $name }
retouch-source-none = Nenhuma origem ainda: escolha um quadro ou um resultado, ou Ctrl+clique no resultado.
retouch-source-loading = Carregando a origem…
retouch-frame = Quadro
retouch-other-output = Outro resultado
retouch-pick = Escolher…
retouch-follow = Seguir o quadro mais nítido
tip-follow = Enquanto o ponteiro fica parado num ponto do resultado, a origem passa a ser o quadro em que esse ponto está mais nítido.
retouch-jump-hint = Ctrl+clique num ponto do resultado para usar o quadro em que ele está mais nítido.
retouch-map = Mapear os quadros mais nítidos
tip-map = Mede o foco dos quadros uma vez, para que clicar num ponto possa pular para o quadro em que ele está mais nítido.
retouch-mapping = Mapeando os quadros mais nítidos…
retouch-brush = Pincel
brush-details = Detalhes
brush-pixels = Pixels
brush-darken = Escurecer
brush-lighten = Clarear
brush-eraser = Borracha
tip-brush-details = Pinta o detalhe da origem, com o brilho e a cor igualados ao resultado para que as pinceladas se integrem, com borda dura onde há detalhe fino. O pincel para a maior parte do retoque.
tip-brush-pixels = Pinta a origem exatamente como ela é, com a dureza que você definir.
tip-brush-darken = Pinta a origem só onde ela é mais escura que o resultado: cerdas ou pelos escuros sobre um fundo claro.
tip-brush-lighten = Pinta a origem só onde ela é mais clara que o resultado: pelos claros sobre um fundo escuro.
tip-brush-eraser = Traz de volta o resultado como foi empilhado.
brush-size = Tamanho
tip-brush-size = O diâmetro do pincel, em pixels do resultado. [ e ] o diminuem e aumentam.
brush-hardness = Dureza
tip-brush-hardness = Quanto do pincel pinta por completo antes que a borda se desvaneça: baixa para uma borda suave que se integra, alta para uma borda definida.
brush-opacity = Opacidade
tip-brush-opacity = Com que força uma pincelada pinta.
brush-pressure = Usar a pressão da caneta
tip-brush-pressure = A pressão de uma caneta diminui o pincel, onde o sistema a informa (Windows).
retouch-boost = Aumento de brilho
tip-boost = Mostra as duas imagens mais claras, para trabalhar em regiões escuras. Muda só o que você vê, não o resultado.

## Export tab

export-nothing = Primeiro empilhe os quadros: cada pilha é um resultado para exportar.
export-settings = Configurações de exportação
export-format = Formato
tip-export-format = TIFF para editar; PNG para a web sem perda; JPEG para compartilhar; DNG para revelar a pilha como um arquivo RAW; OpenEXR para composição, em ponto flutuante de 32 bits.
export-depth = Profundidade de bits
tip-export-depth = 16 bits mantêm os degradês suaves na edição posterior; 8 bits bastam para uma imagem final; 32 bits em ponto flutuante mantêm todos os valores e a faixa estendida; 16 bits em ponto flutuante mantêm a faixa estendida num arquivo com cerca de metade do tamanho, com uns três dígitos de precisão.
export-depth-8 = 8 bits
export-depth-16 = 16 bits
export-depth-32 = 32 bits flutuante
export-depth-16-float = 16 bits flutuante
export-compression = Compactação
tip-tiff-compression = Deflate e LZW não perdem nada e geram arquivos menores; os arquivos sem compactação abrem em qualquer programa.
tip-exr-compression = ZIP serve para a maioria das imagens; PIZ, para as ruidosas; nenhum deles perde nada.
tip-dng-compression = JPEG sem perdas (arquivos de 16 bits) e Deflate (arquivos de 32 bits flutuante) geram arquivos menores que não perdem nada.
compression-none = Nenhuma
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP, linha por linha
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = JPEG sem perdas
export-exr-half = Meia precisão
tip-exr-half = Ponto flutuante de 16 bits: metade do tamanho, com menos precisão.
export-jpeg-quality = Qualidade
tip-jpeg-quality = De 90 a 95 para uma imagem a guardar, de 75 a 85 para a web.
export-subsampling = Detalhe de cor
tip-jpeg-subsampling = O detalhe de cor completo (4:4:4) mantém as bordas coloridas finas; 4:2:0 gera arquivos menores.
subsampling-444 = Completo (4:4:4)
subsampling-422 = Metade na horizontal (4:2:2)
subsampling-420 = Um quarto (4:2:0)
export-dng-look = Aparência
tip-dng-look = Processada mantém as cores como a pilha as tem; bruta as deixa para o programa de revelação RAW.
dng-look-rendered = Processada
dng-look-raw = Bruta
export-dng-preview = Incorporar uma prévia
tip-dng-preview = Uma imagem pequena no início do arquivo, que os navegadores de arquivos mostram sem revelá-lo.
export-extended-range = Manter a faixa estendida
tip-extended-range = Mantém os valores da pilha além do preto e do branco, antes de serem trazidos para a faixa normal, para editar em ponto flutuante. Só os arquivos em ponto flutuante podem guardá-los.
export-profile = Perfil de cor
export-profile-input = Manter o perfil dos quadros
tip-profile-input = O perfil em que os quadros foram fotografados ou exportados, incorporado ao arquivo.
export-profile-srgb = sRGB
tip-profile-srgb = As cores da web e da maioria das telas: a escolha mais segura para compartilhar.
export-profile-pro-photo = Gama ampla (ProPhoto RGB)
export-profile-rec2020 = Gama ampla (Rec. 2020)
tip-profile-wide = Mantém cores saturadas que o sRGB não comporta, para editar; converta para sRGB antes de compartilhar.
export-metadata = Copiar os metadados do quadro
tip-export-metadata = A câmera, a lente, a exposição, a data, o local e as palavras-chave do quadro, no arquivo.
tip-metadata-frame = O quadro, contado a partir de 1 na ordem da lista de quadros, cujos metadados o arquivo recebe.
export-template = Nome do arquivo
tip-export-template = O nome do arquivo sem a extensão. Os códigos abaixo são preenchidos.
export-tokens = Códigos: { $tokens }
export-alongside = Exportar também
export-depth-map = Mapa de profundidade
tip-export-depth-map = Em qual quadro cada ponto está mais nítido, como um TIFF cinza de 16 bits ao lado do resultado: para máscaras e 3D.
export-confidence-map = Mapa de confiança
tip-export-confidence-map = Quão seguro o mapa de profundidade está em cada ponto, como um TIFF cinza de 16 bits ao lado do resultado.
export-maps-none = Só os resultados por mapa de profundidade têm um mapa de profundidade e um mapa de confiança.
export-aligned-frames = Quadros alinhados
tip-export-aligned-frames = Cada quadro como foi alinhado sobre a área do resultado, como arquivos TIFF de 16 bits numa pasta própria: para retocar em outros programas.
export-aligned-as-output = No formato do resultado
tip-export-aligned-as-output = Grava os quadros alinhados com o formato, a profundidade de bits, a compactação e o perfil de cor definidos acima para o resultado, em vez de TIFF de 16 bits: em JPEG para dar uma olhada rápida, por exemplo.
export-pick = Escolha um resultado para exportar.
export-estimate = { $size } em { $files ->
    [1] um arquivo
   *[other] { $files } arquivos
}
export-estimate-about = Cerca de { $size } em { $files ->
    [1] um arquivo
   *[other] { $files } arquivos
}
tip-export-estimate = O tamanho dos arquivos compactados depende da imagem: o do arquivo principal é medido em alguns recortes do resultado, o que leva um instante, por isso é próximo, mas não exato; o dos arquivos que o acompanham é uma estimativa.
export-overwrite = Substituir os arquivos existentes
tip-export-overwrite = Desativado, uma exportação que substituiria um arquivo para e diz qual.
export-run = Exportar…
tip-export-run = Grava o resultado, e o que o acompanha, numa pasta que você escolher.
export-remove = Remover resultado

## Presets

menu-presets = Predefinições
presets-built-in = Predefinições integradas
presets-apply-file = Aplicar um arquivo de predefinição…
presets-save = Salvar como predefinição…
presets-save-title = Salvar como predefinição
preset-apply-title = Aplicar { $name }
preset-apply-groups = As configurações a tirar dela:
preset-apply = Aplicar
preset-name = Nome
preset-description = Descrição
preset-save-groups = As configurações a salvar:
preset-complete = Todas as configurações, também as padrão
tip-preset-complete = Ativado, aplicar a predefinição dá essas configurações, seja o que for que o projeto tinha. Desativado, ela guarda só o que você mudou e se sobrepõe a outras configurações.
preset-save = Salvar…
preset-group-develop = Revelação RAW
preset-group-align = Alinhamento
preset-group-stack = Empilhamento
preset-group-output = Resultado
notice-preset-applied = { $name } aplicada.
notice-preset-saved = Predefinição salva como { $path }
notice-preset-empty = { $name } não tem nenhuma configuração.

## Batch tab

batch-intro = Empilha todas as pilhas de uma pasta (uma pasta com pastas de pilhas, ou uma única pasta de quadros a separar em pilhas) em projetos e arquivos, conforme as configurações de exportação da predefinição, com um resumo.
batch-input = Pasta de pilhas
batch-output = Pasta de resultados
batch-preset = Predefinição
batch-preset-file = Um arquivo de predefinição
batch-preset-path = Arquivo de predefinição
batch-method = Método: { $method } (como na aba Empilhar)
batch-run = Executar o lote

## Preferences

prefs-title = Preferências
prefs-memory = Memória
prefs-memory-suggested = Usar a sugerida
prefs-memory-installed = Este computador tem { $installed } GB; sugere-se { $suggested } MiB.
prefs-memory-unknown = A memória instalada não é conhecida; sugere-se { $suggested } MiB.
prefs-memory-help = O empilhamento mantém seu trabalho na memória até esse limite. Além dele, o trabalho vai para a pasta de cache no disco: é mais lento, mas as pilhas grandes nunca ficam sem memória. Um quarto da memória instalada deixa o resto para o sistema e seus outros programas.
prefs-compute = Processamento
prefs-device-auto = A GPU quando passa no teste; senão, a CPU
tip-device-auto = A placa de vídeo empilha quando calcula o mesmo que a CPU, o que é verificado quando o FloraStack inicia.
prefs-device-cpu = Só a CPU
tip-device-cpu = Nunca a placa de vídeo: para quando o driver dela se comporta mal.
prefs-device-gpu = Qualquer GPU, também as de software
tip-device-gpu = Os renderizadores de software calculam corretamente, mas mais devagar que a CPU: para testes.
prefs-test-gpu = Testar a GPU
tip-test-gpu = Executa de novo o autoteste da GPU, agora: depois de atualizar o driver, por exemplo.
prefs-gpu-passed = A GPU passou: { $name }
prefs-gpu-unused = A CPU empilha: { $reason }
prefs-cache = Cache
prefs-cache-help = Os projetos temporários e o trabalho que excede a memória acima vão para cá. Os projetos temporários criados antes ficam onde estão.
prefs-cache-projects = Projetos temporários
prefs-cache-tiles = Trabalho do empilhamento no disco
prefs-cache-project = O cache do projeto aberto
prefs-cache-sources = Quadros transformados para retoque (no cache do projeto)
prefs-source-limit = Manter quadros transformados para retoque até
tip-source-limit = Um quadro usado como origem de retoque é mantido transformado sobre o resultado, com precisão total (cerca de 300 MB para 24 MP), para que escolhê-lo de novo seja rápido. Além desse limite, os usados há mais tempo são removidos; eles são transformados de novo quando necessário, e nada do que foi pintado muda.
prefs-cache-clean = Limpar
prefs-orphan-days = Oferecer para a lixeira os projetos sem nome depois de
prefs-days = {" "}dias
tip-orphan-days = Os projetos que você nunca nomeou ficam na pasta de cache. Quando um fica sem uso por esse tempo, você é consultado ao iniciar se quer movê-lo para a lixeira. Nada sai sem sua permissão.
prefs-temporary-limit = Manter projetos sem nome até
prefs-no-limit = sem limite
tip-temporary-limit = Quando os projetos que você nunca nomeou ocupam mais que isso, os usados há mais tempo também são oferecidos para a lixeira ao iniciar, seja qual for a idade: o aberto e o usado mais recentemente sempre ficam. Nada sai sem sua permissão. 0 para sem limite.
drive-removable = A pasta de cache está numa unidade removível: o que for movido para a lixeira a partir dela pode ser excluído para sempre.
drive-network = A pasta de cache está numa unidade de rede: o que for movido para a lixeira a partir dela pode ser excluído para sempre.
tip-cache-clean = Remove o que os empilhamentos interrompidos por uma falha deixaram no disco.
prefs-autosave = Salvamento automático
prefs-minutes = {" "}min
prefs-autosave-help = depois da primeira alteração não salva; 0 para nunca.
prefs-appearance = Aparência
prefs-theme = Tema
prefs-theme-dark = Escuro
prefs-theme-light = Claro
prefs-language = Idioma
language-system = Padrão do sistema ({ $name })
language-beta = { $name } (beta)
prefs-display = Perfil da tela
prefs-display-automatic = Automático
tip-display-automatic = O perfil que o sistema tem para a tela em que a janela está, consultado de novo quando a janela passa para outra tela.
prefs-display-srgb = sRGB
tip-display-srgb = Mostrar as imagens como sRGB, seja qual for a tela.
prefs-display-file = Arquivo de perfil
tip-display-file = Um arquivo de perfil ICC, usado em todas as telas, como um que o seu programa de calibração criou.
prefs-display-help = Como as cores do visualizador são produzidas para o seu monitor. Onde o próprio sistema gerencia as cores (o gerenciamento automático de cores do Windows ou o HDR), o visualizador envia sRGB e deixa o sistema convertê-lo.
display-profile-using = Mostrando as imagens com { $name }.
display-srgb-chosen = Mostrando as imagens como sRGB.
display-srgb-system = Mostrando as imagens como sRGB: o sistema as converte para esta tela.
display-srgb-none = Mostrando as imagens como sRGB: esta tela não tem perfil.
display-srgb-unusable = Mostrando as imagens como sRGB: o perfil da tela não pode ser usado ({ $reason }).
prefs-privacy = Privacidade
prefs-no-telemetry = O { $name } não envia nada a lugar nenhum: nem telemetria, nem estatísticas de uso, nem relatórios de falhas, nem verificação de atualizações. Suas fotos e configurações ficam neste computador.
prefs-ok = OK

## The viewer

view-hint = Solte quadros, uma pasta ou um projeto aqui.
view-hint-web = Solte quadros aqui.
view-loading = Carregando…
drop-hint = Solte para abrir ou adicionar

## Banners

orphans-found = { $count ->
    [1] Um projeto temporário que você não usa há algum tempo ocupa
   *[other] { $count } projetos temporários que você não usa há algum tempo ocupam
} { $size } MB.
orphans-trash = Mover para a lixeira
orphans-keep = Manter

## Dialogs

cancel = Cancelar
close = Fechar
browse = Procurar…
unsaved-title = Alterações não salvas
unsaved-text = O projeto tem alterações que não foram salvas.
unsaved-save = Salvar
unsaved-discard = Não salvar
save-as-name = Nome
save-as-folder = Na pasta
save-as-save = Salvar
about-version = Versão { $version }
about-text = Empilhamento de foco livre e de código aberto. Sob a licença MIT ou Apache 2.0.
stacks-title = Pilhas encontradas
stacks-found = { $count } pilhas nessa pasta. Escolha uma para adicionar:
stacks-found-web = { $count } pilhas entre esses arquivos. Escolha uma para adicionar:
stacks-stack = { $first } e os seguintes, { $count } quadros

## Command palette

palette-hint = Digite um comando ou uma ação…
palette-parameters = Parâmetros:
palette-json = Editar como JSON
palette-json-tip = Escrever os parâmetros como JSON em vez do formulário, ou voltar ao formulário.
palette-form-invalid = Um campo JSON não pode ser lido: corrija-o primeiro.
palette-run = Executar
palette-back = Voltar
palette-nothing = Nada corresponde.

## Scientific export and annotation controls

export-scientific = Resultados científicos e anotações
export-calibrated-depth = Profundidade calibrada (TIFF flutuante, µm)
export-known-step = O passo de captura é conhecido
export-z-step = Passo com sinal
export-z-origin = Z da primeira captura
export-z-convention = O Z segue a ordem de captura registrada, incluindo os quadros desativados ou rejeitados. Passos negativos invertem o sentido.
export-contribution-maps = Mapas de contribuição por quadro
export-alignment-csv = CSV dos parâmetros de alinhamento
export-sidecar-always = Toda exportação inclui um arquivo JSON auxiliar com as configurações, a versão e os hashes das entradas.
export-calibration = Calibração da objetiva ou da ampliação
calibration-none = Sem calibração
calibration-master = Meça os pixels por micrômetro na imagem do quadro mestre do alinhamento. A escala da área do resultado é aplicada automaticamente.
calibration-name = Nome do perfil
calibration-profile = Perfil de calibração
calibration-ppm = Pixels por micrômetro
calibration-save = Salvar e usar a calibração
calibration-delete = Excluir o perfil
export-annotations = Renderizar as camadas de anotação
annotation-remove = Remover camada
annotation-white = Tinta branca
annotation-text-size = Altura do texto (px)
annotation-auto-length = Comprimento da escala automático
annotation-position = Posição
annotation-top-left = Superior esquerda
annotation-top-right = Superior direita
annotation-bottom-left = Inferior esquerda
annotation-bottom-right = Inferior direita
annotation-style = Estilo da barra
annotation-solid = Sólida
annotation-bracket = Colchete
annotation-x = Posição horizontal
annotation-y = Posição vertical
annotation-add-scale = Adicionar barra de escala
annotation-scale-name = Barra de escala
annotation-label = Texto do rótulo
annotation-add-label = Adicionar rótulo de texto
parallax-title = Modelo 3D e estéreo
parallax-relative = Profundidade de foco relativa; inverta se o primeiro quadro for o mais distante. As superfícies ocultas ficam como buracos.
parallax-confidence = Confiança mínima
parallax-smoothing = Suavização da profundidade
parallax-reverse = Inverter o sentido da profundidade
parallax-relief = Altura do relevo
parallax-baseline = Base estéreo
parallax-jump = Salto máximo de profundidade
parallax-resolution = Limite de tamanho da imagem
parallax-grid = Limite da malha
parallax-frames = Quadros da animação
parallax-fps = Quadros por segundo da animação
parallax-view = Gerar a prévia 3D
parallax-show = Mostrar o relevo 3D
parallax-orbit = Arraste para orbitar, role para dar zoom, clique duas vezes para redefinir.
parallax-glb = Exportar GLB…
parallax-obj = Exportar OBJ…
parallax-parallel = Exportar par paralelo…
parallax-cross = Exportar par cruzado…
parallax-anaglyph = Exportar anáglifo vermelho-ciano…
parallax-animation = Exportar GIF oscilante…
parallax-exported = Exportação de paralaxe concluída.
relief-gpu-needed = O visualizador de órbita 3D precisa de um renderizador wgpu.

## The Adjust tab

adjust-nothing = Primeiro empilhe os quadros: os ajustes se aplicam a um resultado.
adjust-output = Resultado
adjust-pick-output = Escolher um resultado
adjust-opening = Abrindo o resultado para ajuste…
adjust-hint = Escolha um resultado para ajustar no painel à direita.
adjust-before = Antes
tip-adjust-before = Mostra o resultado como foi empilhado, sem os ajustes nem o recorte, para comparar.
adjust-show-mask = Mostrar a máscara
tip-adjust-show-mask = Tinge de vermelho a região da máscara selecionada.
adjust-reset = Redefinir tudo
tip-adjust-reset = Remove todos os ajustes e máscaras deste resultado, num único passo que Desfazer reverte.
adjust-geometry = Recortar e girar
adjust-rotate-left = Girar para a esquerda
tip-adjust-rotate-left = Gira a imagem um quarto de volta no sentido anti-horário.
adjust-rotate-right = Girar para a direita
tip-adjust-rotate-right = Gira a imagem um quarto de volta no sentido horário.
adjust-mirror-horizontal = Espelhar na horizontal
tip-adjust-mirror-horizontal = Troca a esquerda pela direita.
adjust-mirror-vertical = Espelhar na vertical
tip-adjust-mirror-vertical = Troca a parte de cima pela de baixo.
adjust-straighten = Endireitar
tip-adjust-straighten = Gira a imagem num ângulo pequeno, no sentido horário ao aumentar, e mantém a maior parte sem cantos vazios.
adjust-crop = Recortar
tip-adjust-crop = Mostra a imagem inteira com uma moldura em volta da parte a manter.
adjust-ratio = Proporção
adjust-ratio-free = Livre
adjust-ratio-original = Original
adjust-crop-done = Concluído
tip-adjust-crop-done = Mostra a imagem recortada. Enter e Esc também.
adjust-crop-reset = Redefinir o recorte
tip-adjust-crop-reset = Mantém de novo a imagem inteira, sem endireitar.
adjust-crop-hint = Arraste os cantos e os lados da moldura para dimensioná-la, ou o interior para movê-la.
adjust-light = Luz
adjust-color = Cor
adjust-detail = Detalhe
adjust-exposure = Exposição
tip-adjust-exposure = O brilho em pontos: +1 é o dobro do brilho.
adjust-contrast = Contraste
tip-adjust-contrast = Afasta os tons em torno do cinza médio, ou os aproxima.
adjust-highlights = Realces
tip-adjust-highlights = O brilho dos tons claros; diminuir recupera o detalhe neles.
adjust-shadows = Sombras
tip-adjust-shadows = O brilho dos tons escuros; aumentar os abre.
adjust-whites = Brancos
tip-adjust-whites = Move o ponto branco.
adjust-blacks = Pretos
tip-adjust-blacks = Move o ponto preto.
adjust-temperature = Temperatura
tip-adjust-temperature = Mais quente (ao aumentar) ou mais frio (ao diminuir) que o resultado como foi empilhado.
adjust-tint = Matiz
tip-adjust-tint = Magenta (ao aumentar) ou verde (ao diminuir).
adjust-vibrance = Vibração
tip-adjust-vibrance = Saturação que poupa as cores já saturadas. Só na imagem inteira.
adjust-saturation = Saturação
tip-adjust-saturation = A saturação de todas as cores por igual; no mínimo, preto e branco.
adjust-texture = Textura
tip-adjust-texture = O contraste do detalhe fino e da textura das superfícies.
adjust-clarity = Claridade
tip-adjust-clarity = O contraste do detalhe de tamanho médio: mais força ao aumentar, mais suavidade ao diminuir.
adjust-dehaze = Remover névoa
tip-adjust-dehaze = Remove a névoa, ou a acrescenta.
adjust-sharpening = Nitidez
tip-adjust-sharpening = Quanto a nitidez da imagem é reforçada.
adjust-sharpen-radius = Raio
tip-adjust-sharpen-radius = O tamanho do detalhe sobre o qual a nitidez atua, em pixels.
adjust-sharpen-detail = Detalhe
tip-adjust-sharpen-detail = Quanto a nitidez favorece o detalhe fino em vez das bordas.
adjust-sharpen-masking = Mascaramento
tip-adjust-sharpen-masking = Limita a nitidez às bordas, poupando as áreas suaves.
adjust-noise-reduction = Redução de ruído
tip-adjust-noise-reduction = Suaviza o ruído de luminância.
adjust-noise-detail = Detalhe
tip-adjust-noise-detail = Quanto detalhe a redução de ruído mantém.
adjust-color-noise = Ruído de cor
tip-adjust-color-noise = Suaviza os pontinhos coloridos.
adjust-masks = Máscaras
adjust-no-masks = Nenhuma máscara: os controles acima ajustam a imagem inteira.
tip-adjust-mask-visible = Mostra ou oculta os ajustes da máscara.
adjust-mask-unnamed = Máscara { $id }
adjust-add-mask = Adicionar máscara
adjust-remove-mask = Remover máscara
adjust-shape-subject = Áreas nítidas
adjust-shape-background = Áreas suaves
adjust-shape-object = Objeto principal (IA)
adjust-shape-described = Descrito (IA)
adjust-object-hint = Clique no objeto na imagem para selecioná-lo com o modelo de IA.
adjust-shape-ai-background = Fundo (IA)
adjust-ai = Seleção por IA
adjust-model-missing = A seleção por IA precisa do modelo SAM 3 da Meta (3,4 GB), que o FloraStack não inclui.
adjust-model-download = Página de download
adjust-model-license = Licença do SAM
adjust-model-steps = Na página de download, aceite a licença da Meta, baixe model.safetensors, vocab.json e merges.txt numa mesma pasta e escolha-a aqui.
adjust-model-choose = Escolher a pasta do modelo…
tip-adjust-model-choose = O FloraStack verifica os arquivos (o que leva um instante com 3,4 GB) e lembra a pasta.
adjust-model-checking = Verificando os arquivos do modelo…
adjust-ai-working = O modelo de IA está trabalhando… A primeira seleção carrega o modelo e lê a imagem, o que pode levar um minuto.
adjust-describe-hint = O que selecionar, em inglês: insect, por exemplo
adjust-describe-select = Selecionar
adjust-object-selected = Selecionado pelo modelo de IA. Clique de novo para acrescentar; Alt+clique para deixar uma parte de fora.
adjust-described = Tudo o que o modelo de IA vê como “{ $text }”.
adjust-shape-depth = Intervalo de profundidade
adjust-shape-linear = Gradiente linear
adjust-shape-radial = Gradiente radial
adjust-shape-brush = Pincel
adjust-shape-luminance = Intervalo de luminância
adjust-shape-color = Intervalo de cores
adjust-shape-whole = Imagem inteira
adjust-mask-name = Nome
adjust-invert = Inverter
tip-adjust-invert = Seleciona, em vez disso, o que a máscara deixa de fora.
adjust-refine = Refinar as bordas
tip-adjust-refine = Faz as bordas da máscara seguirem as da imagem.
adjust-amount = Intensidade
tip-adjust-amount = Com que força a máscara aplica os seus ajustes.
adjust-components = Formas
adjust-op-add = Adicionar
adjust-op-subtract = Subtrair
adjust-op-intersect = Interseção
adjust-remove-component = Remover
tip-adjust-remove-component = Remove esta forma da máscara.
adjust-add-component = Adicionar forma
adjust-mask-adjustments = Ajustes da máscara
adjust-sharpness = Nitidez
tip-adjust-sharpness = Aumenta a nitidez (ao aumentar) ou suaviza (ao diminuir) onde a máscara seleciona.
adjust-noise = Ruído
tip-adjust-noise = Reduz o ruído (ao aumentar) onde a máscara seleciona.
adjust-feather = Difusão
tip-adjust-feather = Quão suavemente a elipse se desvanece na borda.
adjust-angle = Ângulo
tip-adjust-angle = A rotação da elipse, em graus.
adjust-luminance-low = Mais escuro
tip-adjust-luminance-low = O tom mais escuro selecionado por completo, em pontos: 0 fica oito pontos abaixo do branco, 1 é o branco.
adjust-luminance-high = Mais claro
tip-adjust-luminance-high = O tom mais claro selecionado por completo; em 1, também tudo o que é mais claro.
adjust-low-feather = Transição abaixo
tip-adjust-low-feather = Até onde, abaixo do tom mais escuro, a seleção se desvanece.
adjust-high-feather = Transição acima
tip-adjust-high-feather = Até onde, acima do tom mais claro, a seleção se desvanece.
adjust-depth-from = De
tip-adjust-depth-from = Onde o intervalo começa: 0 é o primeiro quadro da pilha, 1 o último.
adjust-depth-to = Até
tip-adjust-depth-to = Onde o intervalo termina.
tip-adjust-depth-feather = Até onde, além do intervalo, a seleção se desvanece.
adjust-refine-color = Tolerância
tip-adjust-refine-color = Mais alta seleciona só as cores muito próximas das amostras.
adjust-color-samples = { $count ->
    [1] Uma cor amostrada
   *[other] { $count } cores amostradas
}
adjust-clear-samples = Limpar as amostras
adjust-brush-strokes = { $count ->
    [1] Uma pincelada
   *[other] { $count } pinceladas
}
adjust-linear-hint = Arraste as duas alças na imagem: efeito total na primeira, nenhum na segunda.
adjust-brush = Pincel
adjust-brush-size = Tamanho
tip-adjust-brush-size = O raio do pincel, como fração do lado maior da imagem.
tip-adjust-brush-feather = Quão suavemente a borda do pincel se desvanece.
adjust-brush-flow = Fluxo
tip-adjust-brush-flow = Quanto cada toque acrescenta.
adjust-erase = Apagar
tip-adjust-erase = Retira o que as pinceladas anteriores pintaram.
adjust-brush-hint = Arraste na imagem para pintar a máscara.
adjust-pick-color = Escolher uma cor
adjust-picking = Clique na imagem…
tip-adjust-pick-color = Clique na imagem para acrescentar a cor desse ponto ao intervalo de cores.
adjust-map-depth = Mapear a profundidade
tip-adjust-map-depth = Mede qual quadro estava em foco em cada ponto, uma vez, para o intervalo de profundidade.
adjust-mapping-depth = Medindo a profundidade da pilha…

## What the engine says (locales/en-US/engine.ftl): commands' titles and summaries

command-adjust-addMask-title = Adicionar máscara
command-adjust-addMask-summary = Adiciona uma máscara por cima das de um resultado, num único passo de desfazer.
command-adjust-close-title = Fechar o ajuste
command-adjust-close-summary = Fecha o resultado aberto para ajuste.
command-adjust-crop-title = Recortar e endireitar
command-adjust-crop-summary = Recorta um resultado, ou o endireita num ângulo, num único passo de desfazer.
command-adjust-describe-title = Descrever (IA)
command-adjust-describe-summary = Seleciona numa máscara, com o modelo de IA, tudo o que uma descrição nomeia no resultado aberto para ajuste, num único passo de desfazer.
command-adjust-get-title = Ajustes
command-adjust-get-summary = Os ajustes de um resultado: os da imagem inteira e os das máscaras.
command-adjust-mapDepth-title = Mapear a profundidade da pilha
command-adjust-mapDepth-summary = Mede a profundidade do resultado aberto para ajuste a partir do foco dos quadros, para as máscaras de profundidade.
command-adjust-mirror-title = Espelhar
command-adjust-mirror-summary = Espelha um resultado da esquerda para a direita ou de cima para baixo, num único passo de desfazer.
command-adjust-model-title = Modelo de IA
command-adjust-model-summary = Se o modelo SAM 3 da Meta, que as seleções por IA precisam, está instalado, e onde.
command-adjust-moveMask-title = Mover máscara
command-adjust-moveMask-summary = Move uma das máscaras de um resultado para outro lugar na ordem, num único passo de desfazer.
command-adjust-open-title = Abrir para ajuste
command-adjust-open-summary = Abre um resultado para ajuste, para que `adjust.preview` possa mostrar os ajustes.
command-adjust-preview-title = Prévia dos ajustes
command-adjust-preview-summary = Renderiza o resultado aberto para ajuste com os ajustes, reduzido para caber numa visualização.
command-adjust-removeMask-title = Remover máscara
command-adjust-removeMask-summary = Remove uma das máscaras de um resultado, num único passo de desfazer.
command-adjust-reset-title = Redefinir os ajustes
command-adjust-reset-summary = Remove os ajustes e as máscaras de um resultado, num único passo de desfazer.
command-adjust-rotate-title = Girar
command-adjust-rotate-summary = Gira um resultado em quartos de volta, num único passo de desfazer.
command-adjust-sampleColor-title = Amostrar cor
command-adjust-sampleColor-summary = A cor do resultado aberto para ajuste num ponto, para uma máscara de intervalo de cores.
command-adjust-select-title = Selecionar (IA)
command-adjust-select-summary = Seleciona numa máscara, com o modelo de IA, um objeto do resultado aberto para ajuste a partir de cliques nele, num único passo de desfazer.
command-adjust-set-title = Definir os ajustes
command-adjust-set-summary = Substitui os ajustes de um resultado, os da imagem inteira e os das máscaras, num único passo de desfazer.
command-adjust-setMask-title = Definir máscara
command-adjust-setMask-summary = Substitui uma das máscaras de um resultado, a que tem o mesmo id, num único passo de desfazer.
command-adjust-setModel-title = Definir a pasta do modelo de IA
command-adjust-setModel-summary = Verifica uma pasta com os arquivos do SAM 3 e a lembra para as seleções por IA.
command-adjust-stroke-title = Pincelada
command-adjust-stroke-summary = Pinta uma pincelada numa máscara, num único passo de desfazer.
command-align-get-title = Configurações de alinhamento
command-align-get-summary = As configurações de alinhamento, ordem, enquadramento e foco da pilha.
command-align-info-title = Alinhamento
command-align-info-summary = O alinhamento da pilha como o projeto o guarda: o de cada quadro, a ordem de processamento e os enquadramentos do resultado.
command-align-reset-title = Redefinir as configurações de alinhamento
command-align-reset-summary = Devolve todas as configurações de alinhamento ao padrão.
command-align-run-title = Alinhar quadros
command-align-run-summary = Alinha os quadros ativados e ordena a pilha a partir da extremidade estreita.
command-align-set-title = Definir as configurações de alinhamento
command-align-set-summary = Muda algumas das configurações de alinhamento, ordem, enquadramento e foco da pilha.
command-align-setMaster-title = Tornar mestre
command-align-setMaster-summary = Torna um quadro o mestre com o qual os outros são alinhados, ou deixa a pilha escolhê-lo de novo.
command-align-sortByScale-title = Ordenar os quadros por escala
command-align-sortByScale-summary = Coloca os quadros ativados na ordem da sua escala e depois os alinha nessa ordem.
command-annotation-get-title = Camadas de anotação
command-annotation-get-summary = Lista as camadas de anotação não destrutivas de um resultado.
command-annotation-set-title = Definir as camadas de anotação
command-annotation-set-summary = Substitui as camadas de anotação de um resultado num único passo de desfazer.
command-batch-run-title = Processar lote
command-batch-run-summary = Coloca pilhas na fila como projetos independentes, exporta os resultados e grava um resumo em CSV.
command-cache-info-title = Tamanho dos caches
command-cache-info-summary = Quanto os caches ocupam: projetos temporários, blocos transferidos para o disco e o cache do projeto aberto.
command-cache-removeAbandoned-title = Remover arquivos de blocos abandonados
command-cache-removeAbandoned-summary = Remove as pastas de blocos que execuções interrompidas por falha deixaram na pasta de blocos.
command-cache-setFolder-title = Definir a pasta de cache
command-cache-setFolder-summary = Coloca os projetos temporários e os blocos transferidos para o disco numa pasta à sua escolha.
command-cache-setSourceLimit-title = Definir o limite das origens de retoque
command-cache-setSourceLimit-summary = Limita o espaço em disco que os quadros transformados para retoque ocupam no cache do projeto.
command-calibration-get-title = Perfis de calibração
command-calibration-get-summary = Lista as calibrações de objetiva e de ampliação do usuário.
command-calibration-set-title = Salvar os perfis de calibração
command-calibration-set-summary = Substitui a biblioteca de perfis de calibração do usuário.
command-capture-calculate-title = Calcular o passo do trilho
command-capture-calculate-summary = Recomenda um espaçamento físico no trilho baseado na difração e explica a amostragem do sensor.
command-capture-camera-title = Controlar a câmera
command-capture-camera-summary = Detecta, conecta ou opera uma câmera compatível num processo de dispositivo.
command-capture-info-title = Dispositivos de captura
command-capture-info-summary = Informa os dispositivos conectados, os recursos e as marcas relativas da lente.
command-capture-rail-title = Controlar o trilho
command-capture-rail-summary = Lista as portas seriais, conecta um trilho, move-o ou o para.
command-capture-run-title = Capturar e empilhar
command-capture-run-summary = Fotografa uma sequência de lente ou de trilho na pasta monitorada enquanto empilha prévias.
command-compute-info-title = Dispositivo de cálculo
command-compute-info-summary = Qual dispositivo empilha, a GPU ou a CPU, por quê, e quanta memória o empilhamento pode usar.
command-compute-set-title = Definir o dispositivo de cálculo
command-compute-set-summary = Escolhe qual dispositivo empilha e quanta memória o empilhamento pode usar.
command-compute-test-title = Testar a GPU
command-compute-test-summary = Sonda a GPU de novo e executa o autoteste dela, agora.
command-defects-clear-title = Remover a máscara de defeitos
command-defects-clear-summary = Remove a máscara de defeitos da pilha, de modo que nenhum pixel é reconstruído.
command-defects-detect-title = Detectar poeira e pixels quentes
command-defects-detect-summary = Encontra a poeira e os pixels quentes dos quadros ativados e cria com eles a máscara de defeitos da pilha.
command-defects-export-title = Exportar a máscara de defeitos
command-defects-export-summary = Grava a máscara de defeitos da pilha como um PNG de 8 bits com manchas pretas sobre branco.
command-defects-import-title = Importar uma máscara de defeitos
command-defects-import-summary = Usa uma imagem de manchas pretas sobre branco como máscara de defeitos da pilha.
command-defects-info-title = Máscara de defeitos
command-defects-info-summary = Se a pilha tem uma máscara de defeitos, de onde ela veio e o que cobre.
command-develop-get-title = Configurações de revelação
command-develop-get-summary = As configurações de revelação dos quadros RAW da pilha e como foram determinadas.
command-develop-reset-title = Redefinir as configurações de revelação
command-develop-reset-summary = Devolve todas as configurações de revelação ao padrão.
command-develop-set-title = Definir as configurações de revelação
command-develop-set-summary = Muda algumas das configurações de revelação dos quadros RAW da pilha.
command-edit-history-title = Histórico de desfazer
command-edit-history-summary = Lista o que desfazer e refazer fariam, e se o projeto tem alterações não salvas.
command-edit-redo-title = Refazer
command-edit-redo-summary = Refaz a última alteração desfeita.
command-edit-undo-title = Desfazer
command-edit-undo-summary = Desfaz a última alteração no projeto.
command-export-estimate-title = Estimar o tamanho da exportação
command-export-estimate-summary = Mais ou menos quantos bytes a exportação de um resultado vai gravar, e em quantos arquivos.
command-export-get-title = Configurações de exportação
command-export-get-summary = As configurações de saída do projeto: formato, profundidade, perfil, metadados, nomes de arquivo e extras.
command-export-measure-title = Medir a compactação da exportação
command-export-measure-summary = Mede quanto um resultado se compacta com as configurações de exportação.
command-export-reproduce-title = Reproduzir uma exportação
command-export-reproduce-summary = Calcula de novo uma exportação a partir do arquivo auxiliar e dos arquivos de entrada originais.
command-export-reset-title = Redefinir as configurações de exportação
command-export-reset-summary = Devolve todas as configurações de saída ao padrão.
command-export-run-title = Exportar resultado
command-export-run-summary = Grava um resultado numa pasta com as configurações de saída, e os extras ao lado.
command-export-set-title = Definir as configurações de exportação
command-export-set-summary = Muda algumas das configurações de saída do projeto.
command-filmstrip-crop-title = Recortar a tira de filme a 100%
command-filmstrip-crop-summary = Faz o recorte alinhado de uma região de cada quadro em tamanho real, para a tira de filme.
command-filmstrip-list-title = Tira de filme
command-filmstrip-list-summary = As prévias de cada quadro, como fotografado e alinhado, com os seus avisos e o movimento encontrado nele.
command-filmstrip-update-title = Atualizar a tira de filme
command-filmstrip-update-summary = Faz as prévias dos quadros que faltam ou estão desatualizadas.
command-job-cancel-title = Cancelar tarefa
command-job-cancel-summary = Cancela uma tarefa.
command-job-list-title = Listar tarefas
command-job-list-summary = Lista as tarefas na fila e em andamento, depois as últimas que terminaram, com o progresso e os resultados.
command-output-list-title = Listar resultados
command-output-list-summary = Lista os resultados, do mais antigo ao mais recente: como cada um foi feito, seus mapas e suas camadas de retoque.
command-output-remove-title = Remover resultado
command-output-remove-summary = Remove um resultado do projeto.
command-output-rename-title = Renomear resultado
command-output-rename-summary = Renomeia um resultado.
command-output-render-title = Renderizar resultado
command-output-render-summary = Renderiza um resultado como ele é gravado: com as pinceladas de retoque visíveis e os ajustes.
command-output-save-title = Salvar resultado
command-output-save-summary = Grava um resultado num arquivo de imagem, com o formato, a profundidade e o perfil de cor indicados.
command-parallax-animate-title = Exportar animação oscilante
command-parallax-animate-summary = Exporta uma animação de paralaxe de vaivém em loop como GIF.
command-parallax-mesh-title = Exportar malha 3D
command-parallax-mesh-summary = Exporta um relevo de profundidade relativa com textura como GLB ou OBJ.
command-parallax-preview-title = Ver o relevo 3D
command-parallax-preview-summary = Gera um relevo com textura para o visualizador de órbita.
command-parallax-stereo-title = Exportar estéreo sintético
command-parallax-stereo-summary = Exporta pares estéreo paralelos ou cruzados, ou um PNG anáglifo vermelho-ciano.
command-preset-apply-title = Aplicar predefinição
command-preset-apply-summary = Aplica uma predefinição, de um arquivo ou integrada, por cima das preferências do projeto.
command-preset-list-title = Predefinições integradas
command-preset-list-summary = As predefinições que acompanham o FloraStack: o id, o nome, a descrição e os grupos de cada uma.
command-preset-read-title = Ler predefinição
command-preset-read-summary = Lê um arquivo de predefinição: o nome, a descrição e as preferências.
command-preset-save-title = Salvar predefinição
command-preset-save-summary = Salva as preferências do projeto, ou alguns grupos delas, como um arquivo de predefinição.
command-project-addFrames-title = Adicionar quadros
command-project-addFrames-summary = Adiciona arquivos de imagem e RAW de câmera ao fim da lista de quadros.
command-project-checkFrames-title = Verificar quadros
command-project-checkFrames-summary = Lista os quadros cujos arquivos estão faltando ou mudaram desde que foram adicionados.
command-project-close-title = Fechar projeto
command-project-close-summary = Fecha o projeto aberto.
command-project-findOrphans-title = Encontrar projetos temporários antigos
command-project-findOrphans-summary = Lista os projetos temporários antigos o bastante, ou além do limite de disco, para ir para a lixeira.
command-project-findStacks-title = Encontrar pilhas
command-project-findStacks-summary = Encontra onde começa cada pilha num lote de arquivos com várias, fotografadas uma depois da outra.
command-project-frames-title = Listar quadros
command-project-frames-summary = Lista os quadros em ordem, com seus arquivos, hashes e resumos de metadados.
command-project-info-title = Informações do projeto
command-project-info-summary = Descreve o projeto aberto: nome, pasta, quadros, resultados e estado de desfazer.
command-project-moveFrames-title = Mover quadros
command-project-moveFrames-summary = Move quadros para outro lugar da lista de quadros.
command-project-new-title = Novo projeto
command-project-new-summary = Cria uma pasta de projeto e abre o novo projeto, fechando o que está aberto.
command-project-open-title = Abrir projeto
command-project-open-summary = Abre uma pasta de projeto, fechando o projeto que está aberto.
command-project-removeFrames-title = Remover quadros
command-project-removeFrames-summary = Remove quadros da lista de quadros.
command-project-rename-title = Renomear projeto
command-project-rename-summary = Dá um nome ao projeto aberto, o que torna permanente um projeto temporário.
command-project-save-title = Salvar projeto
command-project-save-summary = Salva o projeto aberto no seu project.json.
command-project-saveAs-title = Salvar projeto como
command-project-saveAs-summary = Salva o projeto aberto em outra pasta, onde ele continua aberto.
command-project-setFramesEnabled-title = Ativar ou desativar quadros
command-project-setFramesEnabled-summary = Escolhe se os quadros entram nas pilhas.
command-project-trashOrphans-title = Mover projetos temporários antigos para a lixeira
command-project-trashOrphans-summary = Move os projetos temporários órfãos para a lixeira.
command-retouch-addLayer-title = Adicionar camada de retoque
command-retouch-addLayer-summary = Adiciona uma camada de retoque vazia por cima das de um resultado.
command-retouch-cancelPaint-title = Cancelar a pincelada ao vivo
command-retouch-cancelPaint-summary = Desfaz a pincelada que está sendo desenhada.
command-retouch-close-title = Fechar o retoque
command-retouch-close-summary = Fecha o resultado aberto para retoque, guardando o resultado no cache.
command-retouch-mapFocus-title = Mapear os quadros mais nítidos
command-retouch-mapFocus-summary = Associa cada ponto do resultado aberto para retoque ao seu quadro mais nítido.
command-retouch-open-title = Abrir para retoque
command-retouch-open-summary = Abre um resultado para retoque, com as pinceladas visíveis pintadas.
command-retouch-paint-title = Pintar ao vivo
command-retouch-paint-summary = Pinta parte de uma pincelada enquanto ela é desenhada, sem confirmá-la.
command-retouch-removeLayer-title = Remover camada de retoque
command-retouch-removeLayer-summary = Remove uma camada de retoque e as suas pinceladas.
command-retouch-repaint-title = Pintar as pinceladas de novo
command-retouch-repaint-summary = Carrega as origens de que as pinceladas visíveis precisam e as pinta de novo onde mudaram.
command-retouch-setLayerVisible-title = Mostrar camada de retoque
command-retouch-setLayerVisible-summary = Mostra ou oculta as pinceladas de uma camada de retoque.
command-retouch-setSource-title = Definir a origem do retoque
command-retouch-setSource-summary = Escolhe o quadro ou o resultado a partir do qual as pinceladas pintam.
command-retouch-sharpest-title = Quadro mais nítido
command-retouch-sharpest-summary = O quadro em que um ponto do resultado está mais nítido.
command-retouch-stroke-title = Pincelada de retoque
command-retouch-stroke-summary = Pinta uma pincelada no resultado aberto para retoque, num único passo de desfazer.
command-stack-average-title = Empilhar por média ponderada
command-stack-average-summary = Empilha os quadros alinhados por média ponderada num novo resultado.
command-stack-depthMap-title = Empilhar por mapa de profundidade
command-stack-depthMap-summary = Empilha os quadros alinhados com o método de mapa de profundidade num novo resultado.
command-stack-get-title = Configurações de empilhamento
command-stack-get-summary = As configurações dos métodos de empilhamento.
command-stack-preview-title = Prévia da pilha
command-stack-preview-summary = Empilha os quadros alinhados a um quarto do tamanho, como prévia rápida.
command-stack-pyramid-title = Empilhar por pirâmide
command-stack-pyramid-summary = Empilha os quadros alinhados com o método de pirâmide num novo resultado.
command-stack-reset-title = Redefinir as configurações de empilhamento
command-stack-reset-summary = Devolve todas as configurações de empilhamento ao padrão.
command-stack-set-title = Definir as configurações de empilhamento
command-stack-set-summary = Muda algumas das configurações dos métodos de empilhamento.
command-stack-slabbed-title = Empilhar em fatias
command-stack-slabbed-summary = Empilha os quadros alinhados em fatias sobrepostas com um método, e depois as fatias com outro.
command-stack-threshold-title = Mostrar o limiar de contraste
command-stack-threshold-summary = Mostra quais partes da pilha ficam abaixo do limiar de contraste do mapa de profundidade.
command-stack-wavelet-title = Empilhar por wavelet
command-stack-wavelet-summary = Empilha os quadros alinhados com o método wavelet num novo resultado.
command-watch-run-title = Monitorar a pasta de captura
command-watch-run-summary = Incorpora os quadros já gravados, alinha os que chegam e atualiza uma prévia até a captura parar.

## The stages of jobs, beside their progress

stage-aligning-arriving-frames = Alinhando os quadros que chegam
stage-aligning-frames = Alinhando quadros
stage-capturing-frames-and-updating-preview = Capturando quadros e atualizando a prévia
stage-checking-frames = Verificando quadros
stage-checking-the-model = Verificando o modelo
stage-choosing-detail = Escolhendo o detalhe
stage-choosing-the-master = Escolhendo o mestre
stage-comparing-frames = Comparando quadros
stage-compositing = Compondo
stage-cropping-frames = Recortando quadros
stage-encoding = Codificando
stage-finding-dust-and-hot-pixels = Procurando poeira e pixels quentes
stage-finding-files = Procurando arquivos
stage-finishing = Finalizando
stage-listing-files = Listando arquivos
stage-loading-the-ai-model = Carregando o modelo de IA
stage-loading-the-source = Carregando a origem
stage-loading-the-sources = Carregando as origens
stage-making-previews = Gerando prévias
stage-mapping = Mapeando
stage-measuring-compression = Medindo a compactação
stage-measuring-focus = Medindo o foco
stage-measuring-scales = Medindo as escalas
stage-ordering-the-stack = Ordenando a pilha
stage-painting-strokes = Pintando pinceladas
stage-preparing-and-publishing-files = Preparando e publicando arquivos
stage-processing-stack-queue = Processando a fila de pilhas
stage-reading = Lendo
stage-reading-frames = Lendo quadros
stage-reading-the-image = Lendo a imagem
stage-reading-the-mask = Lendo a máscara
stage-rendering = Renderizando
stage-reproducing-export = Reproduzindo a exportação
stage-selecting = Selecionando
stage-shooting-and-stacking-previews = Fotografando e empilhando prévias
stage-showing-the-threshold = Mostrando o limiar
stage-stacking-frames = Empilhando quadros
stage-stacking-slabs = Empilhando cada fatia
stage-stacking-the-slabs = Empilhando as fatias entre si
stage-testing-the-gpu = Testando a GPU
stage-writing = Gravando
stage-writing-the-mask = Gravando a máscara

## The built-in presets

built-in-insect-macro-name = Macro de insetos
built-in-insect-macro-description = Insetos e outros objetos pequenos, com a câmera na mão ou num trilho: todas as correções de alinhamento, refinadas com o quadro mestre, com os quadros em que o objeto se moveu sinalizados; o detalhe fino da pirâmide mantido dentro da faixa dos quadros contra os halos; um TIFF de 16 bits nas cores da câmera, com os metadados.
built-in-product-shot-name = Foto de produto
built-in-product-shot-description = Objetos parados num tripé sob luz controlada: deslocamento e escala corrigidos (respiração de foco), sem rotação, brilho igualado de flash para flash, recorte para o que todos os quadros cobrem; o detalhe mais fino da pirâmide misturado para superfícies limpas (redução de grão 0.75); um TIFF de 16 bits em sRGB, pronto para catálogos e a web.
built-in-landscape-name = Paisagem
built-in-landscape-description = Cenas de perto até longe num tripé: respiração de foco e brilho corrigidos, sem rotação; o mapa de profundidade com uma mistura mais suave e um limiar que preenche céus e água lisos a partir do entorno; um TIFF de 16 bits em gama ampla (ProPhoto) para editar.
built-in-microscope-name = Microscópio
built-in-microscope-description = Pilhas feitas num microscópio, movendo a platina entre os quadros: deslocamento e brilho corrigidos (oscilação da lâmpada), sem escala nem rotação, poeira do sensor detectada e apagada, recorte para o que todos os quadros cobrem; o detalhe mais fino da pirâmide misturado contra o ruído (redução de grão 0.75); um TIFF de 16 bits.

## What introduces an error, before its details in English; $command is the title of the command it stopped

error-unknown-command = “{ $command }” não é um comando.
error-params = “{ $command }” não funciona com essas configurações.
error-unavailable = “{ $command }” não pode ser executado agora.
error-conflict = “{ $command }” precisa esperar uma tarefa em andamento.
error-not-found = “{ $command }” precisa de algo que não existe.
error-forbidden = “{ $command }” não é permitido nesta conexão.
error-cancelled = “{ $command }” foi cancelado.
error-project = Não foi possível ler, alterar ou salvar o projeto.
error-frame = Um quadro não pode ser usado.
error-codec = Não foi possível ler ou gravar um arquivo de imagem.
error-raw = Não foi possível ler um arquivo RAW.
error-align = Não foi possível alinhar os quadros.
error-stack = Não foi possível empilhar os quadros.
error-retouch = Não foi possível pintar as pinceladas.
error-adjust = Não foi possível aplicar os ajustes.
error-internal = “{ $command }” falhou por causa de um erro no programa.
error-view = Não é possível mostrar a imagem.
