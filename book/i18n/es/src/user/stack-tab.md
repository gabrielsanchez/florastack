<!-- source: 15a044813917 -->
# La pestaña Apilar {#the-stack-tab}

La pestaña Apilar, a la derecha de la ventana de la aplicación de escritorio, lleva una pila de fotos de las tomas a la imagen terminada en tres pasos: añadir las tomas, alinearlas y apilarlas. Sus opciones están siempre a la vista; las que la mayoría de las pilas nunca necesitan están en **Opciones avanzadas**. Cada opción tiene una descripción emergente, y su **?** abre su sección de esta página en una ventana, a partir de la copia de esta guía que viene con la aplicación, así que no necesita red y corresponde a la versión que usas.

Cambiar una opción de apilado genera una vista previa a un cuarto del tamaño en cuanto las tomas están alineadas: la primera en unos segundos, mientras se leen las tomas, y las siguientes en menos de un segundo, a partir de las tomas reducidas que FloraStack guarda. Una pila a tamaño completo se hace en segundo plano: puedes seguir cambiando opciones y viendo vistas previas mientras tanto, y cada pila que haces se guarda en la lista de resultados.

## Flujo de trabajo {#workflow}

1. **Tomas.** Suelta fotos o una carpeta con ellas sobre la ventana, o usa **Añadir tomas…**. Sirven archivos RAW, DNG, TIFF, JPEG y PNG.
2. **Alinear.** La alineación averigua cuánto se desplazó, giró y cambió de escala cada toma respecto a su vecina, y lo corrige. Después, cada toma de la lista muestra cuánto coincidió (de 0 a 1, con una barra), si es la toma maestra con la que se alinean las demás y si se rechazó; su descripción emergente da la corrección. Conviene mirar las tomas señaladas como desenfocadas, movidas o fuera de un límite: desmarca una toma para dejarla fuera, y vuelve a alinear después de cambiar qué tomas entran. La alineación es opcional: desmarca **Alinear las tomas** para apilar las tomas tal como se capturaron ([Prescindir de la alineación](#skipping-alignment)).
3. **Apilar.** **Vista previa** muestra una versión a un cuarto del tamaño; **Apilar tomas** genera el resultado a tamaño completo. Con el método de mapa de profundidad, primero se elige el umbral de contraste.

## Método {#method}

- **Pirámide** elige el detalle más nítido escala por escala. Es el más versátil, y el mejor donde se superponen detalles cercanos y lejanos, como pelos, cerdas y antenas. Puede aumentar un poco el contraste y el ruido.
- **Mapa de profundidad** toma cada píxel de la toma en la que está más nítido. Los colores y los fondos lisos quedan exactamente como se fotografiaron, pero los bordes entre partes cercanas y lejanas pueden mostrar halos. Pide su [umbral de contraste](#contrast-threshold) antes de apilar.
- **Promedio ponderado** mezcla todas las tomas, cada una ponderada por su nitidez: rápido y suave, pero menos nítido que los demás.
- **Wavelet** elige el detalle más nítido escala por escala, como la pirámide, y conserva un poco más del detalle más fino, con más o menos el mismo ruido. Apila solo en la CPU y tarda varias veces más que la pirámide, así que es más adecuado para una pila final que para probar opciones.
- **Ambos** genera un resultado de pirámide y otro de mapa de profundidad a partir de las mismas tomas, para compararlos o para retocar uno a partir del otro más tarde. Sus vistas previas muestran los dos métodos comparados, divididos o lado a lado según esté ajustada la comparación de los resultados; cambiar una opción de un método vuelve a generar la vista previa de ese método.

## Radio {#radius}

El tamaño del área, en píxeles de las tomas a tamaño completo, sobre la que se mide la nitidez (promedio ponderado y mapa de profundidad). Un radio mayor ignora el ruido pero difumina el límite entre tomas; uno menor sigue el detalle fino, como los pelos delgados. Súbelo cuando el ruido se confunda con detalle. Los métodos de pirámide y wavelet no tienen radio.

## Suavizado {#smoothing}

Lo gradualmente que el resultado pasa de una toma a la siguiente, en píxeles. Súbelo para ocultar costuras y halos donde cambia la toma nítida; bájalo cuando el detalle fino parezca emborronado. Los métodos de pirámide y wavelet no tienen suavizado.

## Prescindir de la alineación {#skipping-alignment}

**Alinear las tomas**, activado por defecto, alinea las tomas antes de apilarlas. Desmárcalo para apilarlas tal como se capturaron, cuando no necesitan alineación:

- tomas ya alineadas por otro programa, o exportadas alineadas de una pila anterior;
- tomas hechas con una cámara y un sujeto que no se movieron, a través de un objetivo que no «respira» (cuyo aumento no cambia al enfocar), como la platina de enfoque de un microscopio.

Con la alineación desactivada, **Alinear** pasa a ser **Comprobar tomas**: lee cada toma, para comprobar que todas tienen el mismo tamaño y para generar las vistas previas de la tira de imágenes, pero no corrige nada: ni desplazamiento, ni escala, ni rotación, ni brillo, ni color, y ninguna toma se señala ni se rechaza. No hace falta que lo pulses: **Vista previa** y **Apilar tomas** comprueban las tomas primero cuando lo necesitan. El orden de procesado, la toma maestra, el encuadre y la máscara de polvo y píxeles calientes siguen aplicándose; las correcciones y sus límites de **Alineación** y **Opciones avanzadas** no, y aparecen atenuados.

Las tomas que necesitaban alineación salen borrosas, duplicadas o con franjas en los bordes cuando se apilan tal como se capturaron: vuelve a marcar **Alinear las tomas** y apila de nuevo. Activarla o desactivarla requiere una nueva alineación, y la pestaña lo indica. Un preajuste también puede desactivar la alineación (`[align]` `enabled = false`), para [lotes y carpetas vigiladas](batch-and-watch.md).

## Alineación {#alignment}

Qué correcciones hace la alineación:

- **Desplazamiento**: tomas que se movieron hacia los lados o hacia arriba y abajo. Déjalo activado salvo que la cámara estuviera fija y nada pudiera moverse.
- **Escala**: el cambio de aumento a medida que se mueve el enfoque (la «respiración» del enfoque) o cuando un riel mueve la cámara. Déjalo activado en la mayoría de las pilas.
- **Rotación**: tomas que giraron ligeramente. Desactívala en pilas hechas con riel, que no pueden girar, para que la alineación sea más rápida y más estable.
- **Brillo**: iguala el brillo de cada toma con el de la toma maestra, para luces que parpadean o exposiciones que varían.
- **Balance de blancos**: iguala el color de cada toma con el de la toma maestra con una ganancia por canal de color, para JPEG hechos con balance de blancos automático o con luz que cambia de color (una nube, luz de día mezclada con lámparas). Cambia el color, no el brillo, que iguala **Brillo**. Desactivado por defecto; la descripción emergente de una toma en la lista de tomas muestra sus ganancias.

Cambiarlas requiere una nueva alineación: la pestaña lo indica, y **Alinear** la vuelve a hacer. También lo indica cuando las opciones de revelado o la máscara de polvo y píxeles calientes cambiaron desde que se alinearon las tomas, o cuando se añadieron, activaron o movieron tomas. Una pila hecha antes de volver a alinear usa la alineación tal como está.

Cuando las tomas no siguen el orden de su aumento, la pestaña dice cuántas y ofrece **Ordenar por escala**: al enfocar, el aumento cambia de forma continua, así que una toma fuera de ese orden está fuera del orden de enfoque. Los modos de apilado de enfoque de algunas cámaras hacen primero la toma en el punto de enfoque y luego desde la más cercana a la más lejana, lo que deja la primera toma fuera de su sitio. Ordenar pone las tomas en orden y las vuelve a alinear, en un solo paso de deshacer; como acaban de alinearse, lee cada toma una sola vez.

## Encuadre {#framing}

El campo de visión del resultado, que se aplica al apilar (no hace falta una nueva alineación):

- **Estrecho** recorta al campo de visión del extremo estrecho de la pila, para que todas las tomas cubran cada píxel. La opción segura por defecto.
- **Amplio** conserva el campo de visión más amplio; sus bordes salen de menos tomas, y las partes que no cubre ninguna toma quedan transparentes.
- **Común** recorta a lo que cubren todas las tomas una vez alineadas.

## Umbral de contraste {#contrast-threshold}

El método de mapa de profundidad sigue la toma más nítida de cada píxel solo donde esa toma destaca con claridad. En las zonas lisas o borrosas, como un fondo desenfocado, ninguna destaca, y seguir el ruido ahí produce manchas. Por debajo del umbral de contraste, la profundidad de un píxel se rellena en su lugar a partir de los píxeles seguros que lo rodean.

Cuando apilas con mapa de profundidad, la pestaña muestra primero el umbral, sobre una vista previa a un cuarto del tamaño de la pila de mapa de profundidad en sus colores: las zonas en **negro** están por debajo. Sube el umbral hasta que el ruido y el fondo liso se vuelvan negros mientras el detalle del sujeto sigue visible, y luego pulsa **Continuar**.

- **Automático** elige un umbral a partir de la imagen.
- **Percentil** rellena al menos esa proporción de la imagen.
- **Nivel** fija el contraste directamente, para repetir un umbral en varias pilas.

La primera imagen tarda lo que una vista previa a un cuarto del tamaño, ya que se lee cada toma (menos después de una vista previa de mapa de profundidad); después, la imagen sigue al deslizador al instante. Sus colores siguen siendo los del umbral de la primera imagen, que difieren de los de la pila sobre todo donde la imagen está en negro.

## Reducción de grano {#grit}

El detalle más fino de los métodos de pirámide y wavelet puede venir de la toma más nítida sola o de una mezcla de las más nítidas. La reducción de grano fija cuánto se mezclan: súbela para reducir el ruido moteado en las zonas lisas; bájala para una textura fina más definida. 0 desactiva la mezcla y elige la toma más nítida, como hacen los niveles más gruesos.

## Límite de rango {#range-limit}

Mantiene cada píxel de una pila de pirámide o wavelet dentro del brillo que tienen ahí sus tomas, lo que evita los halos y los excesos que, si no, el método puede producir alrededor de los bordes. Bájalo solo para dejar que aumente el contraste local.

## Niveles {#levels}

Cuántas escalas de detalle tiene el método de pirámide o el de wavelet; 0 lo elige según el tamaño de la imagen. Rara vez hace falta cambiarlo.

## Tonos {#tone}

Qué pasa con los pocos valores que el método de pirámide o el de wavelet lleva más allá del blanco o del negro: **Comprimir** los devuelve suavemente, **Recortar** los corta y **Sin recortar** los deja, para editarlos más tarde en un archivo de 32 bits.

## Decisiones {#decisions}

Si la pirámide elige el detalle más nítido una sola vez para todos los colores (**Por luminancia**, por defecto) o para cada canal de color por separado (**Por canal**), lo que puede ayudar con las franjas de color pero puede desplazar los colores.

## Nivel de ruido {#noise-floor}

Cuánto ruido tienen las tomas, en porcentaje del blanco, para el método wavelet. El método compara el detalle de cada toma con este ruido al brillo de la toma, de modo que en un lugar oscuro, que solo la toma nítida muestra oscuro, el ruido de las tomas desenfocadas y más claras no gane ni aparezca como motas de color. Donde el detalle más fino de una toma no es más fuerte que este ruido, ese lugar mezcla las tomas por igual en vez de tomar la más ruidosa, lo que mantiene lisas las zonas planas (con **Reducción de grano** por encima de 0). El valor por defecto, 0.4, va bien para JPEG de cámara a ISO bajo; súbelo (a 1 o más) para tomas de ISO alto cuyas zonas planas se vean granuladas, y bájalo, o ponlo a 0 para desactivarlo, cuando la textura fina se vea suavizada. La vista previa lo divide entre cuatro, ya que una toma a un cuarto del tamaño tiene más o menos una cuarta parte del ruido.

## Ventana {#window}

Sobre cuántos píxeles de ancho mide el método wavelet el detalle antes de elegir una toma: **3 px** (por defecto) sigue el detalle fino con más fidelidad, y **5 px** ignora más ruido pero puede tomar un pelo fino de una toma en la que está un poco blando.

## Tonos generales {#coarse-tones}

De dónde toma el método wavelet los tonos generales, por debajo del detalle más fino:

- **De las tomas nítidas** (por defecto) los toma de las tomas enfocadas en cada lugar, así que una mancha oscura que solo muestran las tomas nítidas queda tan oscura como la muestran ellas.
- **Promedio** toma el promedio de todas las tomas. Suave, pero los objetos oscuros que solo las tomas nítidas muestran oscuros salen más claros, como la media de las tomas borrosas.
- **La toma más elegida** los toma de la toma elegida más a menudo en cada lugar. Los objetos oscuros siguen oscuros, pero los fondos lisos pueden mostrar manchas donde cambia la elección.

## Filtro {#filter}

La wavelet con la que el método descompone las tomas. **Bior 2.2** (por defecto) es simétrica, así que el detalle se queda donde se midió; **Daubechies 2** está para comparar.

## Coherencia {#consistency}

Sustituye una toma elegida en un solo lugar, como hace el ruido, por la toma elegida a su alrededor, en todas las escalas (el método wavelet). Déjalo activado; desactivado, las zonas lisas ganan motas.

## Potencia {#power}

Con cuánta fuerza gana la toma más nítida en el promedio ponderado. Súbela para un resultado más nítido, bájala para uno más suave.

## Refinar {#refine}

Después de alinear cada toma con su vecina, la vuelve a alinear directamente con la toma maestra, para que los pequeños errores no se acumulen a lo largo de una pila larga. Ayuda sobre todo en pilas poco profundas de tomas parecidas; las pilas profundas, cuyas tomas lejanas comparten poco detalle con la toma maestra, mantienen su alineación encadenada. Una toma que no coincide lo bastante con su vecina, y que se rechazaría, se alinea en su lugar con la toma maestra cuando coincide con ella.

## Límites {#limits}

Cuánto puede la alineación desplazar (en porcentaje de la toma), escalar (en porcentaje) o girar (en grados) una toma respecto a la toma maestra. Una toma que superaría un límite se señala, y se rechaza cuando **Rechazar las tomas fallidas** está activado. Sube un límite cuando se señalen tomas buenas por alcanzarlo.

## Coincidencia mínima {#match-score}

Cuánto debe coincidir una toma con su vecina para contar como alineada, de 0 a 1. Las vecinas de una buena pila superan 0.9. Bájala para pilas difíciles con poco detalle.

## Rechazar {#reject}

Con **Rechazar las tomas fallidas** activado, las tomas cuya alineación falló o alcanzó un límite se dejan fuera de la pila. Desactivado, solo se señalan.

## Resolución {#resolution}

El lado más largo, en píxeles, al que se reducen las tomas para alinearlas. A ese tamaño la alineación ya es subpíxel, así que valores mayores cuestan tiempo para poca ganancia.

## Orden {#order}

Por defecto, la pila se procesa desde su extremo de campo de visión más estrecho, para que todas las tomas cubran el resultado. **Invertir el orden** la procesa desde el otro extremo. Cambiar solo el orden no requiere una nueva alineación: **Alinear** vuelve a ordenar entonces la pila alineada, sin leer las tomas.

La toma desde la que se procesa la pila es también la toma maestra, con la que se alinean las demás: se igualan a su brillo y su color, y los encuadres **Amplio** y **Común** usan sus píxeles. Para elegir tú la toma maestra, haz clic derecho en una toma de la lista de tomas y elige **Usar como toma maestra**; la lista de tomas marca la toma maestra. Una pila alineada se reajusta a la nueva toma maestra sin leer las tomas, y las alineaciones posteriores mantienen tu elección mientras la toma esté activada y se alinee. Elige **Dejar que la pila elija la toma maestra** en esa toma para volver atrás. El encuadre **Estrecho** conserva el campo de visión del extremo estrecho sea cual sea la toma maestra.

## Desenfocadas {#out-of-focus}

Las tomas con menos detalle enfocado que esta proporción se señalan como desenfocadas: normalmente las tomas borrosas del principio y del final de una pila, que no aportan más que desenfoque. Solo se señalan; desmárcalas para dejarlas fuera.

## Movimiento {#motion}

Las tomas en las que una parte del sujeto se movió al menos estos píxeles respecto a la toma anterior se señalan como movidas. Solo cuenta el movimiento donde la toma está enfocada: un primer plano o un fondo borroso cambia de forma a medida que se mueve el enfoque, y la pila toma esas partes de otras tomas de todos modos. Reproduce la [tira de imágenes](#filmstrip) para ver qué se movió. Las luces desenfocadas (discos redondos de luz) aún pueden pasar por movimiento, ya que crecen y se desplazan con el enfoque.

## Defectos {#defects}

**Detectar polvo y píxeles calientes** encuentra las motas que quedan en el mismo lugar del sensor en todas las tomas y las borra antes de alinear. Desactivado por defecto: revisa una máscara detectada antes de fiarte de ella.

## Tira de imágenes {#filmstrip}

Arrastra arriba y abajo sobre las miniaturas de la lista de tomas para reproducir la pila toma a toma en el visor, o pulsa **Reproducir**. Por defecto las tomas se reproducen alineadas, de modo que lo que aún se mueve es el sujeto: la pata de un insecto, una hoja al viento. **Sin alinear** las reproduce antes de la alineación. Pulsa Esc para volver al visor.

Las miniaturas son pequeñas, así que un movimiento de pocos píxeles no se ve en ellas. Acerca el visor al lugar que quieres comprobar, en una toma, la vista previa o un resultado, y pulsa **Recortar al 100%**: FloraStack lee cada toma a tamaño completo y recorta esa región, alineada, y la tira de imágenes reproduce entonces los recortes al 100% (**Recorte al 100%**). Tarda más o menos lo que leer las tomas una vez; los recortes se reproducen a medida que llegan. Desmarca **Recorte al 100%** para volver a reproducir las miniaturas, y pulsa **Recortar al 100%** otra vez para otra región.

## Resultados {#outputs}

Cada pila se guarda en la lista de resultados con su método y sus parámetros principales; los parámetros completos están en su descripción emergente. Haz clic en un resultado para verlo. Marca **Comparar** en dos resultados para compararlos, con una línea **Dividido** que arrastras por la vista o **Lado a lado**, con el zoom y el desplazamiento compartidos. Los resultados apilados con encuadres distintos, o recortados de forma distinta, se alinean por lo que muestran, no por sus píxeles; uno girado o reflejado respecto al otro no se alinea. Los resultados con trazos de retoque o ajustes se muestran, solos o comparados, tal como se escribirán: con ellos.
