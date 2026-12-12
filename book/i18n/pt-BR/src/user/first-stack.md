<!-- source: 317bebeba0c5 -->
# Sua primeira pilha em cinco minutos {#your-first-stack-in-five-minutes}

Você precisa de uma pilha: uma série de fotos de um mesmo objeto, cada uma focada um pouco mais longe que a anterior,
do ponto mais próximo que você quer nítido até o mais distante. O bracketing de foco de uma câmera faz uma, um trilho
de foco também, e girar um pouco o anel de foco entre as fotos com a câmera num tripé também.
[Fotografar para o empilhamento de foco](shooting.md) explica como fazer uma boa; para uma primeira tentativa,
quaisquer 5 a 30 fotos de um objeto pequeno servem. Funcionam arquivos RAW, DNG, TIFF, JPEG, PNG, WebP e OpenEXR.

Este capítulo também existe como [vídeo de cinco minutos](https://www.youtube.com/watch?v=RiN_XMd93IQ "Sua primeira pilha em cinco minutos")
(em inglês), que empilha um grilo do começo ao fim.

## 1. Adicione os quadros {#1-add-the-frames}

Inicie o FloraStack e solte as fotos, ou a pasta que as contém, sobre a janela, ou copie-as no Explorador de Arquivos
ou no Finder e cole-as na janela com Ctrl+V (Cmd+V num Mac). (Ou **Arquivo > Adicionar quadros…**.) Elas se tornam os
quadros de um projeto novo e temporário e aparecem na lista de quadros à esquerda, na ordem dos nomes dos arquivos; o
visualizador, no meio, mostra o selecionado.

A ordem importa: os quadros são empilhados de uma ponta à outra da faixa de foco, e os nomes de arquivo de uma câmera
ou de um trilho já vêm nessa ordem. Se os seus não estiverem, veja
[pilhas fora de ordem](troubleshooting.md#out-of-order-stacks).

## 2. Alinhe {#2-align}

Pressione **Alinhar** na aba Empilhar, à direita (ou **Pilha > Alinhar quadros**, ou Ctrl+L; ⌘L no macOS). O
alinhamento mede quanto cada quadro se deslocou, girou e mudou de escala em relação ao vizinho, e corrige isso; focar
muda um pouco a ampliação de uma lente, e até um tripé se mexe. Leva alguns segundos para um punhado de quadros.

Cada quadro da lista mostra então quão bem correspondeu ao vizinho, de 0 a 1. Uma boa pilha pontua acima de 0.9 em
toda parte. Vale a pena olhar os quadros sinalizados como **fora de foco** (os borrados das pontas), **movimento** ou
**pontuação baixa**; desmarque um quadro para deixá-lo de fora, e alinhe de novo.

Quadros que já estão alinhados, por outro software ou porque nada se moveu enquanto eram fotografados, podem pular
este passo: desmarque **Alinhar quadros** e eles serão empilhados como foram fotografados
([Dispensar o alinhamento](stack-tab.md#skipping-alignment)).

## 3. Empilhe {#3-stack}

O método da aba Empilhar é **Pirâmide** por padrão, o mais versátil. Assim que os quadros estão alinhados, uma prévia
a um quarto do tamanho aparece no visualizador: a primeira leva alguns segundos, enquanto os quadros são lidos, e ela é
refeita, em menos de um segundo, sempre que você muda uma configuração.

Pressione **Empilhar quadros** para o resultado em tamanho real. Ele roda em segundo plano, com o progresso e o tempo
restante na barra superior; enquanto isso, você pode continuar mudando configurações e vendo prévias. O resultado
aparece na lista **Resultados**, abaixo das configurações, e no visualizador.

![A aba Empilhar, com a lista de quadros à esquerda e o resultado no visualizador](../images/stack.webp)

Dê zoom de 100% (Ctrl+1, ou **Exibir > Zoom de 100%**) e observe o detalhe fino. Imagens de até 16.384 pixels no lado
maior mostram cada pixel a 100%; as maiores aparecem reduzidas a esse tamanho. Se você vir halos ao longo das bordas,
pelos borrados ou manchas, [Escolher um método](methods.md) explica no que cada método é bom, e **Ambos** gera um
resultado de pirâmide e um de mapa de profundidade para comparar: marque **Comparar** em dois resultados para vê-los
lado a lado ou com uma linha divisória.

## 4. Exporte {#4-export}

Abra a aba **Exportar**, escolha o resultado e pressione **Exportar…**: escolha uma pasta, e a imagem empilhada é
gravada ali, como um TIFF de 16 bits com os metadados do primeiro quadro, a menos que você mude as configurações de
exportação. O TIFF guarda tudo para edição; o JPEG é para compartilhar.
[Exportação, predefinições e preferências](export.md) explica as opções.

![A aba Exportar](../images/export.webp)

## 5. Guarde o projeto, ou não {#5-keep-the-project-or-not}

O projeto guarda o alinhamento dos quadros, cada resultado e seu retoque. Até você dar um nome a ele, é temporário:
**Arquivo > Salvar como…** o nomeia e o coloca numa pasta à sua escolha, como `<name>.florastack/`, que
**Arquivo > Abrir projeto…** abre de novo. Projetos temporários sem uso há 30 dias são oferecidos para a lixeira na
próxima vez que o FloraStack inicia.

Um projeto aponta para as suas fotos onde elas estão; não guarda cópia delas. Mantenha a pasta do projeto junto das
fotos, na mesma pasta ou numa próxima, e você poderá mover os dois juntos, para outro disco ou outro computador: o
projeto encontra os quadros pela posição deles em relação a ele mesmo. Quando um projeto abre, o FloraStack avisa quais
quadros estão faltando ou mudaram desde que você os adicionou.

## O mesmo pela linha de comando {#the-same-from-the-command-line}

```sh
florastack-cli stack path/to/photos --out result.tif
```

alinha e empilha as fotos dessa pasta pelo método de pirâmide e grava um TIFF de 16 bits. No Windows, você também pode
arrastar as fotos sobre `florastack-cli.exe` no Explorador de Arquivos: ele as empilha com as configurações padrão em
`<first photo>-stacked.tif`, ao lado delas. [A ferramenta de linha de comando](../reference/cli.md) (em inglês) lista
todas as opções.

## Próximos passos {#next}

- **Ajuda > Atalhos de teclado** (F1) lista os atalhos, e Ctrl+K (⌘K no macOS) abre a paleta de comandos, que executa
  qualquer um dos [comandos](../reference/commands.md) (em inglês) do FloraStack pelo nome. Um comando com parâmetros
  os abre como um formulário, preenchido a partir de um exemplo: marque uma configuração para mudá-la do padrão, ou
  marque **Editar como JSON** para escrevê-los em JSON.
- [Retoque](retouching.md) conserta o que nenhum método acerta sozinho, pintando a partir dos quadros.
- [Ajustar a imagem](adjusting.md) a finaliza: tons, cor e detalhe, para a imagem inteira e dentro de máscaras, como o
  objeto principal ou uma faixa da sua profundidade.
- [A aba Empilhar](stack-tab.md) explica cada configuração.
- [Fotografar para o empilhamento de foco](shooting.md) facilita empilhar a próxima pilha.
