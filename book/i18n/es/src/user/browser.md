<!-- source: 8ff2be255668 -->
# En el navegador {#in-the-browser}

FloraStack también funciona en un navegador web: la misma aplicación de escritorio, compilada a WebAssembly, en una
página. No se instala nada y nada sale de tu equipo. Las tomas que le das a la página se quedan en ella, la página las
apila en tu propio procesador o tarjeta gráfica, y lo que exportas vuelve como descargas.

La versión para navegador sirve para probar FloraStack, para una pila rápida en un equipo donde no puedes instalarlo y
para los sitios que quieran ofrecerlo. Para pilas grandes, archivos RAW por cientos, proyectos que quieras conservar,
lotes y control de la cámara, usa la [aplicación de escritorio](install.md).

## Qué necesitas {#what-you-need}

- **Un navegador actual** que ejecute WebAssembly en varios hilos. Está probado en Chrome y Edge; Firefox y Safari
  tienen lo que necesita, pero aún no se han probado.
- **Un sitio que lo sirva correctamente.** La página necesita cabeceras que la hagan *cross-origin isolated* (aislada
  entre orígenes), que es lo que exige la memoria compartida entre hilos. Cuando faltan, la página lo dice en vez de
  arrancar. Puedes servir el tuyo propio, más abajo.
- **Para apilar en la GPU, WebGPU:** lo tienen Chrome y Edge, igual que Safari 26 y Firefox en Windows. Sin él,
  FloraStack apila en los hilos de la CPU y dibuja su ventana con WebGL; también apila en la CPU cuando la GPU no supera
  su autoprueba.

## Cómo se usa {#using-it}

La página abre la aplicación en la pestaña Apilar, como se abre la aplicación de escritorio.

1. **Dale tomas.** Suelta archivos de imagen o RAW sobre la página, o elige **Archivo > Añadir tomas…**, que abre el
   selector de archivos del navegador. Un navegador no puede abrir carpetas: elige los archivos mismos (Ctrl+A en el
   selector toma los archivos de una carpeta). **Archivo > Importar pilas de archivos…** también abre el selector, y
   separa los archivos elegidos en sus pilas.
2. **Alinea y apila** como en [Tu primera pila](first-stack.md): Ctrl+L alinea, Ctrl+Intro apila.
3. **Retoca** en la pestaña Retocar si la pila lo necesita ([Retoque](retouching.md)).
4. **Exporta.** En la pestaña Exportar, **Exportar…** escribe el resultado con las opciones que hay encima, y el
   navegador descarga los archivos: búscalos en tu carpeta de descargas.

La línea de estado indica dónde se hacen las pilas: `GPU: WebGPU` o `CPU`. La GPU se prueba una vez por página, al
arrancar la aplicación: hasta que termina la prueba, la línea de estado dice `CPU`, y una pila iniciada mientras tanto
la espera.

## Qué cambia {#whats-different}

- **No se conserva nada al cerrar la página.** El proyecto vive en la memoria de la página: **Archivo > Guardar** lo
  guarda ahí, para deshacer y retocar, pero cerrar o recargar la página lo pierde. Exporta lo que quieras conservar. Los
  proyectos no se pueden abrir desde tus carpetas ni guardar en ellas, y no hay proyectos recientes.
- **La memoria es limitada.** Una página puede ocupar como mucho 4 GB, el límite de la memoria de 32 bits de
  WebAssembly, y los archivos que se le dan pueden ocupar como mucho la mitad. Los archivos que no caben se rechazan con
  un mensaje que dice cuánto ocupan, igual que una pila que no cabría al apilar y una toma demasiado grande para leerla
  junto a los archivos que guarda la página (por encima de unos 97 megapíxeles en una página vacía), que se rechaza al
  añadirla. Una pila de 20 JPEG de 24 megapíxeles cabe; 100 archivos RAW, no. Por encima de un presupuesto de 512 MB, las
  pilas pasan teselas al sistema de archivos privado del navegador, que el sitio obtiene para sí y que se vacía al
  cerrar la página.
- **Sin lotes, carpetas vigiladas ni captura.** Las pestañas Lotes y Captura, que necesitan carpetas y dispositivos, no
  están.
- **El visor** dibuja en la GPU, como el de escritorio, donde el navegador dibuja la página con WebGPU o WebGL y los
  shaders del visor funcionan ahí; si no, a través de egui, con las imágenes muy grandes mostradas reducidas. La vista
  3D se dibuja igual.
- **Más lento.** WebAssembly es más lento que el código nativo de la aplicación de escritorio, y con WebGPU cada toma se
  copia al hilo que posee la GPU, lo que en pilas pequeñas cuesta más de lo que ahorra: 20 tomas de 480 x 360 se apilan
  en 0.5 a 0.7 s en los hilos de la CPU y en 0.9 a 4 s con WebGPU. Un navegador le da a una página menos memoria de la
  GPU de la que tiene la aplicación de escritorio: una pila que se queda sin ella vuelve a empezar en la CPU, lo que
  cuesta el tiempo que tardó en llegar ahí. Para apilar en la CPU, ejecuta **Elegir el dispositivo de cálculo** desde
  la paleta de comandos (Ctrl+K) con `{"device": "cpu"}`.

## Servir tu propia copia {#running-your-own}

La versión para navegador es un sitio estático sin código en el servidor. Compílala desde el código fuente con
`cargo xtask web` ([Building and packaging the browser version](../dev/web.md), en inglés), o construye la imagen de
Docker de la raíz del repositorio, que la sirve con nginx:

```sh
docker build -t florastack-web .
docker run --rm -p 8080:8080 florastack-web
```

y luego abre <http://localhost:8080/>. Sirve cualquier servidor web que envíe las cabeceras de aislamiento entre
orígenes con cada archivo:

```text
Cross-Origin-Opener-Policy: same-origin
Cross-Origin-Embedder-Policy: require-corp
```

[Las notas de alojamiento](https://github.com/gabrielsanchez/florastack/blob/main/packaging/web/README.md) (en inglés)
dan la lista completa de cabeceras, con ejemplos para nginx, Apache, Caddy, Netlify y Cloudflare Pages, y qué vigilar
detrás de un proxy o dentro de un marco. Sírvela por HTTPS: los navegadores solo dan hilos a las páginas seguras (y a
`localhost`).

## Opciones de la página {#page-options}

Las opciones van tras la dirección de la página, como en `https://example.org/florastack/?threads=4`:

| Opción | Efecto |
|---|---|
| `threads=N` | Cuántos hilos apilan (por defecto, tantos como núcleos indica el navegador) |
| `log=debug` | Un registro detallado en la consola del navegador (`info`, `debug` o `trace`; `warn` por defecto) |

## Scripts {#scripts}

La página tiene `window.florastack.dispatch(name, params)`, que ejecuta cualquier
[comando del motor](../reference/commands.md) y da una promesa de su resultado; la promesa de una tarea espera a que
termine. Un script de la página, como una prueba del navegador, puede manejar la aplicación de este modo:
`await florastack.dispatch('align.run', {})`. Los archivos que un script escribe en `/downloads/` (la `folder` de una
exportación, por ejemplo) se descargan en cuanto no hay ninguna tarea en curso.
