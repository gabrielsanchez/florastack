<!-- source: 9eed1000f77e -->
# Captura {#capture}

O caminho principal da aba Captura, em todas as plataformas, é uma pasta monitorada. Escolha uma pasta de entrada, uma pasta de resultados separada e uma predefinição (`builtin:insect-macro`, por exemplo), e depois **Monitorar a pasta e empilhar**. O caminho de um arquivo de predefinição pode ser colado no campo da predefinição. As fotos cuja gravação termina são decodificadas, alinhadas e empilhadas numa prévia contínua. O projeto final, o resultado, a prévia e o CSV são salvos depois que a captura fica em silêncio. O comando de monitoramento avulso processa uma pilha e sai; defina o tempo de inatividade maior que o intervalo entre as fotos, contando a exposição e a transferência.

Muitas câmeras atuais oferecem bracketing de foco na própria câmera. Defina a faixa de foco, o número de imagens e o incremento na câmera, e use o software de tethering compatível para transferir cada original para a pasta monitorada. Uma câmera que faz o bracketing só para o cartão também pode ser usada: copie o bracketing terminado para a pasta, ou abra-o diretamente na aba Empilhar. A calculadora abaixo não consegue traduzir um espaçamento físico no incremento de foco arbitrário de um fabricante.

No Windows, configure o aplicativo de tethering do fabricante da câmera para salvar na pasta monitorada: [Canon EOS Utility](https://www.usa.canon.com/support/eos-utilities), [Nikon NX Tether](https://downloadcenter.nikonimglib.com/en/products/578/NX_Tether.html), [Sony Imaging Edge Desktop Remote](https://support.d-imaging.sony.co.jp/app/imagingedge/en/instruction/4_5_remote.php) ou [Fujifilm X Acquire](https://fujifilm-x.com/global/products/software/x-acquire/). A disponibilidade da captura conectada e da transferência automática depende do modelo, da conexão, do firmware e do aplicativo. Confira a lista de compatibilidade do fabricante. O controle de câmera embutido usa a libgphoto2 no Linux/macOS; o Windows usa este caminho da pasta monitorada e tem os mesmos controles de trilho serial.

## Captura conectada no Windows, passo a passo {#tethered-capture-on-windows-step-by-step}

As versões para Windows não têm controle de câmera embutido: o aplicativo de tethering do fabricante da câmera tira
as fotos e as salva, e o FloraStack as empilha à medida que chegam. Os mesmos passos funcionam no macOS e no Linux com
qualquer aplicativo de tethering.

1. **Crie duas pastas vazias**, por exemplo `C:\Capture\Bee` para as fotos e `C:\Capture\Bee-results` para o que o
   FloraStack gerar. Mantenha a pasta de resultados fora da pasta das fotos.
2. **Configure o aplicativo de tethering** (EOS Utility, NX Tether, Imaging Edge Desktop, X Acquire ou outro) para
   salvar cada foto em `C:\Capture\Bee`, com um arquivo por foto e com o nome final. RAW ou JPEG funcionam; RAW é o
   melhor.
3. **Ajuste a câmera** como para qualquer pilha (veja [Fotografar para o empilhamento de foco](shooting.md)): exposição
   manual, balanço de branco fixo, autofoco desligado. Use o bracketing de foco dela, se tiver, ou um trilho.
4. **Comece a monitorar.** Na aba **Captura** do FloraStack, escolha `C:\Capture\Bee` como pasta monitorada,
   `C:\Capture\Bee-results` como pasta de resultados e uma predefinição (**Macro de insetos**, por exemplo), e então
   pressione **Monitorar a pasta e empilhar**.
5. **Fotografe.** Cada foto aparece numa pilha contínua no visualizador logo depois de chegar, e a aba Captura conta os
   quadros empilhados até ali.
6. **Pare de fotografar.** Quando nenhuma foto nova chegou durante o tempo de inatividade, o FloraStack alinha de novo
   a pilha inteira, a empilha com qualidade total e salva o projeto, o TIFF empilhado e um resumo na pasta de
   resultados. Abra o projeto dali para retocá-lo ou exportá-lo de outra forma.

Se a câmera só faz o bracketing para o cartão, copie o bracketing terminado para a pasta monitorada, ou solte-o na aba
Empilhar. Com um trilho serial, a aba Captura também pode mover o trilho entre as fotos e esperar cada uma
([Trilhos seriais](#serial-rails), abaixo).

## O monitor avulso {#the-standalone-watcher}

Para um monitor avulso, a CLI oferece:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Use uma pasta de resultados nova. Os arquivos precisam manter o tamanho e a data de modificação durante o intervalo de estabilização (um segundo por padrão), ser decodificados sem erro e continuar inalterados durante a leitura. Use um nome de arquivo final por foto. Arquivos gravados pela metade são tentados de novo; substituir um arquivo já ingerido para a execução. Não coloque os resultados dentro da entrada. O TIFF contínuo aparece no visualizador e é exposto pelos eventos da tarefa com o número de quadros ingeridos. A barra superior mostra o progresso e o cancelamento.

## Controle de câmera no Linux e no macOS {#camera-control-on-linux-and-macos}

A versão padrão não tem controle de câmera embutido. Ative o recurso opcional no Linux ou no macOS:

```sh
cargo build -p florastack --features gphoto
cargo build -p florastack-cli --features gphoto
```

As versões para Windows precisam omitir `gphoto`; ativá-lo ali dá um erro de compilação explícito. O módulo FFI opcional fica de fora das versões para Windows e das versões padrão. Não há vínculo estático, crate Rust LGPL nem dependência dos cabeçalhos da libgphoto2 em tempo de compilação. Instale uma biblioteca compartilhada libgphoto2 atual com o gerenciador de pacotes do sistema (`sudo apt install libgphoto2-6` no Debian/Ubuntu, `brew install libgphoto2` no macOS). Feche importadores de fotos e aplicativos de tethering concorrentes, conecte exatamente uma câmera compatível e então **Conectar câmera**. A descoberta também está disponível por `capture.camera` com `action=discover`; conexões ambíguas são recusadas.

A biblioteca é LGPL-2.1. O FloraStack carrega `libgphoto2.so.6` no Linux ou `libgphoto2.6.dylib` no macOS em tempo de execução: no macOS, primeiro a cópia dentro do pacote do aplicativo, depois os caminhos absolutos habituais do Homebrew. Os pacotes de versão ([guia de empacotamento](../dev/packaging.md#camera-control-and-libgphoto2), em inglês) a levam no aplicativo do macOS e no Flatpak, como bibliotecas compartilhadas separadas, compiladas a partir de fontes fixadas que cada versão anexa; o .deb e o .rpm dependem do pacote da distribuição, e o tarball, o AppImage e os arquivos da CLI usam a que estiver instalada. Os pacotes para Windows nunca a incluem. Para usar outra compilação compatível, defina `FLORASTACK_GPHOTO_LIBRARY` com o caminho **absoluto** da biblioteca compartilhada antes de iniciar o aplicativo (e `CAMLIBS` e `IOLIBS` com as pastas dos drivers dela, se não estiverem onde ela foi compilada para encontrá-las). Os drivers, o acesso USB e as bibliotecas que a acompanham continuam sendo responsabilidade da biblioteca instalada. Bibliotecas, símbolos ou permissões ausentes, ou operações não suportadas, produzem erros. [API pública](https://gphoto.sourceforge.io/doc/api/) e [suporte a câmeras e controles de foco](https://gphoto.sourceforge.io/doc/remote/) (em inglês).

**Atualizar a visualização ao vivo** obtém uma imagem parada da visualização ao vivo; atualize de novo depois de focar. Com um `manualfocusdrive` suportado, mova por pulsos unitários para perto/longe e marque as duas extremidades a partir dessa vista. Desligue o autofoco contínuo, evite o autofoco acionado pelo obturador e não toque no anel de foco nem mude as configurações de foco da câmera. As marcas contam comandos relativos do motor dentro da conexão; não são posições medidas da lente e não corrigem folga, deslizamento ou movimento óptico irregular. Reconexões, erros de foco e **Redefinir as marcas da lente** invalidam as duas marcas. Redefina-as depois de qualquer movimento incerto. Capacidades de câmera/driver não suportadas produzem um erro em vez de fingir que um movimento deu certo.

Selecione **Bracketing entre as marcas da lente** e a captura com a câmera integrada. O número de fotos inclui as duas extremidades: 21 fotos significam 20 intervalos. As posições são pulsos inteiros do motor distribuídos ao longo do trecho marcado; precisa haver pelo menos um pulso por intervalo. A sequência volta à marca próxima e então avança para a distante. Teste a faixa e a sobreposição na lente real antes de um bracketing longo.

Os downloads mantêm o formato codificado original e aparecem com nomes únicos `capture-00000-<random>.<extension>` só depois que o arquivo temporário `.part` foi descarregado e publicado sem substituir um arquivo existente. O monitor trata esses arquivos exatamente como fotos de captura conectada. A captura gerenciada sinaliza o seu fim explicitamente, então a inatividade durante exposições longas não pode encerrá-la. O cancelamento para as operações futuras, espera que uma chamada bloqueante à câmera em andamento retorne e preserva qualquer original concluído; não consegue interromper toda transação USB ou exposição de qualquer câmera. Uma sequência que falha mantém os originais, mas não publica uma pilha final parcial. Os originais são efeitos externos incrementais e não são edições do projeto que se possam desfazer.

## Trilhos seriais {#serial-rails}

Defina o dispositivo serial (`COM3`, `/dev/ttyACM0` etc.), a taxa de transmissão, o dialeto do firmware, a calibração e o limite de curso seguro. As configurações de linha são 8N1 sem controle de fluxo. Estabeleça um zero físico seguro **antes de conectar**. O limite de curso é o deslocamento absoluto permitido em qualquer direção a partir desse zero, não um retorno automático à origem nem um fim de curso de hardware. Não há retorno automático à origem; use o procedimento do próprio controlador e os limites de hardware. O movimento é recusado fora do envelope configurado. O comando `capture.rail` com `action=ports` lista as portas disponíveis.

Os dialetos suportados são explícitos, sem detecção de protocolo:

| Adaptador | Inicialização | Movimento relativo e conclusão | Obturador | Parada |
|---|---|---|---|---|
| G-code Marlin, eixo X | `G21` e depois `G91`, cada um `ok` | `G1 X<mm> F<mm/min>`, depois `M400`; cada um deve responder `ok` | Foto externa de captura conectada | `M112` parada de emergência; reinicie o controlador antes de reconectar |
| Protocolo de linha FloraStack DIY Arduino | `HELLO` → `DONE` | `MOVE <signed integer steps>` → `DONE` **depois do movimento físico** | `SHUTTER` → `DONE` depois do ciclo de exposição/disparo do controlador | `STOP`, processado imediatamente mesmo durante o movimento |
| Zaber ASCII | Esboço indisponível; conexão recusada | Protocolo público reservado para validação futura com hardware | — | — |

O contrato DIY é uma interface de firmware a implementar num Arduino, não uma afirmação de que todo trilho Arduino já o usa. Comandos e respostas são ASCII terminados por quebra de linha, com no máximo 256 bytes de resposta por linha. `MOVE` usa micrômetros calibrados por passo do controlador e arredonda para o passo inteiro mais próximo; um pedido diferente de zero menor que um passo representável é recusado. Mantenha o espaçamento pedido como múltiplo inteiro da calibração para evitar erro de arredondamento. O firmware precisa informar uma falha com `ERROR <reason>` e nunca deve confirmar a conclusão só porque o movimento foi enfileirado. `STOP` não exige confirmação e precisa parar o movimento sem esperar os movimentos enfileirados; quaisquer respostas são descartadas ao reconectar. O transporte serial verifica o cancelamento no máximo a cada 100 ms durante a leitura, com um prazo geral por operação; tempos esgotados, respostas malformadas e desconexão invalidam a posição do trilho e enviam uma parada na medida do possível. A parada exige reconectar num zero conhecido. As linhas de ocupado/eco aceitas do Marlin não contam como conclusão. Referências (em inglês): [Marlin M400](https://marlinfw.org/docs/gcode/M400.html), [M112](https://marlinfw.org/docs/gcode/M112.html) e [o manual ASCII público da Zaber](https://www.zaber.com/protocol-manual?protocol=ascii). Protocolos comerciais proprietários não passam por engenharia reversa.

Para uma sequência gerenciada de trilho, use uma pasta de entrada vazia e selecione o número de fotos, o espaçamento do trilho com sinal, o tempo de estabilização e a fonte de disparo. A primeira foto é tirada na posição atual do trilho; há `photos-1` movimentos. O controlador precisa terminar cada movimento antes de a estabilização começar. Escolha:

- **Captura com a câmera integrada** nas versões compatíveis para Linux/macOS, para captura e download automáticos.
- **Disparo pelo controlador e arquivo da captura conectada** para a saída de obturador do controlador DIY, com o aplicativo de tethering do fabricante da câmera transferindo a foto. Defina o tempo limite por quadro para incluir a exposição completa, a transferência e o processamento da prévia.
- **Esperar uma foto externa em cada posição**, inclusive no Windows, para disparar cada foto pela câmera ou pelo aplicativo de tethering. Espere o trilho terminar de se mover e de se estabilizar antes de disparar. Este fluxo exige uma foto por posição; não use uma captura repetitiva independente nem uma rajada. O próximo movimento espera até o novo arquivo ser decodificado, alinhado e mostrado na prévia.

**Parar a captura** envia o cancelamento da tarefa mesmo enquanto os dispositivos estão ocupados; ele para os disparos/movimentos seguintes e envia uma parada do trilho na medida do possível. A parada de emergência do controlador físico continua sendo a parada imediata para um dispositivo que não responde. Uma parada `capture.rail` enfileirada não pode interromper uma tarefa de dispositivo ativa; use `job.cancel` para essa tarefa. O empilhamento e as tarefas pesadas normais podem rodar ao lado da faixa de dispositivos. Uma única operação de dispositivo roda por vez.

## Calculadora de passo físico {#physical-step-calculator}

A calculadora usa o termo de difração (óptica ondulatória) da [equação de profundidade de campo da Nikon MicroscopyU](https://www.microscopyu.com/microscopy-basics/depth-of-field-and-depth-of-focus) (em inglês). Ela omite de propósito o termo geométrico do detector/círculo de confusão:

```text
λ = 0.55 µm (green light), refractive index n = 1 (air)
m = image size / object size
N = marked f-number at infinity, pupil magnification assumed 1
N_eff = N (1 + m)
NA ≈ m / (2 N_eff)                 [paraxial object-space numerical aperture]
diffraction depth = λ / NA² = 4 λ (N_eff / m)²  [µm, object space]
recommended step = diffraction depth / 2       [50% overlap]
sensor Airy diameter = 2.44 λ N_eff / pixel_pitch [pixels]
```

A 1:1, f/4 marcado e pixels de 4 µm: f/8 efetivo, profundidade de difração de 140.8 µm, espaçamento recomendado de **70.4 µm**, diâmetro de Airy de 2.684 pixels. A 5:1, f/2.8 marcado e pixels de 4 µm: f/16.8 efetivo, profundidade de 24.83712 µm e espaçamento de **12.41856 µm**. Mudar o tamanho do pixel muda o relatório de amostragem, não o espaçamento da óptica ondulatória. Um diâmetro de Airy abaixo de dois pixels indica subamostragem; uma difração de vários pixels limita o detalhe fino. Fechar a abertura aumenta a sobreposição axial, mas reduz a resolução lateral.

Este é um modelo paraxial, de pupila unitária, no ar, com uma sobreposição fixa conservadora, não uma garantia para toda lente, comprimento de onda, abertura, objetiva de microscópio de alta NA ou objeto que oculta outro. Uma ampliação de pupila diferente de um, imersão, aberrações, respiração do foco e movimento físico alteram o resultado. Valide uma pilha de teste e reduza o espaçamento se necessário. O resultado é a translação do trilho ao longo do eixo óptico, nunca pulsos do motor da lente nem o incremento de bracketing arbitrário de uma câmera. Use uma abertura marcada, não um número f efetivo já compensado.

## Comandos do motor e verificação {#engine-commands-and-verification}

`capture.info` lê o estado de conexão em cache; `capture.calculate` é uma consulta pura. `capture.camera`, `capture.rail` e `capture.run` são tarefas da faixa de dispositivos, com esquemas JSON tipados e validação. Elas não alteram o projeto atual; a ingestão gerenciada tem um projeto separado, assim como `watch.run`. Um exemplo de pedido gerenciado de trilho:

```json
{"watch":{"input":"C:/Capture","output":"C:/Results","preset":"builtin:insect-macro"},"frames":20,"mode":"rail","trigger":"external","stepMicrometers":50,"settleMs":300,"frameTimeoutMs":120000}
```

As compilações/testes padrão rodam no Windows, no Linux e no macOS; o Linux e o macOS também passam o lint em todos os alvos e testam os crates de captura/motor com `--features gphoto`. Os testes de câmera e trilho simulados usam despacho JSON, arquivos TIFF reais monitorados, uma prévia contínua antes de a captura terminar e uma pilha final, além de exposições longas, cancelamento, desconexão, confirmações de quadros externos e marcas da lente. Os testes do analisador serial e de referência óptica não precisam de hardware. A compatibilidade física de câmera/trilho ainda exige testar o dispositivo e o firmware reais.
