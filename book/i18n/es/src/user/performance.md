<!-- source: 2ffe55ab6694 -->
# GPU, memoria y caché {#gpu-memory-and-the-cache}

## La GPU {#the-gpu}

FloraStack apila en la tarjeta gráfica cuando tiene una que calcula lo mismo que la CPU, y en la CPU en caso contrario.
La primera vez que empieza a apilar, elige el mejor adaptador (mediante Vulkan, Metal o DirectX 12), compila sus
núcleos de cálculo y ejecuta una autoprueba frente a los resultados de la CPU; una tarjeta que no la supera se deja de
lado. No hay que instalar nada más que el controlador gráfico. La línea de estado, abajo a la derecha de la ventana,
dice qué dispositivo apila: `GPU:` y el nombre de la tarjeta, o `CPU`.

Los resultados de la GPU coinciden con los de la CPU dentro de tolerancias pequeñas y probadas, no bit a bit. Una GPU
que falla a mitad de una pila hace que la pila vuelva a empezar en la CPU.

**Archivo > Preferencias > Procesamiento** elige:

- **La GPU si supera su prueba; si no, la CPU** (por defecto).
- **Solo la CPU**: cuando un controlador da problemas, o para obtener resultados iguales en todos los equipos.
- **Cualquier GPU, también las emuladas por software**: los procesadores gráficos por software, como lavapipe de Mesa
  y WARP de Windows, calculan bien, pero más despacio que la CPU; para pruebas.

**Probar la GPU** vuelve a ejecutar la autoprueba, por ejemplo después de actualizar un controlador. Desde la línea de
comandos, `--device auto|cpu|gpu` hace lo mismo, y `compute.info` dice qué dispositivo se eligió y por qué apila la CPU
cuando lo hace.

La misma elección se aplica a las vistas previas de la pestaña Ajustar, que el procesador de LightCraft dibuja en la
tarjeta gráfica (una de hardware: nunca usa un procesador gráfico por software) salvo que se elija la CPU; los archivos
exportados siempre se procesan en la CPU, para que sean iguales en todos los equipos.

Cuánto más rápida es la GPU depende de la tarjeta y del método. En una RTX 3060 de portátil frente a 16 hilos de CPU,
100 tomas de 24 megapíxeles tardaron 17 s en vez de 94 s con promedio ponderado, 19 s en vez de 238 s con pirámide y
31 s en vez de 112 s con mapa de profundidad. El método wavelet no tiene versión para GPU: apila en la CPU sea cual sea
la opción.

## Memoria {#memory}

El apilado lee una toma cada vez y solo guarda los totales acumulados del método, así que una pila de cientos de tomas
no necesita más memoria que una de diez. Aun así, los totales de un lienzo grande ocupan espacio: FloraStack los guarda
en memoria hasta un presupuesto y pasa el resto al disco, tesela a tesela, más allá de él. Así, las pilas grandes nunca
se quedan sin memoria; solo van más despacio.

**Archivo > Preferencias > Memoria** fija el presupuesto. La sugerencia, una cuarta parte de la memoria instalada, deja
el resto para el sistema y tus otros programas. Súbela en un equipo dedicado a apilar; bájala si el equipo se vuelve
lento mientras se hace una pila. En la GPU, los totales están en la memoria de la tarjeta, dentro de un presupuesto
propio, y pasan a la memoria del equipo más allá de él.

El retoque guarda el resultado, su resultado retocado y hasta tres orígenes del mismo modo, en la mitad del presupuesto
(al menos 64 MiB), para que un resultado grande se pueda retocar en un equipo pequeño: pintar solo lee las teselas que
rodean el pincel.

## La caché y los archivos temporales {#the-cache-and-temporary-files}

- **Los proyectos temporales**, creados cuando sueltas fotos sobre la ventana sin poner nombre a un proyecto, están en
  la carpeta de datos de la aplicación (en Windows, dentro de `%LOCALAPPDATA%`). Tras 30 días sin usarse, o cuando entre
  todos ocupan más de 10 GiB (los usados hace más tiempo por encima de ese límite, sea cual sea su antigüedad),
  FloraStack ofrece al arrancar moverlos a la papelera; las preferencias fijan otra antigüedad y otro límite, 0 para
  ninguno. El proyecto abierto y el usado más recientemente siempre se quedan. `florastack-cli project clean-orphans`
  hace lo mismo desde la línea de comandos (`--dry-run` los enumera primero). La herramienta de línea de comandos
  guarda sus propios proyectos temporales, uno por cada ejecución de `stack`, en la carpeta temporal del sistema dentro
  de un presupuesto de disco, de 10 GiB salvo que `--temporary-budget` diga otra cosa: tras cada ejecución, los usados
  hace más tiempo por encima de él van a la papelera
  ([The command-line tool](../reference/cli.md#stack), en inglés).
- **El trabajo del apilado en el disco**, las teselas que superan el presupuesto de memoria, va a la carpeta temporal
  del sistema y se elimina cuando termina la pila. Una pila que falló deja su carpeta: FloraStack las elimina al
  arrancar, la herramienta de línea de comandos en cada ejecución, y **Limpiar**, en las preferencias, en cualquier
  momento.
- **La caché de un proyecto**, en sus carpetas `cache/` y `previews/`, guarda las tomas reveladas, las vistas previas y
  los resultados, para que nada se calcule dos veces. Al cerrar el proyecto se limpia de lo que el proyecto ya no usa.
  Las tomas adaptadas para el retoque, la parte más grande, se mantienen dentro de 4 GiB
  ([Retoque](retouching.md#what-is-kept)).

**Archivo > Preferencias > Caché** muestra cuánto ocupa cada cosa y puede mover los proyectos temporales y el trabajo
del apilado a otra carpeta: lo mejor es una unidad local rápida con espacio de sobra. En una unidad extraíble o de red,
puede que el sistema no tenga una papelera a la que mover los proyectos temporales antiguos y los elimine
definitivamente en su lugar (Windows no tiene Papelera de reciclaje ahí); las preferencias y el aviso al arrancar lo
indican cuando la carpeta de caché está en una unidad así.
