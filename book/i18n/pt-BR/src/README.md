<!-- source: d27585e046de -->
# FloraStack {#florastack}

O FloraStack é um aplicativo livre e de código aberto de empilhamento de foco. Ele alinha uma série de fotos focadas a
distâncias diferentes e junta as partes nítidas de cada uma em uma única imagem, com mais profundidade de campo do que
qualquer exposição sozinha permite: para fotografia macro, microscopia, fotografia de produto e de paisagem.

![A aba Empilhar com um mosquito empilhado](images/stack.webp)

Ele vem como aplicativo de desktop, ferramenta de linha de comando e pacote Python, os três sobre o mesmo motor, de
modo que o que um deles faz os outros também fazem. Funciona no Windows, no macOS e no Linux, na GPU quando uma passa
no autoteste e na CPU caso contrário. Não envia nada a lugar nenhum: nada de telemetria, estatísticas de uso,
relatórios de falhas ou verificação de atualizações.

## Este guia {#this-guide}

- O **guia do usuário** começa por [instalar o FloraStack](user/install.md) e [uma primeira pilha](user/first-stack.md),
  e depois explica [os métodos de empilhamento](user/methods.md) e cada parte do aplicativo, como
  [fotografar uma pilha](user/shooting.md) que empilhe bem e o que fazer quando um resultado
  [não parece certo](user/troubleshooting.md).
- A **referência** (em inglês) lista [as opções da ferramenta de linha de comando](reference/cli.md) e cada
  [comando do motor](reference/commands.md), as operações que os scripts, a paleta de comandos e os clientes MCP
  chamam.
- O **guia do desenvolvedor** (em inglês) é para quem contribui: [como o código está organizado](dev/architecture.md),
  as regras que ele segue e como [adicionar um método de empilhamento](dev/new-method.md), verificar a qualidade e
  [publicar uma versão](dev/packaging.md).

O código-fonte, o rastreador de problemas e as versões publicadas estão no
[GitHub](https://github.com/gabrielsanchez/florastack). O FloraStack é distribuído sob a licença MIT ou a Apache
License, versão 2.0, à sua escolha.

As fotos deste guia são recortes e capturas de tela de pilhas fotografadas pelo mantenedor do projeto (gabrielsanchez)
com uma OM System OM-1 Mark II e a M.Zuiko 60mm f/2.8 Macro, sob a licença
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
