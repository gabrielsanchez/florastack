<!-- source: db2d49f6cf55 -->
# Ajustar la imagen {#adjusting-the-image}

Una vez apilado y retocado un resultado, la pestaña Ajustar lo termina: gira, refleja, endereza y recorta la imagen, y
ajusta el tono, el color y el detalle de toda ella, y lo mismo dentro de máscaras, regiones como el sujeto, que un
modelo de IA delimita a partir de un clic, el fondo, una parte del sujeto a cierta profundidad, un degradado, una
elipse o trazos de pincel. Los ajustes no son destructivos: son opciones que se guardan con el resultado en el
proyecto, el propio resultado nunca cambia, y cada cambio es un paso de deshacer. Las exportaciones escriben el
resultado con sus ajustes, después de sus trazos de retoque y antes de sus anotaciones.

## Un primer ajuste {#a-first-adjustment}

1. **Abre el resultado.** Abre la pestaña **Ajustar**: abre el resultado seleccionado en la lista de resultados, o el
   más reciente, y lo muestra con sus ajustes. **Resultado** elige otro.
2. **Ajusta la imagen completa.** Los deslizadores de **Luz**, **Color** y **Detalle** ajustan toda la imagen. La vista
   sigue mientras arrastras, con una vista previa rápida mientras se mueve el deslizador y una completa al soltarlo.
   Todo el arrastre de un deslizador es un paso de deshacer. Para mirar más de cerca, haz zoom con la rueda del ratón
   (o pellizcando), y desplázate con el botón central o el derecho (o con Espacio y el botón izquierdo), como en la
   pestaña Retocar; un doble clic vuelve a ajustar el resultado a la vista. Con zoom, solo se procesa la parte visible,
   al tamaño del zoom, así que la nitidez y la reducción de ruido se ven como se escribirán.
3. **Añade una máscara.** **Añadir máscara** añade una máscara de una forma (más abajo) y la selecciona. El panel
   muestra entonces la máscara: sus formas, sus opciones y sus propios deslizadores en **Ajustes de la máscara**, que
   se aplican solo donde selecciona la máscara. **Mostrar máscara** tiñe de rojo la región de la máscara seleccionada.
4. **Compara.** **Antes** muestra el resultado tal como se apiló, sin sus ajustes ni su recorte.
5. **Deshaz.** Ctrl+Z (⌘Z en macOS) deshace el último cambio: el arrastre de un deslizador, una máscara añadida o
   quitada, un control movido o un trazo de pincel. **Restablecer todo** quita todos los ajustes y máscaras del
   resultado, incluidos su recorte y su giro, en un solo paso.

## Recortar y girar {#crop-and-rotate}

**Recortar y girar**, en la parte superior del panel, cambia qué parte del resultado se conserva y hacia dónde queda
orientada. Como cualquier ajuste, no cambia ningún píxel del propio resultado: un recorte se puede volver a ampliar en
cualquier momento.

- **Girar a la izquierda** y **Girar a la derecha** giran la imagen un cuarto de vuelta, y **Reflejar en horizontal** y
  **Reflejar en vertical** intercambian sus lados. Copian los píxeles tal como son, así que no se pierde nada por mucho
  que los uses, y un recorte gira con la imagen.
- **Enderezar** gira la imagen hasta 45° en cualquier sentido, en el de las agujas del reloj cuanto más alto. La imagen
  conserva la parte más grande que no tiene esquinas vacías. Esto remuestrea la imagen una sola vez, por mucho que
  cambies el ángulo.
- **Recortar** muestra la imagen completa con un marco encima. Arrastra las esquinas y los lados del marco para cambiar
  su tamaño, o su interior para moverlo; lo que deja fuera se oscurece, y las líneas marcan sus tercios.
  **Proporción** mantiene la forma del marco: **Original**, **1 : 1**, **5 : 4**, **4 : 3**, **3 : 2** o **16 : 9** (en
  vertical cuando el recorte es más alto que ancho), o **Libre**. **Listo**, Intro o Esc muestran la imagen recortada, y
  **Restablecer el recorte** vuelve a conservar la imagen completa, sin enderezar.

Las máscaras se quedan sobre lo que seleccionan: pintar, tomar una muestra de color y arrastrar controles funcionan
sobre la imagen tal como la ves, girada y recortada o no.

Las exportaciones se escriben tal como la pestaña muestra el resultado, y lo que se escribe junto a él se gira y se
recorta igual, para que todo siga alineado: los mapas de profundidad, de confianza y de contribución, las tomas
alineadas, los relieves 3D y los pares estéreo. Los mapas conservan sus valores medidos, incluso enderezados. Una barra
de escala conserva su calibración y va a una esquina de la imagen recortada. La pestaña Retocar muestra el resultado
completo, tal como se apiló.

## Los deslizadores {#the-sliders}

| Grupo | Deslizador | Qué hace |
|---|---|---|
| Luz | **Exposición** | El brillo en pasos: +1 es el doble de claro. |
| | **Contraste** | Separa los tonos alrededor del gris medio, o los acerca. |
| | **Altas luces**, **Sombras** | El brillo de los tonos claros y de los oscuros: bajar las altas luces recupera su detalle, subir las sombras las abre. |
| | **Blancos**, **Negros** | Los puntos blanco y negro. |
| Color | **Temperatura**, **Matiz** | El balance de blancos, a partir del resultado tal como se apiló: más cálido o más frío, magenta o verde. |
| | **Intensidad** | Una saturación que respeta los colores ya saturados. Solo en la imagen completa. |
| | **Saturación** | Todos los colores por igual; el valor más bajo es blanco y negro. |
| Detalle | **Textura** | El contraste del detalle fino y de la textura de las superficies. |
| | **Claridad** | El contraste del detalle mediano: fuerza, o suavidad. |
| | **Borrar neblina** | Quita la neblina, o la añade. |
| | **Nitidez** | Con su **Radio**, su **Detalle** y su **Enmascaramiento**, que la limita a los bordes. |
| | **Reducción de ruido** | El ruido de luminancia, con su **Detalle**; y **Ruido de color**. |

Los deslizadores propios de una máscara son los mismos, sin intensidad, con **Nitidez** y **Ruido** para el detalle, y
con una **Cantidad**, la fuerza con la que la máscara los aplica.

## Las máscaras y sus formas {#masks-and-their-shapes}

Una máscara está hecha de una o varias formas. La región de la primera es la de la máscara; **Añadir forma** añade
otra, que se le suma, se le resta o se interseca con ella (**Añadir**, **Restar**, **Intersecar**). **Invertir**
selecciona lo que una forma, o la máscara entera, deja fuera. **Refinar bordes** hace que los bordes de la máscara sigan
los de la imagen, lo que más necesitan un sujeto o una máscara pintada con pincel.

- **Sujeto (IA)** y **Fondo (IA)**: haz clic en el sujeto sobre la imagen, y el modelo de IA (SAM 3, de Meta) lo
  delimita; haz clic otra vez para añadir una parte que se le escapó, y Alt+clic para dejar fuera una que tomó. Fondo es
  la misma selección, invertida. La selección se guarda con la máscara, así que las vistas previas y las exportaciones
  nunca vuelven a necesitar el modelo. Necesita el modelo (más abajo); la primera selección en un resultado carga el
  modelo y lee la imagen, lo que puede tardar un minuto en un equipo sin una GPU compatible, y cada una de las
  siguientes tarda alrededor de un segundo.
- **Descripción (IA)**: escribe qué seleccionar, un sintagma nominal corto en inglés como *insect*, *flower* o
  *the red berries*, y el modelo selecciona todo lo que nombra.
- **Zonas nítidas** y **Zonas borrosas**: donde la pila tiene detalle fino y donde no, encontradas sin modelo. Una pila
  de enfoque reúne en una imagen nítida todo lo que sus tomas tenían enfocado y deja el resto tan borroso como lo
  vieron las tomas, así que estas formas separan bien un sujeto de un fondo borroso. No lo consiguen cuando el sujeto
  está sobre una superficie que también estaba enfocada, un suelo con textura o una hoja, que incluyen; y dejan fuera
  una parte lisa del sujeto más ancha que alrededor de una centésima parte de la imagen, un caparazón brillante o la
  membrana transparente de un ala, que no tiene detalle fino que encontrar. Usa ahí Sujeto (IA).
- **Rango de profundidad**: la parte de las zonas nítidas enfocada en un rango de las tomas de la pila, **Desde** 0, la
  primera toma, **Hasta** 1, la última (la más cercana y la más lejana, o al revés, según se hizo la pila), difuminándose
  a lo largo del **Calado**. Necesita el mapa de profundidad de la pila: un resultado de mapa de profundidad tiene el
  suyo; para los demás métodos, **Medir la profundidad** mide una vez el enfoque de las tomas, a un cuarto de su tamaño,
  y guarda el mapa con el resultado (añadir un rango de profundidad lo hace por ti). Las máscaras de un resultado pueden
  seleccionar como mucho cinco rangos de profundidad distintos.
- **Degradado lineal**: efecto completo antes de su primer control, que se desvanece hasta desaparecer en el segundo;
  arrastra los controles sobre la imagen.
- **Degradado radial**: una elipse, con controles para su centro y sus dos radios, y su **Calado** y su **Ángulo**.
- **Pincel**: arrastra sobre la imagen para pintar, con el **Tamaño**, el **Calado** y el **Flujo** del pincel;
  **Borrar** quita lo que pintaron trazos anteriores. Cada trazo es un paso de deshacer.
- **Rango de luminancia**: los tonos de **Más oscuro** a **Más claro**, en pasos: 0 es ocho pasos por debajo del
  blanco, 1 el blanco (en 1, también todo lo más claro).
- **Rango de color**: los colores cercanos a los de las muestras: **Elegir un color** y luego haz clic en la imagen;
  hasta 16 muestras, con una **Tolerancia**.
- **Imagen completa**: todo, para ajustes que deban ir después de otras máscaras.

## Instalar el modelo de IA {#installing-the-ai-model}

FloraStack no incluye el modelo de IA y no puede descargarlo por ti: su creador, Meta, pide a cada persona que acepte
su licencia (la [SAM License](https://github.com/facebookresearch/sam3/blob/main/LICENSE), que no es de código
abierto) en Hugging Face antes de descargarlo. Una sola vez:

1. Abre [facebook/sam3 en Hugging Face](https://huggingface.co/facebook/sam3), inicia sesión y acepta la licencia.
2. En su pestaña **Files**, descarga `model.safetensors` (3.4 GB), `vocab.json` y `merges.txt` en una misma carpeta.
3. En la pestaña Ajustar, añade una máscara Sujeto (IA) y pulsa **Elegir la carpeta del modelo…**. FloraStack comprueba
   los archivos (que los pesos sean los oficiales, lo que tarda un momento con 3.4 GB) y recuerda la carpeta; los
   archivos se quedan donde están.

El modelo ocupa unos 3.5 GB de memoria mientras hay un resultado abierto para ajustar, y la libera cuando cierras el
proyecto. En un Mac funciona en la GPU; en los demás, en la CPU. Las selecciones con IA no están disponibles en la
versión para navegador, aunque las selecciones hechas en el escritorio se ven en ella.

## Scripts {#scripting}

Cada cambio pasa por los comandos `adjust.*` del motor (la [referencia de comandos](../reference/commands.md), en
inglés), así que los scripts, el canal de control y los clientes MCP ajustan los resultados como lo hace la pestaña:
`adjust.set` recibe todas las opciones a la vez, `adjust.rotate`, `adjust.mirror` y `adjust.crop` giran y recortan,
`adjust.addMask`, `adjust.setMask`, `adjust.removeMask`, `adjust.moveMask` y `adjust.stroke` cambian las máscaras,
`adjust.select` y `adjust.describe` hacen selecciones con IA (`adjust.setModel` indica la carpeta del modelo), y
`output.save` o `export.run` escriben el resultado. Los ajustes forman parte del archivo de reproducibilidad de una
exportación, así que `export.reproduce` vuelve a escribir el mismo archivo.
