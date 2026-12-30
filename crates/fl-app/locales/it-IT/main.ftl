# Fauste Live, italiano. Translated from en-US with AI.

show-unnamed = Spettacolo senza nome
scene-unnamed = Nuova scena

## The bar
menu-show = Spettacolo: { $name }
menu-new = Nuovo spettacolo
menu-open = Apri…
menu-save-as = Salva con nome…
menu-undo = Annulla
menu-redo = Ripeti
menu-renumber = Rinumera tutto lo spettacolo
menu-find = Cerca…
find-hint = Numero, nome, note o file
find-count = { $n } trovati
find-next = Risultato successivo
find-previous = Risultato precedente
find-close = Chiudi la ricerca
menu-fold = Comprimi tutte le scene e i gruppi
menu-unfold = Espandi tutte le scene e i gruppi
menu-about = Informazioni su Fauste Live
menu-close = Chiudi
bar-menu = Menu
row-edit = Modifica
row-leave = Esci dalla selezione
bar-add = Aggiungi
bar-outputs = Uscite
bar-mixer = Mixer
bar-panel = Pannello
bar-settings = Impostazioni
saved-at = Salvato { $time }
saved-failed = Non salvato
page-back = Torna alla lista
mode-rehearsal = Prova
mode-show = Spettacolo
mode-rehearsal-name = Modalità prova
mode-show-name = Modalità spettacolo
mode-rehearsal-hint = Ogni cue si può riprodurre dalla sua riga, e spostare con un clic sul suo avanzamento
mode-show-hint = Solo GO e il pannello fanno partire un suono

## The controls
standby = IN STANDBY
standby-enters = ENTRA TRA { $time }
standby-broken = IN STANDBY, NON PUÒ SUONARE
standby-empty = Aggiungi il primo file audio
standby-end = Fine della lista
go-too-soon = Ignorato: troppo presto
go-loading = Caricamento…
go-ends-pass = Alla fine di questo giro
go-enters-now = Fallo entrare ora
fade-stop = Sfuma e ferma tutto
panic = FERMA ORA
panic-key = { $key } due volte
pause-all = Pausa tutto
resume-all = Riprendi
key-space = Spazio
key-escape = Esc

## The list
column-number = N.
column-cue = CUE
column-kind = TIPO
column-before = PRIMA
column-time = DURATA
column-after = DOPO
column-target = USCITA
list-empty-touch = Aggiungi file audio con il pulsante +
list-empty = Aggiungi file audio con il pulsante, o trascinali qui
kind-audio = audio
kind-fade = dissolvenza
kind-stop = arresto
kind-leave = uscita dal loop
kind-wait = attesa
kind-group = gruppo
kind-go-to = vai a
kind-video = video
kind-picture = immagine
kind-black = nero
kind-text = testo
kind-message = messaggio
kind-scene = scena
time-cut = taglio
target-all = tutto
target-missing = cue mancante
target-no-output = nessuna uscita
row-standby = in standby
row-sounding = in riproduzione
row-shown = sullo schermo
row-paused = in pausa
row-folded = compresso
row-broken = non può suonare
row-off = disattivato
row-clears = ferma gli altri
row-until-left = finché non se ne esce
row-loops = { $n ->
    [one] un loop
   *[other] { $n } loop
}
row-at-go = si ripete fino a GO
row-at = alle { $time }
row-waits = attende { $time }
row-play = Riproduci { $cue }
row-stop = Ferma { $cue } dai suoi dettagli
row-loading = Caricamento di { $cue }, non riprodurlo
row-in-group = nel gruppo { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cue
}

## Adding
add-audio = File audio…
add-seen = Immagini e video…
add-fade = Dissolvenza
add-stop = Arresto
add-leave = Uscita dal loop
add-wait = Attesa
add-fade-below = Aggiungi sotto una sua dissolvenza
add-stop-below = Aggiungi sotto un suo stop
add-leave-below = Aggiungi sotto l'uscita dal suo loop
add-wait-below = Aggiungi sotto un'attesa
add-group = Gruppo
add-go-to = Vai a
add-black = Schermo nero
add-text = Testo sullo schermo
add-message = Messaggio a un altro dispositivo
wait-named = Attesa
group-named = Gruppo
go-to-named = Vai a { $cue }
leave-named = { $cue }: esci dal loop
add-scene = Scena
add-scene-inside = Scena dentro questa
fade-named = Dissolvenza in uscita di { $cue }
stop-named = Silenzio
black-named = Nero
text-named = Testo
message-named = Messaggio

## The details
editor-cue = Cue
editor-scene = Scena
editor-close = Chiudi i dettagli
field-number = Numero
field-name = Nome
field-notes = Note
field-colour = Colore
field-off = Disattivato
field-off-more = Mantiene il suo posto e nulla lo lancia. In una catena i suoi tempi contano ancora.
field-file = File
field-picture = Proietta la sua immagine
field-fit = Sullo schermo
fit-whole = Intera, con nero intorno
fit-fill = Copre lo schermo e perde i bordi
field-text = Che cosa dice
text-size = Altezza delle lettere, in % dello schermo
text-place = In quale parte dello schermo
place-top = In alto
place-middle = Al centro
place-bottom = In basso
text-note = Su nero, al posto di ciò che c'era sullo schermo. Se non ci sta, viene rimpicciolito.
field-seen-fade = Dissolvenza dell'immagine
field-message = Che cosa si invia
message-osc = OSC
message-note-on = MIDI: nota on
message-note-off = MIDI: nota off
message-controller = MIDI: control change
message-program = MIDI: cambio di programma
message-bytes = MIDI: in esadecimale
field-address = Indirizzo OSC
field-arguments = Argomenti
field-arguments-more = Separati da spazi: 1 è un intero, 0.5 un decimale e "Scena 1" un testo.
field-bytes = Il messaggio intero, come F0 7F 01 02 01 01 31 F7
field-channel = Canale
field-note = Nota
field-velocity = Velocità
field-controller = Controller
field-value = Valore
field-program = Programma
field-destination = Destinazione
destination-none = Nessuna
destinations-open = Destinazioni…
message-now = Invia ora
message-now-more = Per provarlo. La lista resta dov'è
fault-malformed = il messaggio non è scritto bene
fault-unknown = questo computer non ha una destinazione con quel nome per lui
fault-unreachable = la sua uscita MIDI non è collegata, o il suo indirizzo non è valido
fault-itself = va a questa stessa applicazione, che controllerebbe se stessa
field-at-end = Alla fine resta
end-black = Il nero
end-stay = La sua ultima immagine
field-level = Livello
field-sends = Uscite
send-level = Livello verso { $output }
send-balance = Bilanciamento verso { $output }
field-channels = Scegli i canali del file
channels-ignored = Alcuni di questi canali non sono nel file. Se non ne resta nessuno, viene riprodotto intero, in stereo.
field-duck = Abbassa gli altri mentre suona
duck-level = Di quanto
duck-down = Tempo per scendere
duck-up = Tempo per risalire
field-clears = Ferma gli altri quando inizia
clears-panel = Anche quelli del pannello
field-target = Agisce su
field-to-level = Scendi o sali a
fade-level = Cambia il livello del cue
fade-sends = Uscite che cambiano
fade-nothing = Non cambia nulla: scegli il livello del cue o un'uscita.
field-duration = Durata
field-curve = Curva
field-stop-target = Fermalo alla fine
field-fade = Tempo di dissolvenza (0 taglia)
file-change = Cambia il file…
part-open = Configura…
leave-note = Il passaggio in corso finisce, e il cue prosegue con ciò che segue il loop.
leave-no-loop = Quel cue non ha nessun loop da lasciare.
field-go-to = Va a
go-to-note = Il cue in standby diventa quello, senza un GO, e non suona nulla. Per andare oltre, sposta lo standby con le frecce.
field-chain = Prima e dopo
field-wait = Attesa prima
field-then = Dopo
field-after = Tempo fino al successivo
then-nothing = Niente: attende GO
then-continue = Continua: il successivo, contando dal suo inizio
then-follow = Segui: il successivo, contando dalla sua fine
then-at-go = Al GO: si ripete fino a GO, poi entra il successivo
then-next = Poi lancia { $cue }.
then-none = Dopo non c'è nessun cue da lanciare.
then-in-group = Cosa viene lanciato dopo lo decide il suo gruppo.
at-go-note = Si ripete il suo ultimo loop, o tutto il cue se non ne ha. GO lascia finire il giro e ciò che segue, con un giro di ogni loop rimasto. Un secondo GO fa entrare subito il successivo.
field-at = Lancialo a un'ora del giorno
at-hours = Ore
at-minutes = Minuti
at-seconds = Secondi
at-note = Una volta al giorno, secondo l'orologio di questo computer e solo in Spettacolo. La fascia in basso mostra il prossimo, e lì si può annullare.
field-group = Cue del gruppo
group-how = Come li lancia GO
group-at-once = Tutti insieme
group-empty = È vuoto. Aggiungi qui un cue, o trascinalo nella lista tra quelli del gruppo.
group-make = Raggruppa
group-undo = Separa
group-remove-all = Elimina il gruppo con i suoi cue
group-out = Togli dal gruppo
group-bring = Porta dentro i suoi cue
group-fold = Comprimi il gruppo
group-unfold = Espandi il gruppo
group-elsewhere = Alcuni dei suoi cue sono altrove nella lista: GO li lancia con il gruppo, e di nuovo nelle loro righe.
group-add = Aggiungi un cue al gruppo
group-remove = Togli { $cue } dal gruppo
group-note = GO li lancia tutti insieme, ognuno con la sua attesa. GO non li rilancia quando scende lungo la lista.
group-in-order = Uno dopo l'altro
group-crossfade = Dissolvenza incrociata
group-forever = Ripeti finché non viene fermato
group-times = Volte
group-earlier = Sposta { $cue } in su nel gruppo
group-note-order = GO lancia il primo, e ciascuno degli altri entra quando finisce il precedente. La dissolvenza incrociata è solo tra due cue audio, il secondo senza attesa.
file-broken = Non può suonare:
curve-linear = Lineare
curve-equal-power = Potenza costante
colour-none = Nessun colore
colour-red = Rosso
colour-orange = Arancione
colour-yellow = Giallo
colour-green = Verde
colour-teal = Turchese
colour-blue = Blu
colour-violet = Viola
colour-pink = Rosa
colour-grey = Grigio
cue-to-standby = Metti in standby
cue-remove = Elimina
cue-duplicate = Duplica
cue-turn-off = Disattiva
cue-turn-on = Attiva
cue-mark = Selezionane più di uno
field-settings = Impostazioni per altri cue
settings-copy = Copia le sue impostazioni
settings-none = Copia le impostazioni di un cue e qui potrai incollarle su tutti questi.
settings-of = Incolla quelle di { $cue }:
move-up = Sposta su
move-down = Sposta giù
scene-in = Metti dentro la precedente
scene-out = Porta fuori
scene-renumber = Rinumera ciò che contiene
scene-remove = Elimina solo il titolo
scene-remove-all = Elimina con tutti i suoi cue

## The part of a file
part-title = { $cue }
window-close = Chiudi la finestra
tab-part = Parte, dissolvenze e loop
tab-outputs = Livello e uscite
tab-picture = Immagine
tab-others = Che cosa fa agli altri
part-wave = Forma d'onda
part-reading = Lettura della forma d'onda…
part-start = Inizio
part-end = Fine
part-fade-in = Dissolvenza in entrata
part-fade-out = Dissolvenza in uscita
part-to-end = Fino alla fine del file
loops-title = Loop
loops-help = Si sentono in ordine e nessuno si sovrappone a un altro. Uscendo da uno si prosegue fino al successivo.
loop-add = Aggiungi un loop
loop-remove = Togli il loop { $n }
loop-start = Inizio del loop { $n }
loop-end = Fine del loop { $n }
loop-forever = Finché non se ne esce
loop-times = Passaggi del loop { $n }
points-title = Livello sul suono
points-help = Fai doppio clic sulla forma d'onda per aggiungere un punto, e trascinalo. Il livello può solo scendere rispetto a quello del cue. Ciò che cambi si sente la prossima volta che viene lanciato.
point-add = Aggiungi un punto
point-at = Punto { $n }
point-level = Livello del punto { $n }
point-remove = Togli il punto { $n }
part-fit = Vedila intera
part-play = Riproduci
part-invalid = Alcuni di questi valori non si possono riprodurre e vengono ignorati: controlla che l'inizio sia prima della fine e che ogni loop sia tra i due, senza sovrapporsi a un altro, e non duri meno di 0,05 s.
part-help = Trascina i segni, o scrivi i tempi. La rotella ingrandisce. Ciò che già suona non cambia finché non viene rilanciato. In prova, un clic porta lì il cue in riproduzione.

## The panel
panel-title = Pannello
panel-stop = Ferma il pannello
panel-toggle = Mostra o nascondi il pannello
panel-close = Chiudi il pannello
panel-add = Aggiungi al pannello
panel-empty = Cue che si lanciano in qualsiasi momento, con un pulsante o un tasto. GO non li raggiunge mai. Aggiungi il primo con +.
panel-fire = Lancia { $cue }
panel-edit = Dettagli di { $cue }
panel-details = Dettagli…
panel-earlier = Sposta prima
panel-later = Sposta dopo
field-button = Pulsante
field-key = Tasto
key-none = Nessuno
key-remove = Togli il tasto
field-again = Se si preme mentre suona
again-restart = Ricomincia
again-stop = Si ferma, in dissolvenza
again-over = Ne suona un altro sopra

## What sounds
sounding-none = NON SUONA NULLA
sounding-unknown = NON SI SA CHE COSA SUONA LÌ
sounding = IN RIPRODUZIONE: { $n }
voice-stop = Ferma
screen-black = Nero
screen-black-more = Lascia lo schermo in nero
voice-stop-cue = Ferma { $cue }
voice-cut-cue = Taglia { $cue }
group-next = Cue successivo di { $cue }
voice-pause-cue = Pausa { $cue }
voice-resume-cue = Riprendi { $cue }
voice-repeat = Ripeti una volta
voice-repeat-off = Non ripetere
voice-repeat-cue = Ripeti { $cue } una volta alla fine
voice-repeat-off-cue = { $cue } sarà ripetuto una volta: non ripetere
voice-leave = Esci dal loop
voice-leave-cue = Esci dal loop di { $cue }
voice-last = Ultimo passaggio
voice-position = Posizione di { $cue }
waiting = IN ATTESA: { $n }
timer-waits = Parte da solo tra
timer-loading = Caricamento, parte quando è pronto
timer-cancel = Annulla
timer-cancel-cue = Annulla { $cue }
time-cancelled = non oggi ({ $time })
time-restore = Ripristina
time-cancel-cue = Annulla per oggi l'ora di { $cue }
time-restore-cue = Ripristina l'ora di { $cue }
output-lost = senza suono
output-muted = silenziata

## Notices
no-notices = Nessun avviso
notices-all = { $n ->
    [one] Vedilo
   *[other] Vedine { $n }
}
notices-more = { $n ->
    [one] { $n } altro avviso
   *[other] { $n } altri avvisi
}
notice-close = Chiudi l'avviso
outputs-on = { $outputs } su «{ $device }»
output-unassigned = { $output } (non assegnata)
link-starting = Avvio…
link-lost = Il motore audio è terminato e se ne sta avviando un altro
link-lost-more = Ciò che suonava si è fermato. Lo spettacolo si riapre dov'era, e nulla suona da solo.
link-back = Il motore audio è terminato e se ne è avviato un altro
link-failed = Il motore audio non si avvia
device-lost = «{ $device }» non c'è
device-lost-more = Senza suono: { $outputs }. Lo spettacolo continua e il suono torna con il dispositivo.
device-back = «{ $device }» è tornato
standby-is-broken = Il cue { $cue } non può suonare
standby-is-broken-more = GO non fa nulla finché è in standby.
cues-broken = { $n ->
    [one] { $n } cue della lista non può suonare
   *[other] { $n } cue della lista non possono suonare
}
cue-loading = Il cue { $cue } è in caricamento
cue-loading-more = Suona appena è pronto.
paused = In pausa: { $cues }
paused-more = Nulla riprende da solo, e GO non lo riprende.
pause-key-taken = { $key } è di un pulsante del pannello: Pausa tutto non ha un tasto
pause-key-taken-more = Scegli un altro tasto in Impostazioni.
save-failed = Lo spettacolo non viene salvato in { $path }
save-failed-copy = C'è una copia in { $copy }
end-of-list = La lista è finita: non c'è nessun cue in standby
nothing-sounding = Il cue { $cue } non ha fatto nulla: il suo obiettivo non suona
left-out = Il cue { $cue } non si può riprodurre ed è stato escluso
at-its-time = Il cue { $cue } è partito alla sua ora
just-fired = Quel GO è stato ignorato: l'orologio aveva appena lanciato il cue { $cue }
time-missed = Il cue { $cue } non è partito alla sua ora
time-missed-more = Non era pronto, tutto era in pausa o l'orologio è passato oltre. GO può ancora lanciarlo.
times-wait = Le ore del giorno di questo spettacolo non sono attive
times-wait-more = È stato aperto in Spettacolo. Finché non le attivi, l'orologio non lancia nulla.
times-accept = Attiva le ore
too-many-voices = Il cue { $cue } non è partito: ne suonano troppi
cue-sounding = Il cue { $cue } sta suonando e non si può modificare così
last-output = Uno spettacolo ha bisogno di almeno un'uscita
no-realtime = Il sistema non dà priorità al suono
no-realtime-more = Può interrompersi se il computer è molto occupato.
not-opened = { $path } non è stato aperto
not-opened-newer = È stato fatto con una versione più recente di Fauste Live.
from-backup = Lo spettacolo era danneggiato ed è stata aperta una versione precedente
from-backup-more = Controlla le ultime modifiche.
repaired = Alcuni valori dello spettacolo erano sbagliati e sono stati corretti
still-sounding = Ferma il suono per aprire un altro spettacolo
action-skip = Vai al successivo  { $key }
action-find-file = Trova il file…
action-retry = Riprova
action-send-elsewhere = Invia a un'altra uscita
devices-none = Non c'è nessun altro dispositivo

## Outputs
outputs-title = Spettacolo e uscite
field-show-name = Nome dello spettacolo
show-no-place = Conservato nella cartella dell'applicazione. «Salva con nome…» gli dà un posto.
outputs-text = Ogni uscita dello spettacolo esce dai canali che scegli. La scelta resta su questo computer: in un altro posto basta assegnare le uscite dello spettacolo.
output-add = Aggiungi un'uscita
output-named = Uscita { $n }
output-remove = Elimina
output-delay = Il dispositivo aggiunge circa { $ms } ms a ogni GO
output-delay-much = Una scheda audio con cavo, dalla sua voce diretta o esclusiva se c'è, risponde prima.
field-output-name = Nome dell'uscita
field-layout = Canali
layout-mono = Mono
layout-stereo = Stereo
field-device = Dispositivo
device-system = Uscita del sistema
device-default = Non assegnata: dispositivo del sistema
devices-refresh = Cerca di nuovo i dispositivi
devices-drift = Ci sono uscite su più dispositivi. Ognuno ha il suo orologio: due suoni lunghi possono separarsi. Ciò che deve restare insieme dovrebbe usare un solo dispositivo.
channel = Canale
channel-left = Sinistro
channel-right = Destro

## Settings
settings-title = Impostazioni
settings-general = Generale
settings-meters = Indicatori e avvisi
set-language = Lingua
language-system = Quella del sistema
settings-keys = Tasti
settings-keys-more = Premi un tasto della lista per cambiarlo.
key-go = GO
key-stop = Sfuma e ferma tutto (due volte: ferma ora)
key-next = Cue successivo in standby
key-previous = Cue precedente in standby
key-pause = Pausa tutto, o riprendi
key-press = Premi un tasto…
settings-show = GO e tempi
set-go-interval = Ignora un secondo GO entro
set-stop-fade = Dissolvenza degli arresti
set-pause-fade = Dissolvenza della pausa
set-early-fade = Dissolvenza di ciò che si ripete quando un secondo GO fa entrare il successivo
set-clock-guard = Per quanto tempo GO viene ignorato dopo che l'orologio ha lanciato il cue in standby
set-clock-late = Con quanto ritardo l'orologio può lanciare un cue che non era pronto
set-undo = Passi che si possono annullare
settings-files = File
set-preload = Cue tenuti pronti
set-panel = Cue del pannello tenuti pronti
set-memory = Memoria per loro
set-backups = Versioni precedenti dello spettacolo da conservare
settings-sound = Suono
settings-sound-more = Ha effetto al prossimo avvio dell'applicazione.
set-rate = Frequenza di campionamento
set-buffer = Buffer, in campioni

## About
about-version = Versione { $version }
about-licence = Software libero con licenza GNU General Public License, versione 3 o successiva.
about-warranty = È fornito senza garanzie di alcun tipo, e lo usi a tuo rischio.
about-ai = Il programma, la sua documentazione e le sue traduzioni sono fatti con un aiuto sostanziale di strumenti di IA.
about-family = LA FAMIGLIA FAUSTE
about-notices = NOTE LEGALI
about-libraries = Librerie di altri autori

## Closing
closing-title = Sta suonando qualcosa
closing-text = Chiudendo, il suono si ferma.
closing-cancel = Annulla
closing-stop = Ferma e chiudi

## The check
bar-check = Verifica
check-title = Verifica prima dello spettacolo
check-good = È tutto pronto
check-look = { $n ->
    [one] Nulla fallirebbe, e c'è { $n } cosa da guardare
   *[other] Nulla fallirebbe, e ci sono { $n } cose da guardare
}
check-fails = { $n ->
    [one] { $n } cosa fallirebbe in questo spettacolo
   *[other] { $n } cose fallirebbero in questo spettacolo
}
check-fails-more = Lo spettacolo va avanti senza
check-to-look = DA GUARDARE
check-read = Leggi ogni file fino alla fine
check-read-help = Trova danni che l'inizio di un file non mostra. Può richiedere alcuni minuti
check-read-done = { $n ->
    [one] { $n } file è stato letto
   *[other] { $n } file sono stati letti
}
check-reading = Lettura: { $done } di { $total }
check-stop = Interrompi la lettura
check-lost = il suo dispositivo non c'è
check-unassigned = non assegnata, va al dispositivo predefinito
check-muted = silenziata nel mixer di questo computer
check-broken = il suo file manca o non si può leggere
check-damaged = il suo file è danneggiato
check-short = il suo file è troncato: finisce a { $secs } e dovrebbe arrivare a { $says }
check-no-target = agisce su un cue che non c'è
check-empty-group = il gruppo non ha nulla da lanciare
check-blocked = un cue del gruppo non suonerebbe mai: uno precedente non finisce, o è un gruppo in ordine
check-no-output = non ha nessuna uscita
check-channels = alcuni dei suoi canali non sono nel file e vengono ignorati
check-part = alcuni momenti della sua parte non rientrano nel file e vengono ignorati
check-outside = il suo file non è nella cartella dello spettacolo
check-circle = torna a sé stesso, quindi viene saltato
check-off = è disattivato
check-idle = dopo non c'è niente, quindi non ritarda nulla
check-no-screen = Ci sono immagini o video, e nessuno schermo su cui proiettarli
check-no-video = Ci sono video, e FFmpeg, che li legge, non è su questo computer
action-check = Vedile
locked = Lo spettacolo è bloccato. Passa a Prova per modificarlo

## The show with its media
menu-save-portable = Salva con i suoi file…
menu-sheet = Salva la lista dei cue…
sheet-page = Pagina da stampare
sheet-table = Tabella (CSV)
sheet-chain = PRIMA E DOPO
portable-title = Salva con i suoi file
portable-progress = Copia
portable-going = Lo spettacolo e i suoi file vengono copiati in una nuova cartella. Lo spettacolo aperto non cambia, e puoi continuare a lavorare
portable-stop = Ferma la copia
portable-done = Lo spettacolo è in { $folder }
portable-done-more = Quella cartella funziona su qualsiasi computer. Lo spettacolo aperto è ancora quello di prima
portable-missing = { $n ->
    [one] { $n } file non è stato copiato:
   *[other] { $n } file non sono stati copiati:
}
portable-stopped = La copia è stata fermata, e non ne resta nulla
portable-failed = Non è stato possibile fare la copia

## The report of the show
menu-reports = Rapporti degli spettacoli
report-time = Ora
report-what = Cosa
report-number = N.
report-cue = Cue
report-more = Dettaglio
report-show-starts = Inizia la modalità spettacolo
report-show-ends = Finisce la modalità spettacolo
report-standby = Messo in standby
report-next = Successivo in standby
report-previous = Precedente in standby
report-stop-cue = Arresto di un cue
report-press = Pulsante del pannello
report-leave = Uscita dal loop
report-repeat = Ripetere una volta
report-repeat-off = Ripetizione annullata
report-next-in = Al cue successivo del gruppo
report-pause-cue = In pausa
report-resume-cue = Ripreso
report-starts = Parte
report-fades = Sfuma
report-stops = Si ferma
report-ends = Finisce
report-shows = Sullo schermo
report-sends = Messaggio lanciato
report-dark = Lo schermo è nero
report-not-seen = Non si vede sullo schermo
report-not-sent = Messaggio non inviato
report-projection-back = La proiezione è tornata
report-enters = Entrerà alla fine del giro
report-enters-now = Entrato prima della fine del giro
report-broken = Non può suonare
report-loading = Ancora in caricamento: parte quando è pronto
report-at-time = Partito alla sua ora
report-missed = Non partito alla sua ora
report-just-fired = GO ignorato: l'orologio lo aveva appena lanciato
report-cancel-time = La sua ora è stata annullata per oggi
report-restore-time = La sua ora è stata ripristinata
report-no-target = Non ha fatto nulla: il suo obiettivo non suona
report-too-many = Non è partito: ne suonano troppi
report-lost = Dispositivo perso
report-back = Dispositivo tornato
report-file = Il suo file non ha funzionato
refused = Ciò che hai scelto non si può usare
shows-title = Spettacoli
shows-bring = Porta uno spettacolo…
shows-bring-more = Scegli la cartella che «Salva con i suoi file» ha creato su un altro computer. Viene copiata qui, intera.
shows-open = Apri
shows-open-show = Apri { $show }
shows-open-now = aperto ora
shows-delete = Elimina
shows-delete-show = Elimina { $show }
shows-delete-sure = Lo spettacolo e i suoi file audio vengono eliminati per sempre.
sound-taken = Un'altra applicazione ha preso il suono del dispositivo
sound-taken-more = Lo spettacolo continua, ma si potrebbero sentire entrambe
may-sleep = Il computer può sospendersi da solo
may-sleep-more = Il sistema non permette all'applicazione di impedirlo. Disattiva la sospensione nelle sue impostazioni.

listen-stop = Ferma
listen-more = Ascolta in cuffia
listen-stop-long = Smetti di ascoltare in cuffia
listen-on = nelle tue cuffie
listen-title = Le tue cuffie
listen-text = Per ascoltare un cue senza che il pubblico lo senta. Scegli un dispositivo, o canali di uno, che nessuna uscita dello spettacolo usa. Valgono per tutti gli spettacoli di questo computer.
listen-no-device = Nessuno
listen-none = Scegli le cuffie in Uscite per ascoltare un cue
listen-shared = Lo spettacolo usa i canali delle cuffie: scegline altri in Uscite
listen-lost = Le cuffie non sono collegate

settings-control = Controllo dall'esterno
control-midi = Ascolta i controller MIDI: pedali, pad, tastiere
control-inputs = In ascolto di { $names }
control-no-input = Nessun ingresso MIDI è collegato
control-nothing = Niente
control-press = Premilo sul controller…
control-move = Spostalo dal basso all’alto…
control-forget = Dimentica il controllo di { $name }
control-panel = Pannello { $place } { $name }
control-level = Livello di { $place } { $name }
control-mute = Muto di { $place } { $name }
trigger-note = Nota { $number }, canale { $channel }
trigger-controller = Controller { $number }, canale { $channel }
trigger-program = Programma { $number }, canale { $channel }
control-osc = Ascolta l'OSC di altri programmi
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, e /fauste/standby con il numero di un cue.
control-port = Porta UDP
control-network = Anche da altri dispositivi della rete
control-network-more = Chiunque su questa rete può lanciare lo spettacolo. Usane una che controlli solo tu.
settings-destinations = Messaggi ad altri dispositivi
settings-destinations-more = Dove vanno i cue di messaggio da questo computer: luci, un mixer, un altro programma. Lo spettacolo contiene solo i loro nomi.
destination-add-osc = Aggiungi una destinazione OSC
destination-add-midi = Aggiungi una destinazione MIDI
destination-named = Destinazione { $n }
destination-name = Nome della destinazione
destination-host = Indirizzo IP
destination-bad-host = Non è un indirizzo IP, come 192.168.1.20
destination-port = Uscita MIDI
destination-remove = Togli
destination-remove-named = Togli la destinazione { $name }
input-lost = Il controller { $name } è scollegato
input-lost-more = I suoi pulsanti non fanno nulla. I tasti e il mouse funzionano ancora.
input-back = Il controller { $name } è di nuovo collegato
osc-refused = Impossibile ascoltare l'OSC:
not-seen = { $cue } non si vede sullo schermo
not-sent = { $cue } non viene inviato a { $to }
not-sent-late = non è potuto partire in tempo, e in ritardo farebbe danno
destination-lost = La destinazione { $name } è scollegata
destination-lost-more = I suoi messaggi non vengono inviati. Il suono continua.
destination-back = La destinazione { $name } è di nuovo collegata
projection-lost = Lo schermo della proiezione non c'è
projection-lost-more = Controlla il cavo. L'immagine torna da sola con lui. Il suono continua.
projection-fallen = La proiezione continua a non funzionare
projection-fallen-more = Non viene più riavviata. Il suono continua. Per riprovare, cambia nelle impostazioni dove si proietta.

menu-remote = Controlla un altro computer…
settings-remote = Controllo da un altro dispositivo
remote-on = Permetti a un telefono o a un altro computer di controllare questo spettacolo
remote-on-more = Sull'altro dispositivo, nel menu: «Controlla un altro computer». Entrambi devono essere sulla stessa rete.
remote-address = Indirizzo
remote-others = È anche a { $addresses }
remote-code = Codice
remote-renew = Nuovo codice
remote-port = Porta TCP
remote-no-network = Questo computer non è su nessuna rete
remote-nobody = Nessun dispositivo è collegato
remote-devices = Collegati: { $names }
remote-refused = Altri dispositivi non possono entrare:
remote-title = Controlla un altro computer
remote-how = Sull'altro computer, apri Impostazioni e attiva «Controllo da un altro dispositivo». Scrivi qui ciò che mostra.
remote-connect = Collega
remote-sounds = Qui sta suonando qualcosa. Fermalo prima.
remote-waits = Ricerca in corso…
remote-bad-address = Questo non è un indirizzo.
remote-no-answer = Lì non risponde nessuno. Controlla l'indirizzo, che entrambi siano sulla stessa rete, e il firewall del computer.
remote-bad-code = Il codice non è quello.
remote-full = Ha già tutti i dispositivi che accetta.
remote-version = Ha la versione { $version }. Entrambi devono avere la stessa.
remote-controls = Controllo di { $name }
remote-play-here = Riproduci qui
remote-lost = Nessuna connessione con l'altro computer
remote-lost-more = Il suo spettacolo continua. Ciò che premi ora non viene fatto, neanche più tardi.
device-entered = { $name } controlla questo spettacolo
device-left = { $name } non controlla più questo spettacolo
too-late = Il tuo ordine è arrivato troppo tardi e non è stato eseguito
too-late-more = La rete è lenta. Guarda la lista prima di premere di nuovo.

## Trim silences and match levels
menu-trim = Taglia i silenzi di tutti
menu-match = Uniforma i livelli di tutti
scene-sound = I suoi suoni
trim-cue = Taglia i silenzi
trim-cue-more = L'inizio e la fine vanno dove il file suona
trim-done = { $n ->
    [0] Non c'erano silenzi da tagliare
    [one] Un cue è stato tagliato. Annulla lo riporta com'era
   *[other] { $n } cue sono stati tagliati. Annulla li riporta com'erano
}
match-cue = Uniforma il livello
match-cue-more = Il livello va dove suona forte quanto gli altri
match-going = Misura del loro volume: { $done } di { $total }
match-stop = Ferma
match-done = { $n ->
    [0] I livelli andavano già bene
    [one] Il livello di un cue è cambiato. Annulla lo riporta com'era
   *[other] I livelli di { $n } cue sono cambiati. Annulla li riporta com'erano
}
propose-left = { $n ->
    [one] Uno non è stato misurato
   *[other] { $n } non sono stati misurati
}
set-loudness = Livello uniformato, sotto il fondo scala (LUFS)
set-peak = Distanza dei suoi picchi dal fondo scala
set-match-new = Uniforma il livello degli audio aggiunti
set-silence = Ciò che è a questa distanza dal fondo scala è silenzio
set-margin = Silenzio lasciato a ogni lato
settings-analysis = Taglio dei silenzi e livelli

## The end of a cue, the meters and the tone
voice-ending = sta per finire
meter-highest = Picco più alto di { $output }: { $level } dB. Premi per azzerarlo
meter-over = { $output } ha superato il fondo scala: { $level } dB. Premi per azzerarlo
output-level = Livello su questo computer
mixer-text = Questi livelli sono di questo computer, sopra quelli di ogni cue. Non fanno parte dello spettacolo.
mixer-level = Livello di { $output }
mixer-mute = Muto
mixer-mute-output = Silenzia { $output }
tone-try = Provala
tone-try-output = Prova { $output } con un tono
tone-stop = Ferma il tono
tone-stop-output = Ferma il tono di { $output }
tone-more = In questa uscita suona un tono, a sinistra e poi a destra. Solo in prova
settings-levels = Livello e uscite
settings-projection = Proiezione
set-projection = Le immagini e i video si vedono su
place-none = Nessuno schermo
place-window = Una finestra, per provare
place-this = qui c'è questa finestra
place-gone = non collegato
set-seen-height = Altezza massima di un video, in righe
projection-no-video = Per vedere i video, installa FFmpeg su questo computer. Le immagini non ne hanno bisogno.
settings-fades = Dissolvenze
settings-times = Attesa prima e ciò che viene dopo
settings-others = Cosa fa agli altri
settings-colour = Colore
settings-paste = Incolla
set-end-warning = Avvisa prima che un cue finisca (0: mai)
set-peak-hold = Un indicatore mantiene il picco per
set-tone-level = Tono che prova un'uscita, sotto il fondo scala
set-tone-length = Quanto suona per ogni lato

## The pages of the panel
page-named = Pagina { $n }
page-new = Nuova pagina
page-of = Pagina del pannello: { $page }
page-sounding = Pagina del pannello: { $page }, in riproduzione
page-rename = Rinomina la pagina
page-remove = Elimina la pagina e i suoi pulsanti
key-page-next = Pagina successiva del pannello
key-page-previous = Pagina precedente del pannello
page-name = Nome della pagina
field-page = Pagina
panel-border = Larghezza del pannello
