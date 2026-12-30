# Fauste Live, català. Translated from en-US with AI.

show-unnamed = Espectacle sense nom
scene-unnamed = Escena nova

## The bar
menu-show = Espectacle: { $name }
menu-new = Espectacle nou
menu-open = Obre…
menu-save-as = Desa com a…
menu-undo = Desfés
menu-redo = Refés
menu-renumber = Renumera tot l'espectacle
menu-find = Cercar…
find-hint = Número, nom, notes o fitxer
find-count = { $n } trobats
find-next = Següent trobat
find-previous = Anterior trobat
find-close = Tancar la cerca
menu-fold = Plega totes les escenes i grups
menu-unfold = Desplega totes les escenes i grups
menu-about = Quant a Fauste Live
menu-close = Tanca
bar-menu = Menú
row-edit = Edita
row-leave = Treu la selecció
bar-add = Afegeix
bar-outputs = Sortides
bar-mixer = Mesclador
bar-panel = Panell
bar-settings = Configuració
saved-at = Desat { $time }
saved-failed = Sense desar
page-back = Torna a la llista
mode-rehearsal = Assaig
mode-show = Funció
mode-rehearsal-name = Mode assaig
mode-show-name = Mode funció
mode-rehearsal-hint = Es pot reproduir qualsevol cue des de la seva fila, i moure'l amb un clic al seu progrés
mode-show-hint = Només GO i el panell inicien un so

## The controls
standby = PREPARAT
standby-enters = ENTRA EN { $time }
standby-broken = PREPARAT, NO POT SONAR
standby-empty = Afegeix el primer fitxer d'àudio
standby-end = Final de la llista
go-too-soon = Ignorat: massa aviat
go-loading = S'està carregant…
go-ends-pass = En acabar aquesta passada
go-enters-now = Que entri ara
fade-stop = Fos i atura-ho tot
panic = ATURA ARA
panic-key = { $key } dos cops
pause-all = Pausa-ho tot
resume-all = Reprèn
key-space = Espai
key-escape = Escape

## The list
column-number = Núm.
column-cue = CUE
column-kind = TIPUS
column-before = ABANS
column-time = DURADA
column-after = DESPRÉS
column-target = SORTIDA
list-empty-touch = Afegeix fitxers d'àudio amb el botó +
list-empty = Afegeix fitxers d'àudio amb el botó, o deixa'ls anar aquí
kind-audio = àudio
kind-fade = fos
kind-stop = atura
kind-leave = sortida del bucle
kind-wait = espera
kind-group = grup
kind-go-to = anar a
kind-video = vídeo
kind-picture = imatge
kind-black = negre
kind-text = text
kind-message = missatge
kind-scene = escena
time-cut = tall
target-all = tot
target-missing = falta el cue
target-no-output = sense sortida
row-standby = preparat
row-sounding = sonant
row-shown = en pantalla
row-paused = en pausa
row-folded = plegat
row-broken = no pot sonar
row-off = desactivat
row-clears = atura els altres
row-until-left = fins que se’n surti
row-loops = { $n ->
    [one] un bucle
   *[other] { $n } bucles
}
row-at-go = es repeteix fins a GO
row-at = a les { $time }
row-waits = espera { $time }
row-play = Reprodueix { $cue }
row-stop = Atura { $cue } des dels seus detalls
row-loading = S'està carregant { $cue }, no el reprodueixis
row-in-group = al grup { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Fitxers d'àudio…
add-seen = Imatges i vídeos…
add-fade = Fos
add-stop = Atura
add-leave = Sortida del bucle
add-wait = Espera
add-fade-below = Afegeix a sota una fosa seva
add-stop-below = Afegeix a sota una aturada seva
add-leave-below = Afegeix a sota la sortida del seu bucle
add-wait-below = Afegeix a sota una espera
add-group = Grup
add-go-to = Anar a
add-black = Pantalla en negre
add-text = Text a la pantalla
add-message = Missatge a un altre equip
wait-named = Espera
group-named = Grup
go-to-named = Anar a { $cue }
leave-named = { $cue }: surt del bucle
add-scene = Escena
add-scene-inside = Escena dins d'aquesta
fade-named = Fos de sortida de { $cue }
stop-named = Silenci
black-named = Negre
text-named = Text
message-named = Missatge

## The details
editor-cue = Cue
editor-scene = Escena
editor-close = Tanca els detalls
field-number = Número
field-name = Nom
field-notes = Notes
field-colour = Color
field-off = Desactivat
field-off-more = Conserva el seu lloc i res no el llança. En una cadena, els seus temps continuen comptant.
field-file = Fitxer
field-picture = Projecta'n la imatge
field-fit = A la pantalla
fit-whole = Sencera, amb negre al voltant
fit-fill = Cobreix la pantalla i perd les vores
field-text = El que diu
text-size = Alçada de les lletres, en % de la pantalla
text-place = A quina part de la pantalla
place-top = A dalt
place-middle = Al mig
place-bottom = A baix
text-note = Sobre negre, en lloc del que hi havia a la pantalla. Si no hi cap, es fa més petit.
field-seen-fade = Fos de la imatge
field-message = Què s'envia
message-osc = OSC
message-note-on = MIDI: inici de nota
message-note-off = MIDI: fi de nota
message-controller = MIDI: canvi de control
message-program = MIDI: canvi de programa
message-bytes = MIDI: en hexadecimal
field-address = Adreça OSC
field-arguments = Arguments
field-arguments-more = Separats per espais: 1 és un enter, 0.5 un decimal i "Escena 1" un text.
field-bytes = El missatge sencer, com ara F0 7F 01 02 01 01 31 F7
field-channel = Canal
field-note = Nota
field-velocity = Velocitat
field-controller = Controlador
field-value = Valor
field-program = Programa
field-destination = Destinació
destination-none = Cap
destinations-open = Destinacions…
message-now = Envia ara
message-now-more = Per provar-ho. La llista es queda on és
fault-malformed = el missatge no està ben escrit
fault-unknown = aquest ordinador no té cap destinació amb aquest nom per a ell
fault-unreachable = la seva sortida MIDI no està connectada, o la seva adreça no és vàlida
fault-itself = va a aquesta mateixa aplicació, que es controlaria a si mateixa
field-at-end = En acabar hi queda
end-black = Negre
end-stay = La seva última imatge
field-level = Nivell
field-sends = Sortides
send-level = Nivell a { $output }
send-balance = Balanç a { $output }
field-channels = Tria els canals del fitxer
channels-ignored = Alguns d'aquests canals no són al fitxer. Si no en queda cap, es reprodueix sencer, en estèreo.
field-duck = Abaixa els altres mentre sona
duck-level = Quant
duck-down = Temps per baixar
duck-up = Temps per tornar
field-clears = Atura els altres quan comença
clears-panel = També els del panell
field-target = Actua sobre
field-to-level = Baixa o puja fins a
fade-level = Canvia el nivell del cue
fade-sends = Sortides que canvien
fade-nothing = No canvia res: tria el nivell del cue o una sortida.
field-duration = Durada
field-curve = Corba
field-stop-target = Atura'l al final
field-fade = Temps del fos (0 talla)
file-change = Canvia el fitxer…
part-open = Configura…
leave-note = La passada que sona acaba, i el cue continua amb el que ve després del bucle.
leave-no-loop = Aquest cue no té cap bucle del qual sortir.
field-go-to = Va a
go-to-note = El cue preparat passa a ser aquell, sense gastar cap GO, i no sona res. Per continuar més enllà, mou el preparat amb les fletxes.
field-chain = Abans i després
field-wait = Espera abans
field-then = Després
field-after = Temps fins al següent
then-nothing = Res: espera el GO
then-continue = Continua: el següent, comptant des del seu inici
then-follow = Segueix: el següent, comptant des del seu final
then-at-go = Al GO: es repeteix fins a GO, i llavors entra el següent
then-next = Després llança { $cue }.
then-none = No hi ha cap cue després per llançar.
then-in-group = El que es llança després ho decideix el seu grup.
at-go-note = Es repeteix el seu últim bucle, o tot ell si no en té. GO deixa acabar la passada i el que soni després, amb una passada de cada bucle que quedi. Un segon GO fa entrar el següent a l'instant.
field-at = Llança'l a una hora del dia
at-hours = Hores
at-minutes = Minuts
at-seconds = Segons
at-note = Un cop al dia, pel rellotge d'aquest ordinador i només en Funció. La franja de baix mostra el proper, i allà es pot cancel·lar.
field-group = Cues del grup
group-how = Com els llança GO
group-at-once = Tots alhora
group-empty = És buit. Afegeix-hi un cue aquí, o arrossega'l a la llista entre els del grup.
group-make = Agrupa
group-undo = Desagrupa
group-remove-all = Suprimeix el grup amb els seus cues
group-out = Treu del grup
group-bring = Porta els seus cues a dins
group-fold = Plega el grup
group-unfold = Desplega el grup
group-elsewhere = Alguns dels seus cues són en una altra part de la llista: GO els llança amb el grup, i un altre cop a les seves files.
group-add = Afegeix un cue al grup
group-remove = Treu { $cue } del grup
group-note = GO els llança tots alhora, cadascun amb la seva espera. GO no els torna a llançar quan baixa per la llista.
group-in-order = Un darrere l'altre
group-crossfade = Fos encadenat
group-forever = Repeteix fins que s'aturi
group-times = Vegades
group-earlier = Puja { $cue } dins del grup
group-note-order = GO llança el primer, i cadascun dels altres entra quan acaba l'anterior. El fos encadenat és només entre dos cues d'àudio, el segon sense espera.
file-broken = No pot sonar:
curve-linear = Lineal
curve-equal-power = Potència constant
colour-none = Sense color
colour-red = Vermell
colour-orange = Taronja
colour-yellow = Groc
colour-green = Verd
colour-teal = Verd blavós
colour-blue = Blau
colour-violet = Violeta
colour-pink = Rosa
colour-grey = Gris
cue-to-standby = Prepara'l
cue-remove = Suprimeix
cue-duplicate = Duplicar
cue-turn-off = Desactivar
cue-turn-on = Activar
cue-mark = Selecciona’n uns quants
field-settings = Ajustos per a altres cues
settings-copy = Copiar els seus ajustos
settings-none = Copia els ajustos d’un cue i aquí podràs enganxar-los a tots aquests.
settings-of = Enganxar els de { $cue }:
move-up = Mou amunt
move-down = Mou avall
scene-in = Posa-la dins de l'anterior
scene-out = Treu-la a fora
scene-renumber = Renumera el que conté
scene-remove = Suprimeix només el títol
scene-remove-all = Suprimeix-la amb tots els seus cues

## The part of a file
part-title = { $cue }
window-close = Tanca la finestra
tab-part = Fragment, foses i bucles
tab-outputs = Nivell i sortides
tab-picture = Imatge
tab-others = Què fa amb els altres
part-wave = Forma d'ona
part-reading = S'està llegint la forma d'ona…
part-start = Inici
part-end = Final
part-fade-in = Fos d'entrada
part-fade-out = Fos de sortida
part-to-end = Fins al final del fitxer
loops-title = Bucles
loops-help = S'escolten en ordre i cap no passa per sobre d'un altre. En sortir d'un se segueix fins al següent.
loop-add = Afegir un bucle
loop-remove = Treure el bucle { $n }
loop-start = Inici del bucle { $n }
loop-end = Final del bucle { $n }
loop-forever = Fins que se'n surti
loop-times = Passades del bucle { $n }
points-title = Nivell sobre el so
points-help = Fes doble clic a la forma d'ona per afegir un punt, i arrossega'l. El nivell només baixa des del del cue. El que canviïs se sent el pròxim cop que es llanci.
point-add = Afegeix un punt
point-at = Punt { $n }
point-level = Nivell del punt { $n }
point-remove = Treu el punt { $n }
part-fit = Mostra-la sencera
part-play = Reprodueix
part-invalid = Alguns d'aquests valors no es poden reproduir i s'ignoren: comprova que l'inici és abans que el final i que cada bucle és entre tots dos, sense trepitjar-ne cap altre, i no dura menys de 0,05 s.
part-help = Arrossega les marques o escriu els temps. La roda l'acosta. El que ja sona no canvia fins que es torni a llançar. A l'assaig, un clic hi porta el cue que sona.

## The panel
panel-title = Panell
panel-stop = Atura el panell
panel-toggle = Mostra o amaga el panell
panel-close = Tanca el panell
panel-add = Afegeix al panell
panel-empty = Cues que es llancen en qualsevol moment, amb un botó o una tecla. GO no hi arriba mai. Afegeix el primer amb +.
panel-fire = Llança { $cue }
panel-edit = Detalls de { $cue }
panel-details = Detalls…
panel-earlier = Mou abans
panel-later = Mou després
field-button = Botó
field-key = Tecla
key-none = Cap
key-remove = Treu la tecla
field-again = Si es prem mentre sona
again-restart = Torna a començar
again-stop = S'atura, amb un fos
again-over = En sona un altre a sobre

## What sounds
sounding-none = NO SONA RES
sounding-unknown = NO SE SAP QUÈ HI SONA
sounding = SONANT: { $n }
voice-stop = Atura
screen-black = Negre
screen-black-more = Deixa la pantalla en negre
voice-stop-cue = Atura { $cue }
voice-cut-cue = Talla { $cue }
group-next = Cue següent de { $cue }
voice-pause-cue = Pausa { $cue }
voice-resume-cue = Reprèn { $cue }
voice-repeat = Repeteix una vegada
voice-repeat-off = No repeteixis
voice-repeat-cue = Repeteix { $cue } una vegada quan acabi
voice-repeat-off-cue = { $cue } es repetirà una vegada: no el repeteixis
voice-leave = Surt del bucle
voice-leave-cue = Surt del bucle de { $cue }
voice-last = Última passada
voice-position = Posició de { $cue }
waiting = EN ESPERA: { $n }
timer-waits = Comença sol d'aquí a
timer-loading = S'està carregant, comença quan estigui a punt
timer-cancel = Cancel·la
timer-cancel-cue = Cancel·la { $cue }
time-cancelled = avui no ({ $time })
time-restore = Restaura
time-cancel-cue = Cancel·la per avui l'hora de { $cue }
time-restore-cue = Restaura l'hora de { $cue }
output-lost = sense so
output-muted = silenciada

## Notices
no-notices = Sense avisos
notices-all = { $n ->
    [one] Mostra'l
   *[other] Mostra'n { $n }
}
notices-more = { $n ->
    [one] { $n } avís més
   *[other] { $n } avisos més
}
notice-close = Tanca l'avís
outputs-on = { $outputs } a «{ $device }»
output-unassigned = { $output } (sense assignar)
link-starting = S'està iniciant…
link-lost = El motor de so s'ha tancat i se n'està iniciant un altre
link-lost-more = El que sonava s'ha aturat. L'espectacle es torna a obrir on era, i res no sona sol.
link-back = El motor de so s'ha tancat i se n'ha iniciat un altre
link-failed = El motor de so no s'inicia
device-lost = «{ $device }» no hi és
device-lost-more = Sense so: { $outputs }. L'espectacle continua i el so torna amb el dispositiu.
device-back = «{ $device }» ha tornat
standby-is-broken = El cue { $cue } no pot sonar
standby-is-broken-more = GO no fa res mentre estigui preparat.
cues-broken = { $n ->
    [one] { $n } cue de la llista no pot sonar
   *[other] { $n } cues de la llista no poden sonar
}
cue-loading = El cue { $cue } s'està carregant
cue-loading-more = Sonarà tan bon punt estigui a punt.
paused = En pausa: { $cues }
paused-more = Res no continua sol, i GO no ho reprèn.
pause-key-taken = { $key } és d'un botó del panell: Pausa-ho tot no té tecla
pause-key-taken-more = Tria una altra tecla a Configuració.
save-failed = L'espectacle no es desa a { $path }
save-failed-copy = N'hi ha una còpia a { $copy }
end-of-list = La llista s'ha acabat: no hi ha cap cue preparat
nothing-sounding = El cue { $cue } no ha fet res: el seu objectiu no sona
left-out = El cue { $cue } no es pot reproduir i s'ha deixat fora
at-its-time = El cue { $cue } s'ha llançat a la seva hora
just-fired = Aquest GO s'ha ignorat: el rellotge acabava de llançar el cue { $cue }
time-missed = El cue { $cue } no s'ha llançat a la seva hora
time-missed-more = No estava llest, tot estava en pausa o el rellotge va passar de llarg. GO encara el pot llançar.
times-wait = Les hores del dia d'aquest espectacle no estan actives
times-wait-more = S'ha obert en Funció. Fins que les activis, el rellotge no llança res.
times-accept = Activa les hores
too-many-voices = El cue { $cue } no ha començat: en sonen massa
cue-sounding = El cue { $cue } està sonant i no es pot canviar així
last-output = Un espectacle necessita almenys una sortida
no-realtime = El sistema no dona prioritat al so
no-realtime-more = Es pot tallar si l'ordinador està molt ocupat.
not-opened = No s'ha obert { $path }
not-opened-newer = Es va fer amb una versió més nova de Fauste Live.
from-backup = L'espectacle estava malmès i se n'ha obert una versió anterior
from-backup-more = Comprova els últims canvis.
repaired = Alguns valors de l'espectacle eren incorrectes i s'han corregit
still-sounding = Atura el so per obrir un altre espectacle
action-skip = Ves al següent  { $key }
action-find-file = Cerca el fitxer…
action-retry = Torna-ho a provar
action-send-elsewhere = Envia a una altra sortida
devices-none = No hi ha cap altre dispositiu

## Outputs
outputs-title = Espectacle i sortides
field-show-name = Nom de l'espectacle
show-no-place = Es guarda a la carpeta de l'aplicació. «Desa com a…» li dona un lloc.
outputs-text = Cada sortida de l'espectacle surt pels canals que triïs. La tria es queda en aquest ordinador, així que en un altre lloc només cal assignar les sortides de l'espectacle.
output-add = Afegeix una sortida
output-named = Sortida { $n }
output-remove = Suprimeix
output-delay = El dispositiu afegeix uns { $ms } ms a cada GO
output-delay-much = Una targeta de so amb cable, per la seva entrada directa o exclusiva si en té, respon abans.
field-output-name = Nom de la sortida
field-layout = Canals
layout-mono = Mono
layout-stereo = Estèreo
field-device = Dispositiu
device-system = Sortida del sistema
device-default = Sense assignar: dispositiu del sistema
devices-refresh = Torna a cercar dispositius
devices-drift = Hi ha sortides en diversos dispositius. Cadascun té el seu rellotge: dos sons llargs es poden separar. El que hagi d'anar junt ha d'usar un sol dispositiu.
channel = Canal
channel-left = Esquerre
channel-right = Dret

## Settings
settings-title = Configuració
settings-general = General
settings-meters = Mesuradors i avisos
set-language = Idioma
language-system = El del sistema
settings-keys = Tecles
settings-keys-more = Prem una tecla de la llista per canviar-la.
key-go = GO
key-stop = Fos i atura-ho tot (dos cops: atura ara)
key-next = Prepara el cue següent
key-previous = Prepara el cue anterior
key-pause = Pausa-ho tot, o reprèn
key-press = Prem una tecla…
settings-show = GO i temps
set-go-interval = Ignora un segon GO abans de
set-stop-fade = Fos de les aturades
set-pause-fade = Fos de la pausa
set-early-fade = Fos del que es repeteix quan un segon GO fa entrar el següent
set-clock-guard = Quant de temps s'ignora GO després que el rellotge llanci el cue preparat
set-clock-late = Amb quant de retard pot llançar el rellotge un cue que no estava llest
set-undo = Passos que es poden desfer
settings-files = Fitxers
set-preload = Cues que es mantenen a punt
set-panel = Cues del panell que es mantenen a punt
set-memory = Memòria per a ells
set-backups = Versions anteriors de l'espectacle que es guarden
settings-sound = So
settings-sound-more = Té efecte la propera vegada que s'iniciï l'aplicació.
set-rate = Freqüència de mostreig
set-buffer = Memòria intermèdia, en mostres

## About
about-version = Versió { $version }
about-licence = Programari lliure sota la Llicència Pública General de GNU, versió 3 o posterior.
about-warranty = Es distribueix sense cap mena de garantia, i l'uses sota la teva responsabilitat.
about-ai = El programa, la documentació i les traduccions s'han fet amb ajuda substancial d'eines d'IA.
about-family = LA FAMÍLIA FAUSTE
about-notices = AVISOS LEGALS
about-libraries = Biblioteques d'altres autors

## Closing
closing-title = Hi ha alguna cosa sonant
closing-text = En tancar, el so s'atura.
closing-cancel = Cancel·la
closing-stop = Atura i tanca

## The check
bar-check = Comprova
check-title = Comprovació abans de la funció
check-good = Tot està a punt
check-look = { $n ->
    [one] Res no fallaria, i hi ha { $n } cosa per mirar
   *[other] Res no fallaria, i hi ha { $n } coses per mirar
}
check-fails = { $n ->
    [one] { $n } cosa fallaria en aquest espectacle
   *[other] { $n } coses fallarien en aquest espectacle
}
check-fails-more = L'espectacle continua sense elles
check-to-look = PER MIRAR
check-read = Llegeix tots els fitxers fins al final
check-read-help = Troba danys que l'inici d'un fitxer no mostra. Pot trigar uns minuts
check-read-done = { $n ->
    [one] S'ha llegit { $n } fitxer
   *[other] S'han llegit { $n } fitxers
}
check-reading = S'està llegint: { $done } de { $total }
check-stop = Deixa de llegir
check-lost = el seu dispositiu no hi és
check-unassigned = sense assignar, va al dispositiu per defecte
check-muted = silenciada al mesclador d’aquest ordinador
check-broken = el seu fitxer falta o no es pot llegir
check-damaged = el seu fitxer està malmès
check-short = el seu fitxer està tallat: acaba a { $secs } i hauria d'arribar a { $says }
check-no-target = actua sobre un cue que no hi és
check-empty-group = el grup no té res per llançar
check-blocked = algun cue del grup no sonaria mai: un d'anterior no acaba, o és un grup en ordre
check-no-output = no té cap sortida
check-channels = alguns dels seus canals no són al fitxer i s'ignoren
check-part = alguns moments de la seva part no caben al fitxer i s'ignoren
check-outside = el seu fitxer no és a la carpeta de l'espectacle
check-circle = torna a si mateix, així que es passa de llarg
check-off = està desactivat
check-idle = no hi ha res després, així que no endarrereix res
check-no-screen = Hi ha imatges o vídeos, i cap pantalla on projectar-los
check-no-video = Hi ha vídeos, i FFmpeg, que és el que els llegeix, no és en aquest ordinador
action-check = Mostra-les
locked = L'espectacle està bloquejat. Canvia a Assaig per editar-lo

## The show with its media
menu-save-portable = Desa amb els seus fitxers…
menu-sheet = Desa la llista de cues…
sheet-page = Pàgina per imprimir
sheet-table = Taula (CSV)
sheet-chain = ABANS I DESPRÉS
portable-title = Desa amb els seus fitxers
portable-progress = Còpia
portable-going = L'espectacle i els seus fitxers es copien a una carpeta nova. L'espectacle obert no canvia, i pots continuar treballant
portable-stop = Atura la còpia
portable-done = L'espectacle és a { $folder }
portable-done-more = Aquesta carpeta funciona en qualsevol ordinador. L'espectacle obert continua sent el d'abans
portable-missing = { $n ->
    [one] { $n } fitxer no s'ha pogut copiar:
   *[other] { $n } fitxers no s'han pogut copiar:
}
portable-stopped = La còpia s'ha aturat i no n'ha quedat res
portable-failed = No s'ha pogut fer la còpia

## The report of the show
menu-reports = Informes de les funcions
report-time = Hora
report-what = Què
report-number = Núm.
report-cue = Cue
report-more = Detall
report-show-starts = Comença el mode funció
report-show-ends = Acaba el mode funció
report-standby = Es prepara
report-next = Es prepara el següent
report-previous = Es prepara l'anterior
report-stop-cue = Aturada d'un cue
report-press = Botó del panell
report-leave = Sortida del bucle
report-repeat = Repetir una vegada
report-repeat-off = Repetició anul·lada
report-next-in = Al cue següent del grup
report-pause-cue = En pausa
report-resume-cue = Reprès
report-starts = Comença
report-fades = Fa un fos
report-stops = S'atura
report-ends = Acaba
report-shows = En pantalla
report-sends = Missatge llançat
report-dark = La pantalla queda en negre
report-not-seen = No es veu a la pantalla
report-not-sent = Missatge no enviat
report-projection-back = Torna la projecció
report-enters = Entrarà en acabar la passada
report-enters-now = Ha entrat abans d'acabar la passada
report-broken = No pot sonar
report-loading = Encara es carrega: comença quan estigui a punt
report-at-time = Llançat a la seva hora
report-missed = No llançat a la seva hora
report-just-fired = GO ignorat: el rellotge l'acabava de llançar
report-cancel-time = La seva hora s'ha cancel·lat per avui
report-restore-time = La seva hora s'ha restaurat
report-no-target = No ha fet res: el seu objectiu no sona
report-too-many = No ha començat: en sonen massa
report-lost = Dispositiu perdut
report-back = El dispositiu ha tornat
report-file = El seu fitxer ha fallat
refused = El que has triat no es pot fer servir
shows-title = Espectacles
shows-bring = Porta un espectacle…
shows-bring-more = Tria la carpeta que «Desa amb els seus fitxers» va fer en un altre ordinador. Es copia aquí, sencera.
shows-open = Obre
shows-open-show = Obre { $show }
shows-open-now = obert ara
shows-delete = Suprimeix
shows-delete-show = Suprimeix { $show }
shows-delete-sure = L'espectacle i els seus fitxers d'àudio se suprimeixen per sempre.
sound-taken = Una altra aplicació ha pres el so del dispositiu
sound-taken-more = L'espectacle continua, però es poden sentir totes dues
may-sleep = L'ordinador es pot adormir tot sol
may-sleep-more = El sistema no deixa que l'aplicació ho impedeixi. Desactiva la suspensió a la seva configuració.

listen-stop = Atura
listen-more = Escolta als auriculars
listen-stop-long = Deixa d'escoltar als auriculars
listen-on = als teus auriculars
listen-title = Els teus auriculars
listen-text = Per escoltar un cue sense que el públic el senti. Tria un dispositiu, o canals d'un, que no faci servir cap sortida de l'espectacle. Són per a tots els espectacles d'aquest ordinador.
listen-no-device = Cap
listen-none = Tria els auriculars a Sortides per escoltar un cue
listen-shared = L'espectacle fa servir els canals dels auriculars: tria'n d'altres a Sortides
listen-lost = Els auriculars no estan connectats

settings-control = Control des de fora
control-midi = Escolta controladors MIDI: pedals, pads, teclats
control-inputs = S'escolta { $names }
control-no-input = No hi ha cap entrada MIDI connectada
control-nothing = Res
control-press = Prem-ho al controlador…
control-move = Mou-lo de baix a dalt…
control-forget = Oblida el control de { $name }
control-panel = Panell { $place } { $name }
control-level = Nivell de { $place } { $name }
control-mute = Silenci de { $place } { $name }
trigger-note = Nota { $number }, canal { $channel }
trigger-controller = Controlador { $number }, canal { $channel }
trigger-program = Programa { $number }, canal { $channel }
control-osc = Escolta OSC d'altres programes
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, i /fauste/standby amb el número d'un cue.
control-port = Port UDP
control-network = També des d'altres dispositius de la xarxa
control-network-more = Qualsevol persona d'aquesta xarxa pot llançar l'espectacle. Fes-ne servir una que només controlis tu.
settings-destinations = Missatges a altres equips
settings-destinations-more = On van els cues de missatge des d'aquest ordinador: llums, una taula, un altre programa. L'espectacle només en guarda els noms.
destination-add-osc = Afegeix una destinació OSC
destination-add-midi = Afegeix una destinació MIDI
destination-named = Destinació { $n }
destination-name = Nom de la destinació
destination-host = Adreça IP
destination-bad-host = No és una adreça IP, com ara 192.168.1.20
destination-port = Sortida MIDI
destination-remove = Treu
destination-remove-named = Treu la destinació { $name }
input-lost = El controlador { $name } està desconnectat
input-lost-more = Els seus botons no fan res. Les tecles i el ratolí continuen funcionant.
input-back = El controlador { $name } torna a estar connectat
osc-refused = No es pot escoltar OSC:
not-seen = { $cue } no es veu a la pantalla
not-sent = { $cue } no s'envia a { $to }
not-sent-late = no va poder sortir a temps, i tard faria mal
destination-lost = La destinació { $name } està desconnectada
destination-lost-more = Els seus missatges no s'envien. El so continua.
destination-back = La destinació { $name } torna a estar connectada
projection-lost = No hi ha la pantalla de la projecció
projection-lost-more = Revisa el cable. La imatge hi torna sola. El so continua.
projection-fallen = La projecció falla una vegada i una altra
projection-fallen-more = No es torna a iniciar. El so continua. Per provar-ho un altre cop, canvia als ajustos on es projecta.

menu-remote = Controla un altre ordinador…
settings-remote = Control des d'un altre dispositiu
remote-on = Permet que un telèfon o un altre ordinador controli aquest espectacle
remote-on-more = A l'altre dispositiu, al menú: «Controla un altre ordinador». Tots dos han d'estar a la mateixa xarxa.
remote-address = Adreça
remote-others = També és a { $addresses }
remote-code = Codi
remote-renew = Codi nou
remote-port = Port TCP
remote-no-network = Aquest ordinador no és a cap xarxa
remote-nobody = No hi ha cap dispositiu connectat
remote-devices = Connectats: { $names }
remote-refused = No poden entrar altres dispositius:
remote-title = Controla un altre ordinador
remote-how = A l'altre ordinador, obre Configuració i activa «Control des d'un altre dispositiu». Escriu aquí el que mostra.
remote-connect = Connecta
remote-sounds = Aquí hi ha alguna cosa sonant. Atura-la primer.
remote-waits = S'està cercant…
remote-bad-address = Això no és una adreça.
remote-no-answer = Ningú no hi respon. Comprova l'adreça, que tots dos siguin a la mateixa xarxa, i el tallafoc de l'ordinador.
remote-bad-code = El codi no és aquest.
remote-full = Ja té tots els dispositius que admet.
remote-version = Té la versió { $version }. Tots dos necessiten la mateixa.
remote-controls = Controlant { $name }
remote-play-here = Reprodueix aquí
remote-lost = No hi ha connexió amb l'altre ordinador
remote-lost-more = El seu espectacle continua. El que premis ara no es fa, ni tan sols més tard.
device-entered = { $name } controla aquest espectacle
device-left = { $name } ja no controla aquest espectacle
too-late = La teva ordre ha arribat massa tard i no s'ha fet
too-late-more = La xarxa va lenta. Mira la llista abans de tornar a prémer.

## Trim silences and match levels
menu-trim = Retalla els silencis de tots
menu-match = Iguala els nivells de tots
scene-sound = Els seus sons
trim-cue = Retalla els silencis
trim-cue-more = L'inici i el final van a on sona el fitxer
trim-done = { $n ->
    [0] No hi havia silencis per retallar
    [one] S'ha retallat un cue. Desfés el torna a deixar com estava
   *[other] S'han retallat { $n } cues. Desfés els torna a deixar com estaven
}
match-cue = Iguala el nivell
match-cue-more = El nivell va a on sona tan fort com els altres
match-going = S'està mesurant com de fort sonen: { $done } de { $total }
match-stop = Atura
match-done = { $n ->
    [0] Els nivells ja estaven bé
    [one] Ha canviat el nivell d'un cue. Desfés el torna a deixar com estava
   *[other] Han canviat els nivells de { $n } cues. Desfés els torna a deixar com estaven
}
propose-left = { $n ->
    [one] Un no s'ha pogut mesurar
   *[other] { $n } no s'han pogut mesurar
}
set-loudness = Nivell en igualar, per sota del màxim digital (LUFS)
set-peak = Els seus pics es queden a aquesta distància del màxim digital
set-match-new = Iguala el nivell dels àudios que s'afegeixen
set-silence = El que és a aquesta distància del màxim digital és silenci
set-margin = Silenci que es deixa a cada costat
settings-analysis = Retallar i igualar

## The end of a cue, the meters and the tone
voice-ending = a punt d'acabar
meter-highest = Pic més alt de { $output }: { $level } dB. Prem per esborrar-lo
meter-over = { $output } ha passat del màxim digital: { $level } dB. Prem per esborrar-ho
output-level = Nivell en aquest ordinador
mixer-text = Aquests nivells són d’aquest ordinador, per damunt dels de cada cue. No són a l’espectacle.
mixer-level = Nivell de { $output }
mixer-mute = Silencia
mixer-mute-output = Silencia { $output }
tone-try = Prova-la
tone-try-output = Prova { $output } amb un to
tone-stop = Atura el to
tone-stop-output = Atura el to de { $output }
tone-more = Sona un to en aquesta sortida, a l'esquerra i després a la dreta. Només a l'assaig
settings-levels = Nivell i sortides
settings-projection = Projecció
set-projection = Les imatges i els vídeos es veuen a
place-none = Cap pantalla
place-window = Una finestra, per assajar
place-this = aquí hi ha aquesta finestra
place-gone = no connectada
set-seen-height = Alçada màxima d'un vídeo, en línies
projection-no-video = Per veure vídeos, instal·la FFmpeg en aquest ordinador. Les imatges no el necessiten.
settings-fades = Fosos
settings-times = Espera abans i el que ve després
settings-others = El que fa als altres
settings-colour = Color
settings-paste = Enganxar
set-end-warning = Avisa abans que acabi un cue (0: mai)
set-peak-hold = Un mesurador manté el pic durant
set-tone-level = To que prova una sortida, per sota del màxim digital
set-tone-length = Quant sona a cada costat

## The pages of the panel
page-named = Pàgina { $n }
page-new = Pàgina nova
page-of = Pàgina del panell: { $page }
page-sounding = Pàgina del panell: { $page }, sonant
page-rename = Canvia el nom de la pàgina
page-remove = Esborra la pàgina i els seus botons
key-page-next = Pàgina següent del panell
key-page-previous = Pàgina anterior del panell
page-name = Nom de la pàgina
field-page = Pàgina
panel-border = Amplada del panell
