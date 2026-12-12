<!-- source: 796dbd38ac05 -->
# Fotografiar para el apilado de enfoque {#shooting-for-focus-stacking}

La mayoría de los problemas de apilado empiezan en la cámara. Una pila cuyas tomas se solapan en enfoque, coinciden en
exposición y se mantienen quietas se apila limpiamente con cualquier método; una con huecos, parpadeo o un sujeto que
se mueve deja bandas, manchas y fantasmas que ninguna opción puede reparar del todo. Este capítulo reúne lo que marca
la diferencia.

## Cubrir toda la profundidad, con solapamiento {#cover-the-whole-depth-with-overlap}

Cada toma está nítida en una franja delgada del sujeto. Las franjas consecutivas deben solaparse, o el resultado tendrá
bandas blandas entre ellas: una franja borrosa que cruza una pata, un anillo alrededor del centro de una flor.

- **Empieza delante y termina detrás.** Empieza un poco por delante del punto más cercano que quieres nítido y termina
  un poco por detrás del más lejano. Las tomas de más en cada extremo cuestan poco: la alineación las señala como
  **desenfocada**, y puedes desmarcarlas.
- **Elige el paso.** Con la horquilla de enfoque de una cámara, usa un paso pequeño (un «diferencial de enfoque» más
  fino) a gran aumento y uno mayor para productos y paisajes; uno demasiado pequeño solo cuesta tomas y tiempo, uno
  demasiado grande deja bandas. Con un riel, la **Calculadora del paso por difracción** de la
  [pestaña Captura](capture.md#physical-step-calculator) da un paso con un 50% de solapamiento a partir del aumento y
  la apertura: a 1:1 y f/4, unos 70 µm; a 5:1 y f/2.8, unos 12 µm.
- **Revisa la primera pila.** Mira el resultado al 100% en busca de bandas blandas, y reduce el paso si las encuentras.

## Apertura: no cierres el diafragma para ganar profundidad {#aperture-dont-stop-down-to-gain-depth}

El apilado te da la profundidad de campo; deja que la apertura te dé la nitidez. La mayoría de los objetivos son más
nítidos dos o tres pasos por debajo de la apertura máxima. A aumentos macro, la apertura *efectiva* es mayor que la
marcada, en el aumento más uno: f/8 marcado a 1:1 se comporta como f/16, y la difracción suaviza cada toma. En vez de
cerrar el diafragma para cubrir el sujeto con menos tomas, haz más tomas a una apertura más nítida. La calculadora del
paso indica el tamaño del desenfoque por difracción en píxeles: por debajo de dos píxeles, el sensor lo resuelve; por
encima de varios, el detalle fino se pierde por la difracción, sea cual sea el apilado.

## Mantener constantes la exposición y el color {#keep-exposure-and-color-constant}

- **Exposición manual.** Fija la apertura, la velocidad de obturación y el ISO, para que todas las tomas tengan el mismo
  brillo. La corrección de **Brillo** de la alineación corrige diferencias pequeñas (una luz que parpadea, un flash que
  varía), no una cámara que cambia su exposición entre tomas.
- **Balance de blancos fijo** para los JPEG: con el balance de blancos automático, cada toma puede salir de un color
  distinto. Los archivos RAW se revelan juntos con un solo balance de blancos para toda la pila, así que no tienen este
  problema.
- **Lo mejor es RAW.** FloraStack revela las tomas RAW una vez para toda la pila a color lineal, con las mismas opciones
  para cada toma. Los JPEG de cámara funcionan, pero llevan el enfoque, la reducción de ruido y la curva de tonos de la
  cámara. Un TIFF de 16 bits de un revelador RAW también funciona, si cada toma se exportó con las mismas opciones.

## Luz {#light}

- **Constante o uniforme.** La luz continua es lo más sencillo. El flash funciona cuando cada toma recibe la misma
  potencia: dale tiempo a recargarse entre tomas, o baja su potencia para que siempre pueda.
- **Difumínala.** Una luz grande y suave reduce los reflejos especulares, que se mueven cuando cambia el enfoque y
  confunden la elección de toma de los métodos. Un difusor alrededor de un sujeto pequeño ayuda más que cualquier
  opción.
- **Cuidado con el parpadeo.** Las luces LED y fluorescentes pueden parpadear a velocidades de obturación altas; la
  corrección de brillo corrige parte, y una velocidad más lenta o una luz sin parpadeo, el resto.

## Mantener todo quieto {#keep-still}

- **Estabiliza la cámara.** Un trípode o una columna de reproducción, un disparador remoto o el autodisparador, y un
  obturador electrónico o un retardo del obturador evitan que las tomas tiemblen. La alineación corrige el
  desplazamiento, la escala y la rotación, pero no el desenfoque dentro de una toma.
- **Fotografía rápido a los sujetos vivos.** La horquilla de enfoque de una cámara a alta cadencia hace una pila en un
  segundo o dos, antes de que un insecto se mueva. La alineación señala como **movida** las tomas en las que se movió una
  parte del sujeto; reproduce la [tira de imágenes](stack-tab.md#filmstrip) para ver qué se movió, y desmárcalas o retócalas.
- **Ten en cuenta el viento** al aire libre: protege el sujeto, o espera a que amaine.

## Polvo y píxeles calientes {#dust-and-hot-pixels}

El polvo en el sensor se ve como una mancha oscura y suave en el mismo lugar de cada toma. La alineación mueve las
tomas para que coincida el sujeto, así que en la pila esas manchas ya no coinciden entre sí: una mancha se convierte en
un reguero de manchas. Los píxeles calientes (puntos brillantes, peores en exposiciones largas y cámaras calientes)
hacen lo mismo.

- **Limpia el sensor** antes de una sesión importante, y compruébalo con una toma de una superficie lisa e iluminada de
  manera uniforme con una apertura pequeña.
- **Deja que FloraStack los encuentre.** **Detectar polvo y píxeles calientes**, en **Opciones avanzadas** de la pestaña
  Apilar, busca manchas en la misma posición del sensor en todas las tomas (necesita al menos 5) y las borra antes de
  alinear. Revisa lo que encontró: `defects.export` escribe la máscara como imagen, y puedes dibujar la tuya (manchas
  negras sobre blanco, al tamaño de las tomas) e importarla con `defects.import`, o con `--dust-mask` desde la línea de
  comandos.
- **Las exposiciones más cortas** y una cámara a temperatura ambiente producen menos píxeles calientes; muchas cámaras
  también pueden mapearlos y ocultarlos («mapeo de píxeles»).

## Mantener junta cada pila {#keep-each-stack-together}

Pon las tomas de cada pila en una carpeta propia, en orden de enfoque. Los nombres de archivo de la cámara suelen seguir
el orden de captura, que es el orden de enfoque. Una carpeta que contiene varias pilas se puede separar con
[**Archivo > Importar pilas de una carpeta…**](batch-and-watch.md#several-stacks-in-one-folder), que encuentra dónde
termina una pila y empieza la siguiente.

## Opciones para empezar {#settings-to-start-from}

Los preajustes integrados (**Preajustes > Preajustes integrados**) ajustan la alineación y el apilado para tipos de
sujeto habituales:

| Preajuste | Para |
|---|---|
| Macro de insectos | Insectos y otros sujetos pequeños, a pulso o con riel |
| Foto de producto | Objetos quietos sobre un trípode con luz controlada |
| Paisaje | Escenas de cerca a lejos sobre un trípode |
| Microscopio | Pilas a través de un microscopio, moviendo la platina entre tomas |

[Exportar, preajustes y preferencias](export.md#presets) explica qué ajusta cada uno y cómo crear los tuyos.
