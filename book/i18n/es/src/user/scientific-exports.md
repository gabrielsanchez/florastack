<!-- source: 9be8eb1afdcc -->
# Exportaciones científicas y anotaciones {#scientific-exports-and-annotations}

La sección **Datos científicos y anotaciones** de la pestaña Exportar usa los mismos comandos del registro que los
scripts y la herramienta de línea de comandos. `export.set` guarda las opciones de exportación del proyecto;
`export.run` puede sustituirlas para una sola exportación. `output.save` y las exportaciones de lotes y de carpetas
vigiladas también escriben manifiestos de reproducibilidad.

| Opción | Archivo y valores |
|---|---|
| `depth_map` | TIFF en gris de 16 bits sin perfil: `sample / 65535 * (N - 1)` es el índice fraccionario entre las entradas directas del resultado, en el orden de composición. |
| `calibrated_depth` | TIFF en gris de 32 bits flotante sin perfil, `-depth-um.tif`, con las muestras en micrómetros. Requiere `z_step_micrometers`. |
| `confidence_map` | TIFF en gris de 16 bits sin perfil: la confianza normalizada, con 0.5 en el umbral de contraste del método. No es una probabilidad ni una incertidumbre de la profundidad. |
| `aligned_frames` | TIFF de 16 bits en una carpeta `aligned`, revelados, con los defectos corregidos, alineados y multiplicados por la ganancia de brillo registrada. |
| `contribution_maps` | Un TIFF en gris de 16 bits sin perfil por toma de entrada, en una carpeta `contributions`: el peso normalizado del compositor de profundidad, incluida la cobertura con calado, la mezcla más amplia donde se rellenó la profundidad y su recurso a la toma más cercana que cubre. Los pesos suman 1, salvo el redondeo a enteros, excepto en los píxeles sin cubrir, donde todos son cero. |
| `alignment_csv` | Para cada toma, los índices de captura y de apilado, la ruta de entrada, la traslación de la toma maestra a la entrada en píxeles, la escala isótropa, la rotación en radianes, la ganancia, la coincidencia de la alineación y las ganancias del balance de blancos por canal de color (`wb_red`, `wb_green`, `wb_blue`; 1 cuando no se corrigió). Los campos CSV con rutas van entre comillas. |

La profundidad calibrada usa la profundidad de precisión completa que se conserva al apilar, sin la cuantización del
mapa de 16 bits. Z es `z_origin_micrometers + capture_index * z_step_micrometers`, interpolada entre las tomas a cada
lado de la profundidad. Los índices de captura cuentan desde cero en el orden de tomas registrado cuando se hizo el
resultado, incluidas las tomas desactivadas o rechazadas. Un paso negativo invierte el recorrido. Pon el orden de las
tomas en el orden de captura antes de apilar si los archivos se añadieron desordenados. Los incrementos del motor de
enfoque del objetivo no son una calibración física del recorrido. La profundidad de una etapa final por bloques indexa
bloques, así que la profundidad calibrada y las contribuciones por toma requieren un resultado de mapa de profundidad
hecho directamente a partir de las tomas.

Los resultados conservan sus opciones de revelado, el revelado RAW resuelto, la alineación, el orden de las tomas y la
máscara de defectos. Los cambios posteriores de esas opciones o del orden de las tomas del proyecto no cambian sus
exportaciones científicas. Los resultados de proyectos más antiguos carecen de este registro: vuelve a apilarlos para
conservar la precisión científica y un estado de procesado inmutable.

`calibration.get` y `calibration.set` gestionan una biblioteca de perfiles con nombre de objetivos o aumentos. Cada uno
mide los píxeles por micrómetro en la imagen de entrada de la toma maestra de la alineación. El motor tiene en cuenta
la escala de un lienzo estrecho al dibujar la barra. La biblioteca se guarda en `calibrations.json`, junto a la carpeta
de proyectos temporales del equipo al arrancar, con independencia de proyectos y preajustes. Elegir un perfil copia su
nombre y su valor en `calibration_name` y `pixels_per_micrometer` de las opciones de exportación del proyecto. Los
cambios posteriores de la biblioteca dejan intacta esa medida. Usa un `null` de JSON para borrar con `export.set` un
paso opcional o una calibración lateral.

`annotation.get` enumera las capas de un resultado; `annotation.set` reemplaza la lista en un solo paso de deshacer.
Las capas se guardan con el proyecto y se pueden mostrar, ocultar o quitar. Las etiquetas de texto usan coordenadas
fraccionarias de la imagen, un tamaño entero de fuente de mapa de bits y tinta negra o blanca. La fuente incluida
admite el alfabeto latino y el griego; los caracteres no admitidos se rechazan. Las barras de escala admiten las cuatro
esquinas, estilo sólido o de corchete, y una longitud fija o automática de 1/2/5 que quepa en hasta una cuarta parte
del ancho de la imagen. Una barra visible requiere una calibración lateral. Las barras y las etiquetas que no caben
devuelven un error que dice qué hacer. `annotations: false` exporta el resultado sin dibujar sus capas. Dibujarlas
solo cambia la copia exportada del resultado; los mapas de profundidad, de confianza y de contribución y la imagen
guardada no cambian.

Cada exportación tiene junto a ella un archivo complementario `<image filename>.json`, con un formato versionado, la
versión del programa, todas las opciones de procesado y de exportación, los hashes SHA-256 de las entradas originales,
el estado inmutable de las entradas de cada resultado, las dependencias del resultado, las capas de retoque y de
anotaciones, las convenciones de coordenadas y los hashes de los archivos generados. Las máscaras que no se pueden
regenerar van incrustadas; los píxeles del resultado y las entradas RAW, no. La preparación de la exportación se puede
cancelar; el archivo complementario terminado se publica el último. Los archivos de imagen o complementarios que ya
existen se rechazan salvo que se pida sobrescribirlos.

Reproducir requiere las entradas originales en sus rutas absolutas registradas y la versión del programa que indica el
archivo complementario:

```sh
florastack-cli reproduce 'exports/specimen.tif.json' --out reproduced
```

Esto envía `export.reproduce`. Comprueba los hashes de las entradas y de las máscaras incrustadas, recalcula el grafo
de dependencias del apilado con la alineación y el revelado registrados, vuelve a aplicar las capas de retoque y de
anotaciones visibles y escribe las mismas opciones de exportación en un destino elegido aparte. No necesita el proyecto
original ni la caché de resultados, y nunca escribe en las rutas de destino del manifiesto. La reproducción usa la CPU
para una verificación determinista. Las exportaciones en CPU reproducen las mismas muestras decodificadas con la misma
versión del programa; la aritmética de coma flotante de la GPU y los códecs de cada plataforma pueden diferir un poco.
Los hashes de los bytes de los archivos incluyen los metadatos y detalles del contenedor, así que compara las muestras
decodificadas cuando estos varíen.
