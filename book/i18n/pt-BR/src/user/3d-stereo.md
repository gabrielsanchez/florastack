<!-- source: 3ed632614099 -->
# Relevos 3D e estéreo sintético {#3d-reliefs-and-synthetic-stereo}

Escolha um resultado de **Mapa de profundidade** na aba Exportar e abra **Modelo 3D e estéreo**. Pressione **Gerar a
prévia 3D** e depois arraste para orbitar, role para dar zoom ou clique duas vezes para redefinir. O visualizador usa
wgpu com um buffer de profundidade. Mudar as configurações da superfície exige gerar a prévia de novo. Os botões de
exportação usam as configurações atuais.

A coordenada de profundidade é a ordem de entrada registrada do resultado: o zero é o mais próximo por padrão. Ative
**Inverter o sentido da profundidade** para capturas de longe para perto. A ordem do foco sozinha não determina a
distância física nem a calibração da câmera; estes resultados são ilustrações de profundidade relativa, não metrologia
nem uma reconstrução 3D completa. Os instantâneos dos resultados, incluindo a ordem dos blocos, continuam independentes
de edições posteriores na ordem dos quadros do projeto. O retoque visível é incluído.

**Confiança mínima** remove os pixels incertos. A suavização em caixa ponderada pela confiança reduz o ruído da
profundidade sem restaurar os pixels mascarados. Uma malha grossa também omite as células que cobrem um pixel
mascarado. **Salto máximo de profundidade** remove os triângulos que atravessam grandes descontinuidades de
profundidade. **Altura do relevo** é uma fração do lado mais longo da imagem, que é uma unidade do modelo; Z positivo
aponta para quem olha, X para a direita, Y para cima. Os limites do tamanho da imagem e da malha limitam a memória e o
tamanho dos arquivos; a imagem de entrada e os mapas ainda são decodificados no tamanho original. A malha é um relevo
aberto.

- **GLB** grava `model.glb`, um contêiner glTF 2.0 com um PNG sRGB embutido, coordenadas UV e um material de dupla
  face e sem iluminação, que preserva a aparência da composição.
- **OBJ** grava `model.obj`, `material.mtl` e `texture.png`. Mantenha os três arquivos juntos. O V da textura OBJ é
  invertido para a convenção dele, a partir do canto inferior esquerdo; o GLB e o visualizador usam UVs a partir do
  canto superior esquerdo.
- **Paralelo** grava `parallel.png` com o olho esquerdo primeiro. **Cruzado** grava `cross-eyed.png` com o olho
  direito primeiro. **Vermelho-ciano** grava `anaglyph.png`, com o vermelho da esquerda e o verde e o azul da direita.
- **GIF oscilante** grava `rocking.gif`, um movimento suave e senoidal da câmera que se repete sem fim. No aplicativo,
  o padrão é 32 quadros a 16 fps. O GIF tem uma paleta de 256 cores por quadro e tempos em centésimos de segundo.

A base é uma fração da largura da imagem do resultado, de 0 a 0.25. As vistas convergem na profundidade relativa 0.5:
`x_view = x - camera_offset * baseline * width * (0.5 - depth)`, com deslocamentos de câmera de -0.5 (esquerda) e
+0.5 (direita). Os pontos próximos se movem para a direita no olho esquerdo e para a esquerda no olho direito; os
distantes fazem o contrário. O primeiro plano vence quando pontos projetados se sobrepõem. A reprojeção não consegue
revelar superfícies ocultas: as desoclusões e as amostras mascaradas ficam transparentes no PNG e pretas no GIF.
Mantenha a base pequena para limitar as falhas e o desconforto estéreo.

Todo o trabalho está disponível por tarefas do motor que podem ser canceladas, inclusive pelo comando genérico `run`
da CLI:

```sh
florastack-cli run specimen.florastack --cmd parallax.mesh --params '{"output":3,"folder":"model","format":"glb","settings":{"confidence":0.5,"smoothing":2}}'
florastack-cli run specimen.florastack --cmd parallax.stereo --params '{"output":3,"folder":"stereo","mode":"cross-eyed","settings":{"baseline":0.04}}'
florastack-cli run specimen.florastack --cmd parallax.animate --params '{"output":3,"folder":"animation","frames":48,"fps":24}'
```

`parallax.preview` devolve o caminho de uma malha texturizada em cache para o aplicativo. Todos os comandos de
exportação recusam arquivos existentes, a menos que `overwrite` seja verdadeiro. Os arquivos são preparados antes da
publicação, depois do último ponto de cancelamento. Escolha uma pasta de destino separada para cada resultado. Estas
exportações derivadas ainda não levam o arquivo lateral de reprodução científica; guarde o projeto ou uma exportação
de `export.run` para manter o registro do processamento.

O teste de integração do GLB usa o validador oficial da Khronos, fixado em `gltf-validator@2.0.0-dev.3.10`. Instale o
Node.js/npm e rode `cargo xtask gltf-validator` uma vez para baixá-lo fora do repositório. `cargo xtask ci` e a CI
preparam esse arquivo de teste antes dos testes. Rodar os testes diretamente sem ele registra um teste pulado por falta
do arquivo. O teste do validador rejeita tanto erros quanto avisos. Outros testes verificam a direção da paralaxe em
pilhas sintéticas, os buracos de confiança, a orientação dos triângulos, a montagem do estéreo, a decodificação e os
tempos do GIF, o cancelamento e parâmetros hostis.
