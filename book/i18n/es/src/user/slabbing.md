<!-- source: a1dd6b6e37aa -->
# Apilar pilas profundas por bloques {#slabbing-deep-stacks}

Una pila de cientos de tomas, de un microscopio o de un riel a gran aumento, se puede apilar en dos etapas: primero en
*bloques* de tomas consecutivas, cada bloque en una imagen propia, y luego los bloques en el resultado. Cada bloque
cubre una franja de la profundidad del sujeto, nítida donde lo están sus tomas, y la etapa final une unas pocas docenas
de bloques en vez de cientos de tomas.

Por qué apilar por bloques:

- **Pilas profundas más limpias.** Cada toma que lee un método añade a las decisiones un poco de su ruido y de su
  desenfoque. Apilar primero los bloques mantiene eso a escala local: el desenfoque de un bloque solo viene de tomas
  cercanas a él en enfoque.
- **Segundos intentos más rápidos.** Cada bloque se convierte en un resultado del proyecto, guardado con aquello de lo
  que se hizo. Vuelve a apilar con otras opciones finales, como otro umbral de contraste, y solo se leen los bloques,
  no las tomas.
- **Mejores orígenes para el retoque.** Un bloque está nítido en toda una franja del sujeto, lo que lo convierte en un
  origen mejor para [retocar](retouching.md) que cualquiera de cientos de tomas.

En pilas de unas pocas docenas de tomas, apilar por bloques aporta poco: apílalas directamente.

## Bloques y solapamiento {#slabs-and-overlap}

Las tomas se dividen, en el orden en que se apilan, en bloques de **slab size** (tamaño del bloque) tomas consecutivas,
y los bloques vecinos comparten al menos **overlap** (solapamiento) tomas, para que no se pierda nada entre dos
bloques. Por defecto, un bloque contiene la raíz cuadrada del número de tomas, redondeada hacia arriba, y los vecinos
comparten una quinta parte de un bloque: 200 tomas dan bloques de 15 tomas que comparten 3. Cada bloque se apila con el
**slab method** (método de los bloques) y los bloques con el **final method** (método final), la pirámide en ambos
casos por defecto, cada uno con las opciones de apilado del proyecto salvo que indiques otras.

Los bloques se guardan como archivos de coma flotante de 16 bits, que conservan lo que la etapa final necesita de ellos
(cada valor con unas tres cifras significativas, y los valores más allá del blanco) en unas 2.5 veces menos espacio
que los archivos de coma flotante de 32 bits: los 22 bloques de una pila de 300 tomas de 24 megapíxeles ocupan de 2 a 3
GB. Donde las tomas no cubren toda la imagen (encuadre amplio), cada bloque se desvanece en su borde igual que sus
tomas, para que la etapa final mezcle a través de él sin costura.

La pirámide da la etapa final más limpia. Un mapa de profundidad de bloques puede rellenar zonas lisas a partir de
bloques borrosos que están detrás y dejar motas oscuras a lo largo de los bordes, así que conviene usar la pirámide
como método final, o retocar esos lugares a partir de un bloque.

## En la aplicación de escritorio {#in-the-desktop-app}

El apilado por bloques aún no tiene un botón propio: ejecútalo desde la paleta de comandos. Alinea las tomas, pulsa
Ctrl+K (⌘K en macOS), escribe «bloques» y elige **Apilar en bloques**. Sus parámetros se abren como un formulario;
desmarca todas las opciones para usar los valores por defecto, o marca **Editar como JSON** y escríbelos, por ejemplo:

```json
{ "slabSize": 12, "overlap": 3, "slabs": { "method": "pyramid" }, "final": { "method": "pyramid", "grit": 0.75 } }
```

Cada bloque aparece en la lista de resultados ("Pyramid slab 3 of 15"), seguido del resultado final ("Slabbed
pyramid"), todos añadidos en un solo paso de deshacer. Estos nombres quedan en inglés, como los guarda el proyecto.

## Desde la línea de comandos {#from-the-command-line}

`--slab SIZE:OVERLAP` apila por bloques con el método elegido, en ambas etapas:

```sh
florastack-cli stack photos --slab 15:3 --method pyramid --out result.tif
```

Para usar métodos distintos en los bloques y en la etapa final, ejecuta el comando del motor sobre un proyecto:

```sh
florastack-cli run Specimen.florastack --cmd stack.slabbed --params '{"slabs":{"method":"pyramid"},"final":{"method":"depth-map","threshold":"percentile","percentile":40}}'
```

[`stack.slabbed`](../reference/commands.md#stackslabbed) (en inglés) enumera todos los parámetros.
