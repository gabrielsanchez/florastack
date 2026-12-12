<!-- source: a026345b904e -->
# Solución de problemas {#troubleshooting}

Cada problema de abajo empieza por lo que ves, y sigue con sus causas habituales y qué hacer con cada una. Mira el
resultado al 100% (Ctrl+1): la mayoría solo se ven ahí. [Elegir un método](methods.md#what-they-look-like) tiene
recortes de lo que los métodos hacen bien y mal en una pila real.

## Halos {#halos}

*Un borde claro u oscuro a lo largo del contorno del sujeto, sobre todo contra un fondo borroso.*

- **El mapa de profundidad en un borde entre lo cercano y lo lejano.** Cada píxel viene de una toma, y cerca de un
  borde la toma en la que el fondo está más nítido muestra el borde borroso del sujeto extendido sobre él. Apila con
  **Pirámide**, cuyo límite de rango mantiene cada píxel dentro de lo que tienen ahí las tomas. O conserva el mapa de
  profundidad y sube **Suavizado**, o [retoca](retouching.md) el borde a partir de la toma en la que está más nítido.
- **La pirámide con el límite de rango rebajado.** Vuelve a poner **Límite de rango** (en **Opciones avanzadas**) en 1.
- **El velo del promedio ponderado.** Las tomas desenfocadas dejan un resplandor suave alrededor del sujeto. Usa la
  pirámide, o deja fuera las tomas enfocadas muy por detrás del sujeto.

## Franjas en los bordes {#edge-streaks}

*Bandas emborronadas, estiradas o blandas a lo largo de los bordes del resultado.*

- **Encuadre amplio.** Al enfocar, el campo de visión cambia un poco (la «respiración» del enfoque), así que las tomas
  de un extremo de la pila ven más que las del otro. Con el encuadre **Amplio**, los bordes salen solo de las tomas que
  los ven, que pueden estar todas desenfocadas ahí, y las partes que no cubre ninguna toma quedan transparentes. Usa el
  encuadre **Estrecho** (por defecto), que recorta al extremo estrecho, o **Común**, que recorta a lo que cubren todas
  las tomas.
- **Tomas que giraron o se desplazaron sin corregirse.** Si **Rotación** o **Desplazamiento** está desactivado y la
  cámara se movió, los bordes no coinciden. Activa la corrección y vuelve a alinear.
- **Luz que cae hacia las esquinas** y que cambia con el enfoque. Activa **Brillo**, que iguala el brillo de cada toma
  con el de la toma maestra.

## Regueros de polvo {#dust-trails}

*Una línea o una curva de pequeñas manchas oscuras, la misma mancha repetida, a menudo en una zona lisa como el cielo
o el fondo.*

El polvo del sensor está en el mismo lugar en todas las tomas. La alineación mueve las tomas para que coincida el
sujeto, así que las manchas de polvo caen en un lugar ligeramente distinto en cada una, y la pila las muestra todas, en
fila. Los píxeles calientes dejan regueros brillantes del mismo modo.

- **Detectar polvo y píxeles calientes**, en **Opciones avanzadas** de la pestaña Apilar, encuentra lo que se queda en
  la misma posición del sensor en todas las tomas (a partir de al menos 5 tomas) y lo borra antes de alinear. Vuelve a
  alinear después de activarlo.
- **Revisa la máscara**: `defects.export` la escribe como imagen (manchas negras sobre blanco). Dibuja la tuya, o
  corrige la detectada, e impórtala con `defects.import` o con `florastack-cli stack --dust-mask mask.png`.
- **Limpia el sensor** antes de la siguiente sesión ([Fotografiar para el apilado de enfoque](shooting.md#dust-and-hot-pixels)).

## Resultado desvaído {#washed-out-output}

*El resultado se ve plano, brumoso o más claro que las tomas.*

- **Las tomas RAW se revelan de forma lineal.** FloraStack revela los archivos RAW a un color lineal y referido a la
  escena, sin la curva de tonos ni el «aspecto» que añaden tu cámara o tu revelador RAW, que corresponden a después del
  apilado. El resultado se ve más plano que el JPEG de la cámara: aplica tu curva o tu preajuste habitual en un editor,
  o exporta un **DNG** y revélalo en tu revelador RAW.
- **Un visor que ignora los perfiles de color.** Un archivo con una gama amplia (ProPhoto RGB, Rec. 2020) o un perfil
  lineal se ve pálido en un programa que ignora el perfil incrustado. Exporta con el perfil **sRGB** para la web y para
  esos programas.
- **Un archivo de 32 bits con rango ampliado.** Los valores conservados más allá del blanco necesitan un mapeo de tonos
  en el editor; sin él, se ven recortados o pálidos. Desactiva **Conservar el rango ampliado**, o exporta en 16 bits.
- **Bruma por las tomas desenfocadas.** El promedio ponderado mezcla un poco todas las tomas, y las tomas enfocadas
  mucho más allá del sujeto añaden un velo. Deja fuera las tomas señaladas como **desenfocada**, o usa la pirámide.

## Desviación de color {#color-shift}

*Los colores difieren de los de las tomas: un tinte sobre toda la imagen, o franjas y manchas de color en algunos
lugares.*

- **Tomas con distinto balance de blancos.** Los JPEG hechos con balance de blancos automático pueden tener cada uno un
  color distinto, y la pila los mezcla. Activa **Balance de blancos** en **Alineación** y vuelve a alinear: el color de
  cada toma se iguala con el de la toma maestra. La próxima vez, fija el balance de blancos de la cámara. Las tomas RAW
  se revelan con un solo balance de blancos para toda la pila; elígelo con `develop.set` (el de la toma, automático, o
  una temperatura y un matiz).
- **Decisiones por canal.** **Decisiones: Por canal** de la pirámide elige el detalle de cada color por separado, lo que
  puede desplazar los colores. Usa **Por luminancia**, la opción por defecto.
- **Motas de color en zonas oscuras y lisas** de una pila wavelet. Donde solo queda ruido, como en una mancha oscura
  que una toma muestra nítida, las elecciones del método wavelet pueden cambiar de una toma a otra entre píxeles
  vecinos, y el ruido de color de las tomas se ve como un moteado fino donde la pirámide queda limpia. El método compara
  el detalle de cada toma con su ruido, lo que aparta la mayor parte, y **Nivel de ruido** (en **Opciones avanzadas**)
  fija ese ruido: súbelo para tomas ruidosas. Lo que queda solo se ve al aclarar la imagen; si importa, apila con la
  pirámide o retoca esas zonas a partir de un resultado de pirámide.
- **Franjas de color a lo largo de los bordes** (aberración cromática lateral). En las tomas RAW, el revelado las mide
  y las corrige por defecto (`"chromatic_aberration": "auto"`), y no encuentra nada que corregir en una toma con
  demasiado pocos bordes marcados: en ese caso, ajusta la corrección a mano con `develop.set`. En otros archivos,
  corrígelas en el revelador RAW antes de apilar.
- **Colores RAW distintos de los del JPEG de la cámara.** FloraStack usa la matriz de color de la cámara, sin los
  estilos de color del fabricante. Una cámara sin una matriz conocida se revela con una alternativa neutra, que indica
  `develop.get`. Convierte los archivos a DNG, o a TIFF de 16 bits en tu revelador RAW, para obtener los colores de ese
  revelador.
- **La pirámide en zonas lisas** puede desplazar ligeramente los tonos. El **Mapa de profundidad** conserva el color de
  cada píxel tal como lo tiene una toma.

## Pilas desordenadas {#out-of-order-stacks}

*Muchas tomas señaladas con baja coincidencia o un límite, una alineación que falla a mitad de camino, o un resultado
con bandas blandas y detalle duplicado.*

Las tomas deben estar en orden de enfoque, de un extremo del rango al otro. Los archivos de dos tarjetas, los archivos
renombrados o dos horquillas en una misma carpeta rompen ese orden.

- **Ordenar las tomas por escala** lo arregla: al enfocar, el aumento cambia de forma continua, así que las escalas de
  las tomas dan su orden. Una vez alineadas las tomas, la pestaña Apilar dice cuántas no siguen el orden de su aumento
  y ofrece **Ordenar por escala**; o ejecútalo desde la paleta de comandos (Ctrl+K, «Ordenar las tomas por escala») o
  como el comando del motor `align.sortByScale`. Ordena las tomas y las vuelve a alinear, en un solo paso de deshacer,
  midiendo primero sus escalas si la pila aún no está alineada. Falla, sin cambiar nada, cuando las escalas difieren
  demasiado poco para ordenarlas, como en un riel que mueve el sujeto en vez de la cámara.
- **Arrastra las tomas** en la lista de tomas para ordenarlas a mano, y luego vuelve a alinear.
- **Varias pilas en una carpeta** deben ir por separado: **Archivo > Importar pilas de una carpeta…** encuentra dónde
  empieza cada una ([Lotes y carpetas vigiladas](batch-and-watch.md#several-stacks-in-one-folder)).
- Una pila procesada desde el extremo equivocado, con tomas rechazadas por alcanzar un límite, puede necesitar
  **Invertir el orden** (en **Opciones avanzadas**).

## Archivos RAW no compatibles {#unsupported-raw-files}

*Se rechaza un archivo RAW con el mensaje del motor, en inglés: "files of this kind can't be decoded yet: convert them
to DNG (Adobe DNG Converter does) or to a 16-bit TIFF in your raw converter first".*

FloraStack lee DNG, Canon CR2, CR3 y CRW, Nikon NEF y NRW, Sony ARW, Fujifilm RAF, Panasonic RW2, Pentax PEF, Olympus
ORF sin comprimir, Samsung SRW y algunos más, pero no todas las variantes de cada formato: los archivos ORF comprimidos
que escriben la mayoría de las cámaras Olympus y OM System, y el NEF de alta eficiencia de Nikon, están entre los que
aún no puede leer.

- **Convierte a DNG** con el DNG Converter gratuito de Adobe, que conserva los datos RAW: FloraStack revela los DNG como
  cualquier archivo RAW.
- **O exporta TIFF de 16 bits** desde tu revelador RAW, con las mismas opciones para cada toma y sin enfoque.
- **O apila los JPEG de la cámara** para un resultado rápido.

Un archivo del que se dice que está "damaged or not a valid" (dañado o no válido) está truncado o corrupto: vuelve a
copiarlo desde la tarjeta.

## Otros problemas {#other-problems}

- **Tomas señaladas como movida.** Una parte del sujeto se movió entre tomas: la pata de un insecto, una hoja al viento.
  Reproduce la [tira de imágenes](stack-tab.md#filmstrip) para verlo; desmarca esas tomas, o retoca el lugar a partir de
  una toma.
- **Una toma señalada como fuera de tendencia.** En una pila que por lo demás cambia de forma suave de una toma a otra,
  como en un riel o con pasos de enfoque regulares, el desplazamiento, la escala o la rotación de esta toma están lejos
  de lo que predicen sus vecinas. Lo más frecuente es que esté fuera del orden de enfoque, como la primera toma de los
  modos de apilado de enfoque de algunas cámaras: **Ordenar por escala** la pone en su sitio. Si no, la cámara recibió
  un golpe o su alineación se desvió: reproduce la [tira de imágenes](stack-tab.md#filmstrip) sobre ella en el modo
  **Con alineación**, y desmárcala si no coincide. Las pilas hechas a pulso, en las que cada toma se desvía, no se
  señalan.
- **Coincidencias bajas** en una pila con poco detalle (una superficie lisa, un portaobjetos de microscopio): baja
  **Coincidencia mínima**, en **Opciones avanzadas**.
- **No se usa la GPU.** `compute.info`, o el `CPU` de la línea de estado, dice por qué: no hay adaptador, o hay uno que
  no superó la autoprueba (cuyo mensaje dice qué difería). Actualiza el controlador gráfico y pulsa **Probar la GPU** en
  las preferencias.
- **El apilado es lento o el equipo va lento.** Consulta [GPU, memoria y caché](performance.md): un presupuesto de
  memoria mayor en un equipo dedicado, uno menor en uno ocupado, y una unidad rápida para la caché.
- **Cuadrados en lugar de caracteres** en los nombres de archivos o de proyectos. FloraStack dibuja con las fuentes de tu
  sistema las escrituras que les faltan a sus propias fuentes, y ninguna de las instaladas tiene estos caracteres.
  Instala una (en Debian y Ubuntu, `fonts-noto-cjk` para chino, japonés y coreano, y `fontconfig` si falta) y vuelve a
  iniciar FloraStack.
- **La aplicación de escritorio no muestra nada en una terminal de Windows.** Es un programa con ventana: redirige su
  salida (`florastack.exe --version | more`), o usa `florastack-cli`.
- **Otra cosa.** Ejecútala con `FLORASTACK_LOG=debug` definida para obtener un registro detallado en la salida de
  errores, y [abre una incidencia](https://github.com/gabrielsanchez/florastack/issues/new/choose) con él, tu sistema y,
  si puedes, una muestra de la pila.
