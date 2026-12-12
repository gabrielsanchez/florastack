<!-- source: 9be8eb1afdcc -->
# Exportações científicas e anotações {#scientific-exports-and-annotations}

A seção **Resultados científicos e anotações** da aba Exportar usa os mesmos comandos do registro que os scripts e a
CLI. `export.set` salva as configurações de exportação do projeto; `export.run` pode substituí-las para uma exportação.
`output.save` e as exportações em lote e por monitoramento também gravam manifestos de reprodutibilidade.

| Opção | Arquivo e valores |
|---|---|
| `depth_map` | TIFF cinza de 16 bits sem perfil: `sample / 65535 * (N - 1)` é o índice fracionário nas entradas diretas do resultado, na ordem de composição. |
| `calibrated_depth` | TIFF cinza de ponto flutuante de 32 bits sem perfil, `-depth-um.tif`, com amostras em micrômetros. Exige `z_step_micrometers`. |
| `confidence_map` | TIFF cinza de 16 bits sem perfil: confiança normalizada, com 0.5 no limiar de contraste do método. Não é uma probabilidade nem uma incerteza de profundidade. |
| `aligned_frames` | TIFFs de 16 bits numa pasta `aligned`, revelados, com os defeitos corrigidos, alinhados e multiplicados pelo ganho de brilho registrado. |
| `contribution_maps` | Um TIFF cinza de 16 bits sem perfil por quadro de entrada, numa pasta `contributions`: o peso normalizado do compositor de profundidade, incluindo a cobertura suavizada, a mistura mais ampla onde a profundidade foi preenchida e o seu recurso ao quadro mais próximo que cobre o ponto. Os pesos somam 1, dentro do arredondamento inteiro, exceto nos pixels não cobertos, onde todos são zero. |
| `alignment_csv` | Índices de captura e de empilhamento de cada quadro, caminho de entrada, translação do quadro mestre para a entrada em pixels, escala isotrópica, rotação em radianos, ganho, pontuação do alinhamento e os ganhos do balanço de branco por canal de cor (`wb_red`, `wb_green`, `wb_blue`; 1 quando não foi corrigido). Os campos do CSV com caminhos vão entre aspas. |

A profundidade calibrada usa a profundidade de precisão total guardada ao empilhar, sem a quantização do mapa de 16
bits. Z é `z_origin_micrometers + capture_index * z_step_micrometers`, interpolado entre os quadros de cada lado da
profundidade. Os índices de captura contam a partir de zero na ordem dos quadros registrada quando o resultado foi
feito, incluindo quadros desativados ou rejeitados. Um passo negativo inverte o percurso. Ponha os quadros na ordem de
captura antes de empilhar, se os arquivos foram adicionados fora de ordem. Os incrementos do motor de foco da lente
não são uma calibração física do percurso. A profundidade de uma pilha final de blocos indexa blocos, então a
profundidade calibrada e as contribuições por quadro exigem um resultado de mapa de profundidade feito diretamente a
partir dos quadros.

Os resultados guardam as suas configurações de revelação, a revelação RAW resolvida, o alinhamento, a ordem dos
quadros e a máscara de defeitos. Mudanças posteriores nessas configurações ou na ordem dos quadros do projeto não
alteram as suas exportações científicas. Resultados de projetos mais antigos não têm esse registro: empilhe-os de
novo para manter a precisão científica e um estado de processamento imutável.

`calibration.get` e `calibration.set` gerenciam uma biblioteca de perfis de objetiva/ampliação com nome. Cada um mede
pixels por micrômetro na imagem de entrada do quadro mestre do alinhamento. O motor leva em conta a escala de uma tela
estreita ao desenhar a barra. A biblioteca fica em `calibrations.json`, ao lado da pasta de projetos temporários de
inicialização do aplicativo, independentemente de projetos e predefinições. Escolher um perfil copia o nome e o valor
dele para `calibration_name` e `pixels_per_micrometer` nas configurações de saída do projeto. Mudanças posteriores na
biblioteca deixam essa medida intacta. Use um `null` do JSON para limpar um passo ou uma calibração lateral opcionais
com `export.set`.

`annotation.get` lista as camadas de um resultado; `annotation.set` substitui a lista num só passo de desfazer. As
camadas são salvas com o projeto e podem ser mostradas, ocultadas ou removidas. Os rótulos de texto usam coordenadas
fracionárias da imagem, um tamanho inteiro de fonte bitmap e tinta preta ou branca. A fonte incluída cobre o latim e o
grego; caracteres não suportados são recusados. As barras de escala aceitam os quatro cantos, os estilos sólido ou de
colchete, um comprimento fixo ou um comprimento automático de 1/2/5 que caiba em até um quarto da largura da imagem.
Uma barra visível exige uma calibração lateral. Barras e rótulos que não cabem devolvem um erro que diz o que fazer.
`annotations: false` exporta o resultado sem desenhar as suas camadas. O desenho muda só a cópia exportada do
resultado; a profundidade, a confiança, os mapas de contribuição e a imagem armazenada não mudam.

Toda exportação tem ao lado um arquivo `<image filename>.json`, com um formato versionado, a versão do software, todas
as configurações de processamento e exportação, os hashes SHA-256 originais das entradas, o estado imutável das
entradas de cada resultado, as dependências do resultado, as camadas de retoque e de anotação, as convenções de
coordenadas e os hashes dos arquivos gerados. As máscaras que não podem ser geradas de novo vão embutidas; os pixels do
resultado e as entradas RAW não. A preparação da exportação pode ser cancelada; o arquivo lateral completo é publicado
por último. Arquivos de imagem ou laterais existentes são recusados, a menos que se peça para substituí-los.

A reprodução exige as entradas originais nos caminhos absolutos registrados e a versão do software que o arquivo
lateral indica:

```sh
florastack-cli reproduce 'exports/specimen.tif.json' --out reproduced
```

Isso despacha `export.reproduce`. Ele verifica os hashes das entradas e das máscaras embutidas, recalcula o grafo de
dependências do empilhamento com o alinhamento e a revelação registrados, reproduz as camadas visíveis de retoque e de
anotação e grava as mesmas opções de exportação num destino escolhido à parte. Não precisa do projeto original nem do
cache de resultados, e nunca grava nos caminhos de destino do manifesto. A reprodução usa a CPU para uma verificação
determinística. As exportações pela CPU reproduzem as mesmas amostras decodificadas na mesma versão do software; a
aritmética de ponto flutuante da GPU e os codecs da plataforma podem diferir um pouco. Os hashes dos bytes dos
arquivos incluem os metadados e detalhes do contêiner, então compare as amostras decodificadas quando eles variarem.
