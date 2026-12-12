<!-- source: 151387197627 -->
# Exportar, preajustes y preferencias {#exporting-presets-and-preferences}

## La pestaña Exportar {#the-export-tab}

Cada pila que haces es un *resultado* del proyecto, que se conserva hasta que lo quitas. La pestaña Exportar escribe un
resultado en un archivo, con lo que lo acompaña. Elige el resultado en la lista, revisa las opciones y pulsa
**Exportar…** para elegir una carpeta. Las opciones son las del proyecto, se guardan con él, y un
[preajuste](#presets) puede llevarlas.

![La pestaña Exportar](../images/export.webp)

| Opción | Posibilidades |
|---|---|
| **Formato** | **TIFF** para editar; **PNG** para la web sin pérdida; **JPEG** para compartir; **DNG** para revelar la pila como un archivo RAW en un revelador RAW; **OpenEXR** para composición, en coma flotante de 32 bits |
| **Profundidad de bits** | 16 bits conservan los degradados suaves en la edición posterior; 8 bits bastan para una imagen final; 32 bits flotante conserva cada valor y el rango ampliado; 16 bits flotante (TIFF) también conserva el rango ampliado, con unas tres cifras significativas, en un archivo unas 2.5 veces más pequeño que en 32 bits flotante. Cada formato ofrece lo que puede contener |
| **Compresión** | TIFF: Deflate o LZW (más pequeño, sin pérdida) o ninguna (se abre en todas partes). OpenEXR: ZIP, PIZ (imágenes con ruido) y otras, todas sin pérdida, y flotantes de 16 bits. DNG: JPEG sin pérdida para los archivos de 16 bits y Deflate para los de 32 bits flotante, o ninguna, e **Incluir una vista previa** (activado por defecto), una imagen pequeña al principio del archivo que los exploradores de archivos muestran sin revelarlo. JPEG: calidad (de 90 a 95 para conservar, de 75 a 85 para la web) y detalle de color |
| **Perfil de color** | **Conservar el perfil de las tomas** (por defecto: aquel en que se tomaron o se exportaron), **sRGB** (el más seguro para compartir) o una gama amplia (**ProPhoto RGB** o **Rec. 2020**) que conserva los colores saturados para editar |
| **Copiar los metadatos de la toma** | La cámara, el objetivo, la exposición, la fecha, el lugar y las palabras clave de esa toma (contando desde 1 en la lista de tomas), en el archivo |
| **Nombre del archivo** | El nombre sin su extensión; se rellenan `{project}`, `{name}` (el del resultado), `{method}`, `{frames}`, `{first}`, `{last}` (los nombres de archivo de la primera y la última toma), `{date}` e `{id}` |
| **Exportar también** | El **Mapa de profundidad** y el **Mapa de confianza** de un resultado de mapa de profundidad, como TIFF en gris de 16 bits junto a él; las **Tomas alineadas**, cada una adaptada al lienzo del resultado, como TIFF de 16 bits en una carpeta propia, para retocarlas en otros programas, o, con **En el formato del resultado**, en el formato, la profundidad, la compresión y el perfil elegidos para el resultado |

Un DNG de 32 bits flotante pone el blanco en 1 y necesita un revelador RAW que lea DNG 1.4 o posterior. Los archivos TIFF y DNG se escriben por partes, así que exportar ocupa poca memoria además del propio resultado; uno cuyas muestras pudieran pasar de 4 GB se escribe como BigTIFF, que lee la mayoría de los programas actuales pero quizá no los antiguos.

**Conservar el rango ampliado** (solo archivos en coma flotante) conserva los valores que la pirámide llevó más allá
del negro y del blanco, antes de devolverlos al rango. La pestaña muestra el tamaño que ocupará la exportación y el
nombre del archivo principal; una exportación que reemplazaría un archivo se detiene y dice cuál, salvo que
**Reemplazar los archivos que existan** esté activado. El tamaño de un archivo comprimido depende de la imagen: la
pestaña muestra primero un tamaño típico y, un momento después, uno medido escribiendo con esas opciones unos cuantos
recortes del resultado, que suele quedar dentro de una quinta parte de lo que se escribe.

Cada exportación también escribe junto a la imagen un archivo JSON complementario (`<file>.json`) que registra la
versión del programa, cada opción y los hashes de las entradas, a partir del cual `florastack-cli reproduce` vuelve a
generar la misma imagen. [Exportaciones científicas y anotaciones](scientific-exports.md) lo describe, con la
profundidad calibrada, los mapas de contribución de cada toma, el CSV de alineación y las barras de escala y etiquetas
de la sección **Datos científicos y anotaciones** de la pestaña; [Relieves 3D y estéreo](3d-stereo.md), la sección
**Modelo 3D y estéreo**.

## Preajustes {#presets}

Un preajuste es un archivo TOML que contiene parte de las opciones de un proyecto, en cuatro grupos: **Revelado RAW**,
**Alineación**, **Apilado** y **Exportación**. El menú **Preajustes** aplica uno y guarda las opciones del proyecto
como uno.

- Los **Preajustes integrados** te dan un punto de partida para sujetos habituales: **Macro de insectos**, **Foto de
  producto**, **Paisaje** y **Microscopio**. La descripción emergente de cada uno dice qué ajusta.
- **Aplicar un archivo de preajuste…** aplica un preajuste que guardaste o que te dieron. Al aplicarlo pregunta qué
  grupos tomar, para que puedas tomar, por ejemplo, solo las opciones de exportación de un preajuste.
- **Guardar como preajuste…** guarda las opciones del proyecto. Por defecto, el archivo contiene solo lo que cambiaste
  respecto a los valores por defecto, para que se superponga a otras opciones al aplicarlo; **Todas las opciones,
  también las predeterminadas** las guarda todas, para un preajuste que dé las mismas opciones tenga lo que tenga el
  proyecto.

Los preajustes se superponen: aplicar uno cambia solo las opciones que contiene. Un preajuste para el revelado RAW de
tu cámara y otro para tu formato de salida se pueden aplicar uno tras otro. La herramienta de línea de comandos toma un
preajuste con `--preset FILE`, o uno integrado como `--preset builtin:insect-macro` (`product-shot`, `landscape`,
`microscope`).

Un archivo de preajuste tiene este aspecto; todas las claves son opcionales:

```toml
[preset]
name = "Rail, 5x"
description = "Microscope objective on a rail: shift only, the pyramid with low grit."

[develop]
white_balance = "as-shot"

[align]
shift_x = true
shift_y = true
scale = false
rotation = false
framing = "common"

[stack.pyramid]
grit = 0.25

[output]
format = "tiff"
depth = "u16"
profile = "srgb"
```

Los [comandos del motor](../reference/commands.md) `develop.set`, `align.set`, `stack.set` y `export.set` aceptan las
mismas claves, y `develop.get`, `align.get`, `stack.get` y `export.get` las muestran todas con sus valores actuales.

## Preferencias {#preferences}

**Archivo > Preferencias…** (Ctrl+,) contiene lo que pertenece a este equipo y no a un proyecto:

- **Memoria**: cuánta memoria puede usar el apilado antes de pasar su trabajo al disco; se sugiere una cuarta parte de
  la memoria instalada. [GPU, memoria y caché](performance.md) lo explica.
- **Procesamiento**: la GPU si supera su prueba, solo la CPU, o cualquier GPU (también las emuladas por software, para
  pruebas); **Probar la GPU** vuelve a ejecutar su autoprueba, por ejemplo después de actualizar un controlador.
- **Caché**: dónde van los proyectos temporales y el trabajo del apilado en el disco, cuánto ocupa cada cosa, tras
  cuántos días sin usarse se ofrece enviar a la papelera un proyecto temporal y cuánto disco pueden ocupar los
  proyectos temporales antes de que se quiten los usados hace más tiempo (10 GiB por defecto, 0 sin límite), cuánto
  disco pueden ocupar en la caché de un proyecto las tomas adaptadas para el retoque (4 GiB por defecto; por encima se
  quitan las usadas hace más tiempo), y **Limpiar**, que elimina lo que dejaron las pilas que fallaron.
- **Guardado automático**: guarda el proyecto unos minutos después del primer cambio sin guardar (0 para nunca).
- **Apariencia**: el tema (oscuro o claro, también con Ctrl+Mayús+T) y el idioma, también en **Ver > Idioma
  (Language)**, que cambia al instante. **El del sistema** sigue el idioma de tu sistema (en el navegador, el del
  navegador) cuando FloraStack lo tiene, y si no, usa el inglés. Además del inglés hay español, portugués de Brasil,
  francés, alemán y japonés, cada uno marcado como «beta» porque nadie que hable el idioma ha revisado aún la
  traducción. La introducción y la guía de usuario de esta guía, y las ventanas de ayuda que abre «?», están también en
  todos ellos (el menú de idioma de la parte superior de cada página de la guía cambia de idioma); el resto de la guía, la
  herramienta de línea de comandos y los detalles de los errores están en inglés sea cual sea el idioma.
  [Translating the app](../dev/translating.md) (en inglés) explica cómo corregir una traducción o añadir una.
- **Perfil de la pantalla**: cómo se ajustan los colores del visor a tu monitor. **Automático** usa el perfil que tu
  sistema tiene para la pantalla en la que está la ventana (la configuración de pantalla de Windows, ColorSync de macOS
  o un gestor de color como colord en Linux con X11), y vuelve a mirar cuando mueves la ventana a otra pantalla;
  **sRGB** lo ignora; y **Archivo de perfil** usa un archivo ICC que elijas, como el que creó tu programa de
  calibración, en todas las pantallas. Un perfil que falta o que no se puede usar recurre a sRGB, y el cuadro de diálogo
  dice por qué. Donde el propio sistema convierte los colores para la pantalla (la administración automática del color
  de Windows, o HDR), el visor envía sRGB y le deja la conversión, para que nunca se haga dos veces. Solo el visor se
  gestiona así: los archivos exportados no se ven afectados.

FloraStack no envía nada a ninguna parte: ni telemetría, ni estadísticas de uso, ni informes de fallos, ni
comprobaciones de actualizaciones.
