<!-- source: 2ffe55ab6694 -->
# GPU, memória e cache {#gpu-memory-and-the-cache}

## A GPU {#the-gpu}

O FloraStack empilha na placa de vídeo quando há uma que calcula o mesmo que a CPU, e na CPU caso contrário. Na
primeira vez que começa a empilhar, ele escolhe o melhor adaptador (por Vulkan, Metal ou DirectX 12), compila os seus
kernels e roda um autoteste contra os resultados da CPU; uma placa que falha é deixada de lado. Não é preciso instalar
nada além do driver de vídeo. A linha de status, no canto inferior direito da janela, diz qual dispositivo empilha:
`GPU:` e o nome da placa, ou `CPU`.

Os resultados da GPU coincidem com os da CPU dentro de tolerâncias pequenas e testadas, não bit a bit. Uma GPU que
falha no meio de uma pilha faz a pilha recomeçar na CPU.

**Arquivo > Preferências > Processamento** escolhe:

- **A GPU quando passa no teste; senão, a CPU** (o padrão).
- **Só a CPU**: quando um driver se comporta mal, ou para resultados iguais em todas as máquinas.
- **Qualquer GPU, também as de software**: renderizadores por software, como o lavapipe do Mesa e o WARP do Windows,
  calculam corretamente, mas mais devagar que a CPU; servem para testes.

**Testar a GPU** roda o autoteste de novo, depois de atualizar um driver, por exemplo. Na linha de comando,
`--device auto|cpu|gpu` faz o mesmo, e `compute.info` diz qual dispositivo foi escolhido e por que a CPU empilha,
quando é ela.

A mesma escolha vale para as prévias da aba Ajustar, que o renderizador do LightCraft desenha na placa de vídeo (uma de
hardware: ele nunca usa um renderizador por software), a menos que a CPU seja escolhida; os arquivos exportados são
sempre renderizados na CPU, para que sejam iguais em todas as máquinas.

Quanto a GPU é mais rápida depende da placa e do método. Numa RTX 3060 de notebook contra 16 threads da CPU, 100
quadros de 24 megapixels levaram 17 s em vez de 94 s pela média ponderada, 19 s em vez de 238 s pela pirâmide, e 31 s
em vez de 112 s pelo mapa de profundidade. O método wavelet não tem versão para GPU: ele empilha na CPU, qualquer que
seja a configuração.

## Memória {#memory}

O empilhamento lê um quadro por vez e guarda só os totais parciais do método, então uma pilha de centenas de quadros
não precisa de mais memória que uma de dez. Os totais de uma tela grande ainda ocupam espaço: o FloraStack os mantém
na memória até um orçamento e passa o resto para o disco, bloco a bloco, além dele. Assim, pilhas grandes nunca ficam
sem memória; só ficam mais lentas.

**Arquivo > Preferências > Memória** define o orçamento. A sugestão, um quarto da memória instalada, deixa o resto
para o sistema e os seus outros programas. Aumente-o numa máquina dedicada a empilhar; diminua-o se o computador ficar
lento enquanto uma pilha roda. Na GPU, os totais ficam na memória da placa, dentro de um orçamento próprio, e passam
para a memória do computador além dele.

O retoque guarda o resultado, o resultado retocado e até três fontes do mesmo jeito, na metade do orçamento (pelo
menos 64 MiB), para que um resultado grande possa ser retocado numa máquina pequena: pintar lê só os blocos em volta
do pincel.

## O cache e os arquivos temporários {#the-cache-and-temporary-files}

- **Os projetos temporários**, criados quando você solta fotos na janela sem dar nome a um projeto, ficam na pasta de
  dados do aplicativo (no Windows, em `%LOCALAPPDATA%`). Depois de 30 dias sem uso, ou quando juntos ocupam mais de
  10 GiB (os usados há mais tempo além disso, qualquer que seja a idade), o FloraStack oferece, ao iniciar, movê-los
  para a lixeira; as preferências definem outra idade e outro limite, 0 para nenhum. O projeto aberto e o usado mais
  recentemente sempre ficam. `florastack-cli project clean-orphans` faz o mesmo na linha de comando
  (`--dry-run` os lista antes). A ferramenta de linha de comando mantém os seus próprios projetos temporários, um por
  execução de `stack`, na pasta temporária do sistema, dentro de um orçamento de disco, 10 GiB a menos que
  `--temporary-budget` diga outra coisa: depois de cada execução, os usados há mais tempo além dele vão para a lixeira
  ([The command-line tool](../reference/cli.md#stack), em inglês).
- **O trabalho do empilhamento no disco**, os blocos além do orçamento de memória, vai para a pasta temporária do
  sistema e é removido quando a pilha termina. Uma pilha que travou deixa a sua pasta para trás: o FloraStack remove
  essas pastas ao iniciar, a ferramenta de linha de comando em cada execução, e **Limpar**, nas preferências, a
  qualquer momento.
- **O cache de um projeto**, nas pastas `cache/` e `previews/` dele, guarda os quadros revelados, as prévias e os
  resultados, para que nada seja calculado duas vezes. Ele é limpo do que o projeto não usa mais quando o projeto é
  fechado. Os quadros transformados para o retoque, a maior parte dele, são mantidos dentro de 4 GiB
  ([Retoque](retouching.md#what-is-kept)).

**Arquivo > Preferências > Cache** mostra quanto cada um ocupa e pode mover os projetos temporários e o trabalho do
empilhamento para outra pasta: um disco local rápido e com espaço de sobra é o melhor. Num disco removível ou de rede,
o sistema pode não ter uma lixeira para onde mover os projetos temporários antigos e apagá-los de vez (o Windows não
tem Lixeira ali); as preferências e a oferta ao iniciar avisam quando a pasta do cache está num disco assim.
