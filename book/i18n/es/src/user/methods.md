<!-- source: 18da0363c776 -->
# Elegir un método {#choosing-a-method}

FloraStack une una pila con uno de cuatro métodos. Se diferencian en cómo deciden de qué toma sale cada parte del
resultado, y por tanto en qué resuelven bien y qué mal. La opción **Método** de la pestaña Apilar elige; **Ambos**
genera un resultado de pirámide y otro de mapa de profundidad a partir de las mismas tomas, para compararlos o para
[retocar](retouching.md) uno a partir del otro.

| | Pirámide | Mapa de profundidad | Promedio ponderado | Wavelet |
|---|---|---|---|---|
| Cómo | El detalle más nítido en cada escala, de la fina a la gruesa | Cada píxel de la toma en la que está más nítido | Todas las tomas mezcladas, cada una ponderada por su nitidez | Como la pirámide, sobre un detalle que no se desplaza con la imagen |
| Ideal para | Pelos, cerdas, antenas: detalle cercano y lejano que se superpone | Sujetos y fondos lisos; colores y tonos exactos | Resultados rápidos; sujetos sencillos sin detalle fino superpuesto | Los sujetos de la pirámide, para el último resto de detalle fino |
| Puntos débiles | Puede aumentar un poco el contraste y el ruido | Halos y manchas donde se encuentran el detalle cercano y el lejano | Menos nítido; velos alrededor de los bordes desenfocados | Lento; algo de moteado fino de color en las zonas oscuras |
| Opciones | Reducción de grano, límite de rango, tonos, niveles, decisiones | Radio, suavizado, umbral de contraste | Radio, suavizado, potencia | Reducción de grano, nivel de ruido, límite de rango, tonos, niveles, ventana, tonos generales, filtro, coherencia |
| Velocidad | El más lento en la CPU, rápido en una GPU | Lee las tomas dos veces | El más rápido | Varias veces el tiempo de la pirámide, solo en la CPU, y lee las tomas dos veces |

**Empieza por la pirámide.** Es el método por defecto y el más versátil. Prueba el mapa de profundidad cuando la
pirámide vuelve ruidosas las zonas lisas o desplaza sus tonos, o cuando necesitas el propio mapa de profundidad (para
[3D](3d-stereo.md) o [exportaciones científicas](scientific-exports.md)). Usa el promedio ponderado para un vistazo
rápido, o para sujetos sin detalle fino superpuesto. Usa el método wavelet para una pila final cuyo detalle más fino
importe más que el tiempo que tarda.

## Cómo se ven {#what-they-look-like}

Son recortes al 100%, de 320 píxeles de lado y sin escalar, de los mismos lugares en cuatro resultados de 20
megapíxeles de una misma pila: 8 tomas de la cabeza de un insecto, hechas en un segundo con una OM System OM-1 Mark II
y un objetivo macro de 60 mm a f/8, como JPEG de cámara. Junto a cada uno está la toma que está más nítida en ese
lugar: lo que puede mostrar una sola foto. Los lugares son aquellos donde más difiere el detalle fino de la pirámide,
del mapa de profundidad y del promedio ponderado, elegidos por [el script que hizo los recortes](../dev/docs.md#the-method-crops)
(en inglés).

### Cerdas sobre un fondo oscuro {#bristles-over-a-dark-background}

| Toma más nítida (5 de 8) | Pirámide |
|---|---|
| ![Cerdas sobre un fondo oscuro en la toma más nítida](../images/methods/r1-frame.jpg) | ![Las mismas cerdas apiladas con el método de pirámide](../images/methods/r1-pyramid.jpg) |
| **Mapa de profundidad** | **Promedio ponderado** |
| ![Las mismas cerdas apiladas con el método de mapa de profundidad](../images/methods/r1-depth-map.jpg) | ![Las mismas cerdas apiladas con promedio ponderado](../images/methods/r1-average.jpg) |
| **Wavelet** | |
| ![Las mismas cerdas apiladas con el método wavelet](../images/methods/r1-wavelet.jpg) | |

En la toma sola, solo algunas cerdas están nítidas. La pirámide las tiene todas, definidas, con el fondo oscuro limpio
entre ellas. El mapa de profundidad también las tiene, pero donde una cerda cercana cruza una lejana toma cada píxel de
una toma o de la otra, y aparecen manchas a lo largo de algunas. El promedio ponderado es menos nítido, y un leve velo
de cerdas desenfocadas cubre el fondo. El método wavelet se parece a la pirámide a este tamaño; ampliadas, las puntas de
sus cerdas más finas están algo más definidas, y el fondo oscuro tiene muy ligeramente más grano.

### Cerdas que se cruzan {#crossing-bristles}

| Toma más nítida (3 de 8) | Pirámide |
|---|---|
| ![Cerdas que se cruzan en la toma más nítida](../images/methods/r2-frame.jpg) | ![Cerdas que se cruzan apiladas con el método de pirámide](../images/methods/r2-pyramid.jpg) |
| **Mapa de profundidad** | **Promedio ponderado** |
| ![Cerdas que se cruzan apiladas con el método de mapa de profundidad](../images/methods/r2-depth-map.jpg) | ![Cerdas que se cruzan apiladas con promedio ponderado](../images/methods/r2-average.jpg) |
| **Wavelet** | |
| ![Cerdas que se cruzan apiladas con el método wavelet](../images/methods/r2-wavelet.jpg) | |

Lo mismo, más acusado: las manchas del mapa de profundidad están entre las cerdas de la izquierda, donde las tomas no
coinciden en cuál es la más nítida.

### El ojo compuesto {#the-compound-eye}

| Toma más nítida (3 de 8) | Pirámide |
|---|---|
| ![El ojo compuesto en la toma más nítida](../images/methods/r3-frame.jpg) | ![El ojo compuesto apilado con el método de pirámide](../images/methods/r3-pyramid.jpg) |
| **Mapa de profundidad** | **Promedio ponderado** |
| ![El ojo compuesto apilado con el método de mapa de profundidad](../images/methods/r3-depth-map.jpg) | ![El ojo compuesto apilado con promedio ponderado](../images/methods/r3-average.jpg) |
| **Wavelet** | |
| ![El ojo compuesto apilado con el método wavelet](../images/methods/r3-wavelet.jpg) | |

Una superficie curva de textura uniforme: la toma sola solo está nítida en una franja, y todos los métodos la dejan
nítida por completo. El mapa de profundidad muestra manchas tenues donde cambia su elección de toma; la pirámide, el
promedio y el método wavelet son uniformes.

En esta pila, la pirámide es la que hay que quedarse. En un sujeto liso, como los pétalos de una flor o las superficies
de un producto, pueden ganar en cambio los tonos intactos y el menor ruido del mapa de profundidad: prueba **Ambos** y
compara.

## Pirámide {#pyramid}

El método de pirámide descompone cada toma en capas de detalle, de la más fina (píxeles sueltos) a la más gruesa (los
tonos generales), y en cada capa y cada lugar conserva el detalle de la toma que más tiene ahí. Al reconstruirlas, las
capas dan una imagen en la que cada detalle viene de donde estaba más nítido, en todas las escalas a la vez, y por eso
las estructuras finas que están delante de otras estructuras finas salen bien.

Sus opciones, en **Opciones avanzadas**:

- **Reducción de grano** decide si el detalle más fino viene de la toma más nítida sola (más baja: textura más
  definida) o de una mezcla de las más nítidas (más alta: menos ruido moteado en las zonas lisas).
- **Límite de rango** mantiene cada píxel dentro del brillo que tienen ahí las tomas, lo que evita los halos y los
  excesos alrededor de los bordes. Déjalo en 1 salvo que quieras que aumente el contraste local.
- **Tonos** dice qué pasa con los pocos valores que el método lleva más allá del blanco o del negro: se comprimen
  suavemente (por defecto), se recortan o se conservan para un archivo de 32 bits.
- **Decisiones** por luminancia (por defecto) o por canal; por canal puede reducir las franjas de color, pero puede
  desplazar los colores.

## Mapa de profundidad {#depth-map}

El método de mapa de profundidad averigua, para cada píxel, en qué toma está más nítido (su *profundidad*), suaviza ese
mapa para que los vecinos coincidan y toma cada píxel de las tomas de su profundidad. Los colores y los tonos lisos
quedan exactamente como los tienen las tomas, y el mapa de profundidad se puede exportar o convertir en un relieve 3D.

Donde ninguna toma destaca, como en un fondo borroso o una superficie lisa, la toma más nítida es una suposición, y
seguir el ruido ahí produce manchas. El **umbral de contraste**, que la pestaña pide antes de apilar, marca esas zonas,
cuya profundidad se rellena entonces a partir de los píxeles seguros que las rodean: súbelo hasta que el ruido y el
fondo liso se vuelvan negros en su imagen, mientras el detalle del sujeto sigue visible. Donde se rellenó la
profundidad, cada píxel se mezcla a partir de unas cuantas tomas alrededor de su profundidad en vez de la una o dos que
están en ella, lo que promedia su ruido y los leves anillos que dejarían en un fondo liso tomas de brillo ligeramente
distinto.

**Radio** (el ancho del área sobre la que se mide la nitidez) y **suavizado** (lo gradualmente que se pasa de una toma
a la siguiente) equilibran el detalle fino frente a las costuras y el ruido. [La pestaña Apilar](stack-tab.md) explica
cada uno.

## Promedio ponderado {#weighted-average}

El promedio ponderado mezcla todas las tomas en cada píxel, ponderando cada una según lo nítida que está ahí. Es el
método más rápido y no produce halos propios, pero las tomas desenfocadas siempre aportan un poco, lo que suaviza el
resultado y deja velos alrededor de los bordes del sujeto. **Potencia** fija con cuánta fuerza gana la toma más nítida.

## Wavelet {#wavelet}

El método wavelet también descompone cada toma en capas de detalle y conserva, en cada capa y cada lugar, el detalle de
la toma que más tiene ahí. Sus capas más finas no se reducen como las de la pirámide, así que el detalle que compara no
cambia cuando la imagen se desplaza un píxel, y decide una sola vez para el detalle horizontal, vertical y diagonal de
la capa a la vez. Lee las tomas dos veces: una para decidir qué toma lleva cada lugar en cada capa, sustituyendo las
elecciones aisladas por la elección de su alrededor, y otra para construir el resultado.

Elegir la toma con más detalle fino también elige la toma más ruidosa donde no hay detalle, así que el método compara
el detalle de cada toma con su ruido (el **Nivel de ruido**) al brillo de la toma: en un lugar oscuro, que solo la toma
nítida muestra oscuro, el ruido de las tomas más claras no gana. Donde el detalle más fino de una toma no es más fuerte
que su ruido, las tomas se mezclan ahí por igual. En cuatro pilas reales de JPEG de cámara conservó entre un 2 y un
4.5% más de detalle fino en los sujetos que la pirámide, y sus zonas planas fueron desde un 14% menos ruidosas hasta un
7% más. Apila solo en la CPU, incluso cuando FloraStack usa la GPU, y tardó de 3.1 a 3.5 veces lo que la pirámide en la
CPU, con más o menos el doble de memoria (3.5 GB para tomas de 20 megapíxeles). Sus vistas previas a un cuarto del
tamaño son lo bastante rápidas para seguir una opción.

Sus opciones, en **Opciones avanzadas**: **Reducción de grano**, **Límite de rango**, **Tonos** y **Niveles** funcionan
como los de la pirámide; **Nivel de ruido**, **Ventana**, **Tonos generales**, **Filtro** y **Coherencia** son propias,
y [la pestaña Apilar](stack-tab.md#noise-floor) las explica. Los valores por defecto sirven para la mayoría de las
pilas.

## Vistas previas y resultados {#previews-and-outputs}

Todos los métodos pueden generar una vista previa a un cuarto del tamaño en unos segundos, y cada pila completa se
guarda como un resultado con las opciones con las que se hizo, así que probar otro método u otra opción nunca hace
perder un resultado. Para pilas muy profundas, de cientos de tomas, [apilar por bloques](slabbing.md) apila primero
grupos de tomas y luego los grupos.
