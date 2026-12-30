# Fauste Live, Deutsch. Translated from en-US with AI.

show-unnamed = Show ohne Namen
scene-unnamed = Neue Szene

## The bar
menu-show = Show: { $name }
menu-new = Neue Show
menu-open = Öffnen…
menu-save-as = Speichern unter…
menu-undo = Rückgängig
menu-redo = Wiederholen
menu-renumber = Ganze Show neu nummerieren
menu-find = Suchen…
find-hint = Nummer, Name, Notizen oder Datei
find-count = { $n } gefunden
find-next = Nächster Treffer
find-previous = Voriger Treffer
find-close = Suche schließen
menu-fold = Alle Szenen und Gruppen einklappen
menu-unfold = Alle Szenen und Gruppen ausklappen
menu-about = Über Fauste Live
menu-close = Schließen
bar-menu = Menü
row-edit = Bearbeiten
row-leave = Auswahl aufheben
bar-add = Hinzufügen
bar-outputs = Ausgänge
bar-mixer = Mischpult
bar-panel = Panel
bar-settings = Einstellungen
saved-at = Gespeichert { $time }
saved-failed = Nicht gespeichert
page-back = Zurück zur Liste
mode-rehearsal = Probe
mode-show = Vorstellung
mode-rehearsal-name = Probenmodus
mode-show-name = Vorstellungsmodus
mode-rehearsal-hint = Jeder Cue lässt sich aus seiner Zeile abspielen und mit einem Klick auf seinen Verlauf versetzen
mode-show-hint = Nur GO und das Panel starten einen Klang

## The controls
standby = STANDBY
standby-enters = STARTET IN { $time }
standby-broken = STANDBY, KANN NICHT ERKLINGEN
standby-empty = Erste Audiodatei hinzufügen
standby-end = Ende der Liste
go-too-soon = Ignoriert: zu früh
go-loading = Wird geladen…
go-ends-pass = Am Ende dieses Durchlaufs
go-enters-now = Jetzt starten
fade-stop = Ausblenden und alles stoppen
panic = JETZT STOPPEN
panic-key = { $key } zweimal
pause-all = Alles anhalten
resume-all = Fortsetzen
key-space = Leertaste
key-escape = Escape

## The list
column-number = Nr.
column-cue = CUE
column-kind = ART
column-before = VORHER
column-time = DAUER
column-after = NACHHER
column-target = AUSGANG
list-empty-touch = Audiodateien mit der Taste + hinzufügen
list-empty = Audiodateien mit der Taste hinzufügen oder hier ablegen
kind-audio = Audio
kind-fade = Blende
kind-stop = Stopp
kind-leave = Loop-Ausstieg
kind-wait = Warten
kind-group = Gruppe
kind-go-to = springen
kind-video = Video
kind-picture = Bild
kind-black = Schwarz
kind-text = Text
kind-message = Nachricht
kind-scene = Szene
time-cut = Schnitt
target-all = alles
target-missing = Cue fehlt
target-no-output = kein Ausgang
row-standby = auf Standby
row-sounding = erklingt
row-shown = auf der Leinwand
row-paused = angehalten
row-folded = eingeklappt
row-broken = kann nicht erklingen
row-off = ausgeschaltet
row-clears = stoppt die anderen
row-until-left = bis zum Verlassen
row-loops = { $n ->
    [one] ein Loop
   *[other] { $n } Loops
}
row-at-go = wiederholt sich bis GO
row-at = um { $time }
row-waits = wartet { $time }
row-play = { $cue } abspielen
row-stop = { $cue } in den Details stoppen
row-loading = { $cue } wird geladen, nicht abspielen
row-in-group = in der Gruppe { $group }
scene-cues = { $n ->
    [one] { $n } Cue
   *[other] { $n } Cues
}

## Adding
add-audio = Audiodateien…
add-seen = Bilder und Videos…
add-fade = Blende
add-stop = Stopp
add-leave = Loop-Ausstieg
add-wait = Warten
add-fade-below = Darunter ein Fade dafür hinzufügen
add-stop-below = Darunter einen Stopp dafür hinzufügen
add-leave-below = Darunter seinen Schleifenausgang hinzufügen
add-wait-below = Darunter eine Wartezeit hinzufügen
add-group = Gruppe
add-go-to = Springen zu
add-black = Schwarze Leinwand
add-text = Text auf der Leinwand
add-message = Nachricht an ein anderes Gerät
wait-named = Warten
group-named = Gruppe
go-to-named = Springen zu { $cue }
leave-named = { $cue }: Loop verlassen
add-scene = Szene
add-scene-inside = Szene in dieser Szene
fade-named = { $cue } ausblenden
stop-named = Stille
black-named = Schwarz
text-named = Text
message-named = Nachricht

## The details
editor-cue = Cue
editor-scene = Szene
editor-close = Details schließen
field-number = Nummer
field-name = Name
field-notes = Notizen
field-colour = Farbe
field-off = Ausgeschaltet
field-off-more = Er behält seinen Platz, und nichts startet ihn. In einer Kette zählen seine Zeiten weiter.
field-file = Datei
field-picture = Sein Bild projizieren
field-fit = Auf der Leinwand
fit-whole = Ganz, mit Schwarz ringsum
fit-fill = Füllt die Leinwand und verliert die Ränder
field-text = Was dort steht
text-size = Höhe der Buchstaben, in % der Leinwand
text-place = Wo auf der Leinwand
place-top = Oben
place-middle = In der Mitte
place-bottom = Unten
text-note = Auf Schwarz, anstelle dessen, was auf der Leinwand war. Passt er nicht, wird er kleiner.
field-seen-fade = Blende des Bildes
field-message = Was gesendet wird
message-osc = OSC
message-note-on = MIDI: Note an
message-note-off = MIDI: Note aus
message-controller = MIDI: Controller-Wert
message-program = MIDI: Programmwechsel
message-bytes = MIDI: hexadezimal
field-address = OSC-Adresse
field-arguments = Argumente
field-arguments-more = Durch Leerzeichen getrennt: 1 ist eine ganze Zahl, 0.5 eine Kommazahl und "Szene 1" ein Text.
field-bytes = Die ganze Nachricht, etwa F0 7F 01 02 01 01 31 F7
field-channel = Kanal
field-note = Note
field-velocity = Anschlagstärke
field-controller = Controller
field-value = Wert
field-program = Programm
field-destination = Ziel
destination-none = Keines
destinations-open = Ziele…
message-now = Jetzt senden
message-now-more = Zum Ausprobieren. Die Liste bleibt, wo sie ist
fault-malformed = die Nachricht ist nicht richtig geschrieben
fault-unknown = dieser Computer hat dafür kein Ziel mit diesem Namen
fault-unreachable = sein MIDI-Ausgang ist nicht angeschlossen, oder seine Adresse ist ungültig
fault-itself = sie geht an diese Anwendung selbst, die sich damit selbst steuern würde
field-at-end = Am Ende bleibt
end-black = Schwarz
end-stay = Sein letztes Bild
field-level = Pegel
field-sends = Ausgänge
send-level = Pegel in { $output }
send-balance = Balance in { $output }
field-channels = Kanäle der Datei wählen
channels-ignored = Einige dieser Kanäle sind nicht in der Datei. Bleibt keiner übrig, wird sie ganz und in Stereo abgespielt.
field-duck = Die anderen absenken, solange er erklingt
duck-level = Wie viel
duck-down = Zeit zum Absenken
duck-up = Zeit zum Zurückkehren
field-clears = Die anderen stoppen, wenn er startet
clears-panel = Auch die im Panel
field-target = Wirkt auf
field-to-level = Absenken oder anheben auf
fade-level = Pegel des Cues ändern
fade-sends = Ausgänge, die sich ändern
fade-nothing = Es ändert nichts: den Pegel des Cues oder einen Ausgang wählen.
field-duration = Dauer
field-curve = Kurve
field-stop-target = Am Ende stoppen
field-fade = Blendzeit (0 schneidet ab)
file-change = Datei wechseln…
part-open = Einrichten…
leave-note = Der laufende Durchgang endet, und der Cue geht mit dem weiter, was auf den Loop folgt.
leave-no-loop = Dieser Cue hat keine Schleife zum Verlassen.
field-go-to = Springt zu
go-to-note = Das Standby springt von selbst dorthin, ohne GO, und nichts erklingt. Vorbei geht es, indem das Standby mit den Pfeiltasten bewegt wird.
field-chain = Davor und danach
field-wait = Davor warten
field-then = Danach
field-after = Zeit bis zum nächsten
then-nothing = Nichts: er wartet auf GO
then-continue = Weiter: der nächste, ab seinem Start gezählt
then-follow = Folgen: der nächste, ab seinem Ende gezählt
then-at-go = Bei GO: wiederholt sich bis GO, dann startet der nächste
then-next = Danach startet { $cue }.
then-none = Danach gibt es keinen Cue zu starten.
then-in-group = Was danach startet, bestimmt seine Gruppe.
at-go-note = Sein letzter Loop wiederholt sich, oder der ganze Cue, wenn er keinen hat. GO lässt den Durchlauf und das Folgende zu Ende spielen, jeden übrigen Loop einmal. Ein zweites GO startet den nächsten sofort.
field-at = Zu einer Uhrzeit starten
at-hours = Stunden
at-minutes = Minuten
at-seconds = Sekunden
at-note = Einmal am Tag, nach der Uhr dieses Computers und nur in der Vorstellung. Die Leiste unten zeigt den nächsten, und dort lässt er sich abbrechen.
field-group = Cues der Gruppe
group-how = Wie GO sie startet
group-at-once = Alle gleichzeitig
group-empty = Sie ist leer. Füge hier einen Cue hinzu oder ziehe ihn in der Liste zwischen die der Gruppe.
group-make = Gruppieren
group-undo = Gruppierung aufheben
group-remove-all = Gruppe mit ihren Cues löschen
group-out = Aus der Gruppe nehmen
group-bring = Seine Cues hineinholen
group-fold = Gruppe einklappen
group-unfold = Gruppe ausklappen
group-elsewhere = Einige seiner Cues stehen woanders in der Liste: GO startet sie mit der Gruppe und noch einmal in ihren Zeilen.
group-add = Cue zur Gruppe hinzufügen
group-remove = { $cue } aus der Gruppe entfernen
group-note = GO startet alle gleichzeitig, jeden mit seiner eigenen Wartezeit. Auf dem Weg durch die Liste startet GO sie nicht noch einmal.
group-in-order = Nacheinander
group-crossfade = Überblendung
group-forever = Wiederholen, bis gestoppt wird
group-times = Durchläufe
group-earlier = { $cue } in der Gruppe nach oben
group-note-order = GO startet den ersten, und jeder weitere setzt ein, wenn der vorige endet. Die Überblendung gibt es nur zwischen zwei Audio-Cues, der zweite ohne Wartezeit.
file-broken = Kann nicht erklingen:
curve-linear = Linear
curve-equal-power = Gleiche Leistung
colour-none = Keine Farbe
colour-red = Rot
colour-orange = Orange
colour-yellow = Gelb
colour-green = Grün
colour-teal = Türkis
colour-blue = Blau
colour-violet = Violett
colour-pink = Rosa
colour-grey = Grau
cue-to-standby = Auf Standby setzen
cue-remove = Löschen
cue-duplicate = Duplizieren
cue-turn-off = Ausschalten
cue-turn-on = Einschalten
cue-mark = Mehrere auswählen
field-settings = Einstellungen für andere Cues
settings-copy = Seine Einstellungen kopieren
settings-none = Die Einstellungen eines Cues kopieren: Hier lassen sie sich dann bei allen diesen einfügen.
settings-of = Die von { $cue } einfügen:
move-up = Nach oben
move-down = Nach unten
scene-in = In die vorige Szene legen
scene-out = Herausnehmen
scene-renumber = Inhalt neu nummerieren
scene-remove = Nur den Titel löschen
scene-remove-all = Mit allen Cues löschen

## The part of a file
part-title = { $cue }
window-close = Fenster schließen
tab-part = Ausschnitt, Blenden und Schleifen
tab-outputs = Pegel und Ausgänge
tab-picture = Bild
tab-others = Was er mit den anderen macht
part-wave = Wellenform
part-reading = Wellenform wird gelesen…
part-start = Start
part-end = Ende
part-fade-in = Einblenden
part-fade-out = Ausblenden
part-to-end = Bis zum Ende der Datei
loops-title = Loops
loops-help = Sie erklingen der Reihe nach, und keiner überlappt einen anderen. Nach dem Verlassen des einen geht es weiter bis zum nächsten.
loop-add = Loop hinzufügen
loop-remove = Loop { $n } entfernen
loop-start = Start von Loop { $n }
loop-end = Ende von Loop { $n }
loop-forever = Bis zum Verlassen
loop-times = Durchgänge von Loop { $n }
points-title = Pegel über dem Klang
points-help = Doppelklick auf die Wellenform fügt einen Punkt hinzu, Ziehen verschiebt ihn. Der Pegel geht nur unter den des Cues. Änderungen sind beim nächsten Start zu hören.
point-add = Punkt hinzufügen
point-at = Punkt { $n }
point-level = Pegel von Punkt { $n }
point-remove = Punkt { $n } entfernen
part-fit = Ganz anzeigen
part-play = Abspielen
part-invalid = Einige dieser Werte sind nicht spielbar und werden ignoriert: Der Start muss vor dem Ende liegen und jeder Loop zwischen beiden, ohne einen anderen zu überlappen und nicht kürzer als 0,05 s.
part-help = Die Marken ziehen oder die Zeiten eingeben. Das Mausrad vergrößert. Was schon erklingt, ändert sich erst beim nächsten Start. In der Probe bringt ein Klick den laufenden Cue dorthin.

## The panel
panel-title = Panel
panel-stop = Panel stoppen
panel-toggle = Panel zeigen oder verbergen
panel-close = Panel schließen
panel-add = Zum Panel hinzufügen
panel-empty = Cues, die jederzeit mit einer Schaltfläche oder Taste gestartet werden. GO erreicht sie nie. Den ersten mit + hinzufügen.
panel-fire = { $cue } starten
panel-edit = Details von { $cue }
panel-details = Details…
panel-earlier = Nach vorn
panel-later = Nach hinten
field-button = Schaltfläche
field-key = Taste
key-none = Keine
key-remove = Taste entfernen
field-again = Beim Drücken, während er erklingt
again-restart = Er beginnt von vorn
again-stop = Er stoppt mit einer Blende
again-over = Ein weiterer erklingt darüber

## What sounds
sounding-none = ES ERKLINGT NICHTS
sounding-unknown = UNBEKANNT, WAS DORT ERKLINGT
sounding = ES ERKLINGEN: { $n }
voice-stop = Stopp
screen-black = Schwarz
screen-black-more = Leinwand schwarz schalten
voice-stop-cue = { $cue } stoppen
voice-cut-cue = { $cue } abschneiden
group-next = Nächster Cue von { $cue }
voice-pause-cue = { $cue } anhalten
voice-resume-cue = { $cue } fortsetzen
voice-repeat = Einmal wiederholen
voice-repeat-off = Nicht wiederholen
voice-repeat-cue = { $cue } am Ende einmal wiederholen
voice-repeat-off-cue = { $cue } wird einmal wiederholt: nicht wiederholen
voice-leave = Loop verlassen
voice-leave-cue = Loop von { $cue } verlassen
voice-last = Letzter Durchgang
voice-position = Position von { $cue }
waiting = WARTEN: { $n }
timer-waits = Startet von selbst in
timer-loading = Wird geladen, startet, sobald er bereit ist
timer-cancel = Abbrechen
timer-cancel-cue = { $cue } abbrechen
time-cancelled = heute nicht ({ $time })
time-restore = Zurückholen
time-cancel-cue = Uhrzeit von { $cue } für heute abbrechen
time-restore-cue = Uhrzeit von { $cue } zurückholen
output-lost = kein Ton
output-muted = stummgeschaltet

## Notices
no-notices = Keine Hinweise
notices-all = { $n ->
    [one] Ansehen
   *[other] { $n } ansehen
}
notices-more = { $n ->
    [one] { $n } weiterer Hinweis
   *[other] { $n } weitere Hinweise
}
notice-close = Hinweis schließen
outputs-on = { $outputs } auf „{ $device }“
output-unassigned = { $output } (nicht zugewiesen)
link-starting = Startet…
link-lost = Die Tonmaschine wurde beendet, eine neue startet
link-lost-more = Was erklang, ist verstummt. Die Show öffnet sich wieder an ihrer Stelle, und nichts spielt von selbst.
link-back = Die Tonmaschine wurde beendet, eine neue ist gestartet
link-failed = Die Tonmaschine startet nicht
device-lost = „{ $device }“ ist nicht da
device-lost-more = Ohne Ton: { $outputs }. Die Show geht weiter, und der Ton kehrt mit dem Gerät zurück.
device-back = „{ $device }“ ist wieder da
standby-is-broken = Cue { $cue } kann nicht erklingen
standby-is-broken-more = GO tut nichts, solange er auf Standby ist.
cues-broken = { $n ->
    [one] { $n } Cue der Liste kann nicht erklingen
   *[other] { $n } Cues der Liste können nicht erklingen
}
cue-loading = Cue { $cue } wird geladen
cue-loading-more = Er erklingt, sobald er bereit ist.
paused = Angehalten: { $cues }
paused-more = Nichts läuft von selbst weiter, und GO setzt es nicht fort.
pause-key-taken = { $key } gehört zu einer Taste des Panels: „Alles anhalten“ hat keine Taste
pause-key-taken-more = In den Einstellungen eine andere Taste wählen.
save-failed = Die Show wird nicht in { $path } gespeichert
save-failed-copy = Eine Kopie liegt in { $copy }
end-of-list = Die Liste ist zu Ende: kein Cue ist auf Standby
nothing-sounding = Cue { $cue } tat nichts: sein Ziel erklingt nicht
left-out = Cue { $cue } kann nicht abgespielt werden und wurde ausgelassen
at-its-time = Cue { $cue } wurde durch seine Uhrzeit gestartet
just-fired = Dieses GO wurde ignoriert: Die Uhr hatte Cue { $cue } gerade gestartet
time-missed = Cue { $cue } wurde zu seiner Uhrzeit nicht gestartet
time-missed-more = Er war nicht bereit, alles war angehalten, oder die Uhr sprang darüber hinweg. GO startet ihn weiterhin.
times-wait = Die Uhrzeiten dieser Show sind nicht aktiv
times-wait-more = Sie wurde in der Vorstellung geöffnet. Bis zur Aktivierung startet die Uhr nichts.
times-accept = Uhrzeiten aktivieren
too-many-voices = Cue { $cue } startete nicht: es erklingen zu viele
cue-sounding = Cue { $cue } erklingt und kann so nicht geändert werden
last-output = Eine Show braucht mindestens einen Ausgang
no-realtime = Das System gibt dem Ton keinen Vorrang
no-realtime-more = Er kann aussetzen, wenn der Computer sehr beschäftigt ist.
not-opened = { $path } wurde nicht geöffnet
not-opened-newer = Sie wurde mit einer neueren Version von Fauste Live erstellt.
from-backup = Die Show war beschädigt, eine frühere Version wurde geöffnet
from-backup-more = Die letzten Änderungen prüfen.
repaired = Einige Werte der Show waren falsch und wurden berichtigt
still-sounding = Den Ton stoppen, um eine andere Show zu öffnen
action-skip = Zum nächsten  { $key }
action-find-file = Datei suchen…
action-retry = Erneut versuchen
action-send-elsewhere = An einen anderen Ausgang senden
devices-none = Es gibt kein anderes Gerät

## Outputs
outputs-title = Show und Ausgänge
field-show-name = Name der Show
show-no-place = Liegt im Ordner der Anwendung. „Speichern unter…“ gibt ihr einen Ort.
outputs-text = Jeder Ausgang der Show verlässt den Computer über die gewählten Kanäle. Die Wahl bleibt auf diesem Computer: An einem anderen Ort müssen nur die Ausgänge der Show zugewiesen werden.
output-add = Ausgang hinzufügen
output-named = Ausgang { $n }
output-remove = Löschen
output-delay = Das Gerät verzögert jedes GO um etwa { $ms } ms
output-delay-much = Eine Soundkarte mit Kabel, über ihren direkten oder exklusiven Eintrag, falls vorhanden, reagiert schneller.
field-output-name = Name des Ausgangs
field-layout = Kanäle
layout-mono = Mono
layout-stereo = Stereo
field-device = Gerät
device-system = Ausgang des Systems
device-default = Nicht zugewiesen: Gerät des Systems
devices-refresh = Geräte erneut suchen
devices-drift = Es gibt Ausgänge auf mehreren Geräten. Jedes hat seine eigene Uhr: zwei lange Klänge können auseinanderlaufen. Was zusammenbleiben muss, sollte ein einziges Gerät nutzen.
channel = Kanal
channel-left = Links
channel-right = Rechts

## Settings
settings-title = Einstellungen
settings-general = Allgemein
settings-meters = Pegelanzeigen und Warnungen
set-language = Sprache
language-system = Die des Systems
settings-keys = Tasten
settings-keys-more = Eine Taste der Liste drücken, um sie zu ändern.
key-go = GO
key-stop = Ausblenden und alles stoppen (zweimal: jetzt stoppen)
key-next = Nächster Cue auf Standby
key-previous = Voriger Cue auf Standby
key-pause = Alles anhalten oder fortsetzen
key-press = Taste drücken…
settings-show = GO und Zeiten
set-go-interval = Zweites GO ignorieren innerhalb von
set-stop-fade = Blende der Stopps
set-pause-fade = Blende beim Anhalten
set-early-fade = Ausblenden der Wiederholung, wenn ein zweites GO den nächsten Cue startet
set-clock-guard = Wie lange GO ignoriert wird, nachdem die Uhr den Standby-Cue gestartet hat
set-clock-late = Wie verspätet die Uhr einen Cue starten darf, der nicht bereit war
set-undo = Schritte zum Rückgängigmachen
settings-files = Dateien
set-preload = Bereitgehaltene Cues
set-panel = Bereitgehaltene Cues des Panels
set-memory = Speicher dafür
set-backups = Aufbewahrte frühere Versionen der Show
settings-sound = Ton
settings-sound-more = Wirkt beim nächsten Start der Anwendung.
set-rate = Abtastrate
set-buffer = Puffer, in Samples

## About
about-version = Version { $version }
about-licence = Freie Software unter der GNU General Public License, Version 3 oder später.
about-warranty = Ohne jede Gewährleistung; die Nutzung erfolgt auf eigene Gefahr.
about-ai = Das Programm, seine Dokumentation und seine Übersetzungen entstehen mit wesentlicher Hilfe von KI-Werkzeugen.
about-family = DIE FAUSTE-FAMILIE
about-notices = RECHTLICHE HINWEISE
about-libraries = Bibliotheken anderer Autoren

## Closing
closing-title = Es erklingt noch etwas
closing-text = Beim Schließen verstummt der Ton.
closing-cancel = Abbrechen
closing-stop = Stoppen und schließen

## The check
bar-check = Prüfen
check-title = Prüfung vor der Vorstellung
check-good = Alles ist bereit
check-look = { $n ->
    [one] Nichts würde versagen, { $n } Sache ist anzusehen
   *[other] Nichts würde versagen, { $n } Sachen sind anzusehen
}
check-fails = { $n ->
    [one] { $n } Sache würde in dieser Show versagen
   *[other] { $n } Sachen würden in dieser Show versagen
}
check-fails-more = Die Show geht ohne sie weiter
check-to-look = ANZUSEHEN
check-read = Jede Datei bis zum Ende lesen
check-read-help = Findet Schäden, die der Anfang einer Datei nicht zeigt. Es kann einige Minuten dauern
check-read-done = { $n ->
    [one] { $n } Datei wurde gelesen
   *[other] { $n } Dateien wurden gelesen
}
check-reading = Wird gelesen: { $done } von { $total }
check-stop = Lesen beenden
check-lost = das Gerät ist nicht da
check-unassigned = nicht zugewiesen, geht an das Standardgerät
check-muted = im Mischpult dieses Computers stummgeschaltet
check-broken = die Datei fehlt oder ist nicht lesbar
check-damaged = die Datei ist beschädigt
check-short = die Datei ist abgeschnitten: sie endet bei { $secs } und sollte bis { $says } reichen
check-no-target = wirkt auf einen Cue, der nicht da ist
check-empty-group = die Gruppe hat nichts zu starten
check-blocked = ein Cue der Gruppe würde nie erklingen: ein vorheriger endet nicht, oder er ist eine Gruppe, die nacheinander läuft
check-no-output = hat keinen Ausgang
check-channels = einige Kanäle sind nicht in der Datei und werden ignoriert
check-part = einige Zeitpunkte des Ausschnitts passen nicht in die Datei und werden ignoriert
check-outside = die Datei liegt nicht im Ordner der Show
check-circle = er führt zu sich selbst zurück und wird übersprungen
check-off = er ist ausgeschaltet
check-idle = danach kommt nichts, also verzögert er nichts
check-no-screen = Es gibt Bilder oder Videos und keine Leinwand, um sie zu projizieren
check-no-video = Es gibt Videos, und FFmpeg, das sie liest, ist nicht auf diesem Computer
action-check = Ansehen
locked = Die Show ist gesperrt. Zum Bearbeiten zur Probe wechseln

## The show with its media
menu-save-portable = Mit ihren Medien speichern…
menu-sheet = Cue-Liste speichern…
sheet-page = Seite zum Drucken
sheet-table = Tabelle (CSV)
sheet-chain = DAVOR UND DANACH
portable-title = Mit ihren Medien speichern
portable-progress = Kopie
portable-going = Die Show und ihre Medien werden in einen neuen Ordner kopiert. Die geöffnete Show ändert sich nicht, die Arbeit kann weitergehen
portable-stop = Kopie stoppen
portable-done = Die Show liegt in { $folder }
portable-done-more = Dieser Ordner funktioniert auf jedem Computer. Geöffnet ist weiterhin die vorige Show
portable-missing = { $n ->
    [one] { $n } Datei konnte nicht kopiert werden:
   *[other] { $n } Dateien konnten nicht kopiert werden:
}
portable-stopped = Die Kopie wurde gestoppt, nichts davon bleibt übrig
portable-failed = Die Kopie konnte nicht erstellt werden

## The report of the show
menu-reports = Berichte der Vorstellungen
report-time = Zeit
report-what = Was
report-number = Nr.
report-cue = Cue
report-more = Detail
report-show-starts = Vorstellungsmodus beginnt
report-show-ends = Vorstellungsmodus endet
report-standby = Auf Standby gesetzt
report-next = Nächster auf Standby
report-previous = Voriger auf Standby
report-stop-cue = Stopp eines Cues
report-press = Schaltfläche des Panels
report-leave = Loop verlassen
report-repeat = Einmal wiederholen
report-repeat-off = Wiederholung zurückgenommen
report-next-in = Zum nächsten Cue der Gruppe
report-pause-cue = Angehalten
report-resume-cue = Fortgesetzt
report-starts = Startet
report-fades = Blendet
report-stops = Stoppt
report-ends = Endet
report-shows = Auf der Leinwand
report-sends = Nachricht ausgelöst
report-dark = Die Leinwand ist schwarz
report-not-seen = Auf der Leinwand nicht zu sehen
report-not-sent = Nachricht nicht gesendet
report-projection-back = Die Projektion ist wieder da
report-enters = Startet am Ende des Durchlaufs
report-enters-now = Vor dem Ende des Durchlaufs gestartet
report-broken = Kann nicht erklingen
report-loading = Lädt noch: startet, sobald er bereit ist
report-at-time = Durch seine Uhrzeit gestartet
report-missed = Zu seiner Uhrzeit nicht gestartet
report-just-fired = GO ignoriert: Die Uhr hatte ihn gerade gestartet
report-cancel-time = Seine Uhrzeit wurde für heute abgebrochen
report-restore-time = Seine Uhrzeit wurde zurückgeholt
report-no-target = Tat nichts: sein Ziel erklingt nicht
report-too-many = Startete nicht: es erklingen zu viele
report-lost = Gerät verloren
report-back = Gerät wieder da
report-file = Seine Datei versagte
refused = Die Auswahl kann nicht verwendet werden
shows-title = Shows
shows-bring = Eine Show holen…
shows-bring-more = Den Ordner wählen, den „Mit ihren Medien speichern“ auf einem anderen Computer erstellt hat. Er wird ganz hierher kopiert.
shows-open = Öffnen
shows-open-show = { $show } öffnen
shows-open-now = jetzt geöffnet
shows-delete = Löschen
shows-delete-show = { $show } löschen
shows-delete-sure = Die Show und ihre Audiodateien werden für immer gelöscht.
sound-taken = Eine andere Anwendung hat den Ton des Geräts übernommen
sound-taken-more = Die Show geht weiter, aber beide können zu hören sein
may-sleep = Der Computer kann von selbst in den Ruhezustand gehen
may-sleep-more = Das System erlaubt der Anwendung nicht, das zu verhindern. Den Ruhezustand in den Systemeinstellungen ausschalten.

listen-stop = Stopp
listen-more = Im Kopfhörer anhören
listen-stop-long = Anhören im Kopfhörer beenden
listen-on = im Kopfhörer
listen-title = Eigener Kopfhörer
listen-text = Um einen Cue zu hören, ohne dass das Publikum ihn hört. Ein Gerät oder Kanäle eines Geräts wählen, die kein Ausgang der Show nutzt. Sie gelten für jede Show auf diesem Computer.
listen-no-device = Keiner
listen-none = Den Kopfhörer unter Ausgänge wählen, um einen Cue anzuhören
listen-shared = Die Show nutzt die Kanäle des Kopfhörers: unter Ausgänge andere wählen
listen-lost = Der Kopfhörer ist nicht angeschlossen

settings-control = Steuerung von außen
control-midi = Auf MIDI-Controller hören: Pedale, Pads, Keyboards
control-inputs = Hört auf { $names }
control-no-input = Kein MIDI-Eingang ist angeschlossen
control-nothing = Nichts
control-press = Am Controller drücken…
control-move = Von unten nach oben bewegen…
control-forget = Steuerung von { $name } vergessen
control-panel = Panel { $place } { $name }
control-level = Pegel von { $place } { $name }
control-mute = Stummschaltung von { $place } { $name }
trigger-note = Note { $number }, Kanal { $channel }
trigger-controller = Controller { $number }, Kanal { $channel }
trigger-program = Programm { $number }, Kanal { $channel }
control-osc = Auf OSC anderer Programme hören
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1 und /fauste/standby mit der Nummer eines Cues.
control-port = UDP-Port
control-network = Auch von anderen Geräten im Netzwerk
control-network-more = Jeder in diesem Netzwerk kann die Show auslösen. Ein Netzwerk nutzen, das nur Sie kontrollieren.
settings-destinations = Nachrichten an andere Geräte
settings-destinations-more = Wohin die Nachrichten-Cues von diesem Computer gehen: Licht, Mischpult, ein anderes Programm. Die Show enthält nur ihre Namen.
destination-add-osc = OSC-Ziel hinzufügen
destination-add-midi = MIDI-Ziel hinzufügen
destination-named = Ziel { $n }
destination-name = Name des Ziels
destination-host = IP-Adresse
destination-bad-host = Das ist keine IP-Adresse wie 192.168.1.20
destination-port = MIDI-Ausgang
destination-remove = Entfernen
destination-remove-named = Ziel { $name } entfernen
input-lost = Der Controller { $name } ist getrennt
input-lost-more = Seine Tasten tun nichts. Tastatur und Maus funktionieren weiter.
input-back = Der Controller { $name } ist wieder verbunden
osc-refused = OSC kann nicht empfangen werden:
not-seen = { $cue } ist auf der Leinwand nicht zu sehen
not-sent = { $cue } wird nicht an { $to } gesendet
not-sent-late = sie konnte nicht rechtzeitig hinaus, und zu spät würde sie schaden
destination-lost = Das Ziel { $name } ist getrennt
destination-lost-more = Seine Nachrichten werden nicht gesendet. Der Ton läuft weiter.
destination-back = Das Ziel { $name } ist wieder verbunden
projection-lost = Die Leinwand der Projektion ist nicht da
projection-lost-more = Kabel prüfen. Das Bild kommt mit ihr von selbst zurück. Der Ton läuft weiter.
projection-fallen = Die Projektion fällt immer wieder aus
projection-fallen-more = Sie wird nicht mehr gestartet. Der Ton läuft weiter. Für einen neuen Versuch in den Einstellungen ändern, wo projiziert wird.

menu-remote = Einen anderen Computer steuern…
settings-remote = Steuerung von einem anderen Gerät
remote-on = Ein Telefon oder anderer Computer darf diese Show steuern
remote-on-more = Auf dem anderen Gerät im Menü: „Einen anderen Computer steuern“. Beide müssen im selben Netzwerk sein.
remote-address = Adresse
remote-others = Auch unter { $addresses }
remote-code = Code
remote-renew = Neuer Code
remote-port = TCP-Port
remote-no-network = Dieser Computer ist in keinem Netzwerk
remote-nobody = Kein Gerät ist verbunden
remote-devices = Verbunden: { $names }
remote-refused = Andere Geräte haben keinen Zugang:
remote-title = Einen anderen Computer steuern
remote-how = Auf dem anderen Computer die Einstellungen öffnen und „Steuerung von einem anderen Gerät“ einschalten. Hier eingeben, was dort steht.
remote-connect = Verbinden
remote-sounds = Hier erklingt etwas. Zuerst stoppen.
remote-waits = Wird gesucht…
remote-bad-address = Das ist keine Adresse.
remote-no-answer = Dort antwortet niemand. Die Adresse, das gemeinsame Netzwerk und die Firewall des Computers prüfen.
remote-bad-code = Der Code stimmt nicht.
remote-full = Er hat schon so viele Geräte, wie er annimmt.
remote-version = Er hat Version { $version }. Beide brauchen dieselbe.
remote-controls = Steuert { $name }
remote-play-here = Hier abspielen
remote-lost = Keine Verbindung mit dem anderen Computer
remote-lost-more = Seine Show geht weiter. Was jetzt gedrückt wird, geschieht nicht, auch nicht später.
device-entered = { $name } steuert diese Show
device-left = { $name } steuert diese Show nicht mehr
too-late = Der Befehl kam zu spät und wurde nicht ausgeführt
too-late-more = Das Netzwerk ist langsam. Vor dem nächsten Drücken auf die Liste schauen.

## Trim silences and match levels
menu-trim = Stille bei allen kürzen
menu-match = Pegel aller angleichen
scene-sound = Ihre Klänge
trim-cue = Stille kürzen
trim-cue-more = Start und Ende rücken dorthin, wo die Datei erklingt
trim-done = { $n ->
    [0] Es gab keine Stille zu kürzen
    [one] Ein Cue wurde gekürzt. „Rückgängig“ nimmt es zurück
   *[other] { $n } Cues wurden gekürzt. „Rückgängig“ nimmt es zurück
}
match-cue = Pegel angleichen
match-cue-more = Der Pegel wird so gesetzt, dass er so laut ist wie die anderen
match-going = Lautheit wird gemessen: { $done } von { $total }
match-stop = Stopp
match-done = { $n ->
    [0] Die Pegel stimmten schon
    [one] Der Pegel eines Cues hat sich geändert. „Rückgängig“ nimmt es zurück
   *[other] Die Pegel von { $n } Cues haben sich geändert. „Rückgängig“ nimmt es zurück
}
propose-left = { $n ->
    [one] Einer konnte nicht gemessen werden
   *[other] { $n } konnten nicht gemessen werden
}
set-loudness = Angeglichener Pegel, unter Vollaussteuerung (LUFS)
set-peak = Abstand der Spitzen zur Vollaussteuerung
set-match-new = Pegel hinzugefügter Audios angleichen
set-silence = Als Stille gilt, was so weit unter Vollaussteuerung liegt
set-margin = Stille, die auf jeder Seite bleibt
settings-analysis = Kürzen und angleichen

## The end of a cue, the meters and the tone
voice-ending = endet gleich
meter-highest = Höchste Spitze von { $output }: { $level } dB. Zum Löschen drücken
meter-over = { $output } war über Vollaussteuerung: { $level } dB. Zum Löschen drücken
output-level = Pegel auf diesem Computer
mixer-text = Diese Pegel gehören zu diesem Computer und liegen über denen jedes Cues. Sie sind nicht in der Show.
mixer-level = Pegel von { $output }
mixer-mute = Stumm
mixer-mute-output = { $output } stummschalten
tone-try = Testen
tone-try-output = { $output } mit einem Ton testen
tone-stop = Ton stoppen
tone-stop-output = Ton von { $output } stoppen
tone-more = In diesem Ausgang erklingt ein Ton, erst links, dann rechts. Nur in der Probe
settings-levels = Pegel und Ausgänge
settings-projection = Projektion
set-projection = Bilder und Videos erscheinen auf
place-none = Keine Leinwand
place-window = Ein Fenster, zum Proben
place-this = hier ist dieses Fenster
place-gone = nicht verbunden
set-seen-height = Größte Höhe eines Videos, in Zeilen
projection-no-video = Für Videos FFmpeg auf diesem Computer installieren. Bilder brauchen es nicht.
settings-fades = Blenden
settings-times = Wartezeit davor und was danach kommt
settings-others = Was er mit den anderen macht
settings-colour = Farbe
settings-paste = Einfügen
set-end-warning = Warnen vor dem Ende eines Cues (0: nie)
set-peak-hold = Pegelanzeige hält die Spitze für
set-tone-level = Testton eines Ausgangs, unter Vollaussteuerung
set-tone-length = Wie lange er auf jeder Seite erklingt

## The pages of the panel
page-named = Seite { $n }
page-new = Neue Seite
page-of = Seite des Panels: { $page }
page-sounding = Seite des Panels: { $page }, erklingt
page-rename = Seite umbenennen
page-remove = Seite mit ihren Tasten löschen
key-page-next = Nächste Seite des Panels
key-page-previous = Vorherige Seite des Panels
page-name = Name der Seite
field-page = Seite
panel-border = Breite des Panels
