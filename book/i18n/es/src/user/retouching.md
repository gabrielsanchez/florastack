<!-- source: f3789c1a6117 -->
# Retoque {#retouching}

El apilado no siempre sabe qué toma es la correcta: una cerda delante de un fondo borroso, un halo a lo largo de un
borde, un pelo que se movió entre tomas. La pestaña Retocar los arregla a mano, pintando desde una toma (o desde otro
resultado) sobre el resultado. El retoque no es destructivo: cada trazo es un registro que se guarda en el proyecto,
capa por capa, y el resultado es el resultado apilado con sus trazos pintados encima, así que los trazos se pueden
deshacer, las capas ocultar y el trabajo retomar en una sesión posterior.

![La pestaña Retocar: el origen a la izquierda, el resultado a la derecha](../images/retouch.webp)

## Un primer retoque, paso a paso {#a-first-retouch-step-by-step}

1. **Abre el resultado.** Apila las tomas y abre la pestaña **Retocar**: abre el resultado seleccionado en la lista de
   resultados, o el más reciente. El resultado está a la derecha; el origen, la imagen desde la que pintan los trazos,
   estará a la izquierda. Las dos vistas hacen zoom y se desplazan juntas.
2. **Encuentra un defecto.** Acerca el resultado con la rueda del ratón y desplázate con el botón central o el derecho
   (o con Espacio y el botón izquierdo). Mira a lo largo de los bordes donde algo cercano cruza algo lejano: una cerda
   emborronada, un halo, un pelo duplicado.
3. **Elige el origen.** Haz Ctrl+clic en el defecto (⌘-clic en macOS): el origen pasa a ser la toma en la que ese punto
   está más nítido, y la vista de la izquierda la muestra. Un resultado de mapa de profundidad ya conoce sus tomas más
   nítidas; para un resultado de pirámide o de promedio ponderado, pulsa primero una vez **Localizar las tomas más
   nítidas**, que mide el enfoque de las tomas y guarda el mapa con el resultado. Comprueba la vista de la izquierda: la
   cerda debería estar nítida ahí. Si no lo está, elige una toma vecina en **Toma**.
4. **Elige el pincel.** **Detalles**, el pincel por defecto, sirve para la mayoría de las reparaciones: pinta el detalle
   del origen con su brillo y su color igualados al resultado, para que el trazo se funda. Para una cerda oscura sobre
   un fondo claro, **Oscurecer** pinta solo donde el origen es más oscuro y deja en paz el fondo entre las cerdas;
   **Aclarar** hace lo contrario.
5. **Ajusta su tamaño.** `[` y `]` hacen el pincel más pequeño y más grande; su círculo se ve en ambas vistas, así que
   puedes ver lo que traerá un trazo antes de pintar. Hazlo un poco más ancho que el defecto.
6. **Pinta.** Arrastra sobre el defecto en el resultado. El trazo se ve mientras lo dibujas, y se convierte en un paso
   de deshacer cuando sueltas: Ctrl+Z lo quita, Ctrl+Mayús+Z lo vuelve a poner.
7. **Agrupa y compara.** El primer trazo crea "Layer 1". **Añadir capa** empieza otra, para el siguiente grupo de
   reparaciones; desmarca una capa para ocultar sus trazos y ver el resultado sin ellos.
8. **Consérvalo.** Guarda el proyecto (Ctrl+S): los trazos forman parte de él. Exportar el resultado (la pestaña
   Exportar) lo escribe con sus trazos visibles.

### Pintar desde otro resultado {#painting-from-another-output}

Una pila hecha con **Ambos** tiene un resultado de pirámide y otro de mapa de profundidad de las mismas tomas. Donde un
método acierta y el otro no (las cerdas definidas de la pirámide, el fondo liso del mapa de profundidad), retoca uno a
partir del otro: elige el otro resultado en **Otro resultado** como origen y pinta, con **Píxeles** para copiarlo
exactamente o **Detalles** para fundirlo. Los bloques de una pila apilada por bloques también son resultados, cada uno
cercano en enfoque a su parte del sujeto. Solo los resultados con el mismo encuadre pueden ser un origen.

## Cómo funciona {#how-it-works}

- **Dos vistas.** El origen está a la izquierda y el resultado que se retoca a la derecha, con el zoom y el
  desplazamiento sincronizados. El círculo del pincel se ve en el mismo punto en ambas.
- **El origen.** Elige una toma u otro resultado en el panel. O haz Ctrl+clic en un punto del resultado, y el origen
  pasa a ser la toma en la que ese punto está más nítido. Con **Seguir la toma más nítida** activado, dejar el puntero
  sobre un punto hace lo mismo. Mientras una toma se carga a tamaño completo, su pequeña vista previa alineada la
  sustituye en la vista de la izquierda (sin su brillo igualado), para que veas enseguida qué toma viene.
- **Pintar.** Arrastra sobre el resultado para pintar; el trazo se ve mientras lo dibujas y se convierte en un paso de
  deshacer cuando sueltas. Desplázate con el botón central o el derecho, o con Espacio y el botón izquierdo; haz zoom
  con la rueda. `[` y `]` hacen el pincel más pequeño y más grande.
- **Capas.** Los trazos van a la capa elegida en el panel, o a la de arriba; el primer trazo crea "Layer 1". Oculta una
  capa para ver el resultado sin sus trazos.
- **Deshacer y rehacer** vuelven a pintar los trazos donde cambiaron. Cuando un trazo de ahí pinta desde una toma que
  ya no está en memoria (FloraStack guarda los tres últimos orígenes), primero se carga la toma en segundo plano, lo que
  tarda unos segundos: la vista del resultado lo indica, y el pincel espera a que termine.

## Pinceles {#brushes}

- **Detalles** (por defecto) pinta el detalle del origen con su brillo y su color igualados a los del resultado, de
  modo que una toma un poco más clara o con otro tinte que la pila pinta sin costuras. Su borde es duro donde hay
  detalle fino (para que un pelo pase entero, sin fantasma) y tan suave como su dureza en el resto (para que se funda).
- **Píxeles** pinta el origen exactamente como es.
- **Oscurecer** y **Aclarar** pintan solo donde el origen es más oscuro (o más claro) que el resultado: una cerda oscura
  sobre un fondo claro, sin tocar el fondo entre las cerdas.
- **Borrador** devuelve el resultado tal como se apiló.

Cada pincel tiene un tamaño (su diámetro, en píxeles del resultado), una dureza (cuánto de él pinta del todo antes de
que su borde se difumine) y una opacidad. Con **Usar la presión del lápiz** activado, la presión de un lápiz hace el
pincel más pequeño donde el sistema la indica (Windows). El **Aumento de brillo** muestra ambas vistas más claras para
trabajar en zonas oscuras; solo cambia lo que ves.

## Qué se guarda {#what-is-kept}

- Los trazos se guardan en `project.json`, cada uno con su pincel, sus opciones, su origen y el recorrido del puntero,
  en píxeles del resultado. Volver a pintarlos sobre las mismas imágenes da los mismos píxeles, bit a bit, que es lo
  que hace exacto el deshacer y fiables las sesiones posteriores.
- Cuando se guarda el proyecto (y cuando se abre otro resultado para retocar), el resultado retocado se guarda en caché
  con el resultado, para que volver a abrirlo no requiera recalcular nada. Las tomas usadas como orígenes también se
  guardan en caché, adaptadas al lienzo del resultado, para que se lean en vez de decodificarse otra vez. Ocupan unos
  300 MB cada una a 24 MP, así que por encima de 4 GiB (**Preferencias > Caché**) se quitan las usadas hace más tiempo;
  si se vuelve a necesitar una, se adapta de nuevo, a los mismos píxeles.
- Exportar un resultado retocado (pestaña Exportar, `output.save`) lo escribe con sus trazos visibles.
- Un trazo cuyo origen ha salido del proyecto (una toma quitada o que ya no está alineada; un resultado quitado) no se
  puede volver a pintar. Puede que el resultado en pantalla aún lo muestre, pero deshacer, ocultar una capa, exportar y
  volver a abrir sin el resultado en caché vuelven a pintar los trazos sin él. La sección Capas dice qué capa tiene
  trazos afectados y por qué; volver a añadir la toma y alinear de nuevo los recupera.
- Las vistas muestran un resultado a tamaño completo hasta el doble de la textura más grande de la GPU (16384 píxeles
  en la mayoría de las GPU), dividiéndolo en teselas por encima de esa textura; un resultado más grande se muestra
  reducido.
