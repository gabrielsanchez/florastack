<!-- source: 151387197627 -->
# Exportação, predefinições e preferências {#exporting-presets-and-preferences}

## A aba Exportar {#the-export-tab}

Cada pilha que você faz é um *resultado* do projeto, guardado até você removê-lo. A aba Exportar grava um resultado num
arquivo, com o que o acompanha. Escolha o resultado na lista, confira as configurações e pressione **Exportar…** para
escolher uma pasta. As configurações são do projeto, salvas com ele, e uma [predefinição](#presets) pode levá-las.

![A aba Exportar](../images/export.webp)

| Configuração | Opções |
|---|---|
| **Formato** | **TIFF** para edição; **PNG** para a web sem perda; **JPEG** para compartilhar; **DNG** para revelar a pilha como um arquivo RAW num conversor RAW; **OpenEXR** para composição, em ponto flutuante de 32 bits |
| **Profundidade de bits** | 16 bits mantêm gradientes suaves durante a edição posterior; 8 bits bastam para uma imagem final; ponto flutuante de 32 bits mantém todos os valores e a faixa estendida; ponto flutuante de 16 bits (TIFF) também mantém a faixa estendida, com cerca de três algarismos significativos, num arquivo cerca de 2,5 vezes menor que o de ponto flutuante de 32 bits. Cada formato oferece o que consegue guardar |
| **Compactação** | TIFF: Deflate ou LZW (menores, sem perda) ou nenhuma (abre em qualquer lugar). OpenEXR: ZIP, PIZ (imagens com ruído) e outros, todos sem perda, e meio ponto flutuante. DNG: JPEG sem perda para arquivos de 16 bits e Deflate para os de ponto flutuante de 32 bits, ou nenhuma, e **Incorporar uma prévia** (ativado por padrão), uma pequena imagem no início do arquivo que os navegadores de arquivos mostram sem revelá-lo. JPEG: qualidade (90 a 95 para guardar, 75 a 85 para a web) e detalhe de cor |
| **Perfil de cor** | **Manter o perfil dos quadros** (o padrão: aquele em que foram fotografados ou exportados), **sRGB** (o mais seguro para compartilhar) ou um gamut amplo (**ProPhoto RGB** ou **Rec. 2020**) que mantém as cores saturadas para edição |
| **Copiar os metadados do quadro** | A câmera, a lente, a exposição, a data, o local e as palavras-chave desse quadro (contado a partir de 1 na lista de quadros), no arquivo |
| **Nome do arquivo** | O nome sem a extensão; `{project}`, `{name}` (o do resultado), `{method}`, `{frames}`, `{first}`, `{last}` (os nomes de arquivo do primeiro e do último quadro), `{date}` e `{id}` são preenchidos |
| **Exportar também** | O **mapa de profundidade** e o **mapa de confiança** de um resultado por mapa de profundidade, como TIFFs cinza de 16 bits ao lado dele; os **quadros alinhados**, cada um deformado sobre a tela do resultado, como TIFFs de 16 bits numa pasta própria, para retocar em outros programas, ou com **No formato do resultado** no formato, profundidade, compactação e perfil definidos para o resultado |

Um DNG de ponto flutuante de 32 bits guarda o branco em 1 e precisa de um conversor RAW que leia DNG 1.4 ou posterior.
Os arquivos TIFF e DNG são gravados uma parte de cada vez, então exportar ocupa pouca memória além do próprio
resultado; um cujas amostras possam passar de 4 GB é gravado como BigTIFF, que a maioria dos programas atuais lê, mas
os mais antigos talvez não.

**Manter a faixa estendida** (só arquivos de ponto flutuante) mantém os valores que a pirâmide empurrou além do preto
e do branco, antes de serem trazidos de volta à faixa. A aba mostra o tamanho que a exportação vai ocupar e o nome do
arquivo principal; uma exportação que substituiria um arquivo para e diz qual, a menos que **Substituir os arquivos
existentes** esteja ativado. O tamanho de um arquivo compactado depende da imagem: a aba mostra primeiro um tamanho
típico e, um momento depois, um medido em alguns recortes do resultado gravados com as configurações, geralmente a
menos de um quinto do que é gravado.

Cada exportação também grava um *sidecar* JSON ao lado da imagem (`<file>.json`) que registra a versão do software,
todas as configurações e os hashes das entradas, a partir do qual `florastack-cli reproduce` gera a mesma imagem de
novo. [Exportações científicas e anotações](scientific-exports.md) o descreve, com a profundidade calibrada, os mapas
de contribuição por quadro, o CSV de alinhamento e as barras de escala e rótulos da seção **Resultados científicos e
anotações** da aba; [Relevos 3D e estéreo](3d-stereo.md), a seção **Modelo 3D e estéreo**.

## Predefinições {#presets}

Uma predefinição é um arquivo TOML com parte das configurações de um projeto, em quatro grupos: **Revelação RAW**,
**Alinhamento**, **Empilhamento** e **Resultado**. O menu **Predefinições** aplica uma e salva as configurações do
projeto como uma.

- As **Predefinições integradas** são um ponto de partida para objetos comuns: **Macro de insetos**, **Foto de
  produto**, **Paisagem** e **Microscópio**. A dica de cada uma diz o que ela define.
- **Aplicar um arquivo de predefinição…** aplica uma predefinição que você salvou ou recebeu. Ao aplicar, pergunta
  quais grupos tomar, então você pode tomar só as configurações de saída de uma predefinição, por exemplo.
- **Salvar como predefinição…** salva as configurações do projeto. Por padrão, o arquivo contém só o que você mudou em
  relação aos padrões, para que se sobreponha a outras configurações ao ser aplicado; **Todas as configurações, também
  as padrão** salva todas elas, para uma predefinição que dê as mesmas configurações seja qual for o projeto.

As predefinições se sobrepõem: aplicar uma muda só as configurações que ela contém. Uma predefinição para a revelação
RAW da sua câmera e outra para o seu formato de saída podem ser aplicadas uma depois da outra. A ferramenta de linha
de comando aceita uma predefinição com `--preset FILE`, ou uma integrada como `--preset builtin:insect-macro`
(`product-shot`, `landscape`, `microscope`).

Um arquivo de predefinição tem esta cara; todas as chaves são opcionais:

```toml
[preset]
name = "Rail, 5x"
description = "Microscope objective on a rail: shift only, the pyramid with low grit."

[develop]
white_balance = "as-shot"

[align]
shift_x = true
shift_y = true
scale = false
rotation = false
framing = "common"

[stack.pyramid]
grit = 0.25

[output]
format = "tiff"
depth = "u16"
profile = "srgb"
```

Os [comandos do motor](../reference/commands.md) (em inglês) `develop.set`, `align.set`, `stack.set` e `export.set`
aceitam as mesmas chaves, e `develop.get`, `align.get`, `stack.get` e `export.get` mostram todas com os valores atuais.

## Preferências {#preferences}

**Arquivo > Preferências…** (Ctrl+,) guarda o que pertence a este computador e não a um projeto:

- **Memória**: quanta memória o empilhamento pode usar antes de passar o trabalho para o disco; sugere-se um quarto
  da memória instalada. [GPU, memória e cache](performance.md) explica isso.
- **Processamento**: a GPU quando ela passa no teste, só a CPU, ou qualquer GPU (também as de software, para testes);
  **Testar a GPU** executa de novo o autoteste, depois de uma atualização de driver, por exemplo.
- **Cache**: para onde vão os projetos temporários e o trabalho do empilhamento em disco, quanto cada um ocupa, depois
  de quantos dias sem uso um projeto temporário é oferecido para a lixeira e quanto disco os projetos temporários podem
  ocupar antes que os usados há mais tempo o sejam (10 GiB por padrão, 0 para sem limite), quanto disco os quadros
  deformados para retoque podem ocupar no cache de um projeto (4 GiB por padrão; além disso saem os usados há mais
  tempo), e **Limpar**, que remove o que pilhas que travaram deixaram para trás.
- **Salvamento automático**: salva o projeto alguns minutos depois da primeira mudança não salva (0 para nunca).
- **Aparência**: o tema (escuro ou claro, também com Ctrl+Shift+T) e o idioma, também em **Exibir > Idioma
  (Language)**, que muda na hora. **Padrão do sistema** segue o idioma do seu sistema (no navegador, o do navegador)
  quando o FloraStack o tem, e usa o inglês caso contrário. Além do inglês, há espanhol, português do Brasil, francês,
  alemão e japonês, cada um marcado como "beta" porque ninguém que fale o idioma revisou a tradução ainda. A introdução
  e o guia do usuário deste guia, e as janelas de ajuda que o "?" abre, estão em todos eles também (o menu de idioma no
  topo de cada página do guia troca o idioma); o resto do guia, a ferramenta de linha de comando e os detalhes dos
  erros estão em inglês seja qual for o idioma. [Translating the app](../dev/translating.md) (em inglês) explica como
  corrigir uma tradução ou adicionar uma.
- **Perfil da tela**: como as cores do visualizador são preparadas para o seu monitor. **Automático** usa o perfil que
  o seu sistema tem para a tela em que a janela está (as configurações de tela do Windows, o ColorSync do macOS, ou um
  gerenciador de cores como o colord no Linux sob X11), e verifica de novo quando você move a janela para outra tela;
  **sRGB** o ignora; e **Arquivo de perfil** usa um arquivo ICC que você escolhe, como um que o seu software de
  calibração gerou, em todas as telas. Um perfil ausente ou que não pode ser usado cai para sRGB, e a caixa de diálogo
  diz por quê. Onde o próprio sistema converte as cores para a tela (o gerenciamento automático de cores do Windows, ou
  HDR), o visualizador envia sRGB e deixa a conversão para ele, para que ela nunca aconteça duas vezes. Só o
  visualizador tem as cores gerenciadas assim: os arquivos exportados não são afetados.

O FloraStack não envia nada a lugar nenhum: nada de telemetria, estatísticas de uso, relatórios de falhas ou
verificação de atualizações.
