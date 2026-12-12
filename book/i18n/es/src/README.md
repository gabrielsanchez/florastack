<!-- source: d27585e046de -->
# FloraStack {#florastack}

FloraStack es una aplicación libre y de código abierto de apilado de enfoque. Alinea una serie de fotos enfocadas a
distintas distancias y une las partes nítidas de cada una en una sola imagen, con más profundidad de campo de la que
permite cualquier exposición por sí sola: para fotografía macro, microscopía, fotografía de producto y de paisaje.

![La pestaña Apilar con un mosquito apilado](images/stack.webp)

Se ofrece como aplicación de escritorio, herramienta de línea de comandos y paquete de Python, las tres sobre el mismo
motor, de modo que lo que hace una lo pueden hacer las otras. Funciona en Windows, macOS y Linux, en la GPU cuando una
supera su autoprueba y en la CPU en caso contrario. No envía nada a ninguna parte: ni telemetría, ni estadísticas de
uso, ni informes de fallos, ni comprobaciones de actualizaciones.

## Esta guía {#this-guide}

- La **guía de usuario** empieza por [instalar FloraStack](user/install.md) y [una primera pila](user/first-stack.md),
  y luego explica [los métodos de apilado](user/methods.md) y cada parte de la aplicación, cómo
  [fotografiar una pila](user/shooting.md) que se apile bien y qué hacer cuando un resultado
  [no se ve bien](user/troubleshooting.md).
- La **referencia** (en inglés) enumera [las opciones de la herramienta de línea de comandos](reference/cli.md) y cada
  [comando del motor](reference/commands.md), las operaciones a las que llaman los scripts, la paleta de comandos y los
  clientes MCP.
- La **guía para desarrolladores** (en inglés) es para quienes contribuyen: [cómo está organizado el
  código](dev/architecture.md), las reglas que sigue y cómo [añadir un método de apilado](dev/new-method.md), comprobar
  la calidad y [publicar una versión](dev/packaging.md).

El código fuente, el registro de incidencias y las versiones publicadas están en
[GitHub](https://github.com/gabrielsanchez/florastack). FloraStack se distribuye bajo la licencia MIT o la Apache
License, versión 2.0, a tu elección.

Las fotos de esta guía son recortes y capturas de pantalla de pilas fotografiadas por el responsable del proyecto
(gabrielsanchez) con una OM System OM-1 Mark II y el M.Zuiko 60mm f/2.8 Macro, bajo licencia
[CC BY 4.0](https://creativecommons.org/licenses/by/4.0/).
