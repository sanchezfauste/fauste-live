# Fauste Live, Nederlands. Translated from en-US with AI.

show-unnamed = Show zonder naam
scene-unnamed = Nieuwe scène

## The bar
menu-show = Show: { $name }
menu-new = Nieuwe show
menu-open = Openen…
menu-save-as = Opslaan als…
menu-undo = Ongedaan maken
menu-redo = Opnieuw
menu-renumber = Hele show hernummeren
menu-find = Zoeken…
find-hint = Nummer, naam, notities of bestand
find-count = { $n } gevonden
find-next = Volgende resultaat
find-previous = Vorig resultaat
find-close = Zoeken sluiten
menu-fold = Alle scènes en groepen inklappen
menu-unfold = Alle scènes en groepen uitklappen
menu-about = Over Fauste Live
menu-close = Sluiten
bar-menu = Menu
row-edit = Bewerken
row-leave = Selectie verlaten
bar-add = Toevoegen
bar-outputs = Uitgangen
bar-mixer = Mixer
bar-panel = Paneel
bar-settings = Instellingen
saved-at = Opgeslagen { $time }
saved-failed = Niet opgeslagen
page-back = Terug naar de lijst
mode-rehearsal = Repetitie
mode-show = Voorstelling
mode-rehearsal-name = Repetitiemodus
mode-show-name = Voorstellingsmodus
mode-rehearsal-hint = Elke cue is vanuit zijn rij af te spelen, en te verplaatsen met een klik op zijn voortgang
mode-show-hint = Alleen GO en het paneel starten een geluid

## The controls
standby = STAND-BY
standby-enters = BEGINT OVER { $time }
standby-broken = STAND-BY, KAN NIET KLINKEN
standby-empty = Voeg het eerste audiobestand toe
standby-end = Einde van de lijst
go-too-soon = Genegeerd: te snel
go-loading = Laden…
go-ends-pass = Aan het eind van deze ronde
go-enters-now = Nu laten beginnen
fade-stop = Uitfaden en alles stoppen
panic = NU STOPPEN
panic-key = { $key } tweemaal
pause-all = Alles pauzeren
resume-all = Hervatten
key-space = Spatie
key-escape = Escape

## The list
column-number = Nr.
column-cue = CUE
column-kind = SOORT
column-before = VOORAF
column-time = DUUR
column-after = DAARNA
column-target = UITGANG
list-empty-touch = Voeg audiobestanden toe met de knop +
list-empty = Voeg audiobestanden toe met de knop, of zet ze hier neer
kind-audio = audio
kind-fade = fade
kind-stop = stop
kind-leave = uit de loop
kind-wait = wachten
kind-group = groep
kind-go-to = ga naar
kind-video = video
kind-picture = beeld
kind-black = zwart
kind-text = tekst
kind-message = bericht
kind-scene = scène
time-cut = afkappen
target-all = alles
target-missing = cue ontbreekt
target-no-output = geen uitgang
row-standby = stand-by
row-sounding = klinkt
row-shown = op het scherm
row-paused = gepauzeerd
row-folded = ingeklapt
row-broken = kan niet klinken
row-off = uitgeschakeld
row-clears = stopt de andere
row-until-left = tot je hem verlaat
row-loops = { $n ->
    [one] een loop
   *[other] { $n } loops
}
row-at-go = herhaalt tot GO
row-at = om { $time }
row-waits = wacht { $time }
row-play = { $cue } afspelen
row-stop = { $cue } stoppen vanuit de details
row-loading = { $cue } wordt geladen, niet afspelen
row-in-group = in de groep { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Audiobestanden…
add-seen = Beelden en video's…
add-fade = Fade
add-stop = Stop
add-leave = Uit de loop
add-wait = Wachten
add-fade-below = Hieronder een fade ervan toevoegen
add-stop-below = Hieronder een stop ervan toevoegen
add-leave-below = Hieronder de uitgang van zijn lus toevoegen
add-wait-below = Hieronder een wachttijd toevoegen
add-group = Groep
add-go-to = Ga naar
add-black = Zwart scherm
add-text = Tekst op het scherm
add-message = Bericht naar een ander apparaat
wait-named = Wachten
group-named = Groep
go-to-named = Ga naar { $cue }
leave-named = { $cue }: loop verlaten
add-scene = Scène
add-scene-inside = Scène in deze scène
fade-named = { $cue } uitfaden
stop-named = Stilte
black-named = Zwart
text-named = Tekst
message-named = Bericht

## The details
editor-cue = Cue
editor-scene = Scène
editor-close = Details sluiten
field-number = Nummer
field-name = Naam
field-notes = Notities
field-colour = Kleur
field-off = Uitgeschakeld
field-off-more = Hij houdt zijn plaats en niets start hem. In een keten tellen zijn tijden nog mee.
field-file = Bestand
field-picture = Het beeld projecteren
field-fit = Op het scherm
fit-whole = Helemaal, met zwart eromheen
fit-fill = Vult het scherm en verliest de randen
field-text = Wat er staat
text-size = Hoogte van de letters, in % van het scherm
text-place = Waar op het scherm
place-top = Bovenaan
place-middle = In het midden
place-bottom = Onderaan
text-note = Op zwart, in plaats van wat op het scherm stond. Past hij niet, dan wordt hij kleiner.
field-seen-fade = Fade van het beeld
field-message = Wat er wordt verzonden
message-osc = OSC
message-note-on = MIDI: noot aan
message-note-off = MIDI: noot uit
message-controller = MIDI: controllerwaarde
message-program = MIDI: programmawissel
message-bytes = MIDI: hexadecimaal
field-address = OSC-adres
field-arguments = Argumenten
field-arguments-more = Gescheiden door spaties: 1 is een geheel getal, 0.5 een kommagetal en "Scène 1" een tekst.
field-bytes = Het hele bericht, zoals F0 7F 01 02 01 01 31 F7
field-channel = Kanaal
field-note = Noot
field-velocity = Aanslagsterkte
field-controller = Controller
field-value = Waarde
field-program = Programma
field-destination = Bestemming
destination-none = Geen
destinations-open = Bestemmingen…
message-now = Nu verzenden
message-now-more = Om te proberen. De lijst blijft waar ze is
fault-malformed = het bericht is niet goed geschreven
fault-unknown = deze computer heeft er geen bestemming met die naam voor
fault-unreachable = de MIDI-uitgang is niet aangesloten, of het adres is niet geldig
fault-itself = het gaat naar deze toepassing zelf, die zichzelf zou bedienen
field-at-end = Aan het einde blijft
end-black = Zwart
end-stay = Het laatste beeld
field-level = Niveau
field-sends = Uitgangen
send-level = Niveau naar { $output }
send-balance = Balans naar { $output }
field-channels = Kanalen van het bestand kiezen
channels-ignored = Sommige van deze kanalen zitten niet in het bestand. Blijft er geen over, dan speelt het geheel, in stereo.
field-duck = De andere verlagen terwijl hij klinkt
duck-level = Hoeveel
duck-down = Tijd om te zakken
duck-up = Tijd om terug te keren
field-clears = De andere stoppen als hij begint
clears-panel = Ook die van het paneel
field-target = Werkt op
field-to-level = Omlaag of omhoog naar
fade-level = Niveau van de cue wijzigen
fade-sends = Uitgangen die veranderen
fade-nothing = Er verandert niets: kies het niveau van de cue of een uitgang.
field-duration = Duur
field-curve = Curve
field-stop-target = Aan het einde stoppen
field-fade = Fadetijd (0 kapt af)
file-change = Ander bestand…
part-open = Instellen…
leave-note = De doorgang die klinkt loopt af, en de cue gaat verder met wat op de loop volgt.
leave-no-loop = Die cue heeft geen lus om te verlaten.
field-go-to = Gaat naar
go-to-note = De cue op stand-by wordt vanzelf die, zonder GO, en er klinkt niets. Verplaats de stand-by met de pijlen om verder te gaan.
field-chain = Ervoor en erna
field-wait = Wachten ervoor
field-then = Erna
field-after = Tijd tot de volgende
then-nothing = Niets: hij wacht op GO
then-continue = Doorgaan: de volgende, geteld vanaf zijn begin
then-follow = Volgen: de volgende, geteld vanaf zijn einde
then-at-go = Bij GO: herhaalt tot GO, en dan begint de volgende
then-next = Daarna start { $cue }.
then-none = Er is geen cue na deze om te starten.
then-in-group = Wat erna start, bepaalt de groep.
at-go-note = Zijn laatste loop herhaalt, of de hele cue als hij er geen heeft. GO laat de ronde en wat volgt uitspelen, met één ronde van elke loop die nog komt. Een tweede GO laat de volgende meteen beginnen.
field-at = Op een tijdstip starten
at-hours = Uren
at-minutes = Minuten
at-seconds = Seconden
at-note = Eén keer per dag, volgens de klok van deze computer en alleen in Voorstelling. De strook onderaan toont de volgende, en daar kan hij worden geannuleerd.
field-group = Cues van de groep
group-how = Hoe GO ze start
group-at-once = Allemaal tegelijk
group-empty = Hij is leeg. Voeg hier een cue toe, of sleep hem in de lijst tussen die van de groep.
group-make = Groeperen
group-undo = Groep opheffen
group-remove-all = Groep met zijn cues verwijderen
group-out = Uit de groep halen
group-bring = Zijn cues naar binnen halen
group-fold = Groep inklappen
group-unfold = Groep uitklappen
group-elsewhere = Sommige van zijn cues staan elders in de lijst: GO start ze met de groep, en nog eens op hun rij.
group-add = Een cue aan de groep toevoegen
group-remove = { $cue } uit de groep halen
group-note = GO start ze allemaal tegelijk, elk met zijn eigen wachttijd. GO start ze niet nog eens op zijn weg door de lijst.
group-in-order = Na elkaar
group-crossfade = Crossfade
group-forever = Herhalen tot het wordt gestopt
group-times = Aantal keer
group-earlier = { $cue } omhoog in de groep
group-note-order = GO start de eerste, en elke volgende komt binnen als de vorige eindigt. De crossfade is er alleen tussen twee audiocues, de tweede zonder wachttijd.
file-broken = Kan niet klinken:
curve-linear = Lineair
curve-equal-power = Gelijk vermogen
colour-none = Geen kleur
colour-red = Rood
colour-orange = Oranje
colour-yellow = Geel
colour-green = Groen
colour-teal = Turquoise
colour-blue = Blauw
colour-violet = Violet
colour-pink = Roze
colour-grey = Grijs
cue-to-standby = Stand-by zetten
cue-remove = Verwijderen
cue-duplicate = Dupliceren
cue-turn-off = Uitschakelen
cue-turn-on = Inschakelen
cue-mark = Meerdere selecteren
field-settings = Instellingen voor andere cues
settings-copy = Zijn instellingen kopiëren
settings-none = Kopieer de instellingen van een cue en plak ze hier op al deze cues.
settings-of = Die van { $cue } plakken:
move-up = Omhoog
move-down = Omlaag
scene-in = In de vorige zetten
scene-out = Eruit halen
scene-renumber = Inhoud hernummeren
scene-remove = Alleen de titel verwijderen
scene-remove-all = Verwijderen met al zijn cues

## The part of a file
part-title = { $cue }
window-close = Venster sluiten
tab-part = Deel, fades en lussen
tab-outputs = Niveau en uitgangen
tab-picture = Beeld
tab-others = Wat hij met de andere doet
part-wave = Golfvorm
part-reading = Golfvorm wordt gelezen…
part-start = Begin
part-end = Einde
part-fade-in = Fade-in
part-fade-out = Fade-out
part-to-end = Tot het einde van het bestand
loops-title = Loops
loops-help = Ze klinken op volgorde en geen enkele overlapt een andere. Wie er een verlaat, gaat door tot de volgende.
loop-add = Loop toevoegen
loop-remove = Loop { $n } verwijderen
loop-start = Begin van loop { $n }
loop-end = Einde van loop { $n }
loop-forever = Tot hij wordt verlaten
loop-times = Doorgangen van loop { $n }
points-title = Niveau over het geluid
points-help = Dubbelklik op de golfvorm om een punt toe te voegen, en versleep het. Het niveau gaat alleen omlaag vanaf dat van de cue. Wat je wijzigt, hoor je de volgende keer dat hij start.
point-add = Punt toevoegen
point-at = Punt { $n }
point-level = Niveau van punt { $n }
point-remove = Punt { $n } verwijderen
part-fit = Geheel tonen
part-play = Afspelen
part-invalid = Sommige van deze waarden zijn niet speelbaar en worden genegeerd: controleer of het begin vóór het einde ligt en of elke loop daartussen ligt, geen andere overlapt en niet korter is dan 0,05 s.
part-help = Sleep de markeringen, of typ de tijden. Het wiel zoomt in. Wat al klinkt, verandert pas als het opnieuw wordt gestart. In de repetitie brengt een klik de cue die klinkt daarheen.

## The panel
panel-title = Paneel
panel-stop = Paneel stoppen
panel-toggle = Paneel tonen of verbergen
panel-close = Paneel sluiten
panel-add = Aan het paneel toevoegen
panel-empty = Cues die op elk moment worden gestart, met een knop of een toets. GO komt er nooit. Voeg de eerste toe met +.
panel-fire = { $cue } starten
panel-edit = Details van { $cue }
panel-details = Details…
panel-earlier = Naar voren
panel-later = Naar achteren
field-button = Knop
field-key = Toets
key-none = Geen
key-remove = Toets weghalen
field-again = Als erop wordt gedrukt terwijl hij klinkt
again-restart = Hij begint opnieuw
again-stop = Hij stopt, met een fade
again-over = Er klinkt nog een overheen

## What sounds
sounding-none = ER KLINKT NIETS
sounding-unknown = ONBEKEND WAT DAAR KLINKT
sounding = KLINKT: { $n }
voice-stop = Stoppen
screen-black = Zwart
screen-black-more = Zet het scherm op zwart
voice-stop-cue = { $cue } stoppen
voice-cut-cue = { $cue } afkappen
group-next = Volgende cue van { $cue }
voice-pause-cue = { $cue } pauzeren
voice-resume-cue = { $cue } hervatten
voice-repeat = Eén keer herhalen
voice-repeat-off = Niet herhalen
voice-repeat-cue = { $cue } één keer herhalen aan het einde
voice-repeat-off-cue = { $cue } wordt één keer herhaald: niet herhalen
voice-leave = Loop verlaten
voice-leave-cue = Loop van { $cue } verlaten
voice-last = Laatste doorgang
voice-position = Positie van { $cue }
waiting = WACHT: { $n }
timer-waits = Start vanzelf over
timer-loading = Laden, start zodra hij klaar is
timer-cancel = Annuleren
timer-cancel-cue = { $cue } annuleren
time-cancelled = vandaag niet ({ $time })
time-restore = Herstellen
time-cancel-cue = Het tijdstip van { $cue } voor vandaag annuleren
time-restore-cue = Het tijdstip van { $cue } herstellen
output-lost = geen geluid
output-muted = gedempt

## Notices
no-notices = Geen meldingen
notices-all = { $n ->
    [one] Bekijken
   *[other] { $n } bekijken
}
notices-more = { $n ->
    [one] nog { $n } melding
   *[other] nog { $n } meldingen
}
notice-close = Melding sluiten
outputs-on = { $outputs } op “{ $device }”
output-unassigned = { $output } (niet toegewezen)
link-starting = Starten…
link-lost = De geluidsmotor is gestopt en er start een andere
link-lost-more = Wat klonk is gestopt. De show opent weer waar hij was, en niets speelt vanzelf.
link-back = De geluidsmotor is gestopt en er is een andere gestart
link-failed = De geluidsmotor start niet
device-lost = “{ $device }” is er niet
device-lost-more = Zonder geluid: { $outputs }. De show gaat door en het geluid komt terug met het apparaat.
device-back = “{ $device }” is terug
standby-is-broken = Cue { $cue } kan niet klinken
standby-is-broken-more = GO doet niets zolang hij stand-by staat.
cues-broken = { $n ->
    [one] { $n } cue van de lijst kan niet klinken
   *[other] { $n } cues van de lijst kunnen niet klinken
}
cue-loading = Cue { $cue } wordt geladen
cue-loading-more = Hij klinkt zodra hij klaar is.
paused = Gepauzeerd: { $cues }
paused-more = Niets gaat vanzelf verder, en GO hervat het niet.
pause-key-taken = { $key } is van een knop van het paneel: Alles pauzeren heeft geen toets
pause-key-taken-more = Kies een andere toets in Instellingen.
save-failed = De show wordt niet opgeslagen in { $path }
save-failed-copy = Er is een kopie in { $copy }
end-of-list = De lijst is afgelopen: er staat geen cue stand-by
nothing-sounding = Cue { $cue } deed niets: zijn doel klinkt niet
left-out = Cue { $cue } is niet af te spelen en is weggelaten
at-its-time = Cue { $cue } is op zijn tijdstip gestart
just-fired = Die GO is genegeerd: de klok had cue { $cue } net gestart
time-missed = Cue { $cue } is niet op zijn tijdstip gestart
time-missed-more = Hij was niet klaar, alles was gepauzeerd of de klok sloeg eroverheen. GO kan hem nog starten.
times-wait = De tijdstippen van deze show zijn niet actief
times-wait-more = Ze is in Voorstelling geopend. Tot je ze activeert, start de klok niets.
times-accept = Tijdstippen activeren
too-many-voices = Cue { $cue } startte niet: er klinken er te veel
cue-sounding = Cue { $cue } klinkt en kan zo niet worden gewijzigd
last-output = Een show heeft minstens één uitgang nodig
no-realtime = Het systeem geeft het geluid geen voorrang
no-realtime-more = Het kan haperen als de computer het erg druk heeft.
not-opened = { $path } is niet geopend
not-opened-newer = Hij is gemaakt met een nieuwere versie van Fauste Live.
from-backup = De show was beschadigd, en een eerdere versie is geopend
from-backup-more = Controleer de laatste wijzigingen.
repaired = Sommige waarden van de show waren fout en zijn gecorrigeerd
still-sounding = Stop het geluid om een andere show te openen
action-skip = Naar de volgende  { $key }
action-find-file = Bestand zoeken…
action-retry = Opnieuw proberen
action-send-elsewhere = Naar een andere uitgang sturen
devices-none = Er is geen ander apparaat

## Outputs
outputs-title = Show en uitgangen
field-show-name = Naam van de show
show-no-place = Staat in de map van de toepassing. “Opslaan als…” geeft hem een plek.
outputs-text = Elke uitgang van de show gaat naar buiten via de kanalen die je kiest. De keuze blijft op deze computer: op een andere plek hoeven alleen de uitgangen van de show te worden toegewezen.
output-add = Uitgang toevoegen
output-named = Uitgang { $n }
output-remove = Verwijderen
output-delay = Het apparaat voegt ongeveer { $ms } ms toe aan elke GO
output-delay-much = Een geluidskaart met kabel, via zijn directe of exclusieve ingang als die er is, reageert sneller.
field-output-name = Naam van de uitgang
field-layout = Kanalen
layout-mono = Mono
layout-stereo = Stereo
field-device = Apparaat
device-system = Uitgang van het systeem
device-default = Niet toegewezen: apparaat van het systeem
devices-refresh = Opnieuw naar apparaten zoeken
devices-drift = Er zijn uitgangen op meerdere apparaten. Elk heeft zijn eigen klok: twee lange geluiden kunnen uit elkaar lopen. Wat samen moet blijven, gebruikt beter één apparaat.
channel = Kanaal
channel-left = Links
channel-right = Rechts

## Settings
settings-title = Instellingen
settings-general = Algemeen
settings-meters = Meters en waarschuwingen
set-language = Taal
language-system = Die van het systeem
settings-keys = Toetsen
settings-keys-more = Druk op een toets van de lijst om hem te wijzigen.
key-go = GO
key-stop = Uitfaden en alles stoppen (tweemaal: nu stoppen)
key-next = Volgende cue stand-by
key-previous = Vorige cue stand-by
key-pause = Alles pauzeren, of hervatten
key-press = Druk op een toets…
settings-show = GO en tijden
set-go-interval = Een tweede GO negeren binnen
set-stop-fade = Fade van de stops
set-pause-fade = Fade van de pauze
set-early-fade = Fade van wat herhaalt als een tweede GO de volgende cue laat beginnen
set-clock-guard = Hoe lang GO wordt genegeerd nadat de klok de stand-bycue heeft gestart
set-clock-late = Hoe laat de klok een cue die niet klaar was nog mag starten
set-undo = Stappen die ongedaan te maken zijn
settings-files = Bestanden
set-preload = Cues die klaar worden gehouden
set-panel = Cues van het paneel die klaar worden gehouden
set-memory = Geheugen daarvoor
set-backups = Eerdere versies van de show om te bewaren
settings-sound = Geluid
settings-sound-more = Werkt de volgende keer dat de toepassing start.
set-rate = Samplefrequentie
set-buffer = Buffer, in samples

## About
about-version = Versie { $version }
about-licence = Vrije software onder de GNU General Public License, versie 3 of later.
about-warranty = Zonder enige garantie; gebruik is op eigen risico.
about-ai = Het programma, de documentatie en de vertalingen zijn gemaakt met aanzienlijke hulp van AI-hulpmiddelen.
about-family = DE FAUSTE-FAMILIE
about-notices = JURIDISCHE VERMELDINGEN
about-libraries = Bibliotheken van andere auteurs

## Closing
closing-title = Er klinkt nog iets
closing-text = Sluiten stopt het geluid.
closing-cancel = Annuleren
closing-stop = Stoppen en sluiten

## The check
bar-check = Controle
check-title = Controle vóór de voorstelling
check-good = Alles is klaar
check-look = { $n ->
    [one] Er zou niets misgaan, en { $n } punt vraagt een blik
   *[other] Er zou niets misgaan, en { $n } punten vragen een blik
}
check-fails = { $n ->
    [one] { $n } ding zou misgaan in deze show
   *[other] { $n } dingen zouden misgaan in deze show
}
check-fails-more = De show gaat zonder door
check-to-look = TE BEKIJKEN
check-read = Elk bestand tot het einde lezen
check-read-help = Vindt schade die het begin van een bestand niet toont. Het kan enkele minuten duren
check-read-done = { $n ->
    [one] { $n } bestand is gelezen
   *[other] { $n } bestanden zijn gelezen
}
check-reading = Lezen: { $done } van { $total }
check-stop = Stoppen met lezen
check-lost = zijn apparaat is er niet
check-unassigned = niet toegewezen, gaat naar het standaardapparaat
check-muted = gedempt in de mixer van deze computer
check-broken = zijn bestand ontbreekt of is niet te lezen
check-damaged = zijn bestand is beschadigd
check-short = zijn bestand is afgekapt: het eindigt op { $secs } en zou tot { $says } moeten gaan
check-no-target = werkt op een cue die er niet is
check-empty-group = de groep heeft niets te starten
check-blocked = een cue van de groep zou nooit klinken: een eerdere eindigt niet, of het is een groep op volgorde
check-no-output = heeft geen uitgang
check-channels = sommige van zijn kanalen zitten niet in het bestand en worden genegeerd
check-part = sommige momenten van zijn deel passen niet in het bestand en worden genegeerd
check-outside = zijn bestand staat niet in de map van de show
check-circle = hij leidt naar zichzelf terug en wordt overgeslagen
check-off = hij is uitgeschakeld
check-idle = er komt niets na, dus het vertraagt niets
check-no-screen = Er zijn beelden of video's, en geen scherm om ze op te projecteren
check-no-video = Er zijn video's, en FFmpeg, dat ze leest, staat niet op deze computer
action-check = Bekijken
locked = De show is vergrendeld. Ga naar Repetitie om hem te bewerken

## The show with its media
menu-save-portable = Opslaan met zijn media…
menu-sheet = Cuelijst opslaan…
sheet-page = Pagina om af te drukken
sheet-table = Tabel (CSV)
sheet-chain = ERVOOR EN ERNA
portable-title = Opslaan met zijn media
portable-progress = Kopie
portable-going = De show en zijn media worden naar een nieuwe map gekopieerd. De geopende show verandert niet, en je kunt doorwerken
portable-stop = Kopie stoppen
portable-done = De show staat in { $folder }
portable-done-more = Die map werkt op elke computer. Geopend is nog steeds de show van ervoor
portable-missing = { $n ->
    [one] { $n } bestand kon niet worden gekopieerd:
   *[other] { $n } bestanden konden niet worden gekopieerd:
}
portable-stopped = De kopie is gestopt, en er is niets van over
portable-failed = De kopie kon niet worden gemaakt

## The report of the show
menu-reports = Verslagen van de voorstellingen
report-time = Tijd
report-what = Wat
report-number = Nr.
report-cue = Cue
report-more = Detail
report-show-starts = Voorstellingsmodus begint
report-show-ends = Voorstellingsmodus eindigt
report-standby = Stand-by gezet
report-next = Volgende stand-by
report-previous = Vorige stand-by
report-stop-cue = Stop van één cue
report-press = Knop van het paneel
report-leave = Loop verlaten
report-repeat = Eén keer herhalen
report-repeat-off = Herhaling ingetrokken
report-next-in = Naar de volgende cue van de groep
report-pause-cue = Gepauzeerd
report-resume-cue = Hervat
report-starts = Start
report-fades = Fadet
report-stops = Stopt
report-ends = Eindigt
report-shows = Op het scherm
report-sends = Bericht gestart
report-dark = Het scherm is zwart
report-not-seen = Niet te zien op het scherm
report-not-sent = Bericht niet verzonden
report-projection-back = De projectie is terug
report-enters = Begint aan het eind van de ronde
report-enters-now = Begonnen voor het eind van de ronde
report-broken = Kan niet klinken
report-loading = Nog aan het laden: start zodra hij klaar is
report-at-time = Op zijn tijdstip gestart
report-missed = Niet op zijn tijdstip gestart
report-just-fired = GO genegeerd: de klok had hem net gestart
report-cancel-time = Zijn tijdstip is voor vandaag geannuleerd
report-restore-time = Zijn tijdstip is hersteld
report-no-target = Deed niets: zijn doel klinkt niet
report-too-many = Startte niet: er klinken er te veel
report-lost = Apparaat kwijt
report-back = Apparaat terug
report-file = Zijn bestand werkte niet
refused = Wat je koos is niet te gebruiken
shows-title = Shows
shows-bring = Een show binnenhalen…
shows-bring-more = Kies de map die “Opslaan met zijn media” op een andere computer heeft gemaakt. Hij wordt in zijn geheel hierheen gekopieerd.
shows-open = Openen
shows-open-show = { $show } openen
shows-open-now = nu open
shows-delete = Verwijderen
shows-delete-show = { $show } verwijderen
shows-delete-sure = De show en zijn audiobestanden worden voorgoed verwijderd.
sound-taken = Een andere toepassing heeft het geluid van het apparaat overgenomen
sound-taken-more = De show gaat door, maar beide kunnen te horen zijn
may-sleep = De computer kan vanzelf in slaapstand gaan
may-sleep-more = Het systeem laat de toepassing dat niet voorkomen. Zet de slaapstand uit in de instellingen ervan.

listen-stop = Stoppen
listen-more = Beluisteren in de koptelefoon
listen-stop-long = Stoppen met beluisteren in de koptelefoon
listen-on = in je koptelefoon
listen-title = Je koptelefoon
listen-text = Om een cue te beluisteren zonder dat het publiek hem hoort. Kies een apparaat, of kanalen ervan, dat geen uitgang van de show gebruikt. Het geldt voor elke show op deze computer.
listen-no-device = Geen
listen-none = Kies de koptelefoon in Uitgangen om een cue te beluisteren
listen-shared = De show gebruikt de kanalen van de koptelefoon: kies andere in Uitgangen
listen-lost = De koptelefoon is niet aangesloten

settings-control = Bediening van buitenaf
control-midi = Naar MIDI-controllers luisteren: pedalen, pads, keyboards
control-inputs = Luistert naar { $names }
control-no-input = Er is geen MIDI-ingang aangesloten
control-nothing = Niets
control-press = Druk erop op de controller…
control-move = Beweeg hem van onder naar boven…
control-forget = Bediening van { $name } vergeten
control-panel = Paneel { $place } { $name }
control-level = Niveau van { $place } { $name }
control-mute = Dempen van { $place } { $name }
trigger-note = Noot { $number }, kanaal { $channel }
trigger-controller = Controller { $number }, kanaal { $channel }
trigger-program = Programma { $number }, kanaal { $channel }
control-osc = Naar OSC van andere programma's luisteren
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, en /fauste/standby met het nummer van een cue.
control-port = UDP-poort
control-network = Ook vanaf andere apparaten in het netwerk
control-network-more = Iedereen op dit netwerk kan de show starten. Gebruik er een dat alleen jij beheert.
settings-destinations = Berichten naar andere apparaten
settings-destinations-more = Waar de berichtcues vanaf deze computer heen gaan: licht, een mengtafel, een ander programma. De show bevat alleen hun namen.
destination-add-osc = OSC-bestemming toevoegen
destination-add-midi = MIDI-bestemming toevoegen
destination-named = Bestemming { $n }
destination-name = Naam van de bestemming
destination-host = IP-adres
destination-bad-host = Dit is geen IP-adres, zoals 192.168.1.20
destination-port = MIDI-uitgang
destination-remove = Verwijderen
destination-remove-named = Bestemming { $name } verwijderen
input-lost = De controller { $name } is losgekoppeld
input-lost-more = Zijn knoppen doen niets. De toetsen en de muis werken nog.
input-back = De controller { $name } is weer verbonden
osc-refused = OSC kan niet worden ontvangen:
not-seen = { $cue } is niet te zien op het scherm
not-sent = { $cue } wordt niet verzonden naar { $to }
not-sent-late = het kon niet op tijd weg, en te laat zou het schaden
destination-lost = De bestemming { $name } is losgekoppeld
destination-lost-more = De berichten worden niet verzonden. Het geluid gaat door.
destination-back = De bestemming { $name } is weer aangesloten
projection-lost = Het scherm van de projectie is er niet
projection-lost-more = Controleer de kabel. Het beeld komt vanzelf terug. Het geluid gaat door.
projection-fallen = De projectie valt steeds weer uit
projection-fallen-more = Ze wordt niet opnieuw gestart. Het geluid gaat door. Verander in de instellingen waar wordt geprojecteerd om het opnieuw te proberen.

menu-remote = Een andere computer bedienen…
settings-remote = Bediening vanaf een ander apparaat
remote-on = Een telefoon of andere computer deze show laten bedienen
remote-on-more = Op het andere apparaat, in het menu: “Een andere computer bedienen”. Beide moeten op hetzelfde netwerk zitten.
remote-address = Adres
remote-others = Ook op { $addresses }
remote-code = Code
remote-renew = Nieuwe code
remote-port = TCP-poort
remote-no-network = Deze computer zit op geen netwerk
remote-nobody = Er is geen apparaat verbonden
remote-devices = Verbonden: { $names }
remote-refused = Andere apparaten kunnen niet binnenkomen:
remote-title = Een andere computer bedienen
remote-how = Open op de andere computer Instellingen en zet “Bediening vanaf een ander apparaat” aan. Typ hier wat hij toont.
remote-connect = Verbinden
remote-sounds = Hier klinkt iets. Stop het eerst.
remote-waits = Zoeken…
remote-bad-address = Dat is geen adres.
remote-no-answer = Daar antwoordt niemand. Controleer het adres, of beide op hetzelfde netwerk zitten, en de firewall van de computer.
remote-bad-code = Dat is niet de code.
remote-full = Hij heeft al zoveel apparaten als hij toelaat.
remote-version = Hij heeft versie { $version }. Beide hebben dezelfde nodig.
remote-controls = Bedient { $name }
remote-play-here = Hier afspelen
remote-lost = Geen verbinding met de andere computer
remote-lost-more = De show daar gaat door. Wat je nu indrukt gebeurt niet, ook later niet.
device-entered = { $name } bedient deze show
device-left = { $name } bedient deze show niet meer
too-late = Je opdracht kwam te laat aan en is niet uitgevoerd
too-late-more = Het netwerk is traag. Kijk naar de lijst voordat je weer drukt.

## Trim silences and match levels
menu-trim = Stiltes van alle bijsnijden
menu-match = Niveaus van alle gelijkmaken
scene-sound = Zijn geluiden
trim-cue = Stiltes bijsnijden
trim-cue-more = Het begin en het einde gaan naar waar het bestand klinkt
trim-done = { $n ->
    [0] Er waren geen stiltes om bij te snijden
    [one] Eén cue is bijgesneden. ‘Ongedaan maken’ draait het terug
   *[other] { $n } cues zijn bijgesneden. ‘Ongedaan maken’ draait het terug
}
match-cue = Niveau gelijkmaken
match-cue-more = Het niveau gaat naar waar hij even luid is als de andere
match-going = Luidheid wordt gemeten: { $done } van { $total }
match-stop = Stoppen
match-done = { $n ->
    [0] De niveaus klopten al
    [one] Het niveau van één cue is gewijzigd. ‘Ongedaan maken’ draait het terug
   *[other] De niveaus van { $n } cues zijn gewijzigd. ‘Ongedaan maken’ draait het terug
}
propose-left = { $n ->
    [one] Eén kon niet worden gemeten
   *[other] { $n } konden niet worden gemeten
}
set-loudness = Gelijkgemaakt niveau, onder volle schaal (LUFS)
set-peak = Afstand van de pieken tot volle schaal
set-match-new = Niveau van toegevoegde audio gelijkmaken
set-silence = Wat zo ver onder volle schaal ligt, is stilte
set-margin = Stilte die aan elke kant blijft
settings-analysis = Bijsnijden en gelijkmaken

## The end of a cue, the meters and the tone
voice-ending = bijna afgelopen
meter-highest = Hoogste piek van { $output }: { $level } dB. Druk om te wissen
meter-over = { $output } ging over volle schaal: { $level } dB. Druk om te wissen
output-level = Niveau op deze computer
mixer-text = Deze niveaus horen bij deze computer, boven die van elke cue. Ze staan niet in de show.
mixer-level = Niveau van { $output }
mixer-mute = Dempen
mixer-mute-output = { $output } dempen
tone-try = Testen
tone-try-output = { $output } testen met een toon
tone-stop = Toon stoppen
tone-stop-output = Toon van { $output } stoppen
tone-more = In deze uitgang klinkt een toon, eerst links en dan rechts. Alleen in de repetitie
settings-levels = Niveau en uitgangen
settings-projection = Projectie
set-projection = Beelden en video's zijn te zien op
place-none = Geen scherm
place-window = Een venster, om te repeteren
place-this = hier staat dit venster
place-gone = niet verbonden
set-seen-height = Grootste hoogte van een video, in lijnen
projection-no-video = Installeer FFmpeg op deze computer om video's te zien. Beelden hebben het niet nodig.
settings-fades = Fades
settings-times = Wachttijd ervoor en wat erna komt
settings-others = Wat hij met de andere doet
settings-colour = Kleur
settings-paste = Plakken
set-end-warning = Waarschuwen voordat een cue eindigt (0: nooit)
set-peak-hold = Een meter houdt zijn piek vast gedurende
set-tone-level = Toon om een uitgang te testen, onder volle schaal
set-tone-length = Hoe lang hij aan elke kant klinkt

## The pages of the panel
page-named = Pagina { $n }
page-new = Nieuwe pagina
page-of = Pagina van het paneel: { $page }
page-sounding = Pagina van het paneel: { $page }, klinkt
page-rename = Pagina hernoemen
page-remove = Pagina met haar knoppen verwijderen
key-page-next = Volgende pagina van het paneel
key-page-previous = Vorige pagina van het paneel
page-name = Naam van de pagina
field-page = Pagina
panel-border = Breedte van het paneel
