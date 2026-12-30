# Fauste Live, español (España).

show-unnamed = Espectáculo sin nombre
scene-unnamed = Escena nueva

## The bar
menu-show = Espectáculo: { $name }
menu-new = Espectáculo nuevo
menu-open = Abrir…
menu-save-as = Guardar como…
menu-undo = Deshacer
menu-redo = Rehacer
menu-renumber = Renumerar todo el espectáculo
menu-find = Buscar…
find-hint = Número, nombre, notas o archivo
find-count = { $n } encontrados
find-next = Siguiente encontrado
find-previous = Anterior encontrado
find-close = Cerrar la búsqueda
menu-fold = Plegar todas las escenas y grupos
menu-unfold = Desplegar todas las escenas y grupos
menu-about = Acerca de Fauste Live
menu-close = Cerrar
bar-menu = Menú
row-edit = Editar
row-leave = Quitar la selección
bar-add = Añadir
bar-outputs = Salidas
bar-mixer = Mezclador
bar-panel = Panel
bar-settings = Ajustes
saved-at = Guardado { $time }
saved-failed = Sin guardar
page-back = Volver a la lista
mode-rehearsal = Ensayo
mode-show = Función
mode-rehearsal-name = Modo ensayo
mode-show-name = Modo función
mode-rehearsal-hint = Cualquier cue se puede reproducir desde su fila, y mover con un clic en su barra
mode-show-hint = Solo GO y el panel lanzan sonidos

## The controls
standby = PREPARADO
standby-enters = ENTRA EN { $time }
standby-broken = PREPARADO, NO PUEDE SONAR
standby-empty = Añade el primer audio
standby-end = Fin de la lista
go-too-soon = Ignorado: demasiado seguido
go-loading = Cargando…
go-ends-pass = Al acabar esta vuelta
go-enters-now = Que entre ya
fade-stop = Fundir y parar todo
panic = PARAR YA
panic-key = { $key } dos veces
pause-all = Pausar todo
resume-all = Reanudar
key-space = Espacio
key-escape = Escape

## The list
column-number = N.º
column-cue = CUE
column-kind = TIPO
column-before = ANTES
column-time = DURACIÓN
column-after = DESPUÉS
column-target = SALIDA
list-empty-touch = Añade audios con el botón +
list-empty = Añade audios con el botón, o suéltalos aquí
kind-audio = audio
kind-fade = fundido
kind-stop = parada
kind-leave = salir del bucle
kind-wait = espera
kind-group = grupo
kind-go-to = ir a
kind-video = vídeo
kind-picture = imagen
kind-black = negro
kind-text = texto
kind-message = mensaje
kind-scene = escena
time-cut = corte
target-all = todo
target-missing = falta el cue
target-no-output = sin salida
row-standby = preparado
row-sounding = sonando
row-shown = en pantalla
row-paused = en pausa
row-folded = plegado
row-broken = no puede sonar
row-off = desactivado
row-clears = para los demás
row-until-left = hasta que se salga de él
row-loops = { $n ->
    [one] un bucle
   *[other] { $n } bucles
}
row-at-go = se repite hasta GO
row-at = a las { $time }
row-waits = espera { $time }
row-play = Reproducir { $cue }
row-stop = Parar { $cue } desde sus detalles
row-loading = Cargando { $cue }, no reproducirlo
row-in-group = en el grupo { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Audios…
add-seen = Imágenes y vídeos…
add-fade = Fundido
add-stop = Parada
add-leave = Salir del bucle
add-wait = Espera
add-fade-below = Añadir debajo un fundido suyo
add-stop-below = Añadir debajo una parada suya
add-leave-below = Añadir debajo la salida de su bucle
add-wait-below = Añadir debajo una espera
add-group = Grupo
add-go-to = Ir a
add-black = Pantalla en negro
add-text = Texto en la pantalla
add-message = Mensaje a otro equipo
wait-named = Espera
group-named = Grupo
go-to-named = Ir a { $cue }
leave-named = { $cue }: salir del bucle
add-scene = Escena
add-scene-inside = Escena dentro de esta
fade-named = Fundir { $cue }
stop-named = Silencio
black-named = Negro
text-named = Texto
message-named = Mensaje

## The details
editor-cue = Cue
editor-scene = Escena
editor-close = Cerrar los detalles
field-number = Número
field-name = Nombre
field-notes = Notas
field-colour = Color
field-off = Desactivado
field-off-more = Conserva su sitio y nada lo lanza. En una cadena, sus tiempos siguen contando.
field-file = Archivo
field-picture = Proyectar su imagen
field-fit = En la pantalla
fit-whole = Entera, con negro alrededor
fit-fill = Cubre la pantalla y pierde los bordes
field-text = Lo que dice
text-size = Altura de las letras, en % de la pantalla
text-place = En qué parte de la pantalla
place-top = Arriba
place-middle = En el centro
place-bottom = Abajo
text-note = Sobre negro, en lugar de lo que había en la pantalla. Si no cabe, se hace más pequeño.
field-seen-fade = Fundido de la imagen
field-message = Qué se envía
message-osc = OSC
message-note-on = MIDI: inicio de nota
message-note-off = MIDI: fin de nota
message-controller = MIDI: cambio de control
message-program = MIDI: cambio de programa
message-bytes = MIDI: en hexadecimal
field-address = Dirección OSC
field-arguments = Argumentos
field-arguments-more = Separados por espacios: 1 es un entero, 0.5 un decimal y "Escena 1" un texto.
field-bytes = El mensaje entero, como F0 7F 01 02 01 01 31 F7
field-channel = Canal
field-note = Nota
field-velocity = Velocidad
field-controller = Controlador
field-value = Valor
field-program = Programa
field-destination = Destino
destination-none = Ninguno
destinations-open = Destinos…
message-now = Enviar ahora
message-now-more = Para probarlo. La lista se queda donde está
fault-malformed = el mensaje no está bien escrito
fault-unknown = este ordenador no tiene ningún destino con ese nombre para él
fault-unreachable = su salida MIDI no está conectada, o su dirección no es válida
fault-itself = va a esta misma aplicación, que se controlaría a sí misma
field-at-end = Al acabar queda
end-black = Negro
end-stay = Su última imagen
field-level = Nivel
field-sends = Salidas
send-level = Nivel hacia { $output }
send-balance = Balance hacia { $output }
field-channels = Elegir los canales del archivo
channels-ignored = Algunos de estos canales no están en el archivo. Si no queda ninguno, suena entero, en estéreo.
field-duck = Bajar los demás mientras suena
duck-level = Cuánto
duck-down = Tiempo en bajar
duck-up = Tiempo en volver
field-clears = Parar los demás cuando empieza
clears-panel = También los del panel
field-target = Actúa sobre
field-to-level = Baja o sube hasta
fade-level = Cambiar el nivel del cue
fade-sends = Salidas que cambian
fade-nothing = No cambia nada: elige el nivel del cue o una salida.
field-duration = Duración
field-curve = Curva
field-stop-target = Pararlo al terminar
field-fade = Tiempo de fundido (0 corta)
file-change = Cambiar el archivo…
part-open = Configurar…
leave-note = Termina la vuelta que suena y el cue sigue con lo que hay después del bucle.
leave-no-loop = Ese cue no tiene ningún bucle del que salir.
field-go-to = Va a
go-to-note = El cue preparado pasa a ser ese, sin gastar un GO, y no suena nada. Para seguir más allá, mueve el preparado con las flechas.
field-chain = Antes y después
field-wait = Espera antes de empezar
field-then = Después
field-after = Tiempo hasta el siguiente
then-nothing = Nada: espera al GO
then-continue = Continuar: el siguiente, contando desde su inicio
then-follow = Seguir: el siguiente, contando desde su final
then-at-go = Al GO: se repite hasta GO, y entonces entra el siguiente
then-next = Luego lanza { $cue }.
then-none = No hay ningún cue después que lanzar.
then-in-group = Lo que se lanza después lo decide su grupo.
at-go-note = Se repite su último bucle, o todo él si no tiene. GO deja acabar la vuelta y lo que suene después, con una vuelta de cada bucle que quede. Un segundo GO hace entrar el siguiente al momento.
field-at = Lanzarlo a una hora del día
at-hours = Horas
at-minutes = Minutos
at-seconds = Segundos
at-note = Una vez al día, por el reloj de este ordenador y solo en Función. La franja de abajo muestra el próximo, y ahí se puede cancelar.
field-group = Cues del grupo
group-how = Cómo los lanza GO
group-at-once = Todos a la vez
group-empty = Está vacío. Añade aquí un cue, o arrástralo en la lista entre los del grupo.
group-make = Agrupar
group-undo = Desagrupar
group-remove-all = Borrar el grupo con sus cues
group-out = Sacar del grupo
group-bring = Traer sus cues dentro
group-fold = Plegar el grupo
group-unfold = Desplegar el grupo
group-elsewhere = Algunos de sus cues están en otra parte de la lista: GO los lanza con el grupo, y otra vez en sus filas.
group-add = Añadir un cue al grupo
group-remove = Quitar { $cue } del grupo
group-note = GO los lanza todos a la vez, cada uno con su espera. Al bajar por la lista, GO no los vuelve a lanzar.
group-in-order = Uno detrás de otro
group-crossfade = Fundido cruzado
group-forever = Repetir hasta que se pare
group-times = Veces
group-earlier = Subir { $cue } en el grupo
group-note-order = GO lanza el primero, y cada uno de los demás entra cuando acaba el anterior. El fundido cruzado es solo entre dos cues de audio, el segundo sin espera.
file-broken = No puede sonar:
curve-linear = Lineal
curve-equal-power = Potencia constante
colour-none = Sin color
colour-red = Rojo
colour-orange = Naranja
colour-yellow = Amarillo
colour-green = Verde
colour-teal = Turquesa
colour-blue = Azul
colour-violet = Violeta
colour-pink = Rosa
colour-grey = Gris
cue-to-standby = Preparar
cue-remove = Borrar
cue-duplicate = Duplicar
cue-turn-off = Desactivar
cue-turn-on = Activar
cue-mark = Seleccionar varios
field-settings = Ajustes para otros cues
settings-copy = Copiar sus ajustes
settings-none = Copia los ajustes de un cue y aquí podrás pegarlos en todos estos.
settings-of = Pegar los de { $cue }:
move-up = Subir
move-down = Bajar
scene-in = Meter en la anterior
scene-out = Sacar
scene-renumber = Renumerar lo que contiene
scene-remove = Borrar solo el título
scene-remove-all = Borrarla con todos sus cues

## The part of a file
part-title = { $cue }
window-close = Cerrar la ventana
tab-part = Fragmento, fundidos y bucles
tab-outputs = Nivel y salidas
tab-picture = Imagen
tab-others = Qué hace con los demás
part-wave = Forma de onda
part-reading = Leyendo la forma de onda…
part-start = Inicio
part-end = Fin
part-fade-in = Fundido de entrada
part-fade-out = Fundido de salida
part-to-end = Hasta el final del archivo
loops-title = Bucles
loops-help = Se oyen en orden y ninguno pasa por encima de otro. Al salir de uno se sigue hasta el siguiente.
loop-add = Añadir un bucle
loop-remove = Quitar el bucle { $n }
loop-start = Inicio del bucle { $n }
loop-end = Fin del bucle { $n }
loop-forever = Hasta que se salga
loop-times = Vueltas del bucle { $n }
points-title = Nivel sobre el sonido
points-help = Haz doble clic en la forma de onda para añadir un punto, y arrástralo. El nivel solo baja desde el del cue. Lo que cambies se oye la próxima vez que se lance.
point-add = Añadir un punto
point-at = Punto { $n }
point-level = Nivel del punto { $n }
point-remove = Quitar el punto { $n }
part-fit = Verla entera
part-play = Reproducir
part-invalid = Algunos de estos valores no se pueden reproducir y se ignoran: comprueba que el inicio va antes que el fin y que cada bucle está entre los dos, sin pisar otro, y no dura menos de 0,05 s.
part-help = Arrastra las marcas o escribe los tiempos. La rueda acerca y aleja. Lo que ya suena no cambia hasta que se vuelva a lanzar. En ensayo, un clic lleva ahí al cue que suena.

## The panel
panel-title = Panel
panel-stop = Parar el panel
panel-toggle = Mostrar u ocultar el panel
panel-close = Cerrar el panel
panel-add = Añadir al panel
panel-empty = Cues que se lanzan en cualquier momento, con un botón o una tecla. GO nunca llega a ellos. Añade el primero con +.
panel-fire = Lanzar { $cue }
panel-edit = Detalles de { $cue }
panel-details = Detalles…
panel-earlier = Mover antes
panel-later = Mover después
field-button = Botón
field-key = Tecla
key-none = Ninguna
key-remove = Quitar la tecla
field-again = Si se pulsa mientras suena
again-restart = Empieza de nuevo
again-stop = Se para, con un fundido
again-over = Suena otro encima

## What sounds
sounding-none = NO SUENA NADA
sounding-unknown = NO SE SABE QUÉ SUENA ALLÍ
sounding = SONANDO: { $n }
voice-stop = Parar
screen-black = Negro
screen-black-more = Dejar la pantalla en negro
voice-stop-cue = Parar { $cue }
voice-cut-cue = Cortar { $cue }
group-next = Cue siguiente de { $cue }
voice-pause-cue = Pausar { $cue }
voice-resume-cue = Reanudar { $cue }
voice-repeat = Repetir una vez
voice-repeat-off = No repetir
voice-repeat-cue = Repetir { $cue } una vez cuando termine
voice-repeat-off-cue = { $cue } se repetirá una vez: no repetirlo
voice-leave = Salir del bucle
voice-leave-cue = Salir del bucle de { $cue }
voice-last = Última vuelta
voice-position = Posición de { $cue }
waiting = EN ESPERA: { $n }
timer-waits = Empieza solo en
timer-loading = Cargando, empieza en cuanto esté listo
timer-cancel = Cancelar
timer-cancel-cue = Cancelar { $cue }
time-cancelled = hoy no ({ $time })
time-restore = Restaurar
time-cancel-cue = Cancelar por hoy la hora de { $cue }
time-restore-cue = Restaurar la hora de { $cue }
output-lost = sin sonido
output-muted = silenciada

## Notices
no-notices = Sin avisos
notices-all = { $n ->
    [one] Verlo
   *[other] Ver { $n }
}
notices-more = { $n ->
    [one] { $n } aviso más
   *[other] { $n } avisos más
}
notice-close = Cerrar el aviso
outputs-on = { $outputs } en «{ $device }»
output-unassigned = { $output } (sin asignar)
link-starting = Arrancando…
link-lost = El motor de sonido ha terminado y arranca otro
link-lost-more = Lo que sonaba se ha parado. El espectáculo se abre donde estaba, y nada suena solo.
link-back = El motor de sonido terminó y ha arrancado otro
link-failed = El motor de sonido no arranca
device-lost = «{ $device }» no está
device-lost-more = Sin sonido: { $outputs }. El espectáculo sigue y el sonido vuelve con el dispositivo.
device-back = «{ $device }» ha vuelto
standby-is-broken = El cue { $cue } no puede sonar
standby-is-broken-more = GO no hace nada mientras esté preparado.
cues-broken = { $n ->
    [one] { $n } cue de la lista no puede sonar
   *[other] { $n } cues de la lista no pueden sonar
}
cue-loading = El cue { $cue } se está cargando
cue-loading-more = Suena en cuanto esté listo.
paused = En pausa: { $cues }
paused-more = Nada sigue solo, y GO no lo reanuda.
pause-key-taken = { $key } es de un botón del panel: Pausar todo no tiene tecla
pause-key-taken-more = Elige otra tecla en Ajustes.
save-failed = El espectáculo no se está guardando en { $path }
save-failed-copy = Hay una copia en { $copy }
end-of-list = La lista ha terminado: no hay ningún cue preparado
nothing-sounding = El cue { $cue } no ha hecho nada: su objetivo no suena
left-out = El cue { $cue } no puede sonar y se ha saltado
at-its-time = El cue { $cue } se ha lanzado a su hora
just-fired = Ese GO se ha ignorado: el reloj acababa de lanzar el cue { $cue }
time-missed = El cue { $cue } no se ha lanzado a su hora
time-missed-more = No estaba listo, todo estaba en pausa o el reloj pasó de largo. GO aún lo puede lanzar.
times-wait = Las horas del día de este espectáculo no están activas
times-wait-more = Se ha abierto en Función. Hasta que las actives, el reloj no lanza nada.
times-accept = Activar las horas
too-many-voices = El cue { $cue } no ha empezado: suenan demasiados
cue-sounding = El cue { $cue } está sonando y no se puede cambiar así
last-output = Un espectáculo necesita al menos una salida
no-realtime = El sistema no da prioridad al sonido
no-realtime-more = Podría cortarse si el ordenador está muy ocupado.
not-opened = No se ha abierto { $path }
not-opened-newer = Lo hizo una versión más nueva de Fauste Live.
from-backup = El espectáculo estaba dañado y se ha abierto una versión anterior
from-backup-more = Comprueba los últimos cambios.
repaired = Algunos valores del espectáculo eran incorrectos y se han corregido
still-sounding = Para el sonido para abrir otro espectáculo
action-skip = Pasar al siguiente  { $key }
action-find-file = Buscar el archivo…
action-retry = Volver a intentarlo
action-send-elsewhere = Enviar a otra salida
devices-none = No hay otro dispositivo

## Outputs
outputs-title = Espectáculo y salidas
field-show-name = Nombre del espectáculo
show-no-place = Guardado en la carpeta de la aplicación. «Guardar como…» le da un sitio.
outputs-text = Cada salida del espectáculo sale por los canales que elijas. La elección se queda en este ordenador: en otro sitio solo hay que asignar las salidas.
output-add = Añadir una salida
output-named = Salida { $n }
output-remove = Borrar
output-delay = El dispositivo añade unos { $ms } ms a cada GO
output-delay-much = Una tarjeta de sonido con cable, por su entrada directa o exclusiva si la tiene, responde antes.
field-output-name = Nombre de la salida
field-layout = Canales
layout-mono = Mono
layout-stereo = Estéreo
field-device = Dispositivo
device-system = Salida del sistema
device-default = Sin asignar: el del sistema
devices-refresh = Volver a buscar dispositivos
devices-drift = Hay salidas en varios dispositivos. Cada uno tiene su propio reloj: dos sonidos largos pueden separarse. Lo que deba ir junto debería usar un solo dispositivo.
channel = Canal
channel-left = Izquierdo
channel-right = Derecho

## Settings
settings-title = Ajustes
settings-general = General
settings-meters = Medidores y avisos
set-language = Idioma
language-system = El del sistema
settings-keys = Teclas
settings-keys-more = Pulsa una tecla de la lista para cambiarla.
key-go = GO
key-stop = Fundir y parar todo (dos veces: parar ya)
key-next = Preparar el cue siguiente
key-previous = Preparar el cue anterior
key-pause = Pausar todo, o reanudar
key-press = Pulsa una tecla…
settings-show = GO y tiempos
set-go-interval = Ignorar un segundo GO antes de
set-stop-fade = Fundido de las paradas
set-pause-fade = Fundido de la pausa
set-early-fade = Fundido de lo que se repite cuando un segundo GO hace entrar el siguiente
set-clock-guard = Cuánto se ignora GO después de que el reloj lance el cue preparado
set-clock-late = Con cuánto retraso puede lanzar el reloj un cue que no estaba listo
set-undo = Pasos que se pueden deshacer
settings-files = Archivos
set-preload = Cues que se tienen listos
set-panel = Cues del panel listos para sonar
set-memory = Memoria para ellos
set-backups = Versiones anteriores del espectáculo que se guardan
settings-sound = Sonido
settings-sound-more = Tiene efecto la próxima vez que se abra la aplicación.
set-rate = Frecuencia de muestreo
set-buffer = Búfer, en muestras

## About
about-version = Versión { $version }
about-licence = Software libre bajo la GNU General Public License, versión 3 o posterior.
about-warranty = No tiene garantía de ningún tipo, y lo usas bajo tu responsabilidad.
about-ai = El programa, su documentación y sus traducciones se hacen con ayuda sustancial de herramientas de IA.
about-family = LA FAMILIA FAUSTE
about-libraries = Bibliotecas de otros autores
about-notices = AVISOS LEGALES

## Closing
closing-title = Hay algo sonando
closing-text = Al cerrar se para el sonido.
closing-cancel = Cancelar
closing-stop = Parar y cerrar

## The check
bar-check = Comprobar
check-title = Comprobación antes de la función
check-good = Todo está listo
check-look = { $n ->
    [one] No fallaría nada, y hay { $n } cosa que mirar
   *[other] No fallaría nada, y hay { $n } cosas que mirar
}
check-fails = { $n ->
    [one] { $n } cosa fallaría en esta función
   *[other] { $n } cosas fallarían en esta función
}
check-fails-more = La función sigue sin ellas
check-to-look = PARA MIRAR
check-read = Leer todos los archivos hasta el final
check-read-help = Encuentra daños que el principio de un archivo no enseña. Puede tardar unos minutos
check-read-done = { $n ->
    [one] Se ha leído { $n } archivo
   *[other] Se han leído { $n } archivos
}
check-reading = Leyendo: { $done } de { $total }
check-stop = Dejar de leer
check-lost = su dispositivo no está
check-unassigned = sin asignar, va al dispositivo predeterminado
check-muted = silenciada en el mezclador de este ordenador
check-broken = su archivo falta o no se puede leer
check-damaged = su archivo está dañado
check-short = su archivo está cortado: acaba en { $secs } y debería llegar a { $says }
check-no-target = actúa sobre un cue que no está
check-empty-group = el grupo no tiene nada que lanzar
check-blocked = algún cue del grupo no sonaría nunca: uno anterior no acaba, o es un grupo en orden
check-no-output = no tiene salida
check-channels = algunos de sus canales no están en el archivo y se ignoran
check-part = algunos momentos de su parte no caben en el archivo y se ignoran
check-outside = su archivo no está en la carpeta del espectáculo
check-circle = vuelve a sí mismo, así que se pasa de largo
check-off = está desactivado
check-idle = no hay nada después, así que no retrasa nada
check-no-screen = Hay imágenes o vídeos, y ninguna pantalla donde proyectarlos
check-no-video = Hay vídeos, y FFmpeg, que es lo que los lee, no está en este ordenador
action-check = Verlas
locked = El espectáculo está bloqueado. Cambia a Ensayo para editarlo

## The show with its media
menu-save-portable = Guardar con sus archivos…
menu-sheet = Guardar la lista de cues…
sheet-page = Página para imprimir
sheet-table = Tabla (CSV)
sheet-chain = ANTES Y DESPUÉS
portable-title = Guardar con sus archivos
portable-progress = Copia
portable-going = El espectáculo y sus archivos se copian a una carpeta nueva. El que está abierto no cambia, y puedes seguir trabajando
portable-stop = Parar la copia
portable-done = El espectáculo está en { $folder }
portable-done-more = Esa carpeta funciona en cualquier ordenador. El que está abierto sigue siendo el de antes
portable-missing = { $n ->
    [one] No se ha podido copiar { $n } archivo:
   *[other] No se han podido copiar { $n } archivos:
}
portable-stopped = La copia se ha parado, y no queda nada de ella
portable-failed = No se ha podido hacer la copia

## The report of the show
menu-reports = Informes de las funciones
report-time = Hora
report-what = Qué
report-number = N.º
report-cue = Cue
report-more = Detalle
report-show-starts = Empieza el modo Función
report-show-ends = Acaba el modo Función
report-standby = Preparado
report-next = Preparado el siguiente
report-previous = Preparado el anterior
report-stop-cue = Parada de un cue
report-press = Botón del panel
report-leave = Salida del bucle
report-repeat = Repetir una vez
report-repeat-off = Repetición anulada
report-next-in = Al cue siguiente del grupo
report-pause-cue = En pausa
report-resume-cue = Reanudado
report-starts = Empieza
report-fades = Se funde
report-stops = Se para
report-ends = Acaba
report-shows = En pantalla
report-sends = Mensaje lanzado
report-dark = La pantalla queda en negro
report-not-seen = No se ve en la pantalla
report-not-sent = Mensaje no enviado
report-projection-back = Vuelve la proyección
report-enters = Entrará al acabar la vuelta
report-enters-now = Ha entrado antes de acabar la vuelta
report-broken = No puede sonar
report-loading = Aún se carga: empieza cuando esté listo
report-at-time = Lanzado a su hora
report-missed = No lanzado a su hora
report-just-fired = GO ignorado: el reloj lo acababa de lanzar
report-cancel-time = Su hora se ha cancelado por hoy
report-restore-time = Su hora se ha restaurado
report-no-target = No ha hecho nada: su objetivo no suena
report-too-many = No ha empezado: suenan demasiados
report-lost = Dispositivo perdido
report-back = Dispositivo recuperado
report-file = Su archivo ha fallado
refused = Lo que has elegido no se puede usar
shows-title = Espectáculos
shows-bring = Traer un espectáculo…
shows-bring-more = Elige la carpeta que hizo «Guardar con sus archivos» en otro ordenador. Se copia aquí, entera.
shows-open = Abrir
shows-open-show = Abrir { $show }
shows-open-now = abierto ahora
shows-delete = Borrar
shows-delete-show = Borrar { $show }
shows-delete-sure = El espectáculo y sus audios se borran para siempre.
sound-taken = Otra aplicación ha tomado el sonido del dispositivo
sound-taken-more = El espectáculo sigue, pero pueden oírse las dos
may-sleep = El ordenador puede suspenderse solo
may-sleep-more = El sistema no deja que la aplicación lo impida. Desactiva la suspensión en sus ajustes.

listen-stop = Parar
listen-more = Escuchar en los auriculares
listen-stop-long = Dejar de escuchar en los auriculares
listen-on = en tus auriculares
listen-title = Tus auriculares
listen-text = Para escuchar un cue sin que lo oiga el público. Elige un dispositivo, o canales de uno, que no use ninguna salida del espectáculo. Sirven para todos los espectáculos de este ordenador.
listen-no-device = Ninguno
listen-none = Elige los auriculares en Salidas para escuchar un cue
listen-shared = El espectáculo usa los canales de los auriculares: elige otros en Salidas
listen-lost = Los auriculares no están conectados

settings-control = Control desde fuera
control-midi = Escuchar controladores MIDI: pedales, pads, teclados
control-inputs = Escuchando { $names }
control-no-input = No hay ninguna entrada MIDI conectada
control-nothing = Nada
control-press = Púlsalo en el controlador…
control-move = Muévelo de abajo arriba…
control-forget = Olvidar el control de { $name }
control-panel = Panel { $place } { $name }
control-level = Nivel de { $place } { $name }
control-mute = Silencio de { $place } { $name }
trigger-note = Nota { $number }, canal { $channel }
trigger-controller = Controlador { $number }, canal { $channel }
trigger-program = Programa { $number }, canal { $channel }
control-osc = Escuchar OSC de otros programas
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, y /fauste/standby con el número de un cue.
control-port = Puerto UDP
control-network = También desde otros dispositivos de la red
control-network-more = Cualquiera en esta red puede lanzar el espectáculo. Usa una que solo controles tú.
settings-destinations = Mensajes a otros equipos
settings-destinations-more = Adónde van los cues de mensaje desde este ordenador: luces, una mesa, otro programa. El espectáculo solo guarda sus nombres.
destination-add-osc = Añadir un destino OSC
destination-add-midi = Añadir un destino MIDI
destination-named = Destino { $n }
destination-name = Nombre del destino
destination-host = Dirección IP
destination-bad-host = No es una dirección IP, como 192.168.1.20
destination-port = Salida MIDI
destination-remove = Quitar
destination-remove-named = Quitar el destino { $name }
input-lost = El controlador { $name } está desconectado
input-lost-more = Sus botones no hacen nada. El teclado y el ratón siguen funcionando.
input-back = El controlador { $name } vuelve a estar conectado
osc-refused = No se puede escuchar OSC:
not-seen = { $cue } no se ve en la pantalla
not-sent = { $cue } no se envía a { $to }
not-sent-late = no pudo salir a tiempo, y tarde haría daño
destination-lost = El destino { $name } está desconectado
destination-lost-more = Sus mensajes no se envían. El sonido sigue.
destination-back = El destino { $name } vuelve a estar conectado
projection-lost = No está la pantalla de la proyección
projection-lost-more = Revisa el cable. La imagen vuelve sola con ella. El sonido sigue.
projection-fallen = La proyección falla una y otra vez
projection-fallen-more = No se vuelve a iniciar. El sonido sigue. Para probar otra vez, cambia en los ajustes dónde se proyecta.

menu-remote = Controlar otro ordenador…
settings-remote = Control desde otro dispositivo
remote-on = Permitir que un móvil u otro ordenador controle este espectáculo
remote-on-more = En el otro dispositivo, en el menú: «Controlar otro ordenador». Los dos tienen que estar en la misma red.
remote-address = Dirección
remote-others = También está en { $addresses }
remote-code = Código
remote-renew = Código nuevo
remote-port = Puerto TCP
remote-no-network = Este ordenador no está en ninguna red
remote-nobody = Ningún dispositivo conectado
remote-devices = Conectados: { $names }
remote-refused = No pueden entrar otros dispositivos:
remote-title = Controlar otro ordenador
remote-how = En el otro ordenador, abre Ajustes y enciende «Control desde otro dispositivo». Escribe aquí lo que muestra.
remote-connect = Conectar
remote-sounds = Aquí suena algo. Páralo antes.
remote-waits = Buscándolo…
remote-bad-address = Eso no es una dirección.
remote-no-answer = Nadie responde ahí. Comprueba la dirección, que los dos estén en la misma red y el cortafuegos del ordenador.
remote-bad-code = El código no es ese.
remote-full = Ya tiene todos los dispositivos que admite.
remote-version = Tiene la versión { $version }. Los dos necesitan la misma.
remote-controls = Controlando { $name }
remote-play-here = Reproducir aquí
remote-lost = Sin conexión con el otro ordenador
remote-lost-more = Su espectáculo sigue. Lo que pulses ahora no se hace, ni siquiera después.
device-entered = { $name } controla este espectáculo
device-left = { $name } ya no controla este espectáculo
too-late = Tu orden llegó demasiado tarde y no se hizo
too-late-more = La red va lenta. Mira la lista antes de volver a pulsar.

## Trim silences and match levels
menu-trim = Recortar los silencios de todos
menu-match = Igualar los niveles de todos
scene-sound = Sus sonidos
trim-cue = Recortar silencios
trim-cue-more = El inicio y el fin van a donde suena el archivo
trim-done = { $n ->
    [0] No había silencios que recortar
    [one] Se ha recortado un cue. Deshacer lo devuelve a como estaba
   *[other] Se han recortado { $n } cues. Deshacer los devuelve a como estaban
}
match-cue = Igualar nivel
match-cue-more = El nivel va a donde suena tan fuerte como los demás
match-going = Midiendo lo fuerte que suenan: { $done } de { $total }
match-stop = Parar
match-done = { $n ->
    [0] Los niveles ya estaban bien
    [one] Ha cambiado el nivel de un cue. Deshacer lo devuelve a como estaba
   *[other] Han cambiado los niveles de { $n } cues. Deshacer los devuelve a como estaban
}
propose-left = { $n ->
    [one] Uno no se ha podido medir
   *[other] { $n } no se han podido medir
}
set-loudness = Nivel al igualar, bajo el máximo digital (LUFS)
set-peak = Sus picos se quedan a esta distancia del máximo digital
set-match-new = Igualar el nivel de los audios que se añaden
set-silence = Lo que está a esta distancia del máximo digital es silencio
set-margin = Silencio que se deja a cada lado
settings-analysis = Recortar e igualar

## The end of a cue, the meters and the tone
voice-ending = a punto de acabar
meter-highest = Pico más alto de { $output }: { $level } dB. Pulsa para borrarlo
meter-over = { $output } ha pasado del máximo digital: { $level } dB. Pulsa para borrarlo
output-level = Nivel en este ordenador
mixer-text = Estos niveles son de este ordenador, por encima de los de cada cue. No están en el espectáculo.
mixer-level = Nivel de { $output }
mixer-mute = Silenciar
mixer-mute-output = Silenciar { $output }
tone-try = Probar
tone-try-output = Probar { $output } con un tono
tone-stop = Parar el tono
tone-stop-output = Parar el tono de { $output }
tone-more = Suena un tono en esta salida, a la izquierda y luego a la derecha. Solo en ensayo
settings-levels = Nivel y salidas
settings-projection = Proyección
set-projection = Las imágenes y los vídeos se ven en
place-none = Ninguna pantalla
place-window = Una ventana, para ensayar
place-this = aquí está esta ventana
place-gone = no conectada
set-seen-height = Altura máxima de un vídeo, en líneas
projection-no-video = Para ver vídeos, instala FFmpeg en este ordenador. Las imágenes no lo necesitan.
settings-fades = Fundidos
settings-times = Espera antes y lo que viene después
settings-others = Lo que hace a los demás
settings-colour = Color
settings-paste = Pegar
set-end-warning = Avisar antes de que acabe un cue (0: nunca)
set-peak-hold = Un medidor mantiene su pico durante
set-tone-level = Tono que prueba una salida, bajo el máximo digital
set-tone-length = Cuánto suena en cada lado

## The pages of the panel
page-named = Página { $n }
page-new = Página nueva
page-of = Página del panel: { $page }
page-sounding = Página del panel: { $page }, sonando
page-rename = Cambiar el nombre de la página
page-remove = Borrar la página y sus botones
key-page-next = Página siguiente del panel
key-page-previous = Página anterior del panel
page-name = Nombre de la página
field-page = Página
panel-border = Ancho del panel
