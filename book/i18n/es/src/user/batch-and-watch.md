<!-- source: b62c35c094b4 -->
# Lotes y carpetas vigiladas {#batch-and-watch-folders}

Dos maneras de apilar sin estar delante de la pestaña Apilar: un **lote** apila cada pila de una carpeta, una tras
otra, y una **carpeta vigilada** apila una pila mientras se fotografía, a medida que llega cada foto. Ambos toman sus
opciones de un [preajuste](export.md#presets), y ambos están en la aplicación de escritorio (las pestañas **Lotes** y
**Captura**) y en la herramienta de línea de comandos (`batch` y `watch`).

## Varias pilas en una carpeta {#several-stacks-in-one-folder}

Un día de fotos suele dejar varias pilas en una carpeta. **Archivo > Importar pilas de una carpeta…** encuentra dónde
termina una pila y empieza la siguiente, y las enumera; elige una para añadir sus tomas. Mira qué cambia entre archivos
consecutivos: un hueco en la hora de captura, otra escena, un salto en el encuadre o en el aumento. `project.findStacks`
hace lo mismo como comando del motor.

## Lote {#batch}

La pestaña **Lotes** toma una carpeta de pilas, una carpeta de resultados y un preajuste, y **Procesar el lote** apila
cada una:

- **Una carpeta de carpetas de pilas**: cada subcarpeta directa es una pila.
- **Una carpeta de tomas**: se separa en pilas como se explica arriba.

Cada pila se convierte en un proyecto con nombre y en un archivo de resultado en la carpeta de resultados, según digan
las opciones de exportación del preajuste (un TIFF de 16 bits salvo que digan otra cosa, con los mapas y las tomas
alineadas que pidan). El método es el de la pestaña Apilar. `summary.csv`, en la carpeta de resultados, registra cada
pila: su número de tomas, el método, el tiempo de procesado, los avisos de alineación (entre ellos las tomas que se
movieron o estaban desenfocadas), el proyecto, el resultado y cualquier error. Una pila que falla se registra y el lote
continúa.

Desde la línea de comandos:

```sh
florastack-cli batch --in stacks --out results --preset builtin:insect-macro --method depthmap
```

La carpeta de resultados debe estar fuera de la de entrada, y ser nueva: se rechazan los archivos existentes y un
`summary.csv` existente, y no aparece nada ahí hasta que el lote lo publica, así que un lote cancelado no deja nada a
medio escribir. `--template` da nombre a los archivos de resultado (por defecto `{stack}-{method}-{range}.tif`):
`{stack}` es el nombre de la pila, `{method}` el método, `{first}` y `{last}` los nombres de archivo de la primera y la
última toma, `{range}` ambos unidos, `{date}` la fecha de procesado (`YYYY-MM-DD`, UTC) y `{params}` las opciones del
método. El comando termina con el código 1 cuando falló alguna pila.

### Un lote interrumpido {#an-interrupted-batch}

Hasta que publica, un lote trabaja en una carpeta `.queue` dentro de la carpeta de resultados, y registra ahí cada pila
que ha terminado. Cuando el lote se interrumpe (el equipo se colgó o se quedó sin corriente, se mató el proceso o lo
detuvo un error), vuelve a ejecutarlo con la misma entrada, la misma carpeta de resultados, el mismo preajuste, el
mismo método y la misma plantilla: continúa desde la primera pila que no había terminado, y el campo `resumed` de su
resultado dice cuántas conservó. Si se ejecuta con otras opciones, se niega y dice por qué; `--restart` (`restart` para
`batch.run`) descarta el trabajo del lote interrumpido y empieza de nuevo. Cancelar un lote descarta su trabajo, como se
pidió.

## Carpeta vigilada {#watch-folder}

Una carpeta vigilada apila una pila mientras se fotografía: cada foto que llega a la carpeta se lee, se alinea con las
anteriores y se apila en una vista previa en curso, y cuando lleva un rato sin llegar ninguna foto nueva, la pila se
termina con la máxima calidad y se guarda. Es la manera de apilar mientras se dispara conectado al equipo, en todas las
plataformas; [Captura](capture.md) muestra cómo dirigir hacia la carpeta el programa de disparo conectado de una
cámara.

En la pestaña **Captura**, elige la carpeta vigilada, una carpeta de resultados distinta y un preajuste, y luego
**Vigilar la carpeta y apilar**. Desde la línea de comandos:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --json-progress
```

Cómo decide que ha llegado una foto:

- Un archivo debe mantener su tamaño y su fecha de modificación durante el intervalo de **asentamiento**
  (`--settle-ms`, un segundo por defecto), decodificarse y no cambiar mientras se lee. Un archivo que aún se está
  escribiendo se vuelve a intentar más tarde. Los nombres temporales se ignoran hasta que el archivo se renombra con una
  extensión de imagen.
- El vigilante despierta con los eventos de archivos del sistema y además revisa la carpeta con regularidad, así que
  también funcionan las carpetas compartidas en red y las carpetas sin eventos. Vigila los archivos de la propia
  carpeta, no las subcarpetas, e incluye las fotos que ya están ahí.
- La captura espera a su primera foto y luego termina cuando no ha llegado ninguna foto nueva o cambiada durante el
  tiempo de **inactividad** (`--idle`, 5 segundos por defecto), contado desde el momento en que está lista la vista
  previa de la última foto, tarde lo que tarde: ponlo más largo que el tiempo entre fotos, contando la exposición y la
  transferencia. Una foto reemplazada después de leerse detiene la captura con un error.

Un preajuste con la alineación desactivada (`[align]` `enabled = false`, o `--no-align` para `florastack-cli stack`)
apila los lotes y las capturas tal como se capturaron: de cada toma solo se comprueba que tenga el tamaño de la pila
([Prescindir de la alineación](stack-tab.md#skipping-alignment)).

Al terminar, las tomas se vuelven a alinear en conjunto, y el proyecto, el TIFF apilado, una vista previa,
`summary.csv` y `captures.json` (qué tomas tomó cada captura) se guardan en la carpeta de resultados (por defecto una
carpeta junto a la vigilada, llamada `<folder>-stacked`). Con `--json-progress`, el evento de cada actualización lleva
la ruta de la vista previa en curso y su número de tomas (`job.preview.path`, `job.preview.frames`), para que otros
programas la muestren.

### Varias pilas en una sesión {#several-stacks-in-one-session}

Cada vigilancia hace una pila. Para fotografiar una pila tras otra en la misma carpeta, mantén la vigilancia activa:

```sh
florastack-cli watch capture --out results --preset builtin:insect-macro --idle 30 --captures 0
```

`--captures N` hace N pilas, una tras otra, cada una iniciada por la primera foto que llega después de terminar la
anterior; `0` sigue vigilando hasta que se detiene el proceso (Ctrl+C), lo que deja la pila en curso para que la
reanude la siguiente vigilancia (más abajo). Cada pila deja fuera las fotos de las anteriores, se numera a continuación
de ellas (`capture-capture`, `capture-capture-2`, …) y añade su fila a `summary.csv`. `--append` une del mismo modo una
nueva vigilancia a las pilas que ya hay en una carpeta de resultados (`append` para `watch.run`).

### Una captura interrumpida {#an-interrupted-capture}

Una captura registra cada foto que toma en la carpeta `.queue` de la carpeta de resultados. Cuando se interrumpe (un
fallo, un corte de corriente, un proceso detenido), vuelve a ejecutar la vigilancia con las mismas carpetas, el mismo
preajuste, el mismo método y la misma plantilla: abre la captura donde estaba, con las fotos de las que ya había hecho
vista previa, toma las que llegaron desde entonces y termina cuando pasa el tiempo de inactividad. Una foto cambiada o
quitada desde entonces la detiene con un error; `--restart` empieza la captura de cero en su lugar. Detener una
vigilancia desde la pestaña Captura, lo que la cancela, descarta la captura en curso.
