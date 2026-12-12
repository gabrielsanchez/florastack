<!-- source: 8ff2be255668 -->
# No navegador {#in-the-browser}

O FloraStack também roda num navegador: o mesmo aplicativo de desktop, compilado para WebAssembly, numa página. Nada é
instalado e nada sai do seu computador. Os quadros que você entrega à página ficam nela, a página os empilha no seu
próprio processador ou placa de vídeo, e o que você exporta volta como downloads.

A versão para navegador serve para experimentar o FloraStack, para uma pilha rápida numa máquina onde você não pode
instalá-lo e para sites que queiram oferecê-lo. Para pilhas grandes, arquivos RAW às centenas, projetos que você
guarda, lotes e controle de câmera, use o [aplicativo de desktop](install.md).

## Do que você precisa {#what-you-need}

- **Um navegador atual** que rode WebAssembly em várias threads. Ele é testado no Chrome e no Edge; o Firefox e o
  Safari têm o necessário, mas ainda não foram testados.
- **Um site que o sirva corretamente.** A página precisa de cabeçalhos que a deixem *isolada entre origens*
  (cross-origin isolated), o que a memória compartilhada entre threads exige. Quando eles faltam, a página avisa em
  vez de iniciar. Você pode hospedar o seu, veja abaixo.
- **Para empilhar na GPU, WebGPU:** o Chrome e o Edge têm, assim como o Safari 26 e o Firefox no Windows. Sem ele, o
  FloraStack empilha nas threads da CPU e desenha sua janela com WebGL; também empilha na CPU quando a GPU falha no
  autoteste.

## Como usar {#using-it}

A página abre o aplicativo na aba Empilhar, como o aplicativo de desktop.

1. **Entregue os quadros.** Solte arquivos de imagem ou RAW na página, ou escolha **Arquivo > Adicionar quadros…**,
   que abre o seletor de arquivos do navegador. Um navegador não abre pastas: escolha os próprios arquivos (Ctrl+A no
   seletor pega os arquivos de uma pasta). **Arquivo > Importar pilhas de arquivos…** também abre o seletor, e divide
   os arquivos escolhidos em suas pilhas.
2. **Alinhe e empilhe** como em [Sua primeira pilha](first-stack.md): Ctrl+L alinha, Ctrl+Enter empilha.
3. **Retoque** na aba Retocar se a pilha precisar ([Retoque](retouching.md)).
4. **Exporte.** Na aba Exportar, **Exportar…** grava o resultado com as configurações acima dele, e o navegador baixa
   os arquivos: procure na sua pasta de downloads.

A linha de status diz onde as pilhas rodam: `GPU: WebGPU` ou `CPU`. A GPU é testada uma vez por página, quando o
aplicativo inicia: até o teste terminar, a linha de status diz `CPU`, e uma pilha iniciada nesse meio-tempo espera
por ele.

## O que muda {#whats-different}

- **Nada é guardado quando a página fecha.** O projeto vive na memória da página: **Arquivo > Salvar** o guarda ali,
  para desfazer e retocar, mas fechar ou recarregar a página o perde. Exporte o que quiser guardar. Projetos não podem
  ser abertos das suas pastas nem salvos nelas, e não há projetos recentes.
- **A memória é limitada.** Uma página pode ocupar no máximo 4 GB, o limite da memória de 32 bits do WebAssembly, e os
  arquivos entregues a ela podem ocupar no máximo metade disso. Arquivos que não cabem são recusados com uma mensagem
  que diz quanto ocupam, assim como uma pilha que não caberia para empilhar e um quadro grande demais para ler ao lado
  dos arquivos que a página guarda (acima de uns 97 megapixels numa página vazia), que é recusado ao ser adicionado.
  Uma pilha de 20 quadros de JPEGs de 24 megapixels cabe; 100 arquivos RAW não. As pilhas passam os blocos além de um
  orçamento de 512 MB para o sistema de arquivos privado do navegador, que o site recebe só para si e que é esvaziado
  quando a página fecha.
- **Sem lotes, pastas monitoradas ou captura.** As abas Lote e Captura, que precisam de pastas e dispositivos, não
  estão lá.
- **O visualizador** desenha na GPU, como o do desktop, onde o navegador desenha a página com WebGPU ou WebGL e os
  shaders do visualizador funcionam ali; caso contrário, pelo egui, com imagens muito grandes mostradas reduzidas. A
  vista 3D é desenhada da mesma forma.
- **Mais lento.** O WebAssembly é mais lento que o código nativo do aplicativo de desktop, e no WebGPU cada quadro é
  copiado para a thread dona da GPU, o que custa mais do que economiza em pilhas pequenas: 20 quadros de 480 x 360
  empilham em 0,5 a 0,7 s nas threads da CPU e em 0,9 a 4 s no WebGPU. Um navegador dá a uma página menos memória da
  GPU do que o aplicativo de desktop tem: uma pilha que a esgota recomeça na CPU, o que custa o tempo que levou para
  chegar ali. Para empilhar na CPU, execute **Definir o dispositivo de cálculo** na paleta de comandos (Ctrl+K) com
  `{"device": "cpu"}`.

## Hospedar o seu {#running-your-own}

A versão para navegador é um site estático, sem código no servidor. Compile-a a partir do código-fonte com
`cargo xtask web` ([Building and packaging the browser version](../dev/web.md), em inglês), ou construa a imagem
Docker na raiz do repositório, que a serve com nginx:

```sh
docker build -t florastack-web .
docker run --rm -p 8080:8080 florastack-web
```

e então abra <http://localhost:8080/>. Qualquer servidor web funciona se enviar os cabeçalhos de isolamento entre
origens em todos os arquivos:

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

[As notas de hospedagem](https://github.com/gabrielsanchez/florastack/blob/main/packaging/web/README.md) (em inglês)
dão a lista completa de cabeçalhos, com exemplos para nginx, Apache, Caddy, Netlify e Cloudflare Pages, e o que
observar atrás de um proxy ou dentro de um frame. Sirva-a por HTTPS: os navegadores só dão threads a páginas seguras
(e a `localhost`).

## Opções da página {#page-options}

As opções vão depois do endereço da página, como em `https://example.org/florastack/?threads=4`:

| Opção | Efeito |
|---|---|
| `threads=N` | Quantas threads empilham (por padrão, tantas quantos núcleos o navegador informar) |
| `log=debug` | Um log detalhado no console do navegador (`info`, `debug` ou `trace`; `warn` por padrão) |

## Scripts {#scripts}

A página tem `window.florastack.dispatch(name, params)`, que executa qualquer
[comando do motor](../reference/commands.md) (em inglês) e devolve uma promessa do seu resultado; a promessa de uma
tarefa espera o fim dela. Um script na página, como um teste de navegador, pode conduzir o aplicativo assim:
`await florastack.dispatch('align.run', {})`. Os arquivos que um script grava em `/downloads/` (a `folder` de uma
exportação, por exemplo) são baixados quando nenhuma tarefa está rodando.
