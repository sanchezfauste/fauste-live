# Fauste Live, euskara. Translated from en-US with AI.

show-unnamed = Izenik gabeko ikuskizuna
scene-unnamed = Eszena berria

## The bar
menu-show = Ikuskizuna: { $name }
menu-new = Ikuskizun berria
menu-open = Ireki…
menu-save-as = Gorde honela…
menu-undo = Desegin
menu-redo = Berregin
menu-renumber = Berriz zenbakitu ikuskizun osoa
menu-find = Bilatu…
find-hint = Zenbakia, izena, oharrak edo fitxategia
find-count = { $n } aurkituta
find-next = Hurrengo aurkitua
find-previous = Aurreko aurkitua
find-close = Itxi bilaketa
menu-fold = Tolestu eszena eta talde guztiak
menu-unfold = Zabaldu eszena eta talde guztiak
menu-about = Fauste Live-ri buruz
menu-close = Itxi
bar-menu = Menua
row-edit = Editatu
row-leave = Utzi hautapena
bar-add = Gehitu
bar-outputs = Irteerak
bar-mixer = Nahasgailua
bar-panel = Panela
bar-settings = Ezarpenak
saved-at = Gordeta { $time }
saved-failed = Gorde gabe
page-back = Itzuli zerrendara
mode-rehearsal = Entsegua
mode-show = Emanaldia
mode-rehearsal-name = Entsegu modua
mode-show-name = Emanaldi modua
mode-rehearsal-hint = Edozein cue bere errenkadatik jo daiteke, eta bere aurrerapenean klik eginda mugitu
mode-show-hint = GO eta panelak soilik abiarazten dute soinua

## The controls
standby = PREST
standby-enters = SARTZEKO: { $time }
standby-broken = PREST, EZIN DU JO
standby-empty = Gehitu lehen audio-fitxategia
standby-end = Zerrendaren amaiera
go-too-soon = Ez ikusi egin zaio: goizegi
go-loading = Kargatzen…
go-ends-pass = Itzuli hau amaitzean
go-enters-now = Sar dadila orain
fade-stop = Itzali eta gelditu dena
panic = GELDITU ORAIN
panic-key = { $key } bi aldiz
pause-all = Pausatu dena
resume-all = Jarraitu
key-space = Zuriunea
key-escape = Ihes

## The list
column-number = Zk.
column-cue = CUE
column-kind = MOTA
column-before = AURRETIK
column-time = IRAUPENA
column-after = ONDOREN
column-target = IRTEERA
list-empty-touch = Gehitu audio-fitxategiak + botoiarekin
list-empty = Gehitu audio-fitxategiak botoiarekin, edo jaregin hemen
kind-audio = audioa
kind-fade = itzaltzea
kind-stop = gelditzea
kind-leave = begiztatik irtetea
kind-wait = itxarotea
kind-group = taldea
kind-go-to = joan
kind-video = bideoa
kind-picture = irudia
kind-black = beltza
kind-text = testua
kind-message = mezua
kind-scene = eszena
time-cut = moztu
target-all = dena
target-missing = cuea falta da
target-no-output = irteerarik gabe
row-standby = prest
row-sounding = jotzen
row-shown = pantailan
row-paused = pausan
row-folded = tolestuta
row-broken = ezin du jo
row-off = desaktibatuta
row-clears = besteak gelditzen ditu
row-until-left = bertatik irten arte
row-loops = { $n ->
    [one] begizta bat
   *[other] { $n } begizta
}
row-at-go = GO arte errepikatzen da
row-at = { $time }
row-waits = { $time } itxaroten du
row-play = Jo { $cue }
row-stop = Gelditu { $cue } bere xehetasunetatik
row-loading = { $cue } kargatzen, ez jo
row-in-group = { $group } taldean
scene-cues = { $n ->
    [one] cue { $n }
   *[other] { $n } cue
}

## Adding
add-audio = Audio-fitxategiak…
add-seen = Irudiak eta bideoak…
add-fade = Itzaltzea
add-stop = Gelditzea
add-leave = Begiztatik irtetea
add-wait = Itxarotea
add-fade-below = Gehitu haren iraungitze bat azpian
add-stop-below = Gehitu haren gelditze bat azpian
add-leave-below = Gehitu haren begiztaren irteera azpian
add-wait-below = Gehitu itxaronaldi bat azpian
add-group = Taldea
add-go-to = Joan hona
add-black = Pantaila beltzean
add-text = Testua pantailan
add-message = Mezua beste gailu bati
wait-named = Itxarotea
group-named = Taldea
go-to-named = Joan hona: { $cue }
leave-named = { $cue }: irten begiztatik
add-scene = Eszena
add-scene-inside = Eszena honen barruan
fade-named = Itzali { $cue }
stop-named = Isiltasuna
black-named = Beltza
text-named = Testua
message-named = Mezua

## The details
editor-cue = Cuea
editor-scene = Eszena
editor-close = Itxi xehetasunak
field-number = Zenbakia
field-name = Izena
field-notes = Oharrak
field-colour = Kolorea
field-off = Desaktibatuta
field-off-more = Bere lekuan geratzen da, eta ezerk ez du jaurtitzen. Kate batean, haren denborak kontatzen dira.
field-file = Fitxategia
field-picture = Proiektatu bere irudia
field-fit = Pantailan
fit-whole = Osorik, inguruan beltza
fit-fill = Pantaila betetzen du eta ertzak galtzen ditu
field-text = Zer dioen
text-size = Letren altuera, pantailaren %tan
text-place = Pantailaren zein aldetan
place-top = Goian
place-middle = Erdian
place-bottom = Behean
text-note = Beltzaren gainean, pantailan zegoenaren ordez. Sartzen ez bada, txikiagotu egiten da.
field-seen-fade = Irudiaren itzaltzea
field-message = Zer bidaltzen den
message-osc = OSC
message-note-on = MIDI: nota hasi
message-note-off = MIDI: nota amaitu
message-controller = MIDI: kontrol-aldaketa
message-program = MIDI: programa-aldaketa
message-bytes = MIDI: hamaseitarrean
field-address = OSC helbidea
field-arguments = Argumentuak
field-arguments-more = Zuriunez bereizita: 1 zenbaki osoa da, 0.5 hamartarra eta "1. eszena" testua.
field-bytes = Mezu osoa, adibidez F0 7F 01 02 01 01 31 F7
field-channel = Kanala
field-note = Nota
field-velocity = Abiadura
field-controller = Kontrolagailua
field-value = Balioa
field-program = Programa
field-destination = Helmuga
destination-none = Bat ere ez
destinations-open = Helmugak…
message-now = Bidali orain
message-now-more = Probatzeko. Zerrenda dagoen tokian geratzen da
fault-malformed = mezua ez dago ondo idatzita
fault-unknown = ordenagailu honek ez du izen horretako helmugarik harentzat
fault-unreachable = haren MIDI irteera ez dago konektatuta, edo haren helbidea ez da baliozkoa
fault-itself = aplikazio honetara bertara doa, eta bere burua kontrolatuko luke
field-at-end = Amaitzean gelditzen da
end-black = Beltza
end-stay = Bere azken irudia
field-level = Maila
field-sends = Irteerak
send-level = { $output } irteerarako maila
send-balance = { $output } irteerarako balantzea
field-channels = Aukeratu fitxategiaren kanalak
channels-ignored = Kanal hauetako batzuk ez daude fitxategian. Bat ere geratzen ez bada, osorik jotzen da, estereoan.
field-duck = Jaitsi besteak jotzen duen bitartean
duck-level = Zenbat
duck-down = Jaisteko denbora
duck-up = Itzultzeko denbora
field-clears = Gelditu besteak hasten denean
clears-panel = Paneleko cueak ere bai
field-target = Honi eragiten dio
field-to-level = Jaitsi edo igo hona arte
fade-level = Aldatu cuearen maila
fade-sends = Aldatzen diren irteerak
fade-nothing = Ez du ezer aldatzen: aukeratu cuearen maila edo irteera bat.
field-duration = Iraupena
field-curve = Kurba
field-stop-target = Gelditu amaieran
field-fade = Itzaltze-denbora (0 moztu)
file-change = Aldatu fitxategia…
part-open = Konfiguratu…
leave-note = Jotzen ari den itzulia amaitzen da, eta cueak begiztaren ondorengoarekin jarraitzen du.
leave-no-loop = Cue horrek ez du irteteko begiztarik.
field-go-to = Nora doan
go-to-note = Hurrengo cuea hara doa bere kabuz, GOrik gabe, eta ez du ezerk jotzen. Aurrera jarraitzeko, mugitu hurrengoa geziekin.
field-chain = Aurretik eta ondoren
field-wait = Aurretik itxaron
field-then = Ondoren
field-after = Hurrengora arteko denbora
then-nothing = Ezer ez: GOren zain dago
then-continue = Jarraitu: hurrengoa, bere hasieratik zenbatuta
then-follow = Segitu: hurrengoa, bere amaieratik zenbatuta
then-at-go = GOrekin: GO arte errepikatzen da, eta orduan hurrengoa sartzen da
then-next = Gero { $cue } jaurtitzen du.
then-none = Ez dago ondoren jaurtitzeko cuerik.
then-in-group = Ondoren zer jaurtitzen den bere taldeak erabakitzen du.
at-go-note = Bere azken begizta errepikatzen da, edo osorik begiztarik ez badu. GOk itzulia eta ondorengoa amaitzen uzten ditu, geratzen den begizta bakoitza behin. Bigarren GO batek hurrengoa berehala sartzen du.
field-at = Jaurti eguneko ordu batean
at-hours = Orduak
at-minutes = Minutuak
at-seconds = Segundoak
at-note = Egunean behin, ordenagailu honen erlojuaren arabera eta Emanaldian bakarrik. Beheko zerrendak hurrengoa erakusten du, eta han bertan behera utz daiteke.
field-group = Taldeko cueak
group-how = GOk nola jaurtitzen dituen
group-at-once = Guztiak batera
group-empty = Hutsik dago. Gehitu cue bat hemen, edo arrastatu zerrendan taldekoen artera.
group-make = Taldekatu
group-undo = Banandu taldea
group-remove-all = Ezabatu taldea bere cueekin
group-out = Atera taldetik
group-bring = Ekarri bere cueak barrura
group-fold = Tolestu taldea
group-unfold = Zabaldu taldea
group-elsewhere = Bere cue batzuk zerrendako beste leku batean daude: GO-k taldearekin jaurtitzen ditu, eta berriro beren lerroetan.
group-add = Gehitu cue bat taldera
group-remove = Kendu { $cue } taldetik
group-note = GOk guztiak batera jaurtitzen ditu, bakoitza bere itxaronaldiarekin. GOk ez ditu berriro jaurtitzen zerrendan behera doanean.
group-in-order = Bata bestearen atzetik
group-crossfade = Itzaltze gurutzatua
group-forever = Errepikatu gelditu arte
group-times = Aldiak
group-earlier = Igo { $cue } taldean
group-note-order = GOk lehenengoa jaurtitzen du, eta besteak aurrekoa amaitzean sartzen dira. Itzaltze gurutzatua bi audio-cueren artean bakarrik da, bigarrena itxaronaldirik gabe.
file-broken = Ezin du jo:
curve-linear = Lineala
curve-equal-power = Potentzia berdina
colour-none = Kolorerik gabe
colour-red = Gorria
colour-orange = Laranja
colour-yellow = Horia
colour-green = Berdea
colour-teal = Turkesa
colour-blue = Urdina
colour-violet = Bioleta
colour-pink = Arrosa
colour-grey = Grisa
cue-to-standby = Jarri prest
cue-remove = Ezabatu
cue-duplicate = Bikoiztu
cue-turn-off = Desaktibatu
cue-turn-on = Aktibatu
cue-mark = Hautatu hainbat
field-settings = Beste cueentzako ezarpenak
settings-copy = Kopiatu haren ezarpenak
settings-none = Kopiatu cue baten ezarpenak, eta hemen hauetan guztietan itsatsi ahal izango dituzu.
settings-of = Itsatsi hauenak: { $cue }
move-up = Eraman gora
move-down = Eraman behera
scene-in = Sartu aurrekoaren barruan
scene-out = Atera
scene-renumber = Berriz zenbakitu duena
scene-remove = Ezabatu titulua soilik
scene-remove-all = Ezabatu bere cue guztiekin

## The part of a file
part-title = { $cue }
window-close = Itxi leihoa
tab-part = Zatia, itzaltzeak eta begiztak
tab-outputs = Maila eta irteerak
tab-picture = Irudia
tab-others = Besteekin zer egiten duen
part-wave = Uhin-forma
part-reading = Uhin-forma irakurtzen…
part-start = Hasiera
part-end = Amaiera
part-fade-in = Sarrerako itzaltzea
part-fade-out = Irteerako itzaltzea
part-to-end = Fitxategiaren amaiera arte
loops-title = Begiztak
loops-help = Ordenan entzuten dira, eta bat ere ez da beste baten gainetik igarotzen. Batetik irtetean, hurrengora arte jarraitzen da.
loop-add = Gehitu begizta bat
loop-remove = Kendu { $n }. begizta
loop-start = { $n }. begiztaren hasiera
loop-end = { $n }. begiztaren amaiera
loop-forever = Irten arte
loop-times = { $n }. begiztaren itzuliak
points-title = Soinuaren gaineko maila
points-help = Egin klik bikoitza uhin-forman puntu bat gehitzeko, eta arrastatu. Maila cuearenetik behera bakarrik doa. Aldatzen duzuna hurrengoan jaurtitzean entzungo da.
point-add = Gehitu puntu bat
point-at = { $n }. puntua
point-level = { $n }. puntuaren maila
point-remove = Kendu { $n }. puntua
part-fit = Ikusi osorik
part-play = Jo
part-invalid = Balio hauetako batzuk ezin dira jo eta ez dira kontuan hartzen: egiaztatu hasiera amaiera baino lehen dagoela, eta begizta bakoitza bien artean dagoela, beste bat zapaldu gabe, eta ez dela 0,05 s baino laburragoa.
part-help = Arrastatu markak, edo idatzi denborak. Gurpilak hurbiltzen du. Dagoeneko jotzen ari dena ez da aldatzen berriro jaurti arte. Entseguan, klik batek hara eramaten du jotzen ari den cuea.

## The panel
panel-title = Panela
panel-stop = Gelditu panela
panel-toggle = Erakutsi edo ezkutatu panela
panel-close = Itxi panela
panel-add = Gehitu panelera
panel-empty = Edozein unetan jaurtitzen diren cueak, botoi edo tekla batekin. GO ez da inoiz haietara iristen. Gehitu lehena + botoiarekin.
panel-fire = Jaurti { $cue }
panel-edit = { $cue }: xehetasunak
panel-details = Xehetasunak…
panel-earlier = Eraman aurrera
panel-later = Eraman atzera
field-button = Botoia
field-key = Tekla
key-none = Bat ere ez
key-remove = Kendu tekla
field-again = Jotzen ari dela sakatzen bada
again-restart = Berriro hasten da
again-stop = Gelditu egiten da, itzaltzearekin
again-over = Beste batek jotzen du gainean

## What sounds
sounding-none = EZ DA EZER JOTZEN ARI
sounding-unknown = EZ DAKIGU ZER ARI DEN HAN JOTZEN
sounding = JOTZEN: { $n }
voice-stop = Gelditu
screen-black = Beltza
screen-black-more = Utzi pantaila beltzean
voice-stop-cue = Gelditu { $cue }
voice-cut-cue = Moztu { $cue }
group-next = { $cue }: hurrengo cuea
voice-pause-cue = Pausatu { $cue }
voice-resume-cue = Jarraitu { $cue }
voice-repeat = Errepikatu behin
voice-repeat-off = Ez errepikatu
voice-repeat-cue = Errepikatu { $cue } behin amaitzean
voice-repeat-off-cue = { $cue } behin errepikatuko da: ez errepikatu
voice-leave = Irten begiztatik
voice-leave-cue = Irten begiztatik: { $cue }
voice-last = Azken itzulia
voice-position = { $cue }: posizioa
waiting = ZAIN: { $n }
timer-waits = Bere kabuz hasiko da:
timer-loading = Kargatzen, prest dagoenean hasiko da
timer-cancel = Utzi
timer-cancel-cue = Utzi { $cue }
time-cancelled = gaur ez ({ $time })
time-restore = Leheneratu
time-cancel-cue = Utzi bertan behera gaurko { $cue } cuearen ordua
time-restore-cue = Leheneratu { $cue } cuearen ordua
output-lost = soinurik gabe
output-muted = isilarazita

## Notices
no-notices = Abisurik ez
notices-all = { $n ->
    [one] Ikusi
   *[other] Ikusi { $n }
}
notices-more = { $n ->
    [one] beste abisu { $n }
   *[other] beste { $n } abisu
}
notice-close = Itxi abisua
outputs-on = { $outputs }: «{ $device }»
output-unassigned = { $output } (esleitu gabe)
link-starting = Abiarazten…
link-lost = Soinu-motorra amaitu da eta beste bat abiarazten ari da
link-lost-more = Jotzen ari zena gelditu da. Ikuskizuna zegoen lekuan irekitzen da berriro, eta ezerk ez du bere kabuz jotzen.
link-back = Soinu-motorra amaitu da eta beste bat abiarazi da
link-failed = Soinu-motorra ez da abiarazten
device-lost = «{ $device }» ez dago
device-lost-more = Soinurik gabe: { $outputs }. Ikuskizunak aurrera jarraitzen du eta soinua gailuarekin itzuliko da.
device-back = «{ $device }» itzuli da
standby-is-broken = { $cue } cueak ezin du jo
standby-is-broken-more = GOk ez du ezer egiten prest dagoen bitartean.
cues-broken = { $n ->
    [one] Zerrendako cue { $n }ek ezin du jo
   *[other] Zerrendako { $n } cuek ezin dute jo
}
cue-loading = { $cue } cuea kargatzen ari da
cue-loading-more = Prest dagoen bezain laster joko du.
paused = Pausan: { $cues }
paused-more = Ezerk ez du bere kabuz jarraitzen, eta GOk ez du berriz abiarazten.
pause-key-taken = { $key } paneleko botoi batena da: «Pausatu dena»k ez du teklarik
pause-key-taken-more = Aukeratu beste tekla bat Ezarpenak atalean.
save-failed = Ikuskizuna ez da hemen gordetzen ari: { $path }
save-failed-copy = Kopia bat dago hemen: { $copy }
end-of-list = Zerrenda amaitu da: ez dago cuerik prest
nothing-sounding = { $cue } cueak ez du ezer egin: bere helburua ez da jotzen ari
left-out = { $cue } cuea ezin da jo eta kanpoan utzi da
at-its-time = { $cue } cuea bere orduan jaurti da
just-fired = GO hori ez da kontuan hartu: erlojuak { $cue } cuea jaurti berri zuen
time-missed = { $cue } cuea ez da bere orduan jaurti
time-missed-more = Ez zegoen prest, dena pausan zegoen edo erlojuak gainetik pasatu zuen. GOk oraindik jaurti dezake.
times-wait = Ikuskizun honen eguneko orduak ez daude aktibo
times-wait-more = Emanaldian ireki da. Aktibatu arte, erlojuak ez du ezer jaurtitzen.
times-accept = Aktibatu orduak
too-many-voices = { $cue } cuea ez da hasi: gehiegi ari dira jotzen
cue-sounding = { $cue } cuea jotzen ari da eta ezin da horrela aldatu
last-output = Ikuskizun batek gutxienez irteera bat behar du
no-realtime = Sistemak ez dio soinuari lehentasunik ematen
no-realtime-more = Eten daiteke ordenagailua oso lanpetuta badago.
not-opened = Ez da ireki: { $path }
not-opened-newer = Fauste Live-ren bertsio berriago batekin egin zen.
from-backup = Ikuskizuna hondatuta zegoen, eta aurreko bertsio bat ireki da
from-backup-more = Egiaztatu azken aldaketak.
repaired = Ikuskizunaren balio batzuk okerrak ziren eta zuzendu dira
still-sounding = Gelditu soinua beste ikuskizun bat irekitzeko
action-skip = Joan hurrengora  { $key }
action-find-file = Bilatu fitxategia…
action-retry = Saiatu berriro
action-send-elsewhere = Bidali beste irteera batera
devices-none = Ez dago beste gailurik

## Outputs
outputs-title = Ikuskizuna eta irteerak
field-show-name = Ikuskizunaren izena
show-no-place = Aplikazioaren karpetan gordeta. «Gorde honela…» aukerak leku bat ematen dio.
outputs-text = Ikuskizunaren irteera bakoitza zuk aukeratutako kanaletatik ateratzen da. Aukera ordenagailu honetan geratzen da: beste leku batean ikuskizunaren irteerak esleitu besterik ez da egin behar.
output-add = Gehitu irteera bat
output-named = { $n }. irteera
output-remove = Ezabatu
output-delay = Gailuak { $ms } ms inguru gehitzen dio GO bakoitzari
output-delay-much = Kabledun soinu-txartel batek azkarrago erantzuten du, bere sarrera zuzen edo esklusibotik, baldin badago.
field-output-name = Irteeraren izena
field-layout = Kanalak
layout-mono = Mono
layout-stereo = Estereo
field-device = Gailua
device-system = Sistemaren irteera
device-default = Esleitu gabe: sistemaren gailua
devices-refresh = Bilatu gailuak berriro
devices-drift = Hainbat gailutan daude irteerak. Bakoitzak bere erlojua du: bi soinu luze elkarrengandik urrun daitezke. Batera joan behar duenak gailu bakarra erabili beharko luke.
channel = Kanala
channel-left = Ezkerra
channel-right = Eskuina

## Settings
settings-title = Ezarpenak
settings-general = Orokorra
settings-meters = Neurgailuak eta abisuak
set-language = Hizkuntza
language-system = Sistemarena
settings-keys = Teklak
settings-keys-more = Sakatu zerrendako tekla bat aldatzeko.
key-go = GO
key-stop = Itzali eta gelditu dena (bi aldiz: gelditu orain)
key-next = Jarri prest hurrengo cuea
key-previous = Jarri prest aurreko cuea
key-pause = Pausatu dena, edo jarraitu
key-press = Sakatu tekla bat…
settings-show = GO eta denborak
set-go-interval = Ez ikusi egin bigarren GO bati denbora honetan
set-stop-fade = Gelditzeen itzaltzea
set-pause-fade = Pausaren itzaltzea
set-early-fade = Errepikatzen denaren itzaltzea bigarren GO batek hurrengoa sartzean
set-clock-guard = Zenbat denboran ez den GO kontuan hartzen erlojuak prest dagoen cuea jaurti ondoren
set-clock-late = Zenbateko atzerapenarekin jaurti dezakeen erlojuak prest ez zegoen cue bat
set-undo = Desegin daitezkeen urratsak
settings-files = Fitxategiak
set-preload = Prest edukitzen diren cueak
set-panel = Prest edukitzen diren panelaren cueak
set-memory = Haientzako memoria
set-backups = Gordetzen diren ikuskizunaren aurreko bertsioak
settings-sound = Soinua
settings-sound-more = Aplikazioa hurrengoan abiaraztean hartzen du eragina.
set-rate = Laginketa-maiztasuna
set-buffer = Bufferra, laginetan

## About
about-version = { $version } bertsioa
about-licence = Software librea, GNU Lizentzia Publiko Orokorraren 3. bertsioaren edo geroagokoaren pean.
about-warranty = Inolako bermerik gabe dator, eta zure ardurapean erabiltzen duzu.
about-ai = Programa, bere dokumentazioa eta bere itzulpenak AA tresnen laguntza nabarmenarekin egin dira.
about-family = FAUSTE FAMILIA
about-notices = LEGE-OHARRAK
about-libraries = Beste egile batzuen liburutegiak

## Closing
closing-title = Zerbait jotzen ari da
closing-text = Ixteak soinua gelditzen du.
closing-cancel = Utzi
closing-stop = Gelditu eta itxi

## The check
bar-check = Egiaztatu
check-title = Emanaldi aurreko egiaztapena
check-good = Dena prest dago
check-look = { $n ->
    [one] Ezerk ez luke huts egingo, eta gauza { $n } dago begiratzeko
   *[other] Ezerk ez luke huts egingo, eta { $n } gauza daude begiratzeko
}
check-fails = { $n ->
    [one] Gauza { $n }ek huts egingo luke ikuskizun honetan
   *[other] { $n } gauzak huts egingo lukete ikuskizun honetan
}
check-fails-more = Ikuskizunak haiek gabe jarraitzen du
check-to-look = BEGIRATZEKO
check-read = Irakurri fitxategi guztiak amaieraraino
check-read-help = Fitxategi baten hasierak erakusten ez dituen kalteak aurkitzen ditu. Minutu batzuk behar izan ditzake
check-read-done = { $n ->
    [one] Fitxategi { $n } irakurri da
   *[other] { $n } fitxategi irakurri dira
}
check-reading = Irakurtzen: { $done } / { $total }
check-stop = Utzi irakurtzeari
check-lost = bere gailua ez dago
check-unassigned = esleitu gabe, gailu lehenetsira doa
check-muted = ordenagailu honetako nahasgailuan isilarazita
check-broken = bere fitxategia falta da edo ezin da irakurri
check-damaged = bere fitxategia hondatuta dago
check-short = bere fitxategia moztuta dago: { $secs } unean amaitzen da eta { $says } unera iritsi beharko luke
check-no-target = ez dagoen cue bati eragiten dio
check-empty-group = taldeak ez du zer jaurtirik
check-blocked = taldeko cueren batek ez luke inoiz joko: aurreko bat ez da amaitzen, edo ordenako taldea da
check-no-output = ez du irteerarik
check-channels = bere kanal batzuk ez daude fitxategian eta ez dira kontuan hartzen
check-part = bere zatiaren une batzuk ez dira fitxategian sartzen eta ez dira kontuan hartzen
check-outside = bere fitxategia ez dago ikuskizunaren karpetan
check-circle = bere buruarengana itzultzen da, beraz gainetik pasatzen da
check-off = desaktibatuta dago
check-idle = ez dago ezer ondoren, beraz ez du ezer atzeratzen
check-no-screen = Irudiak edo bideoak daude, eta haiek proiektatzeko pantailarik ez
check-no-video = Bideoak daude, eta haiek irakurtzen dituen FFmpeg ez dago ordenagailu honetan
action-check = Ikusi
locked = Ikuskizuna blokeatuta dago. Aldatu Entsegura editatzeko

## The show with its media
menu-save-portable = Gorde bere fitxategiekin…
menu-sheet = Gorde cueen zerrenda…
sheet-page = Inprimatzeko orria
sheet-table = Taula (CSV)
sheet-chain = AURRETIK ETA ONDOREN
portable-title = Gorde bere fitxategiekin
portable-progress = Kopia
portable-going = Ikuskizuna eta bere fitxategiak karpeta berri batera kopiatzen ari dira. Irekita dagoen ikuskizuna ez da aldatzen, eta lanean jarrai dezakezu
portable-stop = Gelditu kopia
portable-done = Ikuskizuna hemen dago: { $folder }
portable-done-more = Karpeta horrek edozein ordenagailutan funtzionatzen du. Irekita dagoen ikuskizuna lehengoa da oraindik
portable-missing = { $n ->
    [one] Ezin izan da fitxategi { $n } kopiatu:
   *[other] Ezin izan dira { $n } fitxategi kopiatu:
}
portable-stopped = Kopia gelditu da, eta ez da ezer geratu
portable-failed = Ezin izan da kopia egin

## The report of the show
menu-reports = Emanaldien txostenak
report-time = Ordua
report-what = Zer
report-number = Zk.
report-cue = Cuea
report-more = Xehetasuna
report-show-starts = Emanaldi modua hasten da
report-show-ends = Emanaldi modua amaitzen da
report-standby = Prest jarrita
report-next = Hurrengoa prest
report-previous = Aurrekoa prest
report-stop-cue = Cue bat gelditzea
report-press = Panelaren botoia
report-leave = Begiztatik irtetea
report-repeat = Behin errepikatu
report-repeat-off = Errepikapena bertan behera
report-next-in = Taldeko hurrengo cuera
report-pause-cue = Pausan
report-resume-cue = Berriz abiatuta
report-starts = Hasten da
report-fades = Itzaltzen da
report-stops = Gelditzen da
report-ends = Amaitzen da
report-shows = Pantailan
report-sends = Mezua abiarazita
report-dark = Pantaila beltzean dago
report-not-seen = Ez da pantailan ikusten
report-not-sent = Mezua ez da bidali
report-projection-back = Proiekzioa itzuli da
report-enters = Itzulia amaitzean sartuko da
report-enters-now = Itzulia amaitu baino lehen sartu da
report-broken = Ezin du jo
report-loading = Oraindik kargatzen: prest dagoenean hasiko da
report-at-time = Bere orduan jaurtia
report-missed = Bere orduan jaurti gabea
report-just-fired = GO ez da kontuan hartu: erlojuak jaurti berri zuen
report-cancel-time = Bere ordua gaurko bertan behera utzi da
report-restore-time = Bere ordua leheneratu da
report-no-target = Ez du ezer egin: bere helburua ez da jotzen ari
report-too-many = Ez da hasi: gehiegi ari dira jotzen
report-lost = Gailua galdu da
report-back = Gailua itzuli da
report-file = Bere fitxategiak huts egin du
refused = Aukeratu duzuna ezin da erabili
shows-title = Ikuskizunak
shows-bring = Ekarri ikuskizun bat…
shows-bring-more = Aukeratu «Gorde bere fitxategiekin» aukerak beste ordenagailu batean egin zuen karpeta. Hona kopiatzen da, osorik.
shows-open = Ireki
shows-open-show = Ireki { $show }
shows-open-now = orain irekita
shows-delete = Ezabatu
shows-delete-show = Ezabatu { $show }
shows-delete-sure = Ikuskizuna eta bere audio-fitxategiak betiko ezabatzen dira.
sound-taken = Beste aplikazio batek hartu du gailuaren soinua
sound-taken-more = Ikuskizunak aurrera jarraitzen du, baina biak entzun daitezke
may-sleep = Ordenagailua bere kabuz eseki daiteke
may-sleep-more = Sistemak ez dio aplikazioari hori eragozten uzten. Desgaitu esekitzea sistemaren ezarpenetan.

listen-stop = Gelditu
listen-more = Entzun aurikularretan
listen-stop-long = Utzi aurikularretan entzuteari
listen-on = zure aurikularretan
listen-title = Zure aurikularrak
listen-text = Cue bat publikoak entzun gabe entzuteko. Aukeratu gailu bat, edo haren kanalak, ikuskizunaren irteera batek ere erabiltzen ez duena. Ordenagailu honetako ikuskizun guztietarako dira.
listen-no-device = Bat ere ez
listen-none = Aukeratu aurikularrak Irteerak atalean cue bat entzuteko
listen-shared = Ikuskizunak aurikularren kanalak erabiltzen ditu: aukeratu beste batzuk Irteerak atalean
listen-lost = Aurikularrak ez daude konektatuta

settings-control = Kanpotik kontrolatzea
control-midi = Entzun MIDI kontrolagailuak: pedalak, padak, teklatuak
control-inputs = Entzuten: { $names }
control-no-input = Ez dago MIDI sarrerarik konektatuta
control-nothing = Ezer ez
control-press = Sakatu kontrolagailuan…
control-move = Mugitu behetik gora…
control-forget = Ahaztu { $name } kontrola
control-panel = Panela { $place } { $name }
control-level = Maila: { $place } { $name }
control-mute = Isildu: { $place } { $name }
trigger-note = { $number } nota, { $channel } kanala
trigger-controller = { $number } kontrolagailua, { $channel } kanala
trigger-program = { $number } programa, { $channel } kanala
control-osc = Entzun beste programen OSC
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, eta /fauste/standby cue baten zenbakiarekin.
control-port = UDP ataka
control-network = Sareko beste gailu batzuetatik ere bai
control-network-more = Sare honetako edonork jaurti dezake ikuskizuna. Erabili zuk bakarrik kontrolatzen duzun bat.
settings-destinations = Mezuak beste gailu batzuei
settings-destinations-more = Nora doazen mezu-cueak ordenagailu honetatik: argiak, nahasketa-mahaia, beste programa bat. Ikuskizunak haien izenak baino ez ditu.
destination-add-osc = Gehitu OSC helmuga bat
destination-add-midi = Gehitu MIDI helmuga bat
destination-named = { $n }. helmuga
destination-name = Helmugaren izena
destination-host = IP helbidea
destination-bad-host = Ez da IP helbide bat, 192.168.1.20 bezalakoa
destination-port = MIDI irteera
destination-remove = Kendu
destination-remove-named = Kendu { $name } helmuga
input-lost = { $name } kontrolagailua deskonektatuta dago
input-lost-more = Bere botoiek ez dute ezer egiten. Teklek eta saguak funtzionatzen jarraitzen dute.
input-back = { $name } kontrolagailua berriro konektatuta dago
osc-refused = Ezin da OSC entzun:
not-seen = { $cue } ez da pantailan ikusten
not-sent = { $cue } ez da { $to } helmugara bidaltzen
not-sent-late = ezin izan da garaiz irten, eta berandu kalte egingo luke
destination-lost = { $name } helmuga deskonektatuta dago
destination-lost-more = Haren mezuak ez dira bidaltzen. Soinuak aurrera jarraitzen du.
destination-back = { $name } helmuga berriro konektatuta dago
projection-lost = Proiekzioaren pantaila ez dago
projection-lost-more = Begiratu kablea. Irudia berez itzuliko da harekin. Soinuak jarraitzen du.
projection-fallen = Proiekzioak behin eta berriz huts egiten du
projection-fallen-more = Ez da berriro abiarazten. Soinuak jarraitzen du. Berriro saiatzeko, aldatu ezarpenetan non proiektatzen den.

menu-remote = Kontrolatu beste ordenagailu bat…
settings-remote = Beste gailu batetik kontrolatzea
remote-on = Utzi telefono edo beste ordenagailu bati ikuskizun hau kontrolatzen
remote-on-more = Beste gailuan, menuan: «Kontrolatu beste ordenagailu bat». Biek sare berean egon behar dute.
remote-address = Helbidea
remote-others = Hemen ere badago: { $addresses }
remote-code = Kodea
remote-renew = Kode berria
remote-port = TCP ataka
remote-no-network = Ordenagailu hau ez dago inongo saretan
remote-nobody = Ez dago gailurik konektatuta
remote-devices = Konektatuta: { $names }
remote-refused = Beste gailuak ezin dira sartu:
remote-title = Kontrolatu beste ordenagailu bat
remote-how = Beste ordenagailuan, ireki Ezarpenak eta gaitu «Beste gailu batetik kontrolatzea». Idatzi hemen erakusten duena.
remote-connect = Konektatu
remote-sounds = Zerbait jotzen ari da hemen. Gelditu lehenik.
remote-waits = Bilatzen…
remote-bad-address = Hori ez da helbide bat.
remote-no-answer = Inork ez du han erantzuten. Egiaztatu helbidea, biak sare berean daudela, eta ordenagailuaren suebakia.
remote-bad-code = Kodea ez da hori.
remote-full = Onartzen dituen gailu guztiak ditu dagoeneko.
remote-version = { $version } bertsioa du. Biek bera behar dute.
remote-controls = Kontrolatzen: { $name }
remote-play-here = Jo hemen
remote-lost = Ez dago konexiorik beste ordenagailuarekin
remote-lost-more = Hango ikuskizunak aurrera jarraitzen du. Orain sakatzen duzuna ez da egiten, ezta geroago ere.
device-entered = { $name } gailuak ikuskizun hau kontrolatzen du
device-left = { $name } gailuak ez du jada ikuskizun hau kontrolatzen
too-late = Zure agindua beranduegi iritsi da eta ez da egin
too-late-more = Sarea motela da. Begiratu zerrenda berriro sakatu aurretik.

## Trim silences and match levels
menu-trim = Moztu guztien isiluneak
menu-match = Berdindu guztien mailak
scene-sound = Bere soinuak
trim-cue = Moztu isiluneak
trim-cue-more = Hasiera eta amaiera fitxategiak jotzen duen lekura doaz
trim-done = { $n ->
    [0] Ez zegoen isilunerik mozteko
    [one] Cue bat moztu da. «Desegin» aukerak lehengora itzultzen du
   *[other] { $n } cue moztu dira. «Desegin» aukerak lehengora itzultzen ditu
}
match-cue = Berdindu maila
match-cue-more = Maila besteek bezain ozen jotzen duen lekura doa
match-going = Zein ozen diren neurtzen: { $done } / { $total }
match-stop = Gelditu
match-done = { $n ->
    [0] Mailak ondo zeuden dagoeneko
    [one] Cue baten maila aldatu da. «Desegin» aukerak lehengora itzultzen du
   *[other] { $n } cueren mailak aldatu dira. «Desegin» aukerak lehengora itzultzen ditu
}
propose-left = { $n ->
    [one] Bat ezin izan da neurtu
   *[other] { $n } ezin izan dira neurtu
}
set-loudness = Berdindutako maila, eskala osoaren azpitik (LUFS)
set-peak = Bere gailurren eta eskala osoaren arteko tartea
set-match-new = Berdindu gehitzen diren audioen maila
set-silence = Eskala osotik hain urrun dagoena isiltasuna da
set-margin = Alde bakoitzean uzten den isiltasuna
settings-analysis = Moztea eta berdintzea

## The end of a cue, the meters and the tone
voice-ending = amaitzear
meter-highest = { $output }: gailurrik altuena { $level } dB. Sakatu garbitzeko
meter-over = { $output } eskala osotik pasatu da: { $level } dB. Sakatu garbitzeko
output-level = Maila ordenagailu honetan
mixer-text = Maila hauek ordenagailu honenak dira, cue bakoitzekoen gainetik. Ez daude ikuskizunean.
mixer-level = { $output } irteeraren maila
mixer-mute = Isilarazi
mixer-mute-output = Isilarazi { $output }
tone-try = Probatu
tone-try-output = Probatu { $output } tonu batekin
tone-stop = Gelditu tonua
tone-stop-output = Gelditu { $output } irteeraren tonua
tone-more = Tonu batek jotzen du irteera honetan, ezkerrean eta gero eskuinean. Entseguan soilik
settings-levels = Maila eta irteerak
settings-projection = Proiekzioa
set-projection = Irudiak eta bideoak hemen ikusten dira
place-none = Pantailarik ez
place-window = Leiho bat, entseatzeko
place-this = leiho hau hor dago
place-gone = konektatu gabe
set-seen-height = Bideo baten gehieneko altuera, lerrotan
projection-no-video = Bideoak ikusteko, instalatu FFmpeg ordenagailu honetan. Irudiek ez dute behar.
settings-fades = Itzaltzeak
settings-times = Aurreko itxaronaldia eta ondoren datorrena
settings-others = Besteei egiten diena
settings-colour = Kolorea
settings-paste = Itsatsi
set-end-warning = Abisatu cue bat amaitu aurretik (0: inoiz ez)
set-peak-hold = Neurgailu batek gailurrari eusten dion denbora
set-tone-level = Irteera bat probatzeko tonua, eskala osoaren azpitik
set-tone-length = Zenbat jotzen duen alde bakoitzean

## The pages of the panel
page-named = { $n }. orria
page-new = Orri berria
page-of = Panelaren orria: { $page }
page-sounding = Panelaren orria: { $page }, jotzen
page-rename = Aldatu orriaren izena
page-remove = Ezabatu orria eta bere botoiak
key-page-next = Panelaren hurrengo orria
key-page-previous = Panelaren aurreko orria
page-name = Orriaren izena
field-page = Orria
panel-border = Panelaren zabalera
