# The desktop app's Spanish strings (Project Fluent: https://projectfluent.org/): one translation for every region. A
# draft that no one who speaks Spanish has reviewed yet, so LANGUAGES marks it beta (book/src/dev/translating.md).
#
# How it is written: buttons, menu items and commands are infinitives ("Alinear tomas"); explanations are impersonal or
# address the user as "tú". Words that differ between regions are avoided where one is understood everywhere ("equipo",
# "archivo", "riel"). Numbers keep the decimal point. “ ” are the quotation marks.
#
# Glossary:
#   frame               toma (f.); an animation's frames are fotogramas
#   stack, to stack     pila (f.), apilar; stacking: apilado; focus stacking: apilado de enfoque
#   output, result      resultado
#   master frame        toma maestra
#   alignment           alineación; shift, scale, rotation: desplazamiento, escala, rotación
#   framing             encuadre
#   pyramid             pirámide
#   depth map           mapa de profundidad
#   weighted average    promedio ponderado
#   wavelet             wavelet
#   slab                bloque
#   tile                tesela
#   grit                grano (setting-grit, which lessens it when raised: reducción de grano)
#   contrast threshold  umbral de contraste
#   halo                halo
#   focus, in focus     enfoque, enfocado; sharp: nítido; sharpening: nitidez
#   retouch             retoque, retocar
#   brush, stroke, dab  pincel, trazo, toque
#   source              origen
#   layer               capa
#   adjustment          ajuste; a setting is an opción, so that the two aren't confused
#   mask                máscara; feather: calado; subject: sujeto
#   range               rango
#   develop (RAW)       revelar, revelado
#   preset              preajuste
#   job                 tarea
#   preview             vista previa
#   filmstrip           tira de imágenes
#   focusing rail       riel
#   display             pantalla
#   trash               papelera
#   to remove           quitar; to delete for good: eliminar

untitled = Sin título
title-unsaved = { $name } (sin guardar)

## Menus

menu-file = Archivo
menu-edit = Edición
menu-stack = Pila
menu-view = Ver
menu-language = Idioma (Language)
menu-help = Ayuda
menu-recent = Proyectos recientes
menu-recent-none = No hay proyectos recientes
menu-about = Acerca de { $name }

## Actions: menu items, the command palette and Help > Shortcuts

action-new = Nuevo proyecto
action-open = Abrir proyecto…
action-add-frames = Añadir tomas…
action-import-stacks = Importar pilas de una carpeta…
action-import-stacks-web = Importar pilas de archivos…
action-save = Guardar
action-save-as = Guardar como…
action-close = Cerrar proyecto
action-quit = Salir
action-undo = Deshacer
action-undo-named = Deshacer: { $what }
action-redo = Rehacer
action-redo-named = Rehacer: { $what }
action-palette = Paleta de comandos…
action-align = Alinear tomas
action-preview = Vista previa de la pila
action-stack = Apilar tomas
action-cancel-jobs = Cancelar las tareas en curso
action-zoom-fit = Ajustar a la ventana
action-zoom-100 = Zoom al 100%
action-zoom-200 = Zoom al 200%
action-zoom-in = Acercar
action-zoom-out = Alejar
action-next-frame = Toma siguiente
action-previous-frame = Toma anterior
action-remove-frame = Quitar toma
action-toggle-theme = Cambiar entre oscuro y claro
action-shortcuts = Atajos de teclado
action-preferences = Preferencias…
action-brush-smaller = Pincel más pequeño
action-brush-larger = Pincel más grande

## Workflow tabs

tab-stack = Apilar
tab-retouch = Retocar
tab-adjust = Ajustar
tab-export = Exportar
tab-batch = Lotes
tab-capture = Captura
capture-workflow = Usa el horquillado de enfoque de la cámara o un programa de disparo conectado que guarde cada foto en una carpeta vigilada. Las pilas en curso aparecen en el visor.
capture-windows = El control de cámara integrado usa libgphoto2 en Linux y macOS; en Windows, usa el programa de disparo conectado del fabricante de la cámara.
capture-help = Flujo de captura y configuración de dispositivos
capture-input = Carpeta de captura vigilada
capture-output = Carpeta de resultados
capture-preset = Archivo de preajuste o builtin:id
capture-choose-preset = Elegir un preajuste integrado
capture-watch = Vigilar la carpeta y apilar
capture-calculator = Calculadora del paso por difracción
capture-magnification = Ampliación (imagen / objeto)
capture-aperture = Apertura marcada (número f)
capture-pitch = Tamaño de píxel del sensor (µm)
capture-calculate = Calcular el paso
capture-use-step = Usar el paso de riel recomendado
capture-rail = Riel por puerto serie
capture-port = Puerto serie
capture-baud = Velocidad en baudios
capture-arduino = Protocolo de líneas para Arduino casero
capture-marlin = G-code de Marlin (eje X)
capture-zaber = Zaber ASCII (no disponible)
capture-calibration = Micrómetros por paso del controlador
capture-travel = Límite de recorrido desde cero (µm)
capture-zero = Establece un cero físico seguro antes de conectar. Tras una parada hay que volver a conectar en un cero conocido.
capture-connect-rail = Conectar el riel
capture-disconnect-rail = Desconectar el riel
capture-jog = Mover el riel un paso
capture-camera = Cámara y objetivo
capture-focus-note = Desactiva el enfoque automático continuo y no toques el anillo de enfoque. Restablece las marcas después de cualquier movimiento dudoso. Los pulsos del objetivo no tienen una distancia física calibrada.
capture-connect-camera = Conectar la cámara
capture-disconnect-camera = Desconectar la cámara
capture-live-view = Actualizar la vista en directo
capture-near = Enfocar un pulso más cerca
capture-far = Enfocar un pulso más lejos
capture-mark-near = Marcar el punto cercano
capture-mark-far = Marcar el punto lejano
capture-invalidate = Restablecer las marcas del objetivo
capture-frames = Fotos (incluidos los dos extremos del objetivo)
capture-step = Paso del riel (µm, con signo)
capture-settle = Espera tras el movimiento (ms)
capture-timeout = Tiempo límite de la toma externa (ms)
capture-lens = Horquillar entre las marcas del objetivo
capture-controller = Obturador desde el controlador y archivo por conexión
capture-external = Esperar una foto externa en cada posición
capture-built-in = Captura con el control de cámara integrado
capture-start = Capturar la secuencia y apilar
capture-stop = Detener la captura
capture-progress = Tomas apiladas: { $frames }
capture-preset-insect = Macro de insectos
capture-preset-product = Foto de producto
capture-preset-landscape = Paisaje
capture-preset-microscope = Microscopio

## Jobs

job-cancel = Cancelar
job-cancelling = Cancelando…
job-eta = { $stage }, quedan { $time }

## Status line

notice-dismiss = Descartar
notice-saved-as = Guardado como { $path }
notice-no-stacks = No se encontraron pilas en esa carpeta.
notice-no-stacks-web = No se encontraron pilas entre esos archivos.
notice-exported = { $count ->
    [one] Se exportó un archivo
   *[other] Se exportaron { $count } archivos
} a { $folder }
notice-downloaded = { $count ->
    [one] Se descargó un archivo
   *[other] Se descargaron { $count } archivos
}
web-files-too-large = Estos archivos ocupan { $size } GB y la página ya tiene { $held } GB: una página del navegador puede tener { $limit } GB de archivos. Añade menos tomas o más pequeñas (JPEG en lugar de TIFF, por ejemplo), o apílalas en la aplicación de escritorio.
device-gpu = GPU: { $name }
device-cpu = CPU

## Frame list

frames-heading = Tomas
frames-empty = Suelta aquí tomas o una carpeta, o añádelas:
frames-empty-web = Suelta aquí las tomas, o añádelas:
frames-enabled = Usar esta toma en las pilas
frames-check = { $missing ->
    [0] { $changed ->
        [one] El archivo de una toma cambió desde que se añadió.
       *[other] Los archivos de { $changed } tomas cambiaron desde que se añadieron.
    }
    [one] Falta el archivo de una toma{ $changed ->
        [0] .
        [one] , y el de otra cambió.
       *[other] , y los de otras { $changed } cambiaron.
    }
   *[other] Faltan los archivos de { $missing } tomas{ $changed ->
        [0] .
        [one] , y el de otra cambió.
       *[other] , y los de otras { $changed } cambiaron.
    }
}

flag-limit = límite
flag-limit-help = La alineación llegó a un límite (desplazamiento, escala o rotación) y lo habría superado.
flag-low-score = baja coincidencia
flag-low-score-help = La toma coincidió con su vecina menos que la puntuación mínima.
flag-repeating-pattern = patrón repetido
flag-repeating-pattern-help = Un patrón repetido coincide en varios sitios: la alineación puede estar desviada en un periodo.
flag-no-match = sin coincidencia
flag-no-match-help = La toma no comparte ningún detalle con su vecina.
flag-not-refined = sin refinar
flag-not-refined-help = Al refinarla con la toma maestra no coincidió lo suficiente; se mantiene la estimación encadenada.
flag-out-of-focus = desenfocada
flag-out-of-focus-help = La toma no tiene ningún detalle enfocado. Solo se señala: déjala fuera si no aporta nada.
flag-moved = movida
flag-moved-help = Una parte del sujeto se movió respecto a la toma vecina.
flag-off-trend = fuera de tendencia
flag-off-trend-help = El desplazamiento, la escala o la rotación de la toma se aleja mucho de lo que predicen sus vecinas, en una pila que por lo demás cambia de forma gradual de una toma a otra: no está en el orden de enfoque (Ordenar por escala la pone en su sitio), la cámara recibió un golpe o la alineación falló. Reproduce la tira de imágenes en ese punto y deja fuera la toma si no encaja.
frame-master-help = La toma con la que se alinean las demás, elegida por el orden de procesamiento. Haz clic derecho en otra toma para que sea la maestra en su lugar.
frame-master-chosen-help = La toma con la que se alinean las demás, elegida por ti. Haz clic derecho en ella para que la pila vuelva a elegir.
frame-make-master = Usar como toma maestra
tip-make-master = Alinea las demás tomas con esta: se igualan a su brillo y su color. Una pila ya alineada se adapta a ella sin leer las tomas.
frame-master-automatic = Dejar que la pila elija la toma maestra
tip-master-automatic = El orden de procesamiento vuelve a elegir la toma maestra: por defecto, la del extremo estrecho de la pila.

## Stack tab

stack-no-project = Abre un proyecto o añade tomas para empezar.
step-frames = 1. Tomas: { $count }
step-align = 2. Alinear
step-stack = 3. Apilar
stack-align = Alinear
tip-align = Alinea las tomas entre sí y corrige lo que esté marcado en Alineación.
stack-check-frames = Comprobar tomas
tip-check-frames = Lee las tomas para comprobar que todas tienen el mismo tamaño y las usa tal como se capturaron. Vista previa y Apilar lo hacen antes por su cuenta.
align-enabled = Alinear las tomas
tip-align-enabled = Desactívalo para tomas ya alineadas por otro programa, o capturadas sin que nada se moviera y con un objetivo sin respiración de enfoque: se apilan tal como se capturaron, sin el tiempo ni los avisos de la alineación.
stack-preview = Vista previa
stack-run = Apilar tomas
stack-show-preview = Mostrar la vista previa
tip-preview = Apila una versión a un cuarto del tamaño en unos segundos, para ver cómo quedará la pila completa. Al cambiar una opción se hace por su cuenta.
tip-stack = Apila las tomas alineadas a tamaño completo en un resultado nuevo, en segundo plano: mientras tanto puedes seguir cambiando opciones y viendo vistas previas.
align-none = Aún sin alinear.
align-off = La alineación está desactivada: las tomas se apilarán tal como se capturaron.
align-as-shot = { $count ->
    [one] Una toma comprobada, se apila tal como se capturó.
   *[other] { $count } tomas comprobadas, se apilan tal como se capturaron.
}
align-summary = { $aligned } de { $count } tomas alineadas, { $flagged } con avisos, { $rejected } rechazadas.
align-changed = Las opciones de alineación cambiaron desde que se alinearon las tomas: alinéalas de nuevo.
align-develop-changed = Las opciones de revelado cambiaron desde que se alinearon las tomas: alinéalas de nuevo.
align-defects-changed = La máscara de polvo y píxeles calientes cambió desde que se alinearon las tomas: alinéalas de nuevo.
align-moved = El orden de las tomas cambió desde que se alinearon: alinéalas de nuevo.
align-order-changed = El orden de procesamiento cambió: Alinear vuelve a ordenar la pila, sin leer las tomas.
align-out-of-order = { $count ->
    [one] Una toma no está en el orden de su ampliación: la pila no está en el orden de enfoque.
   *[other] { $count } tomas no están en el orden de su ampliación: la pila no está en el orden de enfoque.
}
align-sort = Ordenar por escala
tip-align-sort = Pone las tomas en el orden de su ampliación, que es su orden de enfoque, y las alinea de nuevo. Hasta entonces, cada toma se alinea con una vecina que no es la más cercana en enfoque, y el encuadre estrecho puede conservar el campo de visión de una toma que no es la más estrecha.
align-missing = { $count ->
    [one] Una toma aún no está alineada: alinea de nuevo.
   *[other] { $count } tomas aún no están alineadas: alinea de nuevo.
}
learn-more = Más información
help-title = Ayuda
help-missing = Esta versión de la guía no tiene esa sección.
help-online = Abrir la guía completa en línea (en inglés)

stack-method = Método
method-pyramid = Pirámide
method-depth-map = Mapa de profundidad
method-average = Promedio ponderado
method-wavelet = Wavelet
method-both = Ambos (pirámide y mapa de profundidad)
tip-method-pyramid = Elige el detalle más nítido escala por escala. El mejor método general, y el mejor donde se superponen detalles cercanos y lejanos, como pelos, cerdas y antenas. Puede aumentar un poco el contraste y el ruido.
tip-method-depth-map = Elige cada píxel de la toma donde está más nítido. Conserva los colores y los fondos lisos tal como se capturaron, y necesita un umbral de contraste. El mejor para sujetos sin detalles superpuestos; puede dejar halos en los bordes.
tip-method-average = Mezcla todas las tomas, cada una según su nitidez. Rápido y suave, pero menos nítido que los demás. Úsalo para resultados rápidos o sujetos sencillos.
tip-method-wavelet = Elige el detalle más nítido escala por escala, como la pirámide, y conserva un poco más del detalle más fino, con un ruido parecido. Apila solo en la CPU, varias veces más despacio que la pirámide.
tip-method-both = Crea un resultado de pirámide y otro de mapa de profundidad con las mismas tomas, para compararlos o para retocar uno con el otro.

setting-radius = Radio
setting-smoothing = Suavizado
tip-radius = El tamaño del área, en píxeles, en la que se mide la nitidez. Auméntalo si el ruido se confunde con detalle; redúcelo para conservar detalles finos, como pelos delgados.
tip-smoothing = Lo gradual que es el paso de una toma a la siguiente en el resultado, en píxeles. Auméntalo para ocultar costuras y halos; redúcelo si el detalle fino se ve emborronado.
tip-radius-pyramid = El método de pirámide no tiene radio ni suavizado: elige el detalle escala por escala. Su opción principal, Reducción de grano, está en Opciones avanzadas.
tip-radius-wavelet = El método wavelet no tiene radio ni suavizado: elige el detalle escala por escala. Sus opciones están en Opciones avanzadas.

align-terms = Alineación
align-shift = Desplazamiento
align-scale = Escala
align-rotation = Rotación
align-brightness = Brillo
tip-align-shift = Corrige las tomas que se movieron hacia los lados o en vertical. Déjalo activado salvo que la cámara estuviera totalmente fija y el sujeto no pueda moverse.
tip-align-scale = Corrige el cambio de ampliación al variar el enfoque (respiración de enfoque) o al mover la cámara con un riel. Déjalo activado para la mayoría de las pilas.
tip-align-rotation = Corrige las tomas que giraron un poco. Desactívalo para pilas hechas con un riel, que no puede girar, para que la alineación sea más rápida y estable.
tip-align-brightness = Iguala el brillo de cada toma al de la maestra, para luces que parpadean o una exposición que fue variando.
align-white-balance = Balance de blancos
tip-align-white-balance = Iguala el color de cada toma al de la maestra, para archivos JPEG con balance de blancos automático o luz que cambia de color. Cambia el color, no el brillo.

setting-framing = Encuadre
framing-narrow = Estrecho
framing-wide = Amplio
framing-common = Común
tip-framing-narrow = Recorta al campo de visión del extremo estrecho de la pila: todas las tomas cubren todos los píxeles. La opción segura por defecto.
tip-framing-wide = Conserva el campo de visión más amplio: los bordes salen de menos tomas, y las partes que ninguna toma cubre son transparentes.
tip-framing-common = Recorta a lo que cubren todas las tomas una vez alineadas.

advanced = Opciones avanzadas
setting-grit = Reducción de grano
tip-grit = Cuánto se mezcla el detalle más fino de las tomas más nítidas, en vez de tomarlo solo de la más nítida. Auméntala para reducir el ruido moteado en zonas lisas; redúcela para una textura fina más definida.
setting-range-limit = Límite de rango
tip-range-limit = Mantiene cada píxel dentro del brillo que las tomas tienen en ese punto, lo que evita los halos y excesos que puede producir el método de pirámide. Redúcelo solo para dejar que aumente el contraste.
setting-levels = Niveles
tip-levels = Cuántas escalas de detalle tiene la pirámide (0 lo decide según el tamaño de la imagen). Rara vez hace falta cambiarlo.
setting-tone = Tonos
tone-compress = Comprimir
tone-clip = Recortar
tone-keep = Sin recortar
tip-tone = Qué pasa con los pocos valores que la pirámide lleva más allá del blanco o del negro: se comprimen de forma suave, se recortan o se conservan para editarlos después en un archivo de 32 bits.
setting-decisions = Decisiones
decisions-luminance = Por luminancia
decisions-channels = Por canal
tip-decisions = Si el detalle más nítido se elige una vez para todos los colores o por separado para cada canal de color. Por canal puede ayudar con los bordes de color, pero puede alterar los colores.
setting-noise-floor = Nivel de ruido
tip-noise-floor = Cuánto ruido tienen las tomas, en porcentaje del blanco (0 lo desactiva). El detalle fino más débil que esto se trata como ruido y se mezcla de varias tomas en vez de tomarlo de la más ruidosa. Auméntalo para tomas con ISO alto; si es demasiado alto, suaviza el detalle fino.
setting-window = Ventana
window-small = 3 px
window-large = 5 px
tip-window = En cuántos píxeles de ancho mide el detalle el método wavelet. 3 sigue mejor el detalle fino; 5 ignora más ruido.
setting-lowpass = Tonos generales
lowpass-focus = De las tomas nítidas
lowpass-average = Promedio
lowpass-select = La toma más elegida
tip-lowpass = De dónde saca el método wavelet los tonos amplios: de las tomas enfocadas en cada punto (por defecto), del promedio de todas las tomas (que puede aclarar objetos oscuros) o de la toma elegida más veces (que puede dejar manchas en fondos lisos).
setting-wavelet = Filtro
wavelet-bior22 = Bior 2.2
wavelet-db2 = Daubechies 2
tip-wavelet = El filtro wavelet. Bior 2.2, el predeterminado, es simétrico y mantiene los bordes en su sitio; Daubechies 2 es una alternativa para comparar.
setting-consistency = Filtro de coherencia
tip-consistency = Sustituye las elecciones aisladas de una toma, que produce el ruido, por la toma elegida a su alrededor. Déjalo activado.
setting-power = Potencia
tip-power = Con cuánta fuerza domina la toma más nítida en la mezcla. Auméntala para un resultado más definido, redúcela para uno más suave.
threshold-when-stacking = Su umbral de contraste se elige al apilar.

align-heading = Alineación
align-refine = Refinar con la toma maestra
tip-align-refine = Alinea de nuevo cada toma directamente con la maestra, para que los errores pequeños no se acumulen en una pila larga, y conserva una toma que coincide con la maestra aunque su vecina la hubiera rechazado. Ayuda sobre todo en pilas poco profundas de tomas parecidas.
align-max-shift = Desplazamiento máximo (%)
align-max-scale = Cambio de escala máximo (%)
align-max-rotation = Rotación máxima (°)
tip-align-limits = Cuánto puede mover, escalar o girar la alineación una toma respecto a la maestra. Aumenta un límite si hay tomas señaladas por alcanzarlo.
align-min-score = Coincidencia mínima
tip-align-min-score = Cuánto debe coincidir una toma con su vecina para darla por alineada, de 0 a 1. Redúcela para pilas difíciles con poco detalle.
align-reject = Rechazar las tomas fallidas
tip-align-reject = Deja fuera las tomas cuya alineación falló o llegó a un límite. Si está desactivado, solo se señalan.
align-resolution = Resolución de alineación
tip-align-resolution = El tamaño, en píxeles, al que se reducen las tomas para alinearlas. La alineación ya es más precisa que un píxel; los valores más altos tardan más y mejoran poco.
align-automatic-order = Empezar por el extremo estrecho
tip-align-automatic-order = Alinea desde el extremo de la pila con el campo de visión más estrecho, para que todas las tomas cubran el resultado.
align-reverse-order = Invertir el orden
tip-align-reverse-order = Procesa la pila desde el otro extremo.
align-min-sharp = Límite de desenfoque
tip-align-min-sharp = Señala las tomas con menos detalle enfocado que esto, como las borrosas del principio y el final de una pila, para que puedas dejarlas fuera.
align-min-motion = Movimiento mínimo señalado (px)
tip-align-min-motion = Señala las tomas en las que una parte del sujeto se movió al menos estos píxeles respecto a la toma anterior, donde la toma está enfocada.
align-detect-defects = Detectar polvo y píxeles calientes
tip-align-detect-defects = Busca el polvo y los píxeles calientes que están en el mismo sitio en todas las tomas y los borra antes de alinear.
stack-reset = Restablecer las opciones de apilado
align-reset = Restablecer las opciones de alineación
threshold-title = Umbral de contraste
threshold-text = Las zonas en negro están por debajo del umbral: son demasiado lisas o borrosas para saber qué toma es la más nítida, así que su profundidad se rellena con la de alrededor. Auméntalo hasta que el ruido y el fondo liso se vuelvan negros y el detalle del sujeto siga visible.
threshold-auto = Automático
threshold-percentile = Percentil
threshold-level = Nivel
tip-threshold-mode = Automático elige un umbral según la imagen; Percentil rellena al menos ese porcentaje de la imagen; Nivel fija el contraste directamente.
tip-threshold = Arrastra para subir o bajar el umbral; la imagen lo sigue.
threshold-measuring = Midiendo el enfoque…
threshold-below = El { $share }% de la imagen está por debajo del umbral.
threshold-continue = Continuar

outputs-heading = Resultados
output-compare = Comparar
tip-compare = Elige dos resultados para compararlos uno al lado del otro o con una línea divisoria.
compare-split = Dividido
compare-side = Lado a lado
compare-hint = Elige dos resultados para compararlos.
made-auto = umbral automático
made-percentile = rellena el { $value }%
made-level = umbral { $value }

## Filmstrip

film-play = Reproducir
film-stop = Detener
film-as-shot = Sin alinear
film-aligned = Con alineación
film-crop = Recorte al 100%
film-crop-make = Recortar al 100%
tip-film-crop = Lee todas las tomas a tamaño completo y recorta, alineada, la zona que muestra el visor, para que la tira de imágenes reproduzca movimientos de unos pocos píxeles que las vistas previas pequeñas ocultan. Tarda más o menos lo mismo que leer las tomas una vez.
tip-film-crop-play = Reproduce los recortes al 100% en vez de las vistas previas pequeñas.
tip-film = Arrastra arriba y abajo sobre las miniaturas para reproducir la pila toma a toma y ver qué se movió entre ellas. Escape vuelve al visor.
film-thumbnail = Vista previa de { $name }
tip-film-as-shot = Reproduce las tomas tal como se capturaron, sin alinear: las correcciones de la alineación se ven entonces como movimiento.
film-caption = Toma { $index } de { $count }: { $name } ({ $how })
quality-master = maestra
quality-rejected = rechazada
quality-score = coincidencia { $score }
quality-tip = Coincidencia { $score } · desplazamiento { $x }, { $y } px · escala { $scale }% · rotación { $rotation }° · brillo ×{ $gain }
quality-tip-white-balance = Balance de blancos: rojo ×{ $red } · verde ×{ $green } · azul ×{ $blue }

## Retouch tab

retouch-nothing = Primero apila las tomas: el retoque pinta sobre un resultado.
retouch-output = Resultado
retouch-pick-output = Elige un resultado
retouch-opening = Abriendo el resultado para retocarlo…
retouch-repainting = Cargando los orígenes para volver a pintar los trazos…
retouch-hint = Elige un resultado para retocar en el panel de la derecha.
retouch-layers = Capas
retouch-no-layers = Aún no hay capas: el primer trazo crea una.
retouch-layer = { $name } ({ $strokes ->
    [one] un trazo
   *[other] { $strokes } trazos
})
retouch-left-out = { $strokes ->
    [one] Un trazo de { $layer } pinta
   *[other] { $strokes } trazos de { $layer } pintan
} desde { $why ->
    [frame-removed] la toma { $source }, que se quitó del proyecto
    [frame-not-aligned] la toma { $source }, que la alineación ya no tiene
   *[output-removed] el resultado { $source }, que se quitó
}: { $strokes ->
    [one] se deja
   *[other] se dejan
} fuera cuando los trazos se vuelven a pintar.
tip-left-out = El resultado que ves puede conservar aún estos trazos, pintados cuando su origen existía. Deshacer, ocultar una capa y exportar vuelven a pintar los trazos, sin ellos; si añades de nuevo la toma y alineas otra vez, vuelven.
tip-layer-visible = Mostrar u ocultar los trazos de esta capa.
tip-layer-active = Los trazos van a esta capa.
retouch-add-layer = Añadir capa
retouch-remove-layer = Quitar capa
retouch-source = Origen
retouch-standin = Origen: vista previa mientras se carga la toma
retouch-source-frame = Toma: { $name }
retouch-source-output = Resultado: { $name }
retouch-source-none = Aún no hay origen: elige una toma o un resultado, o haz Ctrl+clic en el resultado.
retouch-source-loading = Cargando el origen…
retouch-frame = Toma
retouch-other-output = Otro resultado
retouch-pick = Elegir…
retouch-follow = Seguir la toma más nítida
tip-follow = Mientras el puntero descansa en un punto del resultado, el origen pasa a ser la toma donde ese punto está más nítido.
retouch-jump-hint = Haz Ctrl+clic en un punto del resultado para usar la toma donde está más nítido.
retouch-map = Localizar las tomas más nítidas
tip-map = Mide una vez el enfoque de las tomas, para que al hacer clic en un punto se pueda saltar a la toma donde está más nítido.
retouch-mapping = Localizando las tomas más nítidas…
retouch-brush = Pincel
brush-details = Detalles
brush-pixels = Píxeles
brush-darken = Oscurecer
brush-lighten = Aclarar
brush-eraser = Borrador
tip-brush-details = Pinta el detalle del origen, con el brillo y el color igualados al resultado para que los trazos se integren, y con un borde duro donde hay detalle fino. El pincel para la mayoría de los retoques.
tip-brush-pixels = Pinta el origen exactamente como es, con la dureza que elijas.
tip-brush-darken = Pinta el origen solo donde es más oscuro que el resultado: cerdas o pelos oscuros sobre un fondo claro.
tip-brush-lighten = Pinta el origen solo donde es más claro que el resultado: pelos claros sobre un fondo oscuro.
tip-brush-eraser = Recupera el resultado tal como se apiló.
brush-size = Tamaño
tip-brush-size = El diámetro del pincel, en píxeles del resultado. [ y ] lo hacen más pequeño y más grande.
brush-hardness = Dureza
tip-brush-hardness = Qué parte del pincel pinta por completo antes de que el borde se desvanezca: baja para un borde suave que se integra, alta para uno definido.
brush-opacity = Opacidad
tip-brush-opacity = Con cuánta fuerza pinta un trazo.
brush-pressure = Usar la presión del lápiz
tip-brush-pressure = La presión de un lápiz hace más pequeño el pincel, donde el sistema informa de ella (Windows).
retouch-boost = Aumento de brillo
tip-boost = Muestra las dos imágenes más claras, para trabajar en zonas oscuras. Solo cambia lo que ves, no el resultado.

## Export tab

export-nothing = Primero apila las tomas: cada pila es un resultado que se puede exportar.
export-settings = Opciones de exportación
export-format = Formato
tip-export-format = TIFF para editar; PNG para la web sin pérdida; JPEG para compartir; DNG para revelar la pila como un archivo RAW; OpenEXR para composición, en 32 bits flotante.
export-depth = Profundidad de bits
tip-export-depth = 16 bits conservan los degradados suaves al editar después; 8 bits bastan para una imagen final; 32 bits flotante conserva todos los valores y el rango ampliado; 16 bits flotante conserva el rango ampliado en un archivo de más o menos la mitad de tamaño, con unas tres cifras de precisión.
export-depth-8 = 8 bits
export-depth-16 = 16 bits
export-depth-32 = 32 bits flotante
export-depth-16-float = 16 bits flotante
export-compression = Compresión
tip-tiff-compression = Deflate y LZW no pierden nada y dan archivos más pequeños; los archivos sin comprimir se abren en cualquier programa.
tip-exr-compression = ZIP va bien para la mayoría de las imágenes; PIZ, para las que tienen ruido; ninguna pierde nada.
tip-dng-compression = JPEG sin pérdida (archivos de 16 bits) y Deflate (archivos de 32 bits flotante) dan archivos más pequeños sin perder nada.
compression-none = Ninguna
compression-deflate = Deflate
compression-lzw = LZW
compression-zip = ZIP
compression-zips = ZIP, línea a línea
compression-piz = PIZ
compression-rle = RLE
compression-lossless-jpeg = JPEG sin pérdida
export-exr-half = Flotantes de 16 bits
tip-exr-half = Flotantes de 16 bits: la mitad de tamaño, con menos precisión.
export-jpeg-quality = Calidad
tip-jpeg-quality = De 90 a 95 para una imagen que quieras conservar, de 75 a 85 para la web.
export-subsampling = Detalle de color
tip-jpeg-subsampling = El detalle de color completo (4:4:4) conserva los bordes finos de color; 4:2:0 da archivos más pequeños.
subsampling-444 = Completo (4:4:4)
subsampling-422 = Mitad en horizontal (4:2:2)
subsampling-420 = Un cuarto (4:2:0)
export-dng-look = Aspecto
tip-dng-look = Procesado conserva los colores como los tiene la pila; sin procesar los deja al programa de revelado RAW.
dng-look-rendered = Procesado
dng-look-raw = Sin procesar
export-dng-preview = Incluir una vista previa
tip-dng-preview = Una imagen pequeña al principio del archivo, que los exploradores de archivos muestran sin revelarlo.
export-extended-range = Conservar el rango ampliado
tip-extended-range = Conserva los valores de la pila más allá del negro y del blanco, antes de llevarlos al rango normal, para editar en flotante. Solo los archivos flotantes pueden guardarlos.
export-profile = Perfil de color
export-profile-input = Conservar el perfil de las tomas
tip-profile-input = El perfil con el que se capturaron o exportaron las tomas, incluido en el archivo.
export-profile-srgb = sRGB
tip-profile-srgb = Los colores de la web y de la mayoría de las pantallas: la opción más segura para compartir.
export-profile-pro-photo = Gama amplia (ProPhoto RGB)
export-profile-rec2020 = Gama amplia (Rec. 2020)
tip-profile-wide = Conserva colores saturados que no caben en sRGB, para editar; convierte a sRGB antes de compartir.
export-metadata = Copiar los metadatos de la toma
tip-export-metadata = La cámara, el objetivo, la exposición, la fecha, el lugar y las palabras clave de la toma, en el archivo.
tip-metadata-frame = La toma, contada desde 1 en el orden de la lista de tomas, cuyos metadatos recibe el archivo.
export-template = Nombre del archivo
tip-export-template = El nombre del archivo sin su extensión. Los campos de abajo se sustituyen por su valor.
export-tokens = Campos: { $tokens }
export-alongside = Exportar también
export-depth-map = Mapa de profundidad
tip-export-depth-map = En qué toma está más nítido cada punto, como un TIFF gris de 16 bits junto al resultado: para máscaras y 3D.
export-confidence-map = Mapa de confianza
tip-export-confidence-map = Lo seguro que es el mapa de profundidad en cada punto, como un TIFF gris de 16 bits junto al resultado.
export-maps-none = Solo los resultados de mapa de profundidad tienen un mapa de profundidad y un mapa de confianza.
export-aligned-frames = Tomas alineadas
tip-export-aligned-frames = Cada toma tal como se alineó sobre el lienzo del resultado, como archivos TIFF de 16 bits en una carpeta propia: para retocar en otros programas.
export-aligned-as-output = En el formato del resultado
tip-export-aligned-as-output = Escribe las tomas alineadas con el formato, la profundidad de bits, la compresión y el perfil de color elegidos arriba para el resultado, en vez de como TIFF de 16 bits: como JPEG para echarles un vistazo, por ejemplo.
export-pick = Elige un resultado para exportar.
export-estimate = { $size } en { $files ->
    [one] un archivo
   *[other] { $files } archivos
}
export-estimate-about = Unos { $size } en { $files ->
    [one] un archivo
   *[other] { $files } archivos
}
tip-export-estimate = El tamaño de los archivos comprimidos depende de la imagen: el del archivo principal se mide en unos recortes del resultado, lo que tarda un momento, así que es aproximado, no exacto; el de los archivos que lo acompañan es una suposición.
export-overwrite = Reemplazar los archivos que existan
tip-export-overwrite = Si está desactivado, una exportación que reemplazaría un archivo se detiene y dice cuál.
export-run = Exportar…
tip-export-run = Escribe el resultado, y lo que lo acompaña, en la carpeta que elijas.
export-remove = Quitar resultado

## Presets

menu-presets = Preajustes
presets-built-in = Preajustes integrados
presets-apply-file = Aplicar un archivo de preajuste…
presets-save = Guardar como preajuste…
presets-save-title = Guardar como preajuste
preset-apply-title = Aplicar { $name }
preset-apply-groups = Las opciones que se toman de él:
preset-apply = Aplicar
preset-name = Nombre
preset-description = Descripción
preset-save-groups = Las opciones que se guardan:
preset-complete = Todas las opciones, también las predeterminadas
tip-preset-complete = Si está activado, aplicar el preajuste da estas opciones tenga lo que tenga el proyecto. Si no, contiene solo lo que cambiaste y se superpone a las demás opciones.
preset-save = Guardar…
preset-group-develop = Revelado RAW
preset-group-align = Alineación
preset-group-stack = Apilado
preset-group-output = Exportación
notice-preset-applied = Se aplicó { $name }.
notice-preset-saved = Preajuste guardado como { $path }
notice-preset-empty = { $name } no contiene ninguna opción.

## Batch tab

batch-intro = Apila todas las pilas de una carpeta (una carpeta con carpetas de pilas, o una sola carpeta de tomas que se separa en pilas) en proyectos y archivos, según las opciones de exportación del preajuste, con un resumen.
batch-input = Carpeta de pilas
batch-output = Carpeta de resultados
batch-preset = Preajuste
batch-preset-file = Un archivo de preajuste
batch-preset-path = Archivo de preajuste
batch-method = Método: { $method } (como en la pestaña Apilar)
batch-run = Procesar el lote

## Preferences

prefs-title = Preferencias
prefs-memory = Memoria
prefs-memory-suggested = Usar la sugerida
prefs-memory-installed = Este equipo tiene { $installed } GB; se sugieren { $suggested } MiB.
prefs-memory-unknown = No se sabe cuánta memoria hay instalada; se sugieren { $suggested } MiB.
prefs-memory-help = El apilado mantiene su trabajo en la memoria hasta este límite. Más allá, el trabajo va a la carpeta de caché en el disco: es más lento, pero las pilas grandes nunca se quedan sin memoria. Un cuarto de la memoria instalada deja el resto para el sistema y tus demás programas.
prefs-compute = Procesamiento
prefs-device-auto = La GPU si supera su prueba; si no, la CPU
tip-device-auto = La tarjeta gráfica apila si calcula lo mismo que la CPU, lo que se comprueba al iniciar FloraStack.
prefs-device-cpu = Solo la CPU
tip-device-cpu = Nunca la tarjeta gráfica: para cuando su controlador funciona mal.
prefs-device-gpu = Cualquier GPU, también las emuladas por software
tip-device-gpu = Las GPU emuladas por software calculan bien, pero más despacio que la CPU: para pruebas.
prefs-test-gpu = Probar la GPU
tip-test-gpu = Repite ahora la prueba de la GPU: después de actualizar el controlador, por ejemplo.
prefs-gpu-passed = La GPU superó la prueba: { $name }
prefs-gpu-unused = Apila la CPU: { $reason }
prefs-cache = Caché
prefs-cache-help = Aquí van los proyectos temporales y el trabajo que supera la memoria de arriba. Los proyectos temporales creados antes se quedan donde están.
prefs-cache-projects = Proyectos temporales
prefs-cache-tiles = Trabajo del apilado en el disco
prefs-cache-project = Caché del proyecto abierto
prefs-cache-sources = Tomas adaptadas para el retoque (en la caché del proyecto)
prefs-source-limit = Conservar las tomas adaptadas para el retoque hasta
tip-source-limit = Una toma usada como origen del retoque se conserva adaptada al resultado, con toda su precisión (unos 300 MB para 24 MP), para que volver a elegirla sea rápido. Por encima de este límite se quitan las que llevan más tiempo sin usarse; se adaptan de nuevo cuando hacen falta, y nada de lo pintado cambia.
prefs-cache-clean = Limpiar
prefs-orphan-days = Ofrecer enviar a la papelera los proyectos sin nombre tras
prefs-days = {" "}días
tip-orphan-days = Los proyectos a los que nunca diste nombre se quedan en la carpeta de caché. Cuando uno lleva este tiempo sin usarse, se te pregunta al iniciar si quieres enviarlo a la papelera. Nada se va sin tu permiso.
prefs-temporary-limit = Conservar los proyectos sin nombre hasta
prefs-no-limit = sin límite
tip-temporary-limit = Cuando los proyectos a los que nunca diste nombre ocupan más que esto, al iniciar también se ofrece enviar a la papelera los que llevan más tiempo sin usarse, tengan la edad que tengan: el abierto y el último usado se quedan siempre. Nada se va sin tu permiso. 0 para no poner límite.
drive-removable = La carpeta de caché está en una unidad extraíble: lo que se envíe a la papelera desde ahí puede eliminarse para siempre.
drive-network = La carpeta de caché está en una unidad de red: lo que se envíe a la papelera desde ahí puede eliminarse para siempre.
tip-cache-clean = Quita lo que dejaron en el disco los apilados que se interrumpieron por un fallo.
prefs-autosave = Guardado automático
prefs-minutes = {" "}min
prefs-autosave-help = después del primer cambio sin guardar; 0 para nunca.
prefs-appearance = Apariencia
prefs-theme = Tema
prefs-theme-dark = Oscuro
prefs-theme-light = Claro
prefs-language = Idioma
language-system = El del sistema ({ $name })
language-beta = { $name } (beta)
prefs-display = Perfil de la pantalla
prefs-display-automatic = Automático
tip-display-automatic = El perfil que tu sistema tiene para la pantalla donde está la ventana; se vuelve a consultar cuando la ventana pasa a otra pantalla.
prefs-display-srgb = sRGB
tip-display-srgb = Mostrar las imágenes como sRGB, sea cual sea la pantalla.
prefs-display-file = Archivo de perfil
tip-display-file = Un archivo de perfil ICC que se usa en todas las pantallas, como el que creó tu programa de calibración.
prefs-display-help = Cómo se preparan los colores del visor para tu monitor. Donde el sistema gestiona él mismo los colores (la administración automática del color o HDR de Windows), el visor envía sRGB y deja que el sistema lo convierta.
display-profile-using = Las imágenes se muestran con { $name }.
display-srgb-chosen = Las imágenes se muestran como sRGB.
display-srgb-system = Las imágenes se muestran como sRGB: el sistema las convierte para esta pantalla.
display-srgb-none = Las imágenes se muestran como sRGB: esta pantalla no tiene perfil.
display-srgb-unusable = Las imágenes se muestran como sRGB: no se puede usar el perfil de la pantalla ({ $reason }).
prefs-privacy = Privacidad
prefs-no-telemetry = { $name } no envía nada a ninguna parte: ni telemetría, ni estadísticas de uso, ni informes de fallos, ni consultas de actualizaciones. Tus fotos y tus preferencias se quedan en este equipo.
prefs-ok = Aceptar

## The viewer

view-hint = Suelta aquí tomas, una carpeta o un proyecto.
view-hint-web = Suelta aquí las tomas.
view-loading = Cargando…
drop-hint = Suelta para abrir o añadir

## Banners

orphans-found = { $count ->
    [one] Un proyecto temporal que no usas desde hace tiempo ocupa
   *[other] { $count } proyectos temporales que no usas desde hace tiempo ocupan
} { $size } MB.
orphans-trash = Enviar a la papelera
orphans-keep = Conservar

## Dialogs

cancel = Cancelar
close = Cerrar
browse = Examinar…
unsaved-title = Cambios sin guardar
unsaved-text = El proyecto tiene cambios sin guardar.
unsaved-save = Guardar
unsaved-discard = No guardar
save-as-name = Nombre
save-as-folder = En la carpeta
save-as-save = Guardar
about-version = Versión { $version }
about-text = Apilado de enfoque libre y de código abierto. Con licencia MIT o Apache 2.0.
stacks-title = Pilas encontradas
stacks-found = { $count } pilas en esa carpeta. Elige la que quieras añadir:
stacks-found-web = { $count } pilas entre esos archivos. Elige la que quieras añadir:
stacks-stack = { $first } y las siguientes, { $count } tomas

## Command palette

palette-hint = Escribe un comando o una acción…
palette-parameters = Parámetros:
palette-json = Editar como JSON
palette-json-tip = Escribe los parámetros como JSON en lugar del formulario, o vuelve al formulario.
palette-form-invalid = Un campo JSON no es válido: corrígelo primero.
palette-run = Ejecutar
palette-back = Atrás
palette-nothing = No hay coincidencias.

## Scientific export and annotation controls

export-scientific = Datos científicos y anotaciones
export-calibrated-depth = Profundidad calibrada (TIFF flotante, µm)
export-known-step = Se conoce el paso de captura
export-z-step = Paso con signo
export-z-origin = Z de la primera captura
export-z-convention = Z sigue el orden de captura registrado, incluidas las tomas desactivadas o rechazadas. Los pasos negativos invierten el recorrido.
export-contribution-maps = Mapas de contribución de cada toma
export-alignment-csv = CSV con los parámetros de alineación
export-sidecar-always = Cada exportación incluye un archivo JSON complementario con las opciones, la versión y los hashes de los archivos de entrada.
export-calibration = Calibración del objetivo o de la ampliación
calibration-none = Sin calibración
calibration-master = Mide los píxeles por micrómetro en la imagen de la toma maestra de la alineación. La escala del lienzo se aplica automáticamente.
calibration-name = Nombre del perfil
calibration-profile = Perfil de calibración
calibration-ppm = Píxeles por micrómetro
calibration-save = Guardar y usar la calibración
calibration-delete = Eliminar el perfil
export-annotations = Incluir las capas de anotaciones
annotation-remove = Quitar capa
annotation-white = Tinta blanca
annotation-text-size = Altura del texto (px)
annotation-auto-length = Longitud de escala automática
annotation-position = Posición
annotation-top-left = Arriba a la izquierda
annotation-top-right = Arriba a la derecha
annotation-bottom-left = Abajo a la izquierda
annotation-bottom-right = Abajo a la derecha
annotation-style = Estilo de la barra
annotation-solid = Sólida
annotation-bracket = Con topes
annotation-x = Posición horizontal
annotation-y = Posición vertical
annotation-add-scale = Añadir barra de escala
annotation-scale-name = Barra de escala
annotation-label = Texto de la etiqueta
annotation-add-label = Añadir etiqueta de texto
parallax-title = Modelo 3D y estéreo
parallax-relative = Profundidad de enfoque relativa; inviértela si la primera toma es la más lejana. Las superficies ocultas quedan como huecos.
parallax-confidence = Confianza mínima
parallax-smoothing = Suavizado de la profundidad
parallax-reverse = Invertir la dirección de la profundidad
parallax-relief = Altura del relieve
parallax-baseline = Base estéreo
parallax-jump = Salto máximo de profundidad
parallax-resolution = Límite de tamaño de la imagen
parallax-grid = Límite de la malla
parallax-frames = Fotogramas de la animación
parallax-fps = Fotogramas por segundo
parallax-view = Crear la vista previa 3D
parallax-show = Mostrar el relieve 3D
parallax-orbit = Arrastra para girar, usa la rueda para acercar o alejar, y haz doble clic para restablecer.
parallax-glb = Exportar GLB…
parallax-obj = Exportar OBJ…
parallax-parallel = Exportar par paralelo…
parallax-cross = Exportar par cruzado…
parallax-anaglyph = Exportar anaglifo rojo-cian…
parallax-animation = Exportar GIF oscilante…
parallax-exported = Exportación de paralaje terminada.
relief-gpu-needed = El visor 3D necesita un renderizador wgpu.

## The Adjust tab

adjust-nothing = Primero apila las tomas: los ajustes se aplican a un resultado.
adjust-output = Resultado
adjust-pick-output = Elige un resultado
adjust-opening = Abriendo el resultado para ajustarlo…
adjust-hint = Elige un resultado para ajustar en el panel de la derecha.
adjust-before = Antes
tip-adjust-before = Muestra el resultado tal como se apiló, sin sus ajustes ni su recorte, para comparar.
adjust-show-mask = Mostrar máscara
tip-adjust-show-mask = Tiñe de rojo la zona de la máscara seleccionada.
adjust-reset = Restablecer todo
tip-adjust-reset = Quita todos los ajustes y máscaras de este resultado, en un solo paso que Deshacer revierte.
adjust-geometry = Recortar y girar
adjust-rotate-left = Girar a la izquierda
tip-adjust-rotate-left = Gira la imagen un cuarto de vuelta en sentido antihorario.
adjust-rotate-right = Girar a la derecha
tip-adjust-rotate-right = Gira la imagen un cuarto de vuelta en sentido horario.
adjust-mirror-horizontal = Reflejar en horizontal
tip-adjust-mirror-horizontal = Intercambia la izquierda y la derecha.
adjust-mirror-vertical = Reflejar en vertical
tip-adjust-mirror-vertical = Intercambia la parte de arriba y la de abajo.
adjust-straighten = Enderezar
tip-adjust-straighten = Gira la imagen un ángulo pequeño, en sentido horario al aumentar, y conserva la parte más grande sin esquinas vacías.
adjust-crop = Recortar
tip-adjust-crop = Muestra la imagen completa con un marco alrededor de la parte que se conserva.
adjust-ratio = Proporción
adjust-ratio-free = Libre
adjust-ratio-original = Original
adjust-crop-done = Listo
tip-adjust-crop-done = Muestra la imagen recortada. Enter y Escape también lo hacen.
adjust-crop-reset = Restablecer el recorte
tip-adjust-crop-reset = Vuelve a conservar la imagen completa, sin enderezar.
adjust-crop-hint = Arrastra las esquinas y los lados del marco para cambiar su tamaño, o su interior para moverlo.
adjust-light = Luz
adjust-color = Color
adjust-detail = Detalle
adjust-exposure = Exposición
tip-adjust-exposure = Brillo en pasos: +1 es el doble de claro.
adjust-contrast = Contraste
tip-adjust-contrast = Separa los tonos alrededor del gris medio, o los acerca.
adjust-highlights = Altas luces
tip-adjust-highlights = Brillo de los tonos claros; al bajarlo se recupera su detalle.
adjust-shadows = Sombras
tip-adjust-shadows = Brillo de los tonos oscuros; al subirlo se aclaran.
adjust-whites = Blancos
tip-adjust-whites = Mueve el punto blanco.
adjust-blacks = Negros
tip-adjust-blacks = Mueve el punto negro.
adjust-temperature = Temperatura
tip-adjust-temperature = Más cálido (al subir) o más frío (al bajar) que el resultado tal como se apiló.
adjust-tint = Matiz
tip-adjust-tint = Magenta (al subir) o verde (al bajar).
adjust-vibrance = Intensidad
tip-adjust-vibrance = Saturación que respeta los colores ya saturados. Solo para la imagen completa.
adjust-saturation = Saturación
tip-adjust-saturation = Saturación de todos los colores por igual; al mínimo queda en blanco y negro.
adjust-texture = Textura
tip-adjust-texture = Contraste del detalle fino y de la textura de las superficies.
adjust-clarity = Claridad
tip-adjust-clarity = Contraste del detalle de tamaño medio: más fuerza al subir, más suavidad al bajar.
adjust-dehaze = Borrar neblina
tip-adjust-dehaze = Quita la neblina, o la añade.
adjust-sharpening = Nitidez
tip-adjust-sharpening = Cuánta nitidez se da a la imagen.
adjust-sharpen-radius = Radio
tip-adjust-sharpen-radius = El tamaño del detalle sobre el que actúa la nitidez, en píxeles.
adjust-sharpen-detail = Detalle
tip-adjust-sharpen-detail = Cuánto favorece la nitidez al detalle fino frente a los bordes.
adjust-sharpen-masking = Enmascaramiento
tip-adjust-sharpen-masking = Limita la nitidez a los bordes y respeta las zonas lisas.
adjust-noise-reduction = Reducción de ruido
tip-adjust-noise-reduction = Suaviza el ruido de luminancia.
adjust-noise-detail = Detalle
tip-adjust-noise-detail = Cuánto detalle conserva la reducción de ruido.
adjust-color-noise = Ruido de color
tip-adjust-color-noise = Suaviza las motas de color.
adjust-masks = Máscaras
adjust-no-masks = No hay máscaras: los controles de arriba ajustan la imagen completa.
tip-adjust-mask-visible = Muestra u oculta los ajustes de la máscara.
adjust-mask-unnamed = Máscara { $id }
adjust-add-mask = Añadir máscara
adjust-remove-mask = Quitar máscara
adjust-shape-subject = Zonas nítidas
adjust-shape-background = Zonas borrosas
adjust-shape-object = Sujeto (IA)
adjust-shape-described = Descripción (IA)
adjust-object-hint = Haz clic en el sujeto en la imagen para seleccionarlo con el modelo de IA.
adjust-shape-ai-background = Fondo (IA)
adjust-ai = Selección con IA
adjust-model-missing = La selección con IA necesita el modelo SAM 3 de Meta (3.4 GB), que FloraStack no incluye.
adjust-model-download = Página de descarga
adjust-model-license = Licencia de SAM
adjust-model-steps = En la página de descarga, acepta la licencia de Meta; después descarga model.safetensors, vocab.json y merges.txt en una misma carpeta y elígela aquí.
adjust-model-choose = Elegir la carpeta del modelo…
tip-adjust-model-choose = FloraStack comprueba los archivos (lo que tarda un momento con 3.4 GB) y recuerda la carpeta.
adjust-model-checking = Comprobando los archivos del modelo…
adjust-ai-working = El modelo de IA está trabajando… La primera selección carga el modelo y lee la imagen, lo que puede tardar un minuto.
adjust-describe-hint = Qué seleccionar, en inglés: insect, por ejemplo
adjust-describe-select = Seleccionar
adjust-object-selected = Seleccionado por el modelo de IA. Haz clic otra vez para añadir; Alt+clic para dejar fuera una parte.
adjust-described = Todo lo que el modelo de IA ve como “{ $text }”.
adjust-shape-depth = Rango de profundidad
adjust-shape-linear = Degradado lineal
adjust-shape-radial = Degradado radial
adjust-shape-brush = Pincel
adjust-shape-luminance = Rango de luminancia
adjust-shape-color = Rango de color
adjust-shape-whole = Imagen completa
adjust-mask-name = Nombre
adjust-invert = Invertir
tip-adjust-invert = Selecciona en su lugar lo que la máscara deja fuera.
adjust-refine = Refinar bordes
tip-adjust-refine = Hace que los bordes de la máscara sigan los de la imagen.
adjust-amount = Cantidad
tip-adjust-amount = Con cuánta fuerza aplica la máscara sus ajustes.
adjust-components = Formas
adjust-op-add = Añadir
adjust-op-subtract = Restar
adjust-op-intersect = Intersecar
adjust-remove-component = Quitar
tip-adjust-remove-component = Quita esta forma de la máscara.
adjust-add-component = Añadir forma
adjust-mask-adjustments = Ajustes de la máscara
adjust-sharpness = Nitidez
tip-adjust-sharpness = Da nitidez (al subir) o suaviza (al bajar) donde la máscara selecciona.
adjust-noise = Ruido
tip-adjust-noise = Reduce el ruido (al subir) donde la máscara selecciona.
adjust-feather = Calado
tip-adjust-feather = Con cuánta suavidad se desvanece la elipse en su borde.
adjust-angle = Ángulo
tip-adjust-angle = La rotación de la elipse, en grados.
adjust-luminance-low = Más oscuro
tip-adjust-luminance-low = El tono más oscuro que se selecciona por completo, en pasos: 0 es ocho pasos por debajo del blanco, 1 el blanco.
adjust-luminance-high = Más claro
tip-adjust-luminance-high = El tono más claro que se selecciona por completo; en 1, también todo lo más claro.
adjust-low-feather = Desvanecer abajo
tip-adjust-low-feather = Hasta dónde se desvanece la selección por debajo del tono más oscuro.
adjust-high-feather = Desvanecer arriba
tip-adjust-high-feather = Hasta dónde se desvanece la selección por encima del tono más claro.
adjust-depth-from = Desde
tip-adjust-depth-from = Dónde empieza el rango: 0 es la primera toma de la pila, 1 la última.
adjust-depth-to = Hasta
tip-adjust-depth-to = Dónde termina el rango.
tip-adjust-depth-feather = Hasta dónde se desvanece la selección más allá del rango.
adjust-refine-color = Tolerancia
tip-adjust-refine-color = Al subirla selecciona solo colores muy parecidos a las muestras.
adjust-color-samples = { $count ->
    [one] Una muestra de color
   *[other] { $count } muestras de color
}
adjust-clear-samples = Borrar las muestras
adjust-brush-strokes = { $count ->
    [one] Un trazo
   *[other] { $count } trazos
}
adjust-linear-hint = Arrastra los dos controles sobre la imagen: efecto completo en el primero, ninguno en el segundo.
adjust-brush = Pincel
adjust-brush-size = Tamaño
tip-adjust-brush-size = El radio del pincel, como parte del lado largo de la imagen.
tip-adjust-brush-feather = Con cuánta suavidad se desvanece el borde del pincel.
adjust-brush-flow = Flujo
tip-adjust-brush-flow = Cuánto añade cada toque.
adjust-erase = Borrar
tip-adjust-erase = Quita lo que pintaron los trazos anteriores.
adjust-brush-hint = Arrastra sobre la imagen para pintar la máscara.
adjust-pick-color = Elegir un color
adjust-picking = Haz clic en la imagen…
tip-adjust-pick-color = Haz clic en la imagen para añadir el color de ese punto al rango de color.
adjust-map-depth = Medir la profundidad
tip-adjust-map-depth = Mide una vez qué toma estaba enfocada en cada punto, para el rango de profundidad.
adjust-mapping-depth = Midiendo la profundidad de la pila…

# What the engine says (locales/en-US/engine.ftl).

## Commands: the titles the menus' undo, the jobs and the command palette show, and the palette's summaries

command-adjust-addMask-title = Añadir máscara
command-adjust-addMask-summary = Añade una máscara encima de las de un resultado, en un solo paso de deshacer.
command-adjust-close-title = Cerrar el ajuste
command-adjust-close-summary = Cierra el resultado abierto para ajustarlo.
command-adjust-crop-title = Recortar y enderezar
command-adjust-crop-summary = Recorta un resultado, o lo endereza un ángulo, en un solo paso de deshacer.
command-adjust-describe-title = Seleccionar por descripción con IA
command-adjust-describe-summary = Selecciona con el modelo de IA todo lo que nombra una descripción en el resultado abierto para ajustarlo, en una máscara, en un solo paso de deshacer.
command-adjust-get-title = Ajustes
command-adjust-get-summary = Los ajustes de un resultado: los de la imagen completa y los de sus máscaras.
command-adjust-mapDepth-title = Medir la profundidad de la pila
command-adjust-mapDepth-summary = Mide la profundidad del resultado abierto para ajustarlo a partir del enfoque de sus tomas, para sus máscaras de profundidad.
command-adjust-mirror-title = Reflejar
command-adjust-mirror-summary = Refleja un resultado de izquierda a derecha o de arriba abajo, en un solo paso de deshacer.
command-adjust-model-title = Modelo de IA
command-adjust-model-summary = Si está instalado el modelo SAM 3 de Meta, que necesitan las selecciones con IA, y dónde.
command-adjust-moveMask-title = Mover máscara
command-adjust-moveMask-summary = Mueve una de las máscaras de un resultado a otro lugar de su orden, en un solo paso de deshacer.
command-adjust-open-title = Abrir para ajustar
command-adjust-open-summary = Abre un resultado para ajustarlo, de modo que `adjust.preview` pueda mostrar sus ajustes.
command-adjust-preview-title = Vista previa de los ajustes
command-adjust-preview-summary = Genera el resultado abierto para ajustarlo con sus ajustes, reducido para que quepa en una vista.
command-adjust-removeMask-title = Quitar máscara
command-adjust-removeMask-summary = Quita una de las máscaras de un resultado, en un solo paso de deshacer.
command-adjust-reset-title = Restablecer los ajustes
command-adjust-reset-summary = Quita los ajustes y las máscaras de un resultado, en un solo paso de deshacer.
command-adjust-rotate-title = Girar
command-adjust-rotate-summary = Gira un resultado en cuartos de vuelta, en un solo paso de deshacer.
command-adjust-sampleColor-title = Tomar una muestra de color
command-adjust-sampleColor-summary = El color de un punto del resultado abierto para ajustarlo, para una máscara de rango de color.
command-adjust-select-title = Seleccionar con IA
command-adjust-select-summary = Selecciona con el modelo de IA un objeto del resultado abierto para ajustarlo a partir de clics en él, en una máscara, en un solo paso de deshacer.
command-adjust-set-title = Cambiar los ajustes
command-adjust-set-summary = Sustituye los ajustes de un resultado, los de la imagen completa y los de sus máscaras, en un solo paso de deshacer.
command-adjust-setMask-title = Cambiar máscara
command-adjust-setMask-summary = Sustituye una de las máscaras de un resultado, la que tiene el mismo id, en un solo paso de deshacer.
command-adjust-setModel-title = Elegir la carpeta del modelo de IA
command-adjust-setModel-summary = Comprueba una carpeta con los archivos de SAM 3 y la recuerda para las selecciones con IA.
command-adjust-stroke-title = Trazo de pincel
command-adjust-stroke-summary = Pinta un trazo de pincel en una máscara, en un solo paso de deshacer.
command-align-get-title = Opciones de alineación
command-align-get-summary = Las opciones de alineación, orden, encuadre y enfoque de la pila.
command-align-info-title = Alineación
command-align-info-summary = La alineación de la pila tal como la tiene el proyecto: la de cada toma, el orden de procesamiento y los encuadres del resultado.
command-align-reset-title = Restablecer las opciones de alineación
command-align-reset-summary = Devuelve todas las opciones de alineación a su valor predeterminado.
command-align-run-title = Alinear tomas
command-align-run-summary = Alinea las tomas activadas y ordena la pila desde su extremo estrecho.
command-align-set-title = Cambiar las opciones de alineación
command-align-set-summary = Cambia algunas de las opciones de alineación, orden, encuadre y enfoque de la pila.
command-align-setMaster-title = Usar como toma maestra
command-align-setMaster-summary = Hace de una toma la maestra con la que se alinean las demás, o deja que la pila vuelva a elegirla.
command-align-sortByScale-title = Ordenar las tomas por escala
command-align-sortByScale-summary = Pone las tomas activadas en el orden de su escala y las alinea en ese orden.
command-annotation-get-title = Capas de anotaciones
command-annotation-get-summary = Enumera las capas de anotaciones no destructivas de un resultado.
command-annotation-set-title = Cambiar las capas de anotaciones
command-annotation-set-summary = Sustituye las capas de anotaciones de un resultado en un solo paso de deshacer.
command-batch-run-title = Procesar el lote
command-batch-run-summary = Pone pilas en cola como proyectos independientes, exporta sus resultados y escribe un resumen en CSV.
command-cache-info-title = Tamaño de las cachés
command-cache-info-summary = Cuánto ocupan las cachés: los proyectos temporales, las teselas pasadas al disco y la caché del proyecto abierto.
command-cache-removeAbandoned-title = Quitar las teselas abandonadas
command-cache-removeAbandoned-summary = Quita las carpetas que dejaron en la carpeta de teselas las ejecuciones que fallaron.
command-cache-setFolder-title = Elegir la carpeta de caché
command-cache-setFolder-summary = Guarda los proyectos temporales y las teselas pasadas al disco en la carpeta que elijas.
command-cache-setSourceLimit-title = Limitar los orígenes del retoque
command-cache-setSourceLimit-summary = Limita el espacio en disco que ocupan en la caché del proyecto las tomas adaptadas para el retoque.
command-calibration-get-title = Perfiles de calibración
command-calibration-get-summary = Enumera las calibraciones de objetivo y de ampliación del usuario.
command-calibration-set-title = Guardar los perfiles de calibración
command-calibration-set-summary = Sustituye la biblioteca de perfiles de calibración del usuario.
command-capture-calculate-title = Calcular el paso del riel
command-capture-calculate-summary = Recomienda una distancia física entre posiciones del riel según la difracción y explica el muestreo del sensor.
command-capture-camera-title = Controlar la cámara
command-capture-camera-summary = Busca, conecta o maneja una cámara compatible en un hilo dedicado al dispositivo.
command-capture-info-title = Dispositivos de captura
command-capture-info-summary = Informa de los dispositivos conectados, sus funciones y las marcas relativas del objetivo.
command-capture-rail-title = Controlar el riel
command-capture-rail-summary = Enumera los puertos serie, conecta un riel, lo mueve o lo detiene.
command-capture-run-title = Capturar y apilar
command-capture-run-summary = Captura una secuencia de objetivo o de riel en la carpeta vigilada mientras apila vistas previas.
command-compute-info-title = Dispositivo de cálculo
command-compute-info-summary = Qué dispositivo apila, la GPU o la CPU, por qué, y cuánta memoria puede usar el apilado.
command-compute-set-title = Elegir el dispositivo de cálculo
command-compute-set-summary = Elige qué dispositivo apila y cuánta memoria puede usar el apilado.
command-compute-test-title = Probar la GPU
command-compute-test-summary = Vuelve a buscar la GPU y ejecuta ahora su prueba.
command-defects-clear-title = Quitar la máscara de defectos
command-defects-clear-summary = Quita la máscara de defectos de la pila, de modo que no se reconstruye ningún píxel.
command-defects-detect-title = Detectar polvo y píxeles calientes
command-defects-detect-summary = Busca el polvo y los píxeles calientes de las tomas activadas y crea con ellos la máscara de defectos de la pila.
command-defects-export-title = Exportar la máscara de defectos
command-defects-export-summary = Escribe la máscara de defectos de la pila como un PNG de 8 bits con puntos negros sobre blanco.
command-defects-import-title = Importar una máscara de defectos
command-defects-import-summary = Usa una imagen de puntos negros sobre blanco como máscara de defectos de la pila.
command-defects-info-title = Máscara de defectos
command-defects-info-summary = Si la pila tiene una máscara de defectos, de dónde salió y qué cubre.
command-develop-get-title = Opciones de revelado
command-develop-get-summary = Las opciones de revelado de las tomas RAW de la pila y cómo se determinaron.
command-develop-reset-title = Restablecer las opciones de revelado
command-develop-reset-summary = Devuelve todas las opciones de revelado a su valor predeterminado.
command-develop-set-title = Cambiar las opciones de revelado
command-develop-set-summary = Cambia algunas de las opciones de revelado de las tomas RAW de la pila.
command-edit-history-title = Historial de cambios
command-edit-history-summary = Enumera lo que harían deshacer y rehacer, y si el proyecto tiene cambios sin guardar.
command-edit-redo-title = Rehacer
command-edit-redo-summary = Rehace el último cambio deshecho.
command-edit-undo-title = Deshacer
command-edit-undo-summary = Deshace el último cambio del proyecto.
command-export-estimate-title = Estimar el tamaño de la exportación
command-export-estimate-summary = Cuántos bytes escribirá, más o menos, la exportación de un resultado, y en cuántos archivos.
command-export-get-title = Opciones de exportación
command-export-get-summary = Las opciones de exportación del proyecto: formato, profundidad de bits, perfil, metadatos, nombres de archivo y extras.
command-export-measure-title = Medir la compresión de la exportación
command-export-measure-summary = Mide cuánto se comprime un resultado con las opciones de exportación.
command-export-reproduce-title = Reproducir una exportación
command-export-reproduce-summary = Vuelve a calcular una exportación a partir de su archivo complementario y de los archivos de entrada originales.
command-export-reset-title = Restablecer las opciones de exportación
command-export-reset-summary = Devuelve todas las opciones de exportación a su valor predeterminado.
command-export-run-title = Exportar resultado
command-export-run-summary = Escribe un resultado en una carpeta con las opciones de exportación, junto con sus extras.
command-export-set-title = Cambiar las opciones de exportación
command-export-set-summary = Cambia algunas de las opciones de exportación del proyecto.
command-filmstrip-crop-title = Recortar la tira de imágenes al 100%
command-filmstrip-crop-summary = Crea el recorte alineado de una misma zona de cada toma a tamaño completo, para la tira de imágenes.
command-filmstrip-list-title = Tira de imágenes
command-filmstrip-list-summary = Las vistas previas de cada toma, sin alinear y alineadas, con sus avisos y el movimiento encontrado en ella.
command-filmstrip-update-title = Actualizar la tira de imágenes
command-filmstrip-update-summary = Crea las vistas previas de las tomas que faltan o no están al día.
command-job-cancel-title = Cancelar tarea
command-job-cancel-summary = Cancela una tarea.
command-job-list-title = Enumerar las tareas
command-job-list-summary = Enumera las tareas en cola y en curso, y después las últimas que terminaron, con su progreso y sus resultados.
command-output-list-title = Enumerar los resultados
command-output-list-summary = Enumera los resultados, primero los más antiguos: cómo se hizo cada uno, sus mapas y sus capas de retoque.
command-output-remove-title = Quitar resultado
command-output-remove-summary = Quita un resultado del proyecto.
command-output-rename-title = Cambiar el nombre del resultado
command-output-rename-summary = Cambia el nombre de un resultado.
command-output-render-title = Generar resultado
command-output-render-summary = Genera un resultado tal como se escribe: con sus trazos de retoque visibles y sus ajustes.
command-output-save-title = Guardar resultado
command-output-save-summary = Escribe un resultado en un archivo de imagen, con el formato, la profundidad de bits y el perfil de color indicados.
command-parallax-animate-title = Exportar animación oscilante
command-parallax-animate-summary = Exporta como GIF una animación de paralaje en bucle, de un lado a otro.
command-parallax-mesh-title = Exportar malla 3D
command-parallax-mesh-summary = Exporta un relieve de profundidad relativa con textura como GLB u OBJ.
command-parallax-preview-title = Ver el relieve 3D
command-parallax-preview-summary = Crea un relieve con textura para el visor 3D.
command-parallax-stereo-title = Exportar estéreo sintético
command-parallax-stereo-summary = Exporta pares estéreo paralelos o cruzados, o un anaglifo rojo-cian en PNG.
command-preset-apply-title = Aplicar preajuste
command-preset-apply-summary = Aplica un preajuste, un archivo o uno integrado, sobre las preferencias del proyecto.
command-preset-list-title = Preajustes integrados
command-preset-list-summary = Los preajustes incluidos con FloraStack: el id, el nombre, la descripción y los grupos de cada uno.
command-preset-read-title = Leer preajuste
command-preset-read-summary = Lee un archivo de preajuste: su nombre, su descripción y sus preferencias.
command-preset-save-title = Guardar preajuste
command-preset-save-summary = Guarda las preferencias del proyecto, o algunos de sus grupos, como un archivo de preajuste.
command-project-addFrames-title = Añadir tomas
command-project-addFrames-summary = Añade archivos de imagen y RAW de cámara al final de la lista de tomas.
command-project-checkFrames-title = Comprobar tomas
command-project-checkFrames-summary = Enumera las tomas cuyos archivos faltan o cambiaron desde que se añadieron.
command-project-close-title = Cerrar proyecto
command-project-close-summary = Cierra el proyecto abierto.
command-project-findOrphans-title = Buscar proyectos temporales antiguos
command-project-findOrphans-summary = Enumera los proyectos temporales que, por antigüedad o por superar el límite de disco, se pueden enviar a la papelera.
command-project-findStacks-title = Buscar pilas
command-project-findStacks-summary = Busca dónde empieza cada pila en un lote de archivos con varias, capturadas una tras otra.
command-project-frames-title = Enumerar las tomas
command-project-frames-summary = Enumera las tomas en orden, con sus archivos, sus hashes y un resumen de sus metadatos.
command-project-info-title = Información del proyecto
command-project-info-summary = Describe el proyecto abierto: su nombre, su carpeta, sus tomas, sus resultados y lo que se puede deshacer.
command-project-moveFrames-title = Mover tomas
command-project-moveFrames-summary = Mueve tomas a otro lugar de la lista de tomas.
command-project-new-title = Nuevo proyecto
command-project-new-summary = Crea una carpeta de proyecto y abre el proyecto nuevo, cerrando el que está abierto.
command-project-open-title = Abrir proyecto
command-project-open-summary = Abre una carpeta de proyecto, cerrando el proyecto que está abierto.
command-project-removeFrames-title = Quitar tomas
command-project-removeFrames-summary = Quita tomas de la lista de tomas.
command-project-rename-title = Cambiar el nombre del proyecto
command-project-rename-summary = Da un nombre al proyecto abierto, con lo que un proyecto temporal pasa a ser permanente.
command-project-save-title = Guardar proyecto
command-project-save-summary = Guarda el proyecto abierto en su project.json.
command-project-saveAs-title = Guardar proyecto como
command-project-saveAs-summary = Guarda el proyecto abierto en otra carpeta, donde sigue abierto.
command-project-setFramesEnabled-title = Activar o desactivar tomas
command-project-setFramesEnabled-summary = Elige si las tomas entran en las pilas.
command-project-trashOrphans-title = Enviar a la papelera los proyectos temporales antiguos
command-project-trashOrphans-summary = Envía a la papelera los proyectos temporales abandonados.
command-retouch-addLayer-title = Añadir capa de retoque
command-retouch-addLayer-summary = Añade una capa de retoque vacía encima de las de un resultado.
command-retouch-cancelPaint-title = Cancelar el trazo en curso
command-retouch-cancelPaint-summary = Retira el trazo que se está dibujando.
command-retouch-close-title = Cerrar el retoque
command-retouch-close-summary = Cierra el resultado abierto para retocarlo y guarda en la caché lo pintado.
command-retouch-mapFocus-title = Localizar las tomas más nítidas
command-retouch-mapFocus-summary = Relaciona cada punto del resultado abierto para retocarlo con su toma más nítida.
command-retouch-open-title = Abrir para retocar
command-retouch-open-summary = Abre un resultado para retocarlo, con sus trazos visibles pintados.
command-retouch-paint-title = Pintar en directo
command-retouch-paint-summary = Pinta parte de un trazo mientras se dibuja, sin confirmarlo.
command-retouch-removeLayer-title = Quitar capa de retoque
command-retouch-removeLayer-summary = Quita una capa de retoque y sus trazos.
command-retouch-repaint-title = Volver a pintar los trazos
command-retouch-repaint-summary = Carga los orígenes que necesitan los trazos visibles y los vuelve a pintar donde cambiaron.
command-retouch-setLayerVisible-title = Mostrar capa de retoque
command-retouch-setLayerVisible-summary = Muestra u oculta los trazos de una capa de retoque.
command-retouch-setSource-title = Elegir el origen del retoque
command-retouch-setSource-summary = Elige la toma o el resultado desde el que pintan los trazos.
command-retouch-sharpest-title = Toma más nítida
command-retouch-sharpest-summary = La toma donde un punto del resultado está más nítido.
command-retouch-stroke-title = Trazo de retoque
command-retouch-stroke-summary = Pinta un trazo en el resultado abierto para retocarlo, en un solo paso de deshacer.
command-stack-average-title = Apilar por promedio ponderado
command-stack-average-summary = Apila las tomas alineadas por promedio ponderado en un resultado nuevo.
command-stack-depthMap-title = Apilar por mapa de profundidad
command-stack-depthMap-summary = Apila las tomas alineadas con el método de mapa de profundidad en un resultado nuevo.
command-stack-get-title = Opciones de apilado
command-stack-get-summary = Las opciones de los métodos de apilado.
command-stack-preview-title = Vista previa de la pila
command-stack-preview-summary = Apila las tomas alineadas a un cuarto de su tamaño, como vista previa rápida.
command-stack-pyramid-title = Apilar por pirámide
command-stack-pyramid-summary = Apila las tomas alineadas con el método de pirámide en un resultado nuevo.
command-stack-reset-title = Restablecer las opciones de apilado
command-stack-reset-summary = Devuelve todas las opciones de apilado a su valor predeterminado.
command-stack-set-title = Cambiar las opciones de apilado
command-stack-set-summary = Cambia algunas de las opciones de los métodos de apilado.
command-stack-slabbed-title = Apilar en bloques
command-stack-slabbed-summary = Apila las tomas alineadas en bloques superpuestos con un método, y después los bloques con otro.
command-stack-threshold-title = Mostrar el umbral de contraste
command-stack-threshold-summary = Muestra qué partes de la pila quedan por debajo del umbral de contraste del mapa de profundidad.
command-stack-wavelet-title = Apilar por wavelet
command-stack-wavelet-summary = Apila las tomas alineadas con el método wavelet en un resultado nuevo.
command-watch-run-title = Vigilar la carpeta de captura
command-watch-run-summary = Incorpora las tomas ya guardadas del todo, alinea las que llegan y actualiza una vista previa hasta que la captura se detiene.

## The stages of jobs, beside their progress

stage-aligning-arriving-frames = Alineando las tomas que llegan
stage-aligning-frames = Alineando tomas
stage-capturing-frames-and-updating-preview = Capturando tomas y actualizando la vista previa
stage-checking-frames = Comprobando tomas
stage-checking-the-model = Comprobando el modelo
stage-choosing-detail = Eligiendo el detalle
stage-choosing-the-master = Eligiendo la toma maestra
stage-comparing-frames = Comparando tomas
stage-compositing = Componiendo
stage-cropping-frames = Recortando tomas
stage-encoding = Codificando
stage-finding-dust-and-hot-pixels = Buscando polvo y píxeles calientes
stage-finding-files = Buscando archivos
stage-finishing = Terminando
stage-listing-files = Enumerando archivos
stage-loading-the-ai-model = Cargando el modelo de IA
stage-loading-the-source = Cargando el origen
stage-loading-the-sources = Cargando los orígenes
stage-making-previews = Creando vistas previas
stage-mapping = Creando el mapa
stage-measuring-compression = Midiendo la compresión
stage-measuring-focus = Midiendo el enfoque
stage-measuring-scales = Midiendo las escalas
stage-ordering-the-stack = Ordenando la pila
stage-painting-strokes = Pintando trazos
stage-preparing-and-publishing-files = Preparando y publicando archivos
stage-processing-stack-queue = Procesando la cola de pilas
stage-reading = Leyendo
stage-reading-frames = Leyendo tomas
stage-reading-the-image = Leyendo la imagen
stage-reading-the-mask = Leyendo la máscara
stage-rendering = Generando la imagen
stage-reproducing-export = Reproduciendo la exportación
stage-selecting = Seleccionando
stage-shooting-and-stacking-previews = Capturando y apilando vistas previas
stage-showing-the-threshold = Mostrando el umbral
stage-stacking-frames = Apilando tomas
stage-stacking-slabs = Apilando cada bloque
stage-stacking-the-slabs = Apilando los bloques entre sí
stage-testing-the-gpu = Probando la GPU
stage-writing = Escribiendo
stage-writing-the-mask = Escribiendo la máscara

## The built-in presets

built-in-insect-macro-name = Macro de insectos
built-in-insect-macro-description = Insectos y otros sujetos pequeños, a pulso o con riel: todas las correcciones de alineación, refinadas con la toma maestra, y avisos en las tomas donde el sujeto se movió; el detalle fino de la pirámide se mantiene dentro del rango de las tomas para evitar halos; un TIFF de 16 bits con los colores de la cámara y sus metadatos.
built-in-product-shot-name = Foto de producto
built-in-product-shot-description = Objetos inmóviles en trípode con luz controlada: desplazamiento y escala corregidos (respiración de enfoque), sin rotación, brillo igualado entre destellos del flash, recorte a lo que cubren todas las tomas; el detalle más fino de la pirámide se mezcla para lograr superficies limpias (reducción de grano 0.75); un TIFF de 16 bits en sRGB, listo para catálogos y la web.
built-in-landscape-name = Paisaje
built-in-landscape-description = Escenas de cerca a lejos en trípode: respiración de enfoque y brillo corregidos, sin rotación; el mapa de profundidad con una mezcla más suave y un umbral que rellena los cielos y las aguas lisas con lo que los rodea; un TIFF de 16 bits en gama amplia (ProPhoto) para editar.
built-in-microscope-name = Microscopio
built-in-microscope-description = Pilas hechas con un microscopio, moviendo la platina entre tomas: desplazamiento y brillo corregidos (parpadeo de la lámpara), sin escala ni rotación, polvo del sensor detectado y borrado, recorte a lo que cubren todas las tomas; el detalle más fino de la pirámide se mezcla para reducir el ruido (reducción de grano 0.75); un TIFF de 16 bits.

## What introduces an error, before its details in English; $command is the title of the command it stopped

error-unknown-command = “{ $command }” no es un comando.
error-params = “{ $command }” no puede funcionar con estas opciones.
error-unavailable = “{ $command }” no se puede ejecutar ahora.
error-conflict = “{ $command }” tiene que esperar a que termine una tarea en curso.
error-not-found = “{ $command }” necesita algo que no existe.
error-forbidden = “{ $command }” no está permitido en esta conexión.
error-cancelled = Se canceló “{ $command }”.
error-project = No se pudo leer, cambiar o guardar el proyecto.
error-frame = No se puede usar una toma.
error-codec = No se pudo leer o escribir un archivo de imagen.
error-raw = No se pudo leer un archivo RAW.
error-align = No se pudieron alinear las tomas.
error-stack = No se pudieron apilar las tomas.
error-retouch = No se pudieron pintar los trazos.
error-adjust = No se pudieron aplicar los ajustes.
error-internal = “{ $command }” falló por un error del programa.
error-view = No se puede mostrar la imagen.
