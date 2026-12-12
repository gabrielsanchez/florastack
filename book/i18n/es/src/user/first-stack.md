<!-- source: 317bebeba0c5 -->
# Tu primera pila en cinco minutos {#your-first-stack-in-five-minutes}

Necesitas una pila: una serie de fotos de un mismo sujeto, cada una enfocada un poco más lejos que la anterior, desde el
punto más cercano que quieres nítido hasta el más lejano. La horquilla de enfoque de una cámara genera una, un riel de
enfoque también, y también girar un poco el anillo de enfoque entre disparos con la cámara en un trípode.
[Fotografiar para el apilado de enfoque](shooting.md) explica cómo hacer una buena; para una primera prueba, sirven de
5 a 30 fotos cualesquiera de un sujeto pequeño. Funcionan archivos RAW, DNG, TIFF, JPEG, PNG, WebP y OpenEXR.

Este capítulo también es un [vídeo de cinco minutos](https://www.youtube.com/watch?v=RiN_XMd93IQ "Tu primera pila en cinco minutos") (en inglés), que apila un grillo de
principio a fin.

## 1. Añadir las tomas {#1-add-the-frames}

Abre FloraStack y suelta las fotos, o la carpeta que las contiene, sobre su ventana, o cópialas en el Explorador o en
el Finder y pégalas en la ventana con Ctrl+V (Cmd+V en un Mac). (O **Archivo > Añadir tomas…**.) Se convierten en las
tomas de un proyecto nuevo y temporal y aparecen en la lista de tomas, a la izquierda, en el orden de sus nombres de
archivo; el visor, en el centro, muestra la seleccionada.

El orden importa: las tomas se apilan de un extremo del rango de enfoque al otro, y los nombres de archivo de una
cámara o de un riel ya siguen ese orden. Si los tuyos no, consulta
[pilas desordenadas](troubleshooting.md#out-of-order-stacks).

## 2. Alinear {#2-align}

Pulsa **Alinear** en la pestaña Apilar, a la derecha (o **Pila > Alinear tomas**, o Ctrl+L; ⌘L en macOS). La alineación
mide cuánto se desplazó, giró y cambió de escala cada toma respecto a su vecina, y lo corrige; al enfocar, el aumento
de un objetivo cambia un poco, e incluso un trípode se mueve. Tarda unos segundos con unas pocas tomas.

Después, cada toma de la lista muestra cuánto coincidió con su vecina, de 0 a 1. Una buena pila supera 0.9 en todas.
Conviene mirar las tomas señaladas como **desenfocada** (las borrosas de los extremos), **movida** o **baja
coincidencia**; desmarca una toma para dejarla fuera, y vuelve a alinear.

Las tomas que ya están alineadas, por otro programa o porque nada se movió mientras se hacían, pueden saltarse este
paso: desmarca **Alinear las tomas** y se apilarán tal como se capturaron
([Prescindir de la alineación](stack-tab.md#skipping-alignment)).

## 3. Apilar {#3-stack}

El método de la pestaña Apilar es **Pirámide** por defecto, el más versátil. En cuanto las tomas están alineadas, el
visor muestra una vista previa a un cuarto del tamaño: la primera tarda unos segundos, mientras se leen las tomas, y se
vuelve a generar, en menos de un segundo, cada vez que cambias una opción.

Pulsa **Apilar tomas** para obtener el resultado a tamaño completo. Se hace en segundo plano, con su progreso y el
tiempo restante en la barra superior; mientras tanto puedes seguir cambiando opciones y viendo vistas previas. El
resultado aparece en la lista **Resultados**, debajo de las opciones, y en el visor.

![La pestaña Apilar, con la lista de tomas a la izquierda y el resultado en el visor](../images/stack.webp)

Haz zoom al 100% (Ctrl+1, o **Ver > Zoom al 100%**) y mira el detalle fino. Las imágenes de hasta 16 384 píxeles en su
lado más largo muestran cada píxel al 100%; las más grandes se muestran reducidas a ese tamaño. Si ves halos a lo
largo de los bordes, pelos emborronados o manchas, [Elegir un método](methods.md) explica en qué destaca cada método,
y **Ambos** genera un resultado de pirámide y otro de mapa de profundidad para compararlos: marca **Comparar** en dos
resultados para verlos lado a lado o con una línea divisoria.

## 4. Exportar {#4-export}

Abre la pestaña **Exportar**, elige el resultado y pulsa **Exportar…**: elige una carpeta, y la imagen apilada se
escribe allí, como TIFF de 16 bits con los metadatos de la primera toma salvo que cambies las opciones de exportación.
TIFF lo conserva todo para editar; JPEG es para compartir. [Exportar, preajustes y preferencias](export.md) explica las
opciones.

![La pestaña Exportar](../images/export.webp)

## 5. Conservar el proyecto, o no {#5-keep-the-project-or-not}

El proyecto guarda la alineación de las tomas, cada resultado y su retoque. Hasta que le pones nombre, es temporal:
**Archivo > Guardar como…** le pone nombre y lo coloca en la carpeta que elijas, como `<name>.florastack/`, que
**Archivo > Abrir proyecto…** vuelve a abrir. Los proyectos temporales que pasan 30 días sin usarse se proponen para la
papelera la próxima vez que se inicia FloraStack.

Un proyecto hace referencia a tus fotos allí donde están; no guarda ninguna copia de ellas. Mantén la carpeta del
proyecto junto a las fotos, en la misma carpeta o en una cercana, y podrás mover ambas juntas, a otra unidad o a otro
equipo: el proyecto encuentra sus tomas por su posición respecto a él. Cuando se abre un proyecto, FloraStack te dice
qué tomas faltan o han cambiado desde que las añadiste.

## Lo mismo desde la línea de comandos {#the-same-from-the-command-line}

```sh
florastack-cli stack path/to/photos --out result.tif
```

alinea y apila las fotos de esa carpeta con el método de pirámide y escribe un TIFF de 16 bits. En Windows también
puedes arrastrar las fotos sobre `florastack-cli.exe` en el Explorador: las apila con las opciones por defecto en
`<first photo>-stacked.tif`, junto a ellas. [La herramienta de línea de comandos](../reference/cli.md) (en inglés)
enumera todas las opciones.

## Y ahora {#next}

- **Ayuda > Atajos de teclado** (F1) enumera los atajos, y Ctrl+K (⌘K en macOS) abre la paleta de comandos, que ejecuta
  cualquiera de los [comandos](../reference/commands.md) de FloraStack por su nombre. Un comando con parámetros los abre
  como un formulario, rellenado a partir de un ejemplo: marca una opción para cambiarla respecto a su valor por defecto,
  o marca **Editar como JSON** para escribirlos en JSON.
- [Retoque](retouching.md) repara lo que ningún método resuelve por sí solo, pintando a partir de las tomas.
- [Ajustar la imagen](adjusting.md) la termina: tono, color y detalle, en toda la imagen y dentro de máscaras como el
  sujeto o un rango de su profundidad.
- [La pestaña Apilar](stack-tab.md) explica cada opción.
- [Fotografiar para el apilado de enfoque](shooting.md) hace que la próxima pila sea más fácil de apilar.
