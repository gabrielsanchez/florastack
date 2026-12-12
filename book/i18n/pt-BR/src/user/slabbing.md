<!-- source: a1dd6b6e37aa -->
# Empilhar pilhas profundas em fatias {#slabbing-deep-stacks}

Uma pilha de centenas de quadros, de um microscópio ou de um trilho em alta ampliação, pode ser empilhada em duas
etapas: primeiro em *fatias* de quadros consecutivos, cada fatia numa imagem própria, depois as fatias no resultado.
Cada fatia cobre uma camada da profundidade do objeto, nítida onde seus quadros estão, e a etapa final junta algumas
dezenas de fatias em vez de centenas de quadros.

Por que empilhar em fatias:

- **Pilhas profundas mais limpas.** Cada quadro que um método lê acrescenta às decisões um pouco do seu ruído e do seu
  borrão fora de foco. Empilhar primeiro em fatias mantém isso local: o borrão de uma fatia vem só de quadros próximos
  dela em foco.
- **Segundas tentativas mais rápidas.** Cada fatia vira um resultado do projeto, guardado com aquilo de que foi feita.
  Empilhe de novo com outras configurações finais, como outro limiar de contraste, e só as fatias são lidas, não os
  quadros.
- **Melhores origens de retoque.** Uma fatia é nítida ao longo de uma camada inteira do objeto, o que a torna uma
  origem melhor para [retocar](retouching.md) do que qualquer um de centenas de quadros.

Para pilhas de algumas dezenas de quadros, empilhar em fatias ganha pouco: empilhe-as diretamente.

## Fatias e sobreposição {#slabs-and-overlap}

Os quadros são divididos, na ordem em que são empilhados, em fatias de **tamanho da fatia** quadros consecutivos, com
fatias vizinhas compartilhando pelo menos **sobreposição** quadros, para que nada entre duas fatias se perca. Por
padrão, uma fatia contém a raiz quadrada do número de quadros, arredondada para cima, e as vizinhas compartilham um
quinto de fatia: 200 quadros dão fatias de 15 quadros, compartilhando 3. Cada fatia é empilhada pelo **método das
fatias** e as fatias pelo **método final**, a pirâmide para ambos por padrão, cada um com as configurações de
empilhamento do projeto, a menos que você indique outras.

As fatias são guardadas como arquivos de ponto flutuante de 16 bits, que contêm o que a etapa final precisa delas
(cada valor com cerca de três algarismos significativos, e os valores além do branco) em cerca de 2,5 vezes menos
espaço que arquivos de ponto flutuante de 32 bits: as 22 fatias de uma pilha de 300 quadros de 24 megapixels ocupam de
2 a 3 GB. Onde os quadros não cobrem todos a imagem (enquadramento amplo), cada fatia esmaece na borda como os seus
quadros, então a etapa final mistura através dela sem emenda.

A pirâmide faz a etapa final mais limpa. Um mapa de profundidade de fatias pode preencher áreas suaves a partir de
fatias borradas atrás delas e deixar pontinhos escuros ao longo das bordas, então prefira a pirâmide como método
final, ou retoque esses lugares a partir de uma fatia.

## No aplicativo de desktop {#in-the-desktop-app}

O empilhamento em fatias ainda não tem botão próprio: execute-o pela paleta de comandos. Alinhe os quadros, pressione
Ctrl+K (⌘K no macOS), digite "slabs" e escolha **Empilhar em fatias**. Seus parâmetros abrem como um formulário;
desmarque todas as configurações para os padrões, ou marque **Editar como JSON** e escreva-os, por exemplo:

```json
{ "slabSize": 12, "overlap": 3, "slabs": { "method": "pyramid" }, "final": { "method": "pyramid", "grit": 0.75 } }
```

Cada fatia aparece na lista de resultados ("Pyramid slab 3 of 15"), seguida do resultado final ("Slabbed pyramid"),
todos adicionados como um único passo de desfazer.

## Pela linha de comando {#from-the-command-line}

`--slab SIZE:OVERLAP` empilha em fatias pelo método escolhido, nas duas etapas:

```sh
florastack-cli stack photos --slab 15:3 --method pyramid --out result.tif
```

Para métodos diferentes nas fatias e no final, execute o comando do motor sobre um projeto:

```sh
florastack-cli run Specimen.florastack --cmd stack.slabbed --params '{"slabs":{"method":"pyramid"},"final":{"method":"depth-map","threshold":"percentile","percentile":40}}'
```

[`stack.slabbed`](../reference/commands.md#stackslabbed) (em inglês) lista todos os parâmetros.
