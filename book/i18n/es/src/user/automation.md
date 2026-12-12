<!-- source: 3bdf8077d354 -->
# Automatización {#automation}

Todo el procesado y todas las ediciones del proyecto usan el registro de comandos del motor. `florastack-cli commands`
muestra los nombres de sus comandos, su ayuda, sus ejemplos y los esquemas de sus entradas y resultados. Los mismos
comandos funcionan en MCP, en el canal de control y en Python. Los nombres, los parámetros, la ayuda y los mensajes de
los comandos están en inglés.

## MCP por stdio {#mcp-over-stdio}

Compila con `cargo build -p florastack-cli --release`. Configura un cliente MCP para que ejecute:

```json
{"mcpServers":{"florastack":{"command":"/absolute/path/to/florastack-cli","args":["mcp"]}}}
```

En Windows, el ejecutable lleva la extensión `.exe`. El servidor usa el [SDK oficial de MCP para Rust](https://github.com/modelcontextprotocol/rust-sdk).
Su stdout solo contiene mensajes MCP. Cada comando del registro es una herramienta con su nombre original, su esquema
de parámetros, su esquema de resultado y su ayuda. Por ejemplo, llama a `project.new` con `{}`, a `project.addFrames`
con `{"paths":["/photos"]}`, a `align.run` con `{}` y luego a `stack.pyramid` con `{}`. Las llamadas a herramientas
esperan a que terminen las tareas y devuelven su resultado final como contenido estructurado y como texto JSON. Los
errores del motor son resultados de herramienta con `isError: true`, con códigos de error estables. Una cancelación
de MCP pide a la tarea del motor que se detenga en su siguiente punto de control. El progreso de las tareas se envía
cuando el cliente proporciona un token de progreso.

`florastack://project` es un recurso JSON con el proyecto actual, su ruta, si tiene cambios sin guardar y sus tareas.
Los resultados con vistas previas en caché añaden `florastack://outputs/<id>/thumbnail`, que contiene un JPEG en
base64. Los URI solo se resuelven dentro del proyecto actual; no se pueden leer archivos arbitrarios como recursos.
Vuelve a leer el recurso del proyecto después de un comando para actualizarlo.

Por defecto, MCP tiene su propio motor aislado y sin interfaz. `--device cpu` antes de `mcp` elige el procesado en la
CPU. Los proyectos sin nombre se guardan en la carpeta de proyectos temporales de la herramienta de línea de comandos;
guarda uno con `project.saveAs` para conservarlo en otro lugar.

## Niveles de acceso {#access-levels}

Un servidor MCP y un canal de control dan a sus clientes uno de tres niveles de acceso, según lo que cada comando
declara que puede cambiar (la columna *Changes* de la [referencia de comandos](../reference/commands.md), en inglés):

| Nivel | Los clientes pueden ejecutar |
|---|---|
| `read` | Solo consultas: no cambia nada, ni en el proyecto ni fuera de él. |
| `project` | También los comandos que cambian el proyecto abierto o la sesión (añadir tomas, alinear, apilar, retocar, guardar), y que escriben en la propia carpeta del proyecto. |
| `full` | Todos los comandos, también los que escriben archivos fuera de la carpeta del proyecto: exportaciones, preajustes, proyectos nuevos, la carpeta vigilada, la papelera. Es el nivel por defecto. |

`florastack-cli mcp --access project` y `florastack --control --control-access project` fijan el nivel. A un cliente
solo se le ofrecen las herramientas de su nivel (`commands.list` deja fuera las demás), y un comando que lo supera se
rechaza con el código de error `forbidden` antes de ejecutarse. De las peticiones propias de la aplicación de
escritorio, `ui.screenshot` necesita `full`, y `ui.close` con `discardChanges` necesita `project`. Un servidor MCP
conectado a una aplicación de escritorio está sujeto a ambos niveles, el suyo y el de la aplicación.

Los niveles tratan de lo que cambia, no de lo que se lee: en cualquier nivel, un cliente puede leer el estado del
proyecto y hacer que se lean los archivos que nombra (`project.findStacks`, `preset.read`), y en `project` puede abrir
cualquier carpeta de proyecto y añadir cualquier archivo de imagen como toma. El nivel lo elige el anfitrión al
arrancar; un cliente no puede subirlo.

## Control del escritorio y conexión {#desktop-control-and-bridging}

Genera un archivo de token con Python (o con un generador aleatorio criptográfico equivalente):

```sh
python -c "import os,secrets; f=open(os.open('control-token',os.O_WRONLY|os.O_CREAT|os.O_EXCL,0o600),'w'); f.write(secrets.token_hex(32)); f.close()"
florastack --control --control-token-file control-token
```

Mantén ese archivo en privado. En Windows, usa una carpeta o una ACL privadas del usuario. La aplicación escribe
`control: 127.0.0.1:PORT` en stderr, sin el token. `--control-port PORT` elige un puerto fijo; cero elige un puerto
disponible. La aplicación empaquetada para Windows es un programa gráfico sin consola, así que en una terminal esa línea
solo se ve cuando stderr está redirigido (`florastack.exe --control ... 2> control.txt`, o una tubería, como la que lee
`scripts/readme_screenshots.py`); o fija el puerto con `--control-port`. El control está desactivado salvo que se pase
`--control`. Siempre escucha en la interfaz de bucle local IPv4; los clientes solo aceptan direcciones de bucle local
numéricas. No hay servidor HTTP. Cada petición requiere autenticación, antes de llegar al hilo de la interfaz. El token
da las mismas capacidades sobre archivos locales, proyectos y dispositivos que los comandos del motor, dentro del nivel
de acceso con el que se inició la aplicación (`--control-access`, arriba).

Para conectar MCP a esa aplicación, ejecuta:

```sh
florastack-cli mcp --connect 127.0.0.1:PORT --token-file control-token
```

Las herramientas, los recursos y las tareas usan entonces el motor y el historial de deshacer de la aplicación. La
aplicación sigue respondiendo durante las tareas.

El protocolo de control es una línea JSON en UTF-8 y una respuesta por conexión TCP, terminadas en LF. Por ejemplo:

```json
{"id":1,"token":"<file contents>","method":"command.dispatch","params":{"command":"project.info","params":{}}}
```

La respuesta es `{"id":1,"result":...}` o `{"id":1,"error":{"code":"...","message":"..."}}`. `command.dispatch`
devuelve `{"result":...}` enseguida o `{"job":ID}` para una tarea. Consulta `job.get` con `{"job":ID}`; lee su
`state`, `progress`, `result` y `error`. Cancela con `command.dispatch` y el comando `job.cancel`.

| Método | Parámetros / resultado |
|---|---|
| `commands.list` | `{}` → definiciones del registro |
| `command.dispatch` | `{"command":"align.run","params":{}}` → resultado o tarea |
| `job.get` | `{"job":ID}` → estado actual de la tarea |
| `resources.list` / `resources.read` | `{}` / `{"uri":"florastack://project"}` → recursos y contenidos con la forma de MCP |
| `ui.state` | `{}` → pestaña, zoom, si el visor está listo, número de tomas y de resultados |
| `ui.setView` | `tab` opcional (`stack`, `retouch`, `adjust`, `export`, `batch`, `capture`), ID de `frame` o de `output`, y `zoom` |
| `ui.screenshot` | `{"path":"/absolute/path/ui.png","overwrite":false}` → ruta, ancho y alto, una vez completo el PNG |
| `ui.close` | `{"discardChanges":false}`; los proyectos con cambios sin guardar requieren guardarlos o descartarlos explícitamente |

Las peticiones y las respuestas están limitadas a 24 MiB, y las miniaturas a 4 MiB. Una conexión tiene un plazo de 30
segundos, con como mucho 16 clientes conectados o peticiones en cola. Los comandos largos devuelven ID de tarea para no
agotar el plazo. No hay reintentos automáticos de las modificaciones. Trata un tiempo agotado del transporte durante
una modificación como un resultado incierto, y revisa el estado del proyecto o de la tarea antes de decidir si
reintentar.

## Capturas de pantalla sin ventana {#offscreen-screenshots}

`florastack --headless --control --control-token-file control-token` ejecuta la misma interfaz sobre una textura de wgpu
sin abrir ninguna ventana ni necesitar un servidor gráfico. `--width 1200 --height 720` fija sus dimensiones (hasta
4096 por lado). Hace falta un adaptador de hardware o de software; funcionan WARP de Windows y lavapipe de Mesa.
`ui.screenshot` usa esa textura dibujada, incluido el visor de imágenes en GPU. En una aplicación con ventana, captura
la ventana dibujada. Espera a `ui.state.ready` después de elegir una imagen antes de pedir su captura. La interfaz sin
ventana está en inglés salvo que `--language` indique la etiqueta de otro idioma (`--language es`).
`--temporary-projects FOLDER` separa los proyectos sin nombre de la carpeta de datos habitual del escritorio; el script
de capturas lo usa.

Las capturas de pantalla del README y de esta guía las hace un script a través del canal de control, que carga, alinea
y apila las tomas y captura cada pestaña:

```sh
cargo build -p florastack
python scripts/readme_screenshots.py --frames photos/*.JPG --name Bee
# Without --frames: an original synthetic flower, generated with NumPy
python scripts/readme_screenshots.py
```

El proyecto y el token están en una carpeta temporal; solo se escriben las capturas, en `book/src/images/`, como
archivos WebP (mediante Pillow) o PNG con `--format png`. [Writing the documentation](../dev/docs.md) (en inglés) dice
cuándo volver a hacerlas.

## Flujos de investigación con Python {#python-research-pipelines}

El crate independiente `python/florastack` usa [PyO3](https://pyo3.rs/) y [maturin](https://www.maturin.rs/). Para
compilar desde el código fuente, instala Python 3.9+ con su biblioteca de desarrollo y la cadena de herramientas de
Rust fijada, y luego:

```sh
python -m venv .venv
# Activate .venv (on Windows: .venv\Scripts\activate; on Unix: source .venv/bin/activate)
python -m pip install 'maturin>=1.12,<2' numpy pytest
python -m maturin develop --manifest-path python/florastack/Cargo.toml --locked
python -m pytest python/florastack/tests
```

```python
import florastack

with florastack.Project() as project:
    project.load_frames(["near.tif", "middle.tif", "far.tif"])
    project.align(rotation=False)
    image = project.stack("pyramid")  # also "average", "depth-map" or "wavelet"
    print(image.shape, image.dtype)   # (height, width, channels), float32
    settings = project.run("stack.get")
# image remains valid here and can be passed to NumPy/SciPy routines.
```

Los arrays son dueños de sus datos, son contiguos en orden C y conservan la precisión completa, la codificación lineal y
los primarios del resultado (RGB, o RGBA en un encuadre amplio con píxeles sin cubrir). No se aplica ninguna curva de
visualización, cuantización ni conversión de color. `project.output(ID)` lee un resultado apilado existente. El dibujo
del retoque y de las anotaciones usa los comandos de exportación. El procesado se hace por defecto en la CPU;
`project.run("compute.set", {"device":"gpu"})` pide explícitamente usar la GPU. El trabajo nativo libera el GIL, y
Ctrl+C cancela una tarea en curso. Los fallos del motor lanzan `RuntimeError`; el JSON mal formado y los argumentos de
Python no válidos lanzan excepciones de Python. Usa `with` o `close()` para liberar los bloqueos del proyecto.
`load_frames` devuelve los ID `added` del registro y los archivos `skipped` con sus motivos; revisa `skipped` para ver
las entradas ilegibles o duplicadas.

`cargo xtask python` compila y prueba en `target/python-tests`, y forma parte de `cargo xtask ci` y de la CI en las
tres plataformas. `PYO3_PYTHON` elige un intérprete concreto para las compilaciones de Rust y para crear el entorno de
pruebas. Las versiones publicadas llevan un wheel por plataforma ([Instalar FloraStack](install.md#python)), y
`cargo xtask dist --formats wheel` genera uno.
