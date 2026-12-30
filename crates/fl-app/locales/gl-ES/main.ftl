# Fauste Live, galego. Translated from en-US with AI.

show-unnamed = Espectáculo sen nome
scene-unnamed = Escena nova

## The bar
menu-show = Espectáculo: { $name }
menu-new = Espectáculo novo
menu-open = Abrir…
menu-save-as = Gardar como…
menu-undo = Desfacer
menu-redo = Refacer
menu-renumber = Renumerar todo o espectáculo
menu-find = Buscar…
find-hint = Número, nome, notas ou ficheiro
find-count = { $n } atopados
find-next = Seguinte atopado
find-previous = Anterior atopado
find-close = Pechar a busca
menu-fold = Pregar todas as escenas e grupos
menu-unfold = Despregar todas as escenas e grupos
menu-about = Acerca de Fauste Live
menu-close = Pechar
bar-menu = Menú
row-edit = Editar
row-leave = Quitar a selección
bar-add = Engadir
bar-outputs = Saídas
bar-mixer = Mesturador
bar-panel = Panel
bar-settings = Configuración
saved-at = Gardado { $time }
saved-failed = Sen gardar
page-back = Volver á lista
mode-rehearsal = Ensaio
mode-show = Función
mode-rehearsal-name = Modo ensaio
mode-show-name = Modo función
mode-rehearsal-hint = Calquera cue pódese reproducir desde a súa fila, e mover cun clic no seu progreso
mode-show-hint = Só GO e o panel inician un son

## The controls
standby = PREPARADO
standby-enters = ENTRA EN { $time }
standby-broken = PREPARADO, NON PODE SOAR
standby-empty = Engade o primeiro ficheiro de audio
standby-end = Fin da lista
go-too-soon = Ignorado: demasiado pronto
go-loading = Cargando…
go-ends-pass = Ao rematar esta volta
go-enters-now = Que entre xa
fade-stop = Fundido e parar todo
panic = PARAR XA
panic-key = { $key } dúas veces
pause-all = Pausar todo
resume-all = Retomar
key-space = Espazo
key-escape = Escape

## The list
column-number = N.º
column-cue = CUE
column-kind = TIPO
column-before = ANTES
column-time = DURACIÓN
column-after = DESPOIS
column-target = SAÍDA
list-empty-touch = Engade ficheiros de audio co botón +
list-empty = Engade ficheiros de audio co botón, ou sóltaos aquí
kind-audio = audio
kind-fade = fundido
kind-stop = parada
kind-leave = saída do bucle
kind-wait = espera
kind-group = grupo
kind-go-to = ir a
kind-video = vídeo
kind-picture = imaxe
kind-black = negro
kind-text = texto
kind-message = mensaxe
kind-scene = escena
time-cut = corte
target-all = todo
target-missing = falta o cue
target-no-output = sen saída
row-standby = preparado
row-sounding = soando
row-shown = en pantalla
row-paused = en pausa
row-folded = pregado
row-broken = non pode soar
row-off = desactivado
row-clears = para os demais
row-until-left = ata que se saia del
row-loops = { $n ->
    [one] un bucle
   *[other] { $n } bucles
}
row-at-go = repítese ata GO
row-at = ás { $time }
row-waits = espera { $time }
row-play = Reproducir { $cue }
row-stop = Parar { $cue } desde os seus detalles
row-loading = Cargando { $cue }, non o reproduzas
row-in-group = no grupo { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Ficheiros de audio…
add-seen = Imaxes e vídeos…
add-fade = Fundido
add-stop = Parada
add-leave = Saída do bucle
add-wait = Espera
add-fade-below = Engadir debaixo un fundido seu
add-stop-below = Engadir debaixo unha parada súa
add-leave-below = Engadir debaixo a saída do seu bucle
add-wait-below = Engadir debaixo unha espera
add-group = Grupo
add-go-to = Ir a
add-black = Pantalla en negro
add-text = Texto na pantalla
add-message = Mensaxe a outro equipo
wait-named = Espera
group-named = Grupo
go-to-named = Ir a { $cue }
leave-named = { $cue }: saír do bucle
add-scene = Escena
add-scene-inside = Escena dentro desta
fade-named = Fundido de saída de { $cue }
stop-named = Silencio
black-named = Negro
text-named = Texto
message-named = Mensaxe

## The details
editor-cue = Cue
editor-scene = Escena
editor-close = Pechar os detalles
field-number = Número
field-name = Nome
field-notes = Notas
field-colour = Cor
field-off = Desactivado
field-off-more = Conserva o seu sitio e nada o dispara. Nunha cadea, os seus tempos seguen contando.
field-file = Ficheiro
field-picture = Proxectar a súa imaxe
field-fit = Na pantalla
fit-whole = Enteira, con negro arredor
fit-fill = Cobre a pantalla e perde os bordos
field-text = O que di
text-size = Altura das letras, en % da pantalla
text-place = En que parte da pantalla
place-top = Arriba
place-middle = No centro
place-bottom = Abaixo
text-note = Sobre negro, en lugar do que había na pantalla. Se non cabe, faise máis pequeno.
field-seen-fade = Fundido da imaxe
field-message = Que se envía
message-osc = OSC
message-note-on = MIDI: inicio de nota
message-note-off = MIDI: fin de nota
message-controller = MIDI: cambio de control
message-program = MIDI: cambio de programa
message-bytes = MIDI: en hexadecimal
field-address = Enderezo OSC
field-arguments = Argumentos
field-arguments-more = Separados por espazos: 1 é un enteiro, 0.5 un decimal e "Escena 1" un texto.
field-bytes = A mensaxe enteira, como F0 7F 01 02 01 01 31 F7
field-channel = Canle
field-note = Nota
field-velocity = Velocidade
field-controller = Controlador
field-value = Valor
field-program = Programa
field-destination = Destino
destination-none = Ningún
destinations-open = Destinos…
message-now = Enviar agora
message-now-more = Para probalo. A lista queda onde está
fault-malformed = a mensaxe non está ben escrita
fault-unknown = este ordenador non ten ningún destino con ese nome para ela
fault-unreachable = a súa saída MIDI non está conectada, ou o seu enderezo non é válido
fault-itself = vai a esta mesma aplicación, que se controlaría a si mesma
field-at-end = Ao rematar queda
end-black = Negro
end-stay = A súa última imaxe
field-level = Nivel
field-sends = Saídas
send-level = Nivel a { $output }
send-balance = Balance a { $output }
field-channels = Escoller as canles do ficheiro
channels-ignored = Algunhas destas canles non están no ficheiro. Se non queda ningunha, reprodúcese enteiro, en estéreo.
field-duck = Baixar os outros mentres soa
duck-level = Canto
duck-down = Tempo para baixar
duck-up = Tempo para volver
field-clears = Parar os demais cando empeza
clears-panel = Tamén os do panel
field-target = Actúa sobre
field-to-level = Baixar ou subir ata
fade-level = Cambiar o nivel do cue
fade-sends = Saídas que cambian
fade-nothing = Non cambia nada: escolle o nivel do cue ou unha saída.
field-duration = Duración
field-curve = Curva
field-stop-target = Paralo ao final
field-fade = Tempo do fundido (0 corta)
file-change = Cambiar o ficheiro…
part-open = Configurar…
leave-note = A pasada que soa remata, e o cue segue co que vai despois do bucle.
leave-no-loop = Ese cue non ten ningún bucle do que saír.
field-go-to = Vai a
go-to-note = O cue preparado pasa a ser ese, sen gastar un GO, e non soa nada. Para seguir máis alá, move o preparado coas frechas.
field-chain = Antes e despois
field-wait = Espera antes
field-then = Despois
field-after = Tempo ata o seguinte
then-nothing = Nada: espera o GO
then-continue = Continuar: o seguinte, contando desde o seu inicio
then-follow = Seguir: o seguinte, contando desde o seu final
then-at-go = Co GO: repítese ata GO, e entón entra o seguinte
then-next = Despois lanza { $cue }.
then-none = Non hai ningún cue despois que lanzar.
then-in-group = O que se lanza despois decídeo o seu grupo.
at-go-note = Repítese o seu último bucle, ou todo el se non ten. GO deixa rematar a volta e o que soe despois, cunha volta de cada bucle que quede. Un segundo GO fai entrar o seguinte no momento.
field-at = Disparalo a unha hora do día
at-hours = Horas
at-minutes = Minutos
at-seconds = Segundos
at-note = Unha vez ao día, polo reloxo deste ordenador e só en Función. A franxa de abaixo mostra o próximo, e aí pódese cancelar.
field-group = Cues do grupo
group-how = Como os dispara GO
group-at-once = Todos á vez
group-empty = Está baleiro. Engade aquí un cue, ou arrástrao na lista entre os do grupo.
group-make = Agrupar
group-undo = Desagrupar
group-remove-all = Eliminar o grupo cos seus cues
group-out = Sacar do grupo
group-bring = Traer os seus cues dentro
group-fold = Pregar o grupo
group-unfold = Despregar o grupo
group-elsewhere = Algúns dos seus cues están noutra parte da lista: GO lánzaos co grupo, e outra vez nas súas filas.
group-add = Engadir un cue ao grupo
group-remove = Quitar { $cue } do grupo
group-note = GO dispáraos todos á vez, cada un coa súa espera. GO non os volve disparar ao baixar pola lista.
group-in-order = Un detrás doutro
group-crossfade = Fundido encadeado
group-forever = Repetir ata que se pare
group-times = Veces
group-earlier = Subir { $cue } no grupo
group-note-order = GO dispara o primeiro, e cada un dos demais entra cando remata o anterior. O fundido encadeado é só entre dous cues de audio, o segundo sen espera.
file-broken = Non pode soar:
curve-linear = Lineal
curve-equal-power = Potencia constante
colour-none = Sen cor
colour-red = Vermello
colour-orange = Laranxa
colour-yellow = Amarelo
colour-green = Verde
colour-teal = Turquesa
colour-blue = Azul
colour-violet = Violeta
colour-pink = Rosa
colour-grey = Gris
cue-to-standby = Preparar
cue-remove = Eliminar
cue-duplicate = Duplicar
cue-turn-off = Desactivar
cue-turn-on = Activar
cue-mark = Seleccionar varios
field-settings = Axustes para outros cues
settings-copy = Copiar os seus axustes
settings-none = Copia os axustes dun cue e aquí poderás pegalos en todos estes.
settings-of = Pegar os de { $cue }:
move-up = Mover arriba
move-down = Mover abaixo
scene-in = Meter na anterior
scene-out = Sacar
scene-renumber = Renumerar o que contén
scene-remove = Eliminar só o título
scene-remove-all = Eliminar con todos os seus cues

## The part of a file
part-title = { $cue }
window-close = Pechar a xanela
tab-part = Fragmento, fundidos e bucles
tab-outputs = Nivel e saídas
tab-picture = Imaxe
tab-others = Que fai cos demais
part-wave = Forma de onda
part-reading = Lendo a forma de onda…
part-start = Inicio
part-end = Final
part-fade-in = Fundido de entrada
part-fade-out = Fundido de saída
part-to-end = Ata o final do ficheiro
loops-title = Bucles
loops-help = Óense en orde e ningún pasa por riba doutro. Ao saír dun séguese ata o seguinte.
loop-add = Engadir un bucle
loop-remove = Quitar o bucle { $n }
loop-start = Inicio do bucle { $n }
loop-end = Final do bucle { $n }
loop-forever = Ata que se saia del
loop-times = Pasadas do bucle { $n }
points-title = Nivel sobre o son
points-help = Fai dobre clic na forma de onda para engadir un punto, e arrástrao. O nivel só baixa desde o do cue. O que cambies óese a próxima vez que se dispare.
point-add = Engadir un punto
point-at = Punto { $n }
point-level = Nivel do punto { $n }
point-remove = Quitar o punto { $n }
part-fit = Vela enteira
part-play = Reproducir
part-invalid = Algúns destes valores non se poden reproducir e ignóranse: comproba que o inicio está antes do final e que cada bucle está entre os dous, sen pisar outro, e non dura menos de 0,05 s.
part-help = Arrastra as marcas ou escribe os tempos. A roda achega. O que xa soa non cambia ata que se dispare de novo. No ensaio, un clic leva alí o cue que soa.

## The panel
panel-title = Panel
panel-stop = Parar o panel
panel-toggle = Mostrar ou agochar o panel
panel-close = Pechar o panel
panel-add = Engadir ao panel
panel-empty = Cues que se disparan en calquera momento, cun botón ou unha tecla. GO nunca chega a eles. Engade o primeiro con +.
panel-fire = Disparar { $cue }
panel-edit = Detalles de { $cue }
panel-details = Detalles…
panel-earlier = Mover antes
panel-later = Mover despois
field-button = Botón
field-key = Tecla
key-none = Ningunha
key-remove = Quitar a tecla
field-again = Se se preme mentres soa
again-restart = Volve empezar
again-stop = Para, cun fundido
again-over = Soa outro por riba

## What sounds
sounding-none = NON SOA NADA
sounding-unknown = NON SE SABE QUE SOA ALÍ
sounding = SOANDO: { $n }
voice-stop = Parar
screen-black = Negro
screen-black-more = Deixar a pantalla en negro
voice-stop-cue = Parar { $cue }
voice-cut-cue = Cortar { $cue }
group-next = Cue seguinte de { $cue }
voice-pause-cue = Pausar { $cue }
voice-resume-cue = Retomar { $cue }
voice-repeat = Repetir unha vez
voice-repeat-off = Non repetir
voice-repeat-cue = Repetir { $cue } unha vez cando remate
voice-repeat-off-cue = { $cue } repetirase unha vez: non repetilo
voice-leave = Saír do bucle
voice-leave-cue = Saír do bucle de { $cue }
voice-last = Última pasada
voice-position = Posición de { $cue }
waiting = EN ESPERA: { $n }
timer-waits = Empeza só en
timer-loading = Cargando, empeza cando estea listo
timer-cancel = Cancelar
timer-cancel-cue = Cancelar { $cue }
time-cancelled = hoxe non ({ $time })
time-restore = Restaurar
time-cancel-cue = Cancelar por hoxe a hora de { $cue }
time-restore-cue = Restaurar a hora de { $cue }
output-lost = sen son
output-muted = silenciada

## Notices
no-notices = Sen avisos
notices-all = { $n ->
    [one] Velo
   *[other] Ver { $n }
}
notices-more = { $n ->
    [one] { $n } aviso máis
   *[other] { $n } avisos máis
}
notice-close = Pechar o aviso
outputs-on = { $outputs } en «{ $device }»
output-unassigned = { $output } (sen asignar)
link-starting = Iniciando…
link-lost = O motor de son rematou e estase a iniciar outro
link-lost-more = O que soaba parou. O espectáculo ábrese de novo onde estaba, e nada soa só.
link-back = O motor de son rematou e iniciouse outro
link-failed = O motor de son non se inicia
device-lost = «{ $device }» non está
device-lost-more = Sen son: { $outputs }. O espectáculo segue e o son volve co dispositivo.
device-back = «{ $device }» volveu
standby-is-broken = O cue { $cue } non pode soar
standby-is-broken-more = GO non fai nada mentres estea preparado.
cues-broken = { $n ->
    [one] { $n } cue da lista non pode soar
   *[other] { $n } cues da lista non poden soar
}
cue-loading = O cue { $cue } está cargando
cue-loading-more = Soa en canto estea listo.
paused = En pausa: { $cues }
paused-more = Nada segue só, e GO non o retoma.
pause-key-taken = { $key } é dun botón do panel: Pausar todo non ten tecla
pause-key-taken-more = Escolle outra tecla en Configuración.
save-failed = O espectáculo non se está gardando en { $path }
save-failed-copy = Hai unha copia en { $copy }
end-of-list = A lista rematou: non hai ningún cue preparado
nothing-sounding = O cue { $cue } non fixo nada: o seu obxectivo non soa
left-out = O cue { $cue } non se pode reproducir e quedou fóra
at-its-time = O cue { $cue } disparouse á súa hora
just-fired = Ese GO ignorouse: o reloxo acababa de disparar o cue { $cue }
time-missed = O cue { $cue } non se disparou á súa hora
time-missed-more = Non estaba listo, todo estaba en pausa ou o reloxo pasou por riba. GO aínda o pode disparar.
times-wait = As horas do día deste espectáculo non están activas
times-wait-more = Abriuse en Función. Ata que as actives, o reloxo non dispara nada.
times-accept = Activar as horas
too-many-voices = O cue { $cue } non empezou: soan demasiados
cue-sounding = O cue { $cue } está soando e non se pode cambiar así
last-output = Un espectáculo necesita polo menos unha saída
no-realtime = O sistema non lle dá prioridade ao son
no-realtime-more = Pode cortarse se o ordenador está moi ocupado.
not-opened = Non se abriu { $path }
not-opened-newer = Fíxose cunha versión máis nova de Fauste Live.
from-backup = O espectáculo estaba danado e abriuse unha versión anterior
from-backup-more = Comproba os últimos cambios.
repaired = Algúns valores do espectáculo eran incorrectos e corrixíronse
still-sounding = Para o son para abrir outro espectáculo
action-skip = Ir ao seguinte  { $key }
action-find-file = Buscar o ficheiro…
action-retry = Tentar de novo
action-send-elsewhere = Enviar a outra saída
devices-none = Non hai outro dispositivo

## Outputs
outputs-title = Espectáculo e saídas
field-show-name = Nome do espectáculo
show-no-place = Gárdase no cartafol da aplicación. «Gardar como…» dálle un lugar.
outputs-text = Cada saída do espectáculo sae polas canles que escollas. A escolla queda neste ordenador, así que noutro lugar só hai que asignar as saídas do espectáculo.
output-add = Engadir unha saída
output-named = Saída { $n }
output-remove = Eliminar
output-delay = O dispositivo engade uns { $ms } ms a cada GO
output-delay-much = Unha tarxeta de son con cable, pola súa entrada directa ou exclusiva se a ten, responde antes.
field-output-name = Nome da saída
field-layout = Canles
layout-mono = Mono
layout-stereo = Estéreo
field-device = Dispositivo
device-system = Saída do sistema
device-default = Sen asignar: dispositivo do sistema
devices-refresh = Buscar dispositivos de novo
devices-drift = Hai saídas en varios dispositivos. Cada un ten o seu reloxo: dous sons longos pódense separar. O que teña que ir xunto debe usar un só dispositivo.
channel = Canle
channel-left = Esquerda
channel-right = Dereita

## Settings
settings-title = Configuración
settings-general = Xeral
settings-meters = Medidores e avisos
set-language = Idioma
language-system = O do sistema
settings-keys = Teclas
settings-keys-more = Preme unha tecla da lista para cambiala.
key-go = GO
key-stop = Fundido e parar todo (dúas veces: parar xa)
key-next = Preparar o cue seguinte
key-previous = Preparar o cue anterior
key-pause = Pausar todo, ou retomar
key-press = Preme unha tecla…
settings-show = GO e tempos
set-go-interval = Ignorar un segundo GO antes de
set-stop-fade = Fundido das paradas
set-pause-fade = Fundido da pausa
set-early-fade = Fundido do que se repite cando un segundo GO fai entrar o seguinte
set-clock-guard = Canto se ignora GO despois de que o reloxo dispare o cue preparado
set-clock-late = Con canto atraso pode disparar o reloxo un cue que non estaba listo
set-undo = Pasos que se poden desfacer
settings-files = Ficheiros
set-preload = Cues que se manteñen listos
set-panel = Cues do panel que se manteñen listos
set-memory = Memoria para eles
set-backups = Versións anteriores do espectáculo que se gardan
settings-sound = Son
settings-sound-more = Ten efecto a próxima vez que se inicie a aplicación.
set-rate = Frecuencia de mostraxe
set-buffer = Búfer, en mostras

## About
about-version = Versión { $version }
about-licence = Software libre baixo a Licenza Pública Xeral de GNU, versión 3 ou posterior.
about-warranty = Distribúese sen ningún tipo de garantía, e úsalo baixo a túa responsabilidade.
about-ai = O programa, a súa documentación e as súas traducións están feitos con axuda substancial de ferramentas de IA.
about-family = A FAMILIA FAUSTE
about-notices = AVISOS LEGAIS
about-libraries = Bibliotecas doutros autores

## Closing
closing-title = Hai algo soando
closing-text = Ao pechar, o son para.
closing-cancel = Cancelar
closing-stop = Parar e pechar

## The check
bar-check = Comprobar
check-title = Comprobación antes da función
check-good = Todo está listo
check-look = { $n ->
    [one] Nada fallaría, e hai { $n } cousa que mirar
   *[other] Nada fallaría, e hai { $n } cousas que mirar
}
check-fails = { $n ->
    [one] { $n } cousa fallaría neste espectáculo
   *[other] { $n } cousas fallarían neste espectáculo
}
check-fails-more = O espectáculo segue sen elas
check-to-look = PARA MIRAR
check-read = Ler todos os ficheiros ata o final
check-read-help = Atopa danos que o inicio dun ficheiro non mostra. Pode tardar uns minutos
check-read-done = { $n ->
    [one] Leuse { $n } ficheiro
   *[other] Léronse { $n } ficheiros
}
check-reading = Lendo: { $done } de { $total }
check-stop = Deixar de ler
check-lost = o seu dispositivo non está
check-unassigned = sen asignar, vai ao dispositivo predeterminado
check-muted = silenciada no mesturador deste ordenador
check-broken = o seu ficheiro falta ou non se pode ler
check-damaged = o seu ficheiro está danado
check-short = o seu ficheiro está cortado: acaba en { $secs } e debería chegar a { $says }
check-no-target = actúa sobre un cue que non está
check-empty-group = o grupo non ten nada que disparar
check-blocked = algún cue do grupo non soaría nunca: un anterior non remata, ou é un grupo en orde
check-no-output = non ten ningunha saída
check-channels = algunhas das súas canles non están no ficheiro e ignóranse
check-part = algúns momentos da súa parte non caben no ficheiro e ignóranse
check-outside = o seu ficheiro non está no cartafol do espectáculo
check-circle = volve a si mesmo, así que se pasa de largo
check-off = está desactivado
check-idle = non hai nada despois, así que non atrasa nada
check-no-screen = Hai imaxes ou vídeos, e ningunha pantalla onde proxectalos
check-no-video = Hai vídeos, e FFmpeg, que é o que os le, non está neste ordenador
action-check = Velas
locked = O espectáculo está bloqueado. Cambia a Ensaio para editalo

## The show with its media
menu-save-portable = Gardar cos seus ficheiros…
menu-sheet = Gardar a lista de cues…
sheet-page = Páxina para imprimir
sheet-table = Táboa (CSV)
sheet-chain = ANTES E DESPOIS
portable-title = Gardar cos seus ficheiros
portable-progress = Copia
portable-going = O espectáculo e os seus ficheiros cópianse nun cartafol novo. O espectáculo aberto non cambia, e podes seguir traballando
portable-stop = Parar a copia
portable-done = O espectáculo está en { $folder }
portable-done-more = Ese cartafol funciona en calquera ordenador. O espectáculo aberto segue sendo o de antes
portable-missing = { $n ->
    [one] { $n } ficheiro non se puido copiar:
   *[other] { $n } ficheiros non se puideron copiar:
}
portable-stopped = A copia parouse e non quedou nada dela
portable-failed = Non se puido facer a copia

## The report of the show
menu-reports = Informes das funcións
report-time = Hora
report-what = Que
report-number = N.º
report-cue = Cue
report-more = Detalle
report-show-starts = Empeza o modo función
report-show-ends = Remata o modo función
report-standby = Prepárase
report-next = Prepárase o seguinte
report-previous = Prepárase o anterior
report-stop-cue = Parada dun cue
report-press = Botón do panel
report-leave = Saída do bucle
report-repeat = Repetir unha vez
report-repeat-off = Repetición anulada
report-next-in = Ao cue seguinte do grupo
report-pause-cue = En pausa
report-resume-cue = Retomado
report-starts = Empeza
report-fades = Fai un fundido
report-stops = Para
report-ends = Remata
report-shows = En pantalla
report-sends = Mensaxe lanzada
report-dark = A pantalla queda en negro
report-not-seen = Non se ve na pantalla
report-not-sent = Mensaxe non enviada
report-projection-back = Volve a proxección
report-enters = Entrará ao rematar a volta
report-enters-now = Entrou antes de rematar a volta
report-broken = Non pode soar
report-loading = Aínda cargando: empeza cando estea listo
report-at-time = Disparado á súa hora
report-missed = Non disparado á súa hora
report-just-fired = GO ignorado: o reloxo acababa de disparalo
report-cancel-time = A súa hora cancelouse por hoxe
report-restore-time = A súa hora restaurouse
report-no-target = Non fixo nada: o seu obxectivo non soa
report-too-many = Non empezou: soan demasiados
report-lost = Dispositivo perdido
report-back = O dispositivo volveu
report-file = O seu ficheiro fallou
refused = O que escolliches non se pode usar
shows-title = Espectáculos
shows-bring = Traer un espectáculo…
shows-bring-more = Escolle o cartafol que «Gardar cos seus ficheiros» fixo noutro ordenador. Cópiase aquí, enteiro.
shows-open = Abrir
shows-open-show = Abrir { $show }
shows-open-now = aberto agora
shows-delete = Eliminar
shows-delete-show = Eliminar { $show }
shows-delete-sure = O espectáculo e os seus ficheiros de audio elimínanse para sempre.
sound-taken = Outra aplicación colleu o son do dispositivo
sound-taken-more = O espectáculo segue, pero pódense oír as dúas
may-sleep = O ordenador pode suspenderse só
may-sleep-more = O sistema non deixa que a aplicación o impida. Desactiva a suspensión na súa configuración.

listen-stop = Parar
listen-more = Escoitar nos auriculares
listen-stop-long = Deixar de escoitar nos auriculares
listen-on = nos teus auriculares
listen-title = Os teus auriculares
listen-text = Para escoitar un cue sen que o público o oia. Escolle un dispositivo, ou canles dun, que non use ningunha saída do espectáculo. Son para todos os espectáculos deste ordenador.
listen-no-device = Ningún
listen-none = Escolle os auriculares en Saídas para escoitar un cue
listen-shared = O espectáculo usa as canles dos auriculares: escolle outras en Saídas
listen-lost = Os auriculares non están conectados

settings-control = Control desde fóra
control-midi = Escoitar controladores MIDI: pedais, pads, teclados
control-inputs = Escoitando { $names }
control-no-input = Non hai ningunha entrada MIDI conectada
control-nothing = Nada
control-press = Prémeo no controlador…
control-move = Móveo de abaixo arriba…
control-forget = Esquecer o control de { $name }
control-panel = Panel { $place } { $name }
control-level = Nivel de { $place } { $name }
control-mute = Silencio de { $place } { $name }
trigger-note = Nota { $number }, canle { $channel }
trigger-controller = Controlador { $number }, canle { $channel }
trigger-program = Programa { $number }, canle { $channel }
control-osc = Escoitar OSC doutros programas
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, e /fauste/standby co número dun cue.
control-port = Porto UDP
control-network = Tamén desde outros dispositivos da rede
control-network-more = Calquera persoa desta rede pode disparar o espectáculo. Usa unha que só controles ti.
settings-destinations = Mensaxes a outros equipos
settings-destinations-more = Onde van os cues de mensaxe desde este ordenador: luces, unha mesa, outro programa. O espectáculo só garda os seus nomes.
destination-add-osc = Engadir un destino OSC
destination-add-midi = Engadir un destino MIDI
destination-named = Destino { $n }
destination-name = Nome do destino
destination-host = Enderezo IP
destination-bad-host = Non é un enderezo IP, como 192.168.1.20
destination-port = Saída MIDI
destination-remove = Quitar
destination-remove-named = Quitar o destino { $name }
input-lost = O controlador { $name } está desconectado
input-lost-more = Os seus botóns non fan nada. As teclas e o rato seguen funcionando.
input-back = O controlador { $name } está conectado de novo
osc-refused = Non se pode escoitar OSC:
not-seen = { $cue } non se ve na pantalla
not-sent = { $cue } non se envía a { $to }
not-sent-late = non puido saír a tempo, e tarde faría dano
destination-lost = O destino { $name } está desconectado
destination-lost-more = As súas mensaxes non se envían. O son segue.
destination-back = O destino { $name } volve estar conectado
projection-lost = Non está a pantalla da proxección
projection-lost-more = Revisa o cable. A imaxe volve soa con ela. O son segue.
projection-fallen = A proxección falla unha e outra vez
projection-fallen-more = Non se volve iniciar. O son segue. Para probar outra vez, cambia nos axustes onde se proxecta.

menu-remote = Controlar outro ordenador…
settings-remote = Control desde outro dispositivo
remote-on = Permitir que un teléfono ou outro ordenador controle este espectáculo
remote-on-more = No outro dispositivo, no menú: «Controlar outro ordenador». Os dous teñen que estar na mesma rede.
remote-address = Enderezo
remote-others = Tamén está en { $addresses }
remote-code = Código
remote-renew = Código novo
remote-port = Porto TCP
remote-no-network = Este ordenador non está en ningunha rede
remote-nobody = Non hai ningún dispositivo conectado
remote-devices = Conectados: { $names }
remote-refused = Outros dispositivos non poden entrar:
remote-title = Controlar outro ordenador
remote-how = No outro ordenador, abre Configuración e activa «Control desde outro dispositivo». Escribe aquí o que mostra.
remote-connect = Conectar
remote-sounds = Aquí hai algo soando. Párao primeiro.
remote-waits = Buscando…
remote-bad-address = Iso non é un enderezo.
remote-no-answer = Ninguén responde alí. Comproba o enderezo, que os dous estean na mesma rede, e a devasa do ordenador.
remote-bad-code = O código non é ese.
remote-full = Xa ten todos os dispositivos que admite.
remote-version = Ten a versión { $version }. Os dous necesitan a mesma.
remote-controls = Controlando { $name }
remote-play-here = Reproducir aquí
remote-lost = Sen conexión co outro ordenador
remote-lost-more = O seu espectáculo segue. O que premas agora non se fai, nin sequera máis tarde.
device-entered = { $name } controla este espectáculo
device-left = { $name } xa non controla este espectáculo
too-late = A túa orde chegou demasiado tarde e non se fixo
too-late-more = A rede vai lenta. Mira a lista antes de premer de novo.

## Trim silences and match levels
menu-trim = Recortar os silencios de todos
menu-match = Igualar os niveis de todos
scene-sound = Os seus sons
trim-cue = Recortar silencios
trim-cue-more = O inicio e o final van a onde soa o ficheiro
trim-done = { $n ->
    [0] Non había silencios que recortar
    [one] Recortouse un cue. Desfacer déixao como estaba
   *[other] Recortáronse { $n } cues. Desfacer déixaos como estaban
}
match-cue = Igualar o nivel
match-cue-more = O nivel vai a onde soa tan forte como os outros
match-going = Medindo canto soan: { $done } de { $total }
match-stop = Parar
match-done = { $n ->
    [0] Os niveis xa estaban ben
    [one] Cambiou o nivel dun cue. Desfacer déixao como estaba
   *[other] Cambiaron os niveis de { $n } cues. Desfacer déixaos como estaban
}
propose-left = { $n ->
    [one] Un non se puido medir
   *[other] { $n } non se puideron medir
}
set-loudness = Nivel ao igualar, por baixo do máximo dixital (LUFS)
set-peak = Distancia dos seus picos ao máximo dixital
set-match-new = Igualar o nivel dos audios que se engaden
set-silence = O que está a esta distancia do máximo dixital é silencio
set-margin = Silencio que se deixa a cada lado
settings-analysis = Recortar e igualar

## The end of a cue, the meters and the tone
voice-ending = a piques de rematar
meter-highest = Pico máis alto de { $output }: { $level } dB. Preme para borralo
meter-over = { $output } pasou do máximo dixital: { $level } dB. Preme para borralo
output-level = Nivel neste ordenador
mixer-text = Estes niveis son deste ordenador, por riba dos de cada cue. Non están no espectáculo.
mixer-level = Nivel de { $output }
mixer-mute = Silenciar
mixer-mute-output = Silenciar { $output }
tone-try = Probala
tone-try-output = Probar { $output } cun ton
tone-stop = Parar o ton
tone-stop-output = Parar o ton de { $output }
tone-more = Soa un ton nesta saída, á esquerda e despois á dereita. Só no ensaio
settings-levels = Nivel e saídas
settings-projection = Proxección
set-projection = As imaxes e os vídeos vense en
place-none = Ningunha pantalla
place-window = Unha xanela, para ensaiar
place-this = aquí está esta xanela
place-gone = non conectada
set-seen-height = Altura máxima dun vídeo, en liñas
projection-no-video = Para ver vídeos, instala FFmpeg neste ordenador. As imaxes non o necesitan.
settings-fades = Fundidos
settings-times = Espera antes e o que vén despois
settings-others = O que lles fai aos demais
settings-colour = Cor
settings-paste = Pegar
set-end-warning = Avisar antes de que remate un cue (0: nunca)
set-peak-hold = Un medidor mantén o pico durante
set-tone-level = Ton que proba unha saída, por baixo do máximo dixital
set-tone-length = Canto soa a cada lado

## The pages of the panel
page-named = Páxina { $n }
page-new = Páxina nova
page-of = Páxina do panel: { $page }
page-sounding = Páxina do panel: { $page }, soando
page-rename = Cambiar o nome da páxina
page-remove = Borrar a páxina e os seus botóns
key-page-next = Páxina seguinte do panel
key-page-previous = Páxina anterior do panel
page-name = Nome da páxina
field-page = Páxina
panel-border = Largura do panel
