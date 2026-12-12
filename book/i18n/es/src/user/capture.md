<!-- source: 9eed1000f77e -->
# Captura {#capture}

En todas las plataformas, el camino principal de la pestaña Captura es una carpeta vigilada. Elige una carpeta de entrada, una carpeta de resultados distinta y un preajuste (`builtin:insect-macro`, por ejemplo), y luego **Vigilar la carpeta y apilar**. En el campo del preajuste se puede pegar la ruta de un archivo de preajuste. Las fotos que terminan de escribirse se decodifican, se alinean y se apilan en una vista previa en curso. El proyecto final, el resultado, la vista previa y el CSV se guardan cuando la captura se queda en calma. El comando de vigilancia independiente procesa una pila y termina; pon su tiempo de inactividad más largo que el intervalo entre fotos, contando la exposición y la transferencia.

Muchas cámaras actuales ofrecen horquillado de enfoque en la propia cámara. Ajusta en la cámara el rango de enfoque, el número de imágenes y el incremento, y usa su programa de disparo conectado compatible para transferir cada original a la carpeta vigilada. También se puede usar una cámara que solo horquilla a su tarjeta: copia la horquilla terminada a la carpeta, o ábrela directamente en la pestaña Apilar. La calculadora de más abajo no puede convertir una distancia física en el incremento de enfoque arbitrario de un fabricante.

En Windows, configura la aplicación de disparo conectado del fabricante de la cámara para que guarde en la carpeta vigilada: [Canon EOS Utility](https://www.usa.canon.com/support/eos-utilities), [Nikon NX Tether](https://downloadcenter.nikonimglib.com/en/products/578/NX_Tether.html), [Sony Imaging Edge Desktop Remote](https://support.d-imaging.sony.co.jp/app/imagingedge/en/instruction/4_5_remote.php) o [Fujifilm X Acquire](https://fujifilm-x.com/global/products/software/x-acquire/). La disponibilidad del disparo conectado y de la transferencia automática depende del modelo, la conexión, el firmware y la aplicación. Consulta la lista de compatibilidad del fabricante. El control de cámara integrado usa libgphoto2 en Linux y macOS; Windows usa este camino de la carpeta vigilada y tiene los mismos controles de riel por puerto serie.

## Disparo conectado en Windows, paso a paso {#tethered-capture-on-windows-step-by-step}

Las versiones para Windows no tienen control de cámara integrado: la aplicación de disparo conectado del fabricante de
la cámara hace las fotos y las guarda, y FloraStack las apila a medida que llegan. Los mismos pasos funcionan en macOS y
Linux con cualquier aplicación de disparo conectado.

1. **Crea dos carpetas vacías**, por ejemplo `C:\Capture\Bee` para las fotos y `C:\Capture\Bee-results` para lo que
   genere FloraStack. Mantén la carpeta de resultados fuera de la carpeta de las fotos.
2. **Configura la aplicación de disparo conectado** (EOS Utility, NX Tether, Imaging Edge Desktop, X Acquire u otra)
   para que guarde cada foto en `C:\Capture\Bee`, con un archivo por foto y su nombre definitivo. Sirven RAW o JPEG;
   lo mejor es RAW.
3. **Ajusta la cámara** como para cualquier pila (consulta [Fotografiar para el apilado de enfoque](shooting.md)):
   exposición manual, balance de blancos fijo, autoenfoque desactivado. Usa su horquillado de enfoque si lo tiene, o un
   riel.
4. **Empieza a vigilar.** En la pestaña **Captura** de FloraStack, elige `C:\Capture\Bee` como carpeta vigilada,
   `C:\Capture\Bee-results` como carpeta de resultados y un preajuste (**Macro de insectos**, por ejemplo), y luego
   pulsa **Vigilar la carpeta y apilar**.
5. **Dispara.** Cada foto aparece en una pila en curso en el visor poco después de llegar, y la pestaña Captura cuenta
   las tomas apiladas hasta el momento.
6. **Deja de disparar.** Cuando no ha llegado ninguna foto nueva durante el tiempo de inactividad, FloraStack vuelve a
   alinear toda la pila, la apila con la máxima calidad y guarda el proyecto, el TIFF apilado y un resumen en la
   carpeta de resultados. Abre el proyecto desde ahí para retocarlo o exportarlo de otra manera.

Si la cámara solo horquilla a su tarjeta, copia en su lugar la horquilla terminada a la carpeta vigilada, o suéltala
en la pestaña Apilar. Con un riel por puerto serie, la pestaña Captura también puede mover el riel entre fotos y
esperar a cada una ([Rieles por puerto serie](#serial-rails), más abajo).

## El vigilante independiente {#the-standalone-watcher}

Como vigilante independiente, la herramienta de línea de comandos ofrece:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Usa una carpeta de resultados nueva. Los archivos deben mantener su tamaño y su fecha de modificación durante el intervalo de asentamiento (un segundo por defecto), decodificarse correctamente y no cambiar durante la lectura. Usa un nombre de archivo definitivo por foto. Los archivos escritos a medias se reintentan; reemplazar un archivo ya ingerido detiene la ejecución. No pongas los resultados dentro de la entrada. El TIFF en curso se muestra en el visor y se publica en los eventos de la tarea con su número de tomas ingeridas. La barra superior muestra el progreso y permite cancelar.

## Control de la cámara en Linux y macOS {#camera-control-on-linux-and-macos}

La compilación por defecto no tiene control de cámara integrado. Activa la característica opcional en Linux o macOS:

```sh
cargo build -p florastack --features gphoto
cargo build -p florastack-cli --features gphoto
```

Las compilaciones para Windows deben omitir `gphoto`; activarla ahí da un error de compilación explícito. El módulo FFI opcional queda excluido de Windows y de las compilaciones por defecto. No hay enlace estático, ni crate de Rust con licencia LGPL, ni dependencia en tiempo de compilación de las cabeceras de libgphoto2. Instala una biblioteca compartida de libgphoto2 actual con el gestor de paquetes del sistema (`sudo apt install libgphoto2-6` en Debian/Ubuntu, `brew install libgphoto2` en macOS). Cierra los importadores de fotos y las aplicaciones de disparo conectado que compitan por la cámara, conecta exactamente una cámara compatible y luego pulsa **Conectar la cámara**. La detección también está disponible mediante `capture.camera` con `action=discover`; las conexiones ambiguas se rechazan.

La biblioteca tiene licencia LGPL-2.1. FloraStack carga `libgphoto2.so.6` en Linux o `libgphoto2.6.dylib` en macOS en tiempo de ejecución: en macOS, primero la copia de dentro del paquete de la aplicación y luego las rutas absolutas habituales de Homebrew. Los paquetes publicados ([packaging guide](../dev/packaging.md#camera-control-and-libgphoto2), en inglés) la llevan en la aplicación de macOS y en el Flatpak, como bibliotecas compartidas independientes compiladas a partir de fuentes fijadas que cada versión adjunta; los .deb y .rpm dependen del paquete de la distribución, y el tarball, el AppImage y los archivos de la herramienta de línea de comandos usan la que esté instalada. Los paquetes para Windows nunca la incluyen. Para usar otra compilación compatible, define `FLORASTACK_GPHOTO_LIBRARY` con la ruta **absoluta** de su biblioteca compartida antes de iniciar la aplicación (y `CAMLIBS` e `IOLIBS` con las carpetas de sus controladores, si no están donde se compiló para buscarlos). Sus controladores, el acceso USB y las bibliotecas que la acompañan siguen siendo responsabilidad de la biblioteca instalada. Las bibliotecas, los símbolos o los permisos que faltan y las operaciones no compatibles producen errores. [API pública](https://gphoto.sourceforge.io/doc/api/) y [cámaras compatibles y controles de enfoque](https://gphoto.sourceforge.io/doc/remote/) (en inglés).

**Actualizar la vista en directo** obtiene una imagen fija de la vista en directo; vuelve a actualizar después de enfocar. Con un `manualfocusdrive` compatible, mueve el enfoque por pulsos unitarios cerca/lejos y marca los dos extremos desde esa vista. Desactiva el autoenfoque continuo, evita el autoenfoque al pulsar el disparador y no toques el anillo de enfoque ni cambies los ajustes de enfoque de la cámara. Las marcas cuentan órdenes relativas al motor dentro de la conexión; no son posiciones medidas del objetivo y no pueden corregir la holgura, el deslizamiento ni un movimiento óptico irregular. Las reconexiones, los errores de enfoque y **Restablecer las marcas del objetivo** invalidan ambas marcas. Restablécelas después de cualquier movimiento dudoso. Las capacidades de cámara o de controlador no compatibles producen un error en vez de fingir que un movimiento salió bien.

Elige **Horquillar entre las marcas del objetivo** y **Captura con el control de cámara integrado**. El número de fotos incluye los dos extremos: 21 fotos son 20 intervalos. Las posiciones son pulsos enteros del motor repartidos por el tramo marcado; debe haber al menos un pulso por intervalo. La secuencia vuelve a la marca cercana y luego avanza hacia la lejana. Prueba el rango y el solapamiento con el objetivo real antes de una horquilla larga.

Las descargas conservan su formato codificado original y aparecen con nombres únicos `capture-00000-<random>.<extension>` solo después de que el archivo temporal `.part` se ha volcado y publicado sin reemplazar un archivo existente. El vigilante trata estos archivos exactamente igual que las fotos de disparo conectado. La captura gestionada indica su final de forma explícita, así que el tiempo de inactividad durante las exposiciones largas no puede terminarla. La cancelación detiene las operaciones futuras, espera a que vuelva una llamada bloqueante a la cámara en curso y conserva cualquier original terminado; no puede interrumpir todas las transacciones USB ni todas las exposiciones de cualquier cámara. Una secuencia fallida conserva los originales pero no publica una pila final parcial. Los originales son efectos externos incrementales y no son ediciones del proyecto que se puedan deshacer.

## Rieles por puerto serie {#serial-rails}

Ajusta el dispositivo serie (`COM3`, `/dev/ttyACM0`, etc.), la velocidad en baudios, el dialecto del firmware, la calibración y el límite de recorrido seguro. La línea se configura como 8N1 sin control de flujo. Establece un cero físico seguro **antes de conectar**. El límite de recorrido es el desplazamiento absoluto permitido en cualquier sentido desde ese cero, no un retorno automático al origen ni un final de carrera físico. No hay retorno automático al origen; usa el procedimiento propio del controlador y sus límites físicos. Se rechaza el movimiento fuera del recorrido configurado. El comando `capture.rail` con `action=ports` enumera los puertos disponibles.

Los dialectos compatibles se eligen explícitamente, sin detección de protocolo:

| Adaptador | Inicialización | Movimiento relativo y finalización | Obturador | Parada |
|---|---|---|---|---|
| G-code de Marlin, eje X | `G21` y luego `G91`, cada uno con `ok` | `G1 X<mm> F<mm/min>`, luego `M400`; cada uno debe responder `ok` | Foto externa por disparo conectado | Parada de emergencia `M112`; reinicia el controlador antes de reconectar |
| Protocolo de líneas para Arduino casero de FloraStack | `HELLO` → `DONE` | `MOVE <signed integer steps>` → `DONE` **después del movimiento físico** | `SHUTTER` → `DONE` tras el ciclo de exposición o disparo del controlador | `STOP`, procesado de inmediato incluso durante el movimiento |
| Zaber ASCII | Esbozo no disponible; la conexión se rechaza | Protocolo público reservado para una futura validación con hardware | — | — |

El contrato del Arduino casero es una interfaz de firmware que hay que implementar en un Arduino, no una afirmación de que todos los rieles con Arduino ya la usen. Las órdenes y las respuestas son ASCII terminado en salto de línea, con 256 bytes de respuesta como máximo por línea. `MOVE` usa los micrómetros calibrados por paso del controlador y redondea al paso entero más cercano; se rechaza una petición distinta de cero menor que un paso representable. Mantén el paso pedido como un múltiplo entero de la calibración para evitar errores de redondeo. El firmware debe informar de un fallo con `ERROR <reason>` y nunca debe confirmar la finalización solo porque el movimiento se haya puesto en cola. `STOP` no requiere confirmación y debe detener el movimiento sin esperar a los movimientos en cola; las respuestas que haya se descartan al reconectar. El transporte serie comprueba la cancelación como mucho cada 100 ms mientras lee, con un plazo global por operación; los tiempos agotados, las respuestas mal formadas y la desconexión invalidan la posición del riel y envían una parada en la medida de lo posible. Tras una parada hay que reconectar en un cero conocido. Las líneas de ocupado o de eco que acepta Marlin no cuentan como finalización. Referencias: [Marlin M400](https://marlinfw.org/docs/gcode/M400.html), [M112](https://marlinfw.org/docs/gcode/M112.html) y [el manual público de ASCII de Zaber](https://www.zaber.com/protocol-manual?protocol=ascii). Los protocolos comerciales propietarios no se obtienen por ingeniería inversa.

Para una secuencia de riel gestionada, usa una carpeta de entrada vacía y elige el número de fotos, el paso del riel con signo, el tiempo de espera y el origen del disparo. La primera foto se hace en la posición actual del riel; hay `photos-1` movimientos. El controlador debe terminar cada movimiento antes de que empiece la espera. Elige:

- **Captura con el control de cámara integrado** en las versiones compatibles para Linux y macOS, para disparar y descargar automáticamente.
- **Obturador desde el controlador y archivo por conexión** para la salida de obturador del controlador casero, con una aplicación de disparo conectado del fabricante de la cámara que transfiere la foto. Ajusta el tiempo límite de la toma para que incluya la exposición completa, la transferencia y el procesado de la vista previa.
- **Esperar una foto externa en cada posición**, también en Windows, para disparar cada foto desde la cámara o la aplicación de disparo conectado. Espera a que el riel termine de moverse y de asentarse antes de disparar. Este flujo requiere una foto por posición; no uses a la vez una captura repetitiva independiente ni una ráfaga. El siguiente movimiento espera hasta que el nuevo archivo se ha decodificado, alineado y mostrado en la vista previa.

**Detener la captura** envía la cancelación de la tarea incluso mientras los dispositivos están ocupados; detiene los disparos y los movimientos siguientes y envía una parada del riel en la medida de lo posible. La parada de emergencia física del controlador sigue siendo la parada inmediata para un dispositivo que no responde. Una parada de `capture.rail` en cola no puede adelantarse a una tarea de dispositivo activa; usa `job.cancel` para esa tarea. El apilado y las tareas pesadas normales pueden ejecutarse junto a la cola de dispositivos. Se ejecuta una sola operación de dispositivo a la vez.

## Calculadora del paso físico {#physical-step-calculator}

La calculadora usa el término de difracción (óptica ondulatoria) de [la ecuación de profundidad de campo de Nikon MicroscopyU](https://www.microscopyu.com/microscopy-basics/depth-of-field-and-depth-of-focus) (en inglés). Omite deliberadamente el término geométrico del detector o del círculo de confusión:

```text
λ = 0.55 µm (green light), refractive index n = 1 (air)
m = image size / object size
N = marked f-number at infinity, pupil magnification assumed 1
N_eff = N (1 + m)
NA ≈ m / (2 N_eff)                 [paraxial object-space numerical aperture]
diffraction depth = λ / NA² = 4 λ (N_eff / m)²  [µm, object space]
recommended step = diffraction depth / 2       [50% overlap]
sensor Airy diameter = 2.44 λ N_eff / pixel_pitch [pixels]
```

A 1:1, con f/4 marcado y píxeles de 4 µm: f/8 efectivo, profundidad de difracción de 140.8 µm, paso recomendado de **70.4 µm** y diámetro de Airy de 2.684 píxeles. A 5:1, con f/2.8 marcado y píxeles de 4 µm: f/16.8 efectivo, profundidad de 24.83712 µm y paso de **12.41856 µm**. Cambiar el tamaño de píxel cambia el informe de muestreo, no el paso de la óptica ondulatoria. Un diámetro de Airy por debajo de dos píxeles indica submuestreo; una difracción de varios píxeles limita el detalle fino. Cerrar el diafragma aumenta el solapamiento axial pero reduce la resolución lateral.

Es un modelo paraxial, con pupila unitaria y en aire, con un solapamiento fijo conservador, no una garantía para cualquier objetivo, longitud de onda, apertura, objetivo de microscopio de NA alta o sujeto con oclusiones. Un aumento de pupila distinto de uno, la inmersión, las aberraciones, la respiración del enfoque y el movimiento físico alteran el resultado. Valida con una pila de prueba y reduce el paso si hace falta. El resultado es el desplazamiento del riel a lo largo del eje óptico, nunca pulsos del motor del objetivo ni el incremento de horquillado arbitrario de una cámara. Usa una apertura marcada, no un número f efectivo ya compensado.

## Comandos del motor y verificación {#engine-commands-and-verification}

`capture.info` lee el estado de conexión guardado; `capture.calculate` es una consulta pura. `capture.camera`, `capture.rail` y `capture.run` son tareas de la cola de dispositivos con esquemas JSON tipados y validación. No modifican el proyecto actual; la ingesta gestionada tiene un proyecto propio, igual que `watch.run`. Un ejemplo de petición de riel gestionada:

```json
{"watch":{"input":"C:/Capture","output":"C:/Results","preset":"builtin:insect-macro"},"frames":20,"mode":"rail","trigger":"external","stepMicrometers":50,"settleMs":300,"frameTimeoutMs":120000}
```

Las compilaciones y pruebas por defecto se ejecutan en Windows, Linux y macOS; en Linux y macOS además se pasa el linter a todos los objetivos y se prueban los crates de captura y del motor con `--features gphoto`. Las pruebas con cámara y riel simulados usan el envío de comandos en JSON, archivos TIFF reales en una carpeta vigilada, una vista previa en directo antes de terminar de disparar y una pila final, además de exposiciones largas, cancelación, desconexión, confirmaciones de tomas externas y marcas del objetivo. Las pruebas del analizador serie y de la referencia óptica no necesitan hardware. La compatibilidad física con cámaras y rieles sigue requiriendo probar el dispositivo y el firmware reales.
