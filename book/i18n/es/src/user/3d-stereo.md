<!-- source: 3ed632614099 -->
# Relieves 3D y estéreo sintético {#3d-reliefs-and-synthetic-stereo}

Elige un resultado de **Mapa de profundidad** en la pestaña Exportar y abre **Modelo 3D y estéreo**. Pulsa **Crear la
vista previa 3D** y luego arrastra para girar alrededor, usa la rueda para acercar o alejar, o haz doble clic para
restablecer. El visor usa wgpu con un búfer de profundidad. Cambiar las opciones de la superficie requiere volver a
crear la vista previa. Los botones de exportación usan las opciones actuales.

La coordenada de profundidad es el orden de entrada registrado del resultado: el cero es lo más cercano por defecto.
Activa **Invertir la dirección de la profundidad** para capturas de lejos a cerca. El orden de enfoque por sí solo no
determina la distancia física ni la calibración de la cámara; estos resultados son ilustraciones de la profundidad
relativa, no metrología ni una reconstrucción 3D completa. Las instantáneas de los resultados, incluido el orden de los
bloques, no dependen de los cambios posteriores en el orden de las tomas del proyecto. Se incluye el retoque visible.

**Confianza mínima** quita los píxeles dudosos. El suavizado por caja ponderado por la confianza reduce el ruido de la
profundidad sin recuperar los píxeles enmascarados. Una malla gruesa también omite las celdas que abarcan un píxel
enmascarado. **Salto máximo de profundidad** quita los triángulos que cruzan grandes discontinuidades de profundidad.
**Altura del relieve** es una fracción del lado más largo de la imagen, que es una unidad del modelo; Z positiva apunta
hacia el observador, X a la derecha, Y hacia arriba. Los límites de tamaño de la imagen y de la malla acotan la memoria
y el tamaño de los archivos; la imagen de entrada y los mapas se siguen decodificando a su tamaño original. La malla es
un relieve abierto.

- **GLB** escribe `model.glb`, un contenedor glTF 2.0 con un PNG sRGB incrustado, coordenadas UV y un material de dos
  caras y sin iluminación, que conserva el aspecto de la composición.
- **OBJ** escribe `model.obj`, `material.mtl` y `texture.png`. Mantén juntos los tres archivos. La V de la textura OBJ
  se invierte según su convención de origen abajo a la izquierda; el GLB y el visor usan UV con origen arriba a la
  izquierda.
- **Paralelo** escribe `parallel.png` con el ojo izquierdo primero. **Cruzado** escribe `cross-eyed.png` con el ojo
  derecho primero. **Rojo-cian** escribe `anaglyph.png`, tomando el rojo de la izquierda y el verde y el azul de la
  derecha.
- **GIF oscilante** escribe `rocking.gif`, un recorrido sinusoidal y suave de la cámara que se repite sin fin. En el
  escritorio son por defecto 32 fotogramas a 16 fps. El GIF tiene una paleta de 256 colores por fotograma y una
  temporización en centésimas de segundo.

La base estéreo es una fracción del ancho de la imagen del resultado, de 0 a 0.25. Las vistas convergen en la
profundidad relativa 0.5: `x_view = x - camera_offset * baseline * width * (0.5 - depth)`, con desplazamientos de
cámara de -0.5 (izquierda) y +0.5 (derecha). Los puntos cercanos se mueven a la derecha en el ojo izquierdo y a la
izquierda en el derecho; los lejanos, al revés. El primer plano gana cuando los puntos proyectados se superponen. La
reproyección no puede revelar superficies ocultas: las desoclusiones y las muestras enmascaradas quedan transparentes
en el PNG y negras en el GIF. Mantén pequeña la base para limitar los huecos y la incomodidad estereoscópica.

Todo el trabajo está disponible mediante tareas del motor que se pueden cancelar, incluido el comando genérico `run`
de la herramienta de línea de comandos:

```sh
florastack-cli run specimen.florastack --cmd parallax.mesh --params '{"output":3,"folder":"model","format":"glb","settings":{"confidence":0.5,"smoothing":2}}'
florastack-cli run specimen.florastack --cmd parallax.stereo --params '{"output":3,"folder":"stereo","mode":"cross-eyed","settings":{"baseline":0.04}}'
florastack-cli run specimen.florastack --cmd parallax.animate --params '{"output":3,"folder":"animation","frames":48,"fps":24}'
```

`parallax.preview` devuelve la ruta de una malla texturizada en caché para la aplicación. Todos los comandos de
exportación rechazan los archivos existentes salvo que `overwrite` sea verdadero. Los archivos se preparan antes de
publicarse, después del último punto de cancelación. Elige una carpeta de destino distinta para cada resultado. Estas
exportaciones derivadas no llevan por ahora el archivo complementario de reproducción científica; conserva el proyecto
o una exportación de `export.run` para mantener el registro del procesado.

La prueba de integración del GLB usa el validador oficial de Khronos, fijado en `gltf-validator@2.0.0-dev.3.10`.
Instala Node.js/npm y ejecuta una vez `cargo xtask gltf-validator` para obtenerlo fuera del repositorio.
`cargo xtask ci` y la CI preparan ese recurso antes de las pruebas. Las ejecuciones directas de las pruebas sin él
registran una prueba omitida por falta del recurso. La prueba del validador rechaza tanto los errores como las
advertencias. Otras pruebas comprueban la dirección del paralaje en pilas sintéticas, los huecos por confianza, el
sentido de los triángulos, el empaquetado estéreo, la decodificación y la temporización del GIF, la cancelación y los
parámetros hostiles.
