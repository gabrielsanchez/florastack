<!-- source: 7332d71425e2 -->
# Integración con editores de fotos {#photo-editor-integrations}

El plugin de Lightroom Classic y el script de darktable procesan las fotos seleccionadas con sus ediciones, apilan los
TIFF procesados con la herramienta de línea de comandos e importan un resultado junto a los originales. Otros editores
pueden pasar archivos a la aplicación de escritorio o usar la receta de línea de comandos de más abajo. Un preajuste
guardado controla los parámetros de alineación y de apilado; el selector de método de la integración elige pirámide,
mapa de profundidad, promedio ponderado o wavelet.

Los menús y botones de Lightroom Classic, darktable y LightCraft se nombran aquí como en sus versiones en inglés.

## Compilar e instalar {#build-and-install}

Compila los dos ejecutables y prepara las integraciones desde la raíz del repositorio:

```sh
cargo build -p florastack -p florastack-cli --release
python scripts/package_integrations.py
```

El script de empaquetado necesita Python 3.11+ (solo la biblioteca estándar) y lee la identidad del producto de
`branding.toml`. Crea `target/integrations/` con `FloraStack.lrplugin/`, `darktable/` y la entrada de escritorio.
`--out FOLDER` elige otro destino. Copia los paquetes generados a un lugar permanente antes de activarlos; las carpetas
de código fuente por sí solas no tienen la identidad generada ni los módulos compartidos del puente. Las rutas de más
abajo usan los nombres actuales de `branding.toml`.

### Lightroom Classic (Windows y macOS) {#lightroom-classic-windows-and-macos}

Sigue las [instrucciones de instalación del plugin](https://github.com/gabrielsanchez/florastack/blob/main/packaging/lightroom/README.md)
(en inglés). En el cuadro de diálogo Export elige **Export To > FloraStack**, escribe la ruta absoluta de
`florastack-cli.exe` en Windows o de `florastack-cli` en macOS, y elige un preajuste y un método. Las aplicaciones con
interfaz gráfica pueden tener un `PATH` distinto del de tu terminal, así que usa una ruta absoluta al ejecutable. Los
preajustes aceptan `builtin:insect-macro`, `builtin:product-shot`, `builtin:landscape`, `builtin:microscope` o una ruta
absoluta a un archivo TOML. Guarda estos campos como un preajuste de exportación de Lightroom para reutilizarlos.

Selecciona al menos dos fotos fijas en orden de enfoque. La exportación siempre usa TIFF sRGB a tamaño completo, de 16
bits y con compresión ZIP, incluye los metadatos incrustados y desactiva el enfoque de salida y las marcas de agua. El
plugin espera a cada versión procesada antes de apilar. El TIFF terminado se añade al catálogo y se apila bajo el primer
original. Se permiten fotos de varias carpetas; el primer original determina la carpeta del resultado y el origen de
los metadatos. Lightroom en la nube no admite estos plugins de Lua.

El servicio usa el [ciclo de vida de los proveedores de exportación](https://developer.adobe.com/lightroom-classic/)
documentado por Adobe. Requiere el SDK 6 o posterior; la compatibilidad real con la aplicación sigue necesitando las
comprobaciones manuales de más abajo. Los filtros de exportación adicionales de terceros pueden cambiar los píxeles
procesados y los metadatos; desactívalos para obtener una pila reproducible.

### darktable (compilaciones de escritorio con Lua) {#darktable-lua-enabled-desktop-builds}

Copia el contenido de la carpeta generada `target/integrations/darktable/` en la carpeta `lua/` dentro de la carpeta de
configuración de darktable. La estructura resultante es:

```text
lua/
  florastack.lua
  florastack/
    Branding.lua
    Bridge.lua
```

La carpeta de configuración suele ser `~/.config/darktable` en Linux, `~/.config/darktable` en macOS o
`%LOCALAPPDATA%\darktable` en Windows; inicia darktable con `darktable -d lua` para diagnosticar la carga, y usa la
carpeta de configuración que indique tu instalación si es distinta. Añade esta línea a `luarc` en esa carpeta de
configuración y reinicia darktable:

```lua
require "florastack"
```

En **Preferences > Lua options**, indica el ejecutable de la herramienta de línea de comandos, el preajuste y el método.
En el panel de exportación elige **Stack with FloraStack** como destino de almacenamiento, **TIFF** como formato, un
perfil de salida coherente (sRGB es una opción portable), e incluye EXIF, IPTC y XMP en las opciones de metadatos.
Selecciona al menos dos tomas y exporta. El script fuerza una salida de 16 bits y dimensiones sin límite antes de
procesar. Solo se ofrece TIFF. Ordena las rutas originales lexicográficamente, luego por ID de imagen para deshacer
empates, y numera los TIFF preparados en ese orden, sea cual sea el orden en que terminen las exportaciones. Usa nombres
de archivo con ceros a la izquierda que sigan el orden de enfoque, y una edición y un perfil coherentes en toda la
selección. Importa el resultado obtenido y lo agrupa con el primer original. Si algo falla, informa de un error en
darktable y deja los diagnósticos.

Es un script original que usa la [API de almacenamiento](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.register_storage/),
los [parámetros de TIFF](https://docs.darktable.org/lua/stable/lua.api.manual/types/dt_imageio_module_format_data_tiff/)
y la [importación a la base de datos](https://docs.darktable.org/lua/stable/lua.api.manual/darktable/darktable.database/)
documentados. No se usó ninguna implementación de darktable ni código de scripts de Lua existentes. Las compilaciones
aisladas deben poder ejecutar la herramienta de línea de comandos y leer y escribir las carpetas de las fotos
seleccionadas.

## Archivos, metadatos y fallos {#files-metadata-and-failures}

Para un original llamado `near.raw`, el resultado es `near-stacked.tif`, junto a él. Una nueva ejecución elige
`near-stacked-2.tif`, y así sucesivamente. Los resultados, los archivos complementarios y las carpetas de entrada
existentes se conservan. La carpeta hermana `near-stacked-inputs/` contiene los TIFF procesados numerados, `cli.log`
(stderr) y `result.json` (stdout, incluida la ruta del proyecto guardado por la herramienta de línea de comandos). Solo
se pasan a la herramienta de línea de comandos los TIFF preparados en esa ejecución, así que los resultados existentes
y las fotos ajenas no pueden convertirse en tomas de entrada adicionales. Un fallo de la herramienta de línea de
comandos, una exportación incompleta o la falta del resultado impiden la importación; un fallo de importación deja el
TIFF terminado disponible para importarlo a mano. Los originales nunca se modifican.

El motor copia el EXIF, IPTC y XMP incrustados de la primera entrada y añade los metadatos del programa y del número de
tomas. Los campos que solo están en el catálogo debe incluirlos primero la exportación TIFF del editor. La herramienta
de línea de comandos escribe un TIFF de 16 bits con su perfil de salida por defecto y un archivo complementario de
reproducibilidad `.tif.json`. Su comando `stack` usa las opciones de procesado del preajuste elegido; su profundidad
de salida explícita y su especificación de exportación TIFF por defecto prevalecen sobre el grupo `[output]` del
preajuste.

Conserva la carpeta `-inputs/` mientras necesites volver a abrir el proyecto guardado o ejecutar
`florastack-cli reproduce`: esos registros hacen referencia a las tomas procesadas. Cuando ya solo necesites el TIFF
terminado, puedes quitar tú mismo su carpeta de entradas. Las ejecuciones fallidas o canceladas pueden dejar una
carpeta de entradas parcial. No quites las entradas mientras se ejecuta la herramienta de línea de comandos. Lightroom
libera sus propias versiones temporales tras la exportación; darktable gestiona sus exportaciones temporales aparte de
las copias que conservamos nosotros. En Windows, el script de darktable también conserva `stack.cmd` en esa carpeta,
para sortear la [restricción documentada sobre varios argumentos entre comillas](https://docs.darktable.org/lua/stable/lua.scripts.api.manual/dtutils.system/windows_command/)
de su API de procesos sin una biblioteca de Lua adicional.

Los editores siguen respondiendo mientras sus API de procesos documentadas esperan a la herramienta de línea de
comandos. Sus botones de cancelar no pueden terminar un proceso hijo que ya se está ejecutando: espera a que termine.
Lightroom comprueba la cancelación antes de llamar a la herramienta de línea de comandos y otra vez antes de importar;
darktable rechaza los conjuntos de exportación incompletos. Usa la aplicación independiente cuando necesites cancelar
de forma interactiva durante el apilado.

Todos los argumentos del intérprete de órdenes van entre comillas. Las rutas POSIX pueden incluir espacios, comillas,
signos de dólar y signos de puntuación del intérprete. En Windows se rechazan los argumentos que contienen `%`, `!`,
`"` o `^`, porque `cmd.exe` puede reinterpretarlos; usa otra ruta o la herramienta de línea de comandos directamente.
Los NUL y los saltos de línea se rechazan en todas las plataformas.

## digiKam y «Abrir con» en general {#digikam-and-generic-open-with}

En Linux, pon el ejecutable de escritorio en el `PATH` e instala la entrada generada:

```sh
mkdir -p ~/.local/share/applications
cp target/integrations/io.github.gabrielsanchez.FloraStack.desktop ~/.local/share/applications/
update-desktop-database ~/.local/share/applications
```

Selecciona varios archivos en digiKam o en un gestor de archivos y usa **Abrir con > Open with FloraStack**. La entrada
usa `%F`, que pasa todos los archivos locales a un mismo proceso de escritorio. La aplicación los carga en un solo
proyecto temporal; alinea, apila y exporta en la aplicación. En Windows y macOS, elige el ejecutable o la aplicación de
escritorio con la acción «Abrir con» del editor, o pasa los archivos seleccionados en su línea de comandos. La
disponibilidad y el comportamiento con selecciones múltiples dependen del editor. «Abrir con» pasa los archivos
existentes; para incluir los ajustes del editor que aún no se han aplicado al archivo, exporta antes copias en TIFF.

Para apilar sin intervención, exporta una selección a una carpeta nueva de TIFF de 16 bits a tamaño completo, con un
mismo perfil ICC y los metadatos incrustados. Usa nombres de archivo en orden de enfoque. Pon el resultado fuera de esa
carpeta para que las entradas futuras no sean ambiguas:

```sh
florastack-cli stack "/photos/bee-rendered" --preset builtin:insect-macro --method pyramid --depth 16 --out "/photos/bee-stacked.tif"
```

O pasa archivos concretos en orden de enfoque:

```sh
florastack-cli stack "/photos/near.tif" "/photos/far.tif" --preset "/presets/macro.toml" --method depthmap --depth 16 --out "/photos/stack.tif"
```

Comprueba que el código de salida es 0 y que existe el resultado antes de volver a importarlo en el editor. Los
resultados existentes se rechazan. En PowerShell, invoca un ejecutable por su ruta absoluta con
`& 'C:\Program Files\FloraStack\florastack-cli.exe' stack ...`. La entrada de escritorio abre un proyecto para trabajar
de forma interactiva; estas recetas producen el TIFF terminado.

## LightCraft {#lightcraft}

LightCraft documenta **Settings > General > External Editing** y **Photo > Edit In > Edit in Other Editor** en sus
[notas de la versión](https://github.com/storytold/lightcraft/blob/main/docs/whats-new.md). Elige ahí TIFF de 16 bits
para pasar copias reveladas sueltas a otro editor. Ese flujo foto a foto no permite pasar una selección de varias tomas
ni importar automáticamente un resultado de pila con otro nombre. Para una pila de enfoque completa, exporta la
selección como TIFF numerados y usa «Abrir con» o la receta de línea de comandos de arriba, y luego importa el
resultado en LightCraft.

Para la automatización, LightCraft ofrece un [servidor MCP](https://github.com/storytold/lightcraft/blob/main/docs/mcp.md).
Inicia `lightcraft-cli mcp /photos/shoot` para una sesión sin interfaz, o inicia la aplicación de escritorio con
`lightcraft --control 7980` y conéctala con `lightcraft-cli mcp --connect 127.0.0.1:7980`. Consulta la ayuda de la
versión instalada para las opciones del canal de control. Usa un solo propietario de la biblioteca a la vez; conecta la
aplicación abierta cuando ya es la propietaria de la biblioteca.

Un cliente MCP que pueda ejecutar procesos locales puede coordinar el viaje de ida y vuelta:

1. Usa `query_photos` de LightCraft para identificar las tomas, ordena sus ID por enfoque y exporta cada una con
   `export`, por ejemplo
   `{"id": 42, "path": "/photos/bee-rendered/000001.tif", "format": "tiff", "bitDepth": 16, "colorSpace": "srgb"}`.
   Exporta cada toma a tamaño completo en una carpeta nueva y espera a cada resultado.
2. Ejecuta la receta de la herramienta de línea de comandos de FloraStack con esa carpeta y el preajuste elegido;
   espera al código de salida 0. El servidor MCP de LightCraft ofrece órdenes sobre fotos; el coordinador se encarga de
   llamar a la herramienta de línea de comandos local.
3. Llama a `import` de LightCraft con `{"paths": ["/photos/bee-stacked.tif"]}`. Revisa los metadatos y agrupa el
   resultado con sus originales en LightCraft.

La receta MCP usa los parámetros auxiliares documentados actualmente por LightCraft. Descubre las herramientas y la
ayuda de las órdenes en la versión instalada antes de automatizarla. Nuestro propio [servidor MCP](automation.md)
también está disponible para los clientes que prefieran los comandos del motor a ejecutar `stack`.


Las comprobaciones automáticas de las integraciones, y lo que hay que comprobar a mano en cada editor antes de darlo
por probado, están en [Manual release checks](../dev/manual-checks.md#photo-editor-integrations) (en inglés).
