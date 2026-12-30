# Fauste Live, polski. Translated from en-US with AI.

show-unnamed = Spektakl bez nazwy
scene-unnamed = Nowa scena

## The bar
menu-show = Spektakl: { $name }
menu-new = Nowy spektakl
menu-open = Otwórz…
menu-save-as = Zapisz jako…
menu-undo = Cofnij
menu-redo = Ponów
menu-renumber = Przenumeruj cały spektakl
menu-find = Szukaj…
find-hint = Numer, nazwa, notatki lub plik
find-count = Znaleziono: { $n }
find-next = Następny wynik
find-previous = Poprzedni wynik
find-close = Zamknij wyszukiwanie
menu-fold = Zwiń wszystkie sceny i grupy
menu-unfold = Rozwiń wszystkie sceny i grupy
menu-about = O programie Fauste Live
menu-close = Zamknij
bar-menu = Menu
row-edit = Edytuj
row-leave = Opuść zaznaczenie
bar-add = Dodaj
bar-outputs = Wyjścia
bar-mixer = Mikser
bar-panel = Panel
bar-settings = Ustawienia
saved-at = Zapisano { $time }
saved-failed = Nie zapisano
page-back = Powrót do listy
mode-rehearsal = Próba
mode-show = Spektakl
mode-rehearsal-name = Tryb próby
mode-show-name = Tryb spektaklu
mode-rehearsal-hint = Każdy cue można odtworzyć z jego wiersza i przesunąć kliknięciem na jego postępie
mode-show-hint = Tylko GO i panel uruchamiają dźwięk

## The controls
standby = NASTĘPNY
standby-enters = WCHODZI ZA { $time }
standby-broken = NASTĘPNY, NIE MOŻE ZABRZMIEĆ
standby-empty = Dodaj pierwszy plik audio
standby-end = Koniec listy
go-too-soon = Zignorowano: za wcześnie
go-loading = Ładowanie…
go-ends-pass = Na końcu tego przebiegu
go-enters-now = Wprowadź teraz
fade-stop = Wycisz i zatrzymaj wszystko
panic = ZATRZYMAJ TERAZ
panic-key = { $key } dwa razy
pause-all = Wstrzymaj wszystko
resume-all = Wznów
key-space = Spacja
key-escape = Escape

## The list
column-number = Nr
column-cue = CUE
column-kind = RODZAJ
column-before = PRZED
column-time = CZAS
column-after = PO
column-target = WYJŚCIE
list-empty-touch = Dodaj pliki audio przyciskiem +
list-empty = Dodaj pliki audio przyciskiem albo upuść je tutaj
kind-audio = audio
kind-fade = przejście
kind-stop = stop
kind-leave = wyjście z pętli
kind-wait = czekanie
kind-group = grupa
kind-go-to = przejdź
kind-video = wideo
kind-picture = obraz
kind-black = czerń
kind-text = tekst
kind-message = komunikat
kind-scene = scena
time-cut = cięcie
target-all = wszystko
target-missing = brak cue
target-no-output = brak wyjścia
row-standby = następny
row-sounding = brzmi
row-shown = na ekranie
row-paused = wstrzymany
row-folded = zwinięta
row-broken = nie może zabrzmieć
row-off = wyłączony
row-clears = zatrzymuje inne
row-until-left = do opuszczenia
row-loops = { $n ->
    [one] pętla
    [few] { $n } pętle
   *[many] { $n } pętli
}
row-at-go = powtarza się do GO
row-at = o { $time }
row-waits = czeka { $time }
row-play = Odtwórz { $cue }
row-stop = Zatrzymaj { $cue } ze szczegółów
row-loading = Ładowanie { $cue }, nie odtwarzaj
row-in-group = w grupie { $group }
scene-cues = { $n ->
    [one] { $n } cue
    [few] { $n } cue
    [many] { $n } cue
   *[other] { $n } cue
}

## Adding
add-audio = Pliki audio…
add-seen = Obrazy i wideo…
add-fade = Przejście
add-stop = Stop
add-leave = Wyjście z pętli
add-wait = Czekanie
add-fade-below = Dodaj poniżej jego wyciszenie
add-stop-below = Dodaj poniżej jego zatrzymanie
add-leave-below = Dodaj poniżej wyjście z jego pętli
add-wait-below = Dodaj poniżej oczekiwanie
add-group = Grupa
add-go-to = Przejdź do
add-black = Czarny ekran
add-text = Tekst na ekranie
add-message = Komunikat do innego urządzenia
wait-named = Czekanie
group-named = Grupa
go-to-named = Przejdź do { $cue }
leave-named = { $cue }: opuść pętlę
add-scene = Scena
add-scene-inside = Scena wewnątrz tej
fade-named = Wyciszenie { $cue }
stop-named = Cisza
black-named = Czerń
text-named = Tekst
message-named = Komunikat

## The details
editor-cue = Cue
editor-scene = Scena
editor-close = Zamknij szczegóły
field-number = Numer
field-name = Nazwa
field-notes = Notatki
field-colour = Kolor
field-off = Wyłączony
field-off-more = Zachowuje swoje miejsce i nic go nie uruchamia. W łańcuchu jego czasy nadal się liczą.
field-file = Plik
field-picture = Wyświetlaj jego obraz
field-fit = Na ekranie
fit-whole = W całości, z czernią dookoła
fit-fill = Wypełnia ekran i traci brzegi
field-text = Treść
text-size = Wysokość liter, w % ekranu
text-place = Gdzie na ekranie
place-top = U góry
place-middle = Na środku
place-bottom = Na dole
text-note = Na czarnym tle, w miejsce tego, co było na ekranie. Jeśli się nie mieści, jest zmniejszany.
field-seen-fade = Przenikanie obrazu
field-message = Co jest wysyłane
message-osc = OSC
message-note-on = MIDI: włączenie nuty
message-note-off = MIDI: wyłączenie nuty
message-controller = MIDI: zmiana kontrolera
message-program = MIDI: zmiana programu
message-bytes = MIDI: szesnastkowo
field-address = Adres OSC
field-arguments = Argumenty
field-arguments-more = Oddzielone spacjami: 1 to liczba całkowita, 0.5 dziesiętna, a "Scena 1" to tekst.
field-bytes = Cały komunikat, na przykład F0 7F 01 02 01 01 31 F7
field-channel = Kanał
field-note = Nuta
field-velocity = Siła uderzenia
field-controller = Kontroler
field-value = Wartość
field-program = Program
field-destination = Cel
destination-none = Brak
destinations-open = Cele…
message-now = Wyślij teraz
message-now-more = Na próbę. Lista zostaje tam, gdzie jest
fault-malformed = komunikat jest źle zapisany
fault-unknown = ten komputer nie ma dla niego celu o tej nazwie
fault-unreachable = jego wyjście MIDI nie jest podłączone albo adres jest nieprawidłowy
fault-itself = trafia do tej samej aplikacji, która sterowałaby sama sobą
field-at-end = Na końcu zostaje
end-black = Czerń
end-stay = Jego ostatni obraz
field-level = Poziom
field-sends = Wyjścia
send-level = Poziom do { $output }
send-balance = Balans do { $output }
field-channels = Wybierz kanały pliku
channels-ignored = Niektórych z tych kanałów nie ma w pliku. Jeśli nie zostanie żaden, plik jest odtwarzany w całości, w stereo.
field-duck = Ścisz pozostałe, gdy brzmi
duck-level = O ile
duck-down = Czas ściszania
duck-up = Czas powrotu
field-clears = Zatrzymaj inne, gdy się zaczyna
clears-panel = Także te z panelu
field-target = Działa na
field-to-level = Ścisz lub podgłośnij do
fade-level = Zmień poziom cue
fade-sends = Wyjścia, które się zmieniają
fade-nothing = Nic się nie zmienia: wybierz poziom cue albo wyjście.
field-duration = Czas trwania
field-curve = Krzywa
field-stop-target = Zatrzymaj na końcu
field-fade = Czas wyciszania (0 ucina)
file-change = Zmień plik…
part-open = Konfiguruj…
leave-note = Bieżące przejście pętli dobiega końca, a cue gra dalej to, co jest po pętli.
leave-no-loop = Ten cue nie ma pętli do opuszczenia.
field-go-to = Przechodzi do
go-to-note = Następny cue sam tam przechodzi, bez GO, i nic nie gra. Aby pójść dalej, przesuń następny cue strzałkami.
field-chain = Przed i po
field-wait = Czekanie przed
field-then = Po nim
field-after = Czas do następnego
then-nothing = Nic: czeka na GO
then-continue = Kontynuuj: następny, licząc od jego początku
then-follow = Podążaj: następny, licząc od jego końca
then-at-go = Przy GO: powtarza się do GO, a potem wchodzi następny
then-next = Potem uruchamia { $cue }.
then-none = Nie ma po nim cue do uruchomienia.
then-in-group = O tym, co uruchamia się potem, decyduje jego grupa.
at-go-note = Powtarza się jego ostatnia pętla albo całość, jeśli pętli nie ma. GO pozwala dokończyć przebieg i to, co jest dalej, z każdą pozostałą pętlą raz. Drugie GO od razu wprowadza następny.
field-at = Uruchom o danej godzinie
at-hours = Godziny
at-minutes = Minuty
at-seconds = Sekundy
at-note = Raz dziennie, według zegara tego komputera i tylko w trybie Spektakl. Pasek na dole pokazuje następny i tam można go anulować.
field-group = Cue w grupie
group-how = Jak uruchamia je GO
group-at-once = Wszystkie naraz
group-empty = Jest pusta. Dodaj tu cue albo przeciągnij go na liście między cue grupy.
group-make = Zgrupuj
group-undo = Rozgrupuj
group-remove-all = Usuń grupę z jej cue
group-out = Wyjmij z grupy
group-bring = Przenieś jego cue do środka
group-fold = Zwiń grupę
group-unfold = Rozwiń grupę
group-elsewhere = Niektóre z jego cue są gdzie indziej na liście: GO uruchamia je z grupą i ponownie w ich wierszach.
group-add = Dodaj cue do grupy
group-remove = Usuń { $cue } z grupy
group-note = GO uruchamia wszystkie naraz, każdy z własnym czekaniem. GO nie uruchamia ich ponownie, idąc w dół listy.
group-in-order = Jeden po drugim
group-crossfade = Przenikanie
group-forever = Powtarzaj do zatrzymania
group-times = Ile razy
group-earlier = Przesuń { $cue } w górę grupy
group-note-order = GO uruchamia pierwszy, a każdy następny wchodzi, gdy poprzedni się kończy. Przenikanie jest tylko między dwoma cue audio, drugi bez oczekiwania.
file-broken = Nie może zabrzmieć:
curve-linear = Liniowa
curve-equal-power = Stała moc
colour-none = Bez koloru
colour-red = Czerwony
colour-orange = Pomarańczowy
colour-yellow = Żółty
colour-green = Zielony
colour-teal = Turkusowy
colour-blue = Niebieski
colour-violet = Fioletowy
colour-pink = Różowy
colour-grey = Szary
cue-to-standby = Ustaw jako następny
cue-remove = Usuń
cue-duplicate = Duplikuj
cue-turn-off = Wyłącz
cue-turn-on = Włącz
cue-mark = Zaznacz kilka
field-settings = Ustawienia dla innych cue
settings-copy = Kopiuj jego ustawienia
settings-none = Skopiuj ustawienia cue, a tutaj wkleisz je do wszystkich tych cue.
settings-of = Wklej ustawienia z { $cue }:
move-up = Przesuń w górę
move-down = Przesuń w dół
scene-in = Umieść w poprzedniej
scene-out = Wyjmij
scene-renumber = Przenumeruj zawartość
scene-remove = Usuń tylko tytuł
scene-remove-all = Usuń ze wszystkimi cue

## The part of a file
part-title = { $cue }
window-close = Zamknij okno
tab-part = Fragment, wyciszenia i pętle
tab-outputs = Poziom i wyjścia
tab-picture = Obraz
tab-others = Co robi z innymi
part-wave = Przebieg
part-reading = Odczyt przebiegu…
part-start = Początek
part-end = Koniec
part-fade-in = Narastanie
part-fade-out = Wyciszanie
part-to-end = Do końca pliku
loops-title = Pętle
loops-help = Słychać je po kolei i żadna nie nachodzi na inną. Po wyjściu z jednej gra się dalej aż do następnej.
loop-add = Dodaj pętlę
loop-remove = Usuń pętlę { $n }
loop-start = Początek pętli { $n }
loop-end = Koniec pętli { $n }
loop-forever = Aż do wyjścia z niej
loop-times = Powtórzenia pętli { $n }
points-title = Poziom na dźwięku
points-help = Kliknij dwukrotnie przebieg, aby dodać punkt, i przeciągnij go. Poziom tylko opada od poziomu cue. Zmiany usłyszysz przy następnym uruchomieniu.
point-add = Dodaj punkt
point-at = Punkt { $n }
point-level = Poziom punktu { $n }
point-remove = Usuń punkt { $n }
part-fit = Pokaż w całości
part-play = Odtwórz
part-invalid = Niektórych z tych wartości nie da się odtworzyć i są ignorowane: sprawdź, czy początek jest przed końcem, a każda pętla leży między nimi, nie nachodzi na inną i nie jest krótsza niż 0,05 s.
part-help = Przeciągnij znaczniki albo wpisz czasy. Kółko przybliża. To, co już brzmi, nie zmieni się do ponownego uruchomienia. Podczas próby kliknięcie przenosi tam cue, który brzmi.

## The panel
panel-title = Panel
panel-stop = Zatrzymaj panel
panel-toggle = Pokaż lub ukryj panel
panel-close = Zamknij panel
panel-add = Dodaj do panelu
panel-empty = Cue uruchamiane w dowolnej chwili, przyciskiem lub klawiszem. GO nigdy do nich nie dochodzi. Dodaj pierwszy za pomocą +.
panel-fire = Uruchom { $cue }
panel-edit = Szczegóły { $cue }
panel-details = Szczegóły…
panel-earlier = Przesuń wcześniej
panel-later = Przesuń później
field-button = Przycisk
field-key = Klawisz
key-none = Brak
key-remove = Usuń klawisz
field-again = Po naciśnięciu, gdy brzmi
again-restart = Zaczyna od nowa
again-stop = Zatrzymuje się z wyciszeniem
again-over = Kolejny brzmi na nim

## What sounds
sounding-none = NIC NIE BRZMI
sounding-unknown = NIE WIADOMO, CO TAM BRZMI
sounding = BRZMI: { $n }
voice-stop = Zatrzymaj
screen-black = Czerń
screen-black-more = Zostaw czarny ekran
voice-stop-cue = Zatrzymaj { $cue }
voice-cut-cue = Utnij { $cue }
group-next = Następny cue z { $cue }
voice-pause-cue = Wstrzymaj { $cue }
voice-resume-cue = Wznów { $cue }
voice-repeat = Powtórz raz
voice-repeat-off = Nie powtarzaj
voice-repeat-cue = Powtórz { $cue } raz po zakończeniu
voice-repeat-off-cue = { $cue } zostanie powtórzony raz: nie powtarzaj
voice-leave = Opuść pętlę
voice-leave-cue = Opuść pętlę { $cue }
voice-last = Ostatnie powtórzenie
voice-position = Pozycja { $cue }
waiting = CZEKA: { $n }
timer-waits = Zacznie się sam za
timer-loading = Ładowanie, zacznie się, gdy będzie gotowy
timer-cancel = Anuluj
timer-cancel-cue = Anuluj { $cue }
time-cancelled = dziś nie ({ $time })
time-restore = Przywróć
time-cancel-cue = Anuluj na dziś godzinę { $cue }
time-restore-cue = Przywróć godzinę { $cue }
output-lost = brak dźwięku
output-muted = wyciszone

## Notices
no-notices = Brak powiadomień
notices-all = { $n ->
    [one] Zobacz
    [few] Zobacz { $n }
    [many] Zobacz { $n }
   *[other] Zobacz { $n }
}
notices-more = { $n ->
    [one] jeszcze { $n } powiadomienie
    [few] jeszcze { $n } powiadomienia
    [many] jeszcze { $n } powiadomień
   *[other] jeszcze { $n } powiadomienia
}
notice-close = Zamknij powiadomienie
outputs-on = { $outputs } na „{ $device }”
output-unassigned = { $output } (nieprzypisane)
link-starting = Uruchamianie…
link-lost = Silnik dźwięku zakończył pracę, uruchamia się nowy
link-lost-more = To, co brzmiało, ucichło. Spektakl otwiera się tam, gdzie był, i nic nie gra samo.
link-back = Silnik dźwięku zakończył pracę, uruchomiono nowy
link-failed = Silnik dźwięku się nie uruchamia
device-lost = Brak urządzenia „{ $device }”
device-lost-more = Bez dźwięku: { $outputs }. Spektakl trwa, a dźwięk wróci razem z urządzeniem.
device-back = Urządzenie „{ $device }” wróciło
standby-is-broken = Cue { $cue } nie może zabrzmieć
standby-is-broken-more = GO nic nie robi, dopóki jest następny.
cues-broken = { $n ->
    [one] { $n } cue z listy nie może zabrzmieć
    [few] { $n } cue z listy nie mogą zabrzmieć
    [many] { $n } cue z listy nie może zabrzmieć
   *[other] { $n } cue z listy nie może zabrzmieć
}
cue-loading = Cue { $cue } się ładuje
cue-loading-more = Zabrzmi, gdy tylko będzie gotowy.
paused = Wstrzymane: { $cues }
paused-more = Nic nie rusza samo, a GO tego nie wznawia.
pause-key-taken = { $key } należy do przycisku panelu: „Wstrzymaj wszystko” nie ma klawisza
pause-key-taken-more = Wybierz inny klawisz w Ustawieniach.
save-failed = Spektakl nie jest zapisywany w { $path }
save-failed-copy = Kopia jest w { $copy }
end-of-list = Lista się skończyła: nie ma następnego cue
nothing-sounding = Cue { $cue } nic nie zrobił: jego cel nie brzmi
left-out = Cue { $cue } nie da się odtworzyć i został pominięty
at-its-time = Cue { $cue } uruchomił się o swojej godzinie
just-fired = To GO zostało zignorowane: zegar właśnie uruchomił cue { $cue }
time-missed = Cue { $cue } nie uruchomił się o swojej godzinie
time-missed-more = Nie był gotowy, wszystko było wstrzymane albo zegar go przeskoczył. GO nadal może go uruchomić.
times-wait = Godziny tego spektaklu nie są aktywne
times-wait-more = Otwarto go w trybie Spektakl. Dopóki ich nie włączysz, zegar niczego nie uruchamia.
times-accept = Włącz godziny
too-many-voices = Cue { $cue } się nie zaczął: brzmi ich zbyt wiele
cue-sounding = Cue { $cue } brzmi i nie można go tak zmienić
last-output = Spektakl potrzebuje co najmniej jednego wyjścia
no-realtime = System nie daje dźwiękowi pierwszeństwa
no-realtime-more = Dźwięk może się rwać, gdy komputer jest bardzo zajęty.
not-opened = Nie otwarto { $path }
not-opened-newer = Utworzono go w nowszej wersji Fauste Live.
from-backup = Spektakl był uszkodzony, otwarto wcześniejszą wersję
from-backup-more = Sprawdź ostatnie zmiany.
repaired = Niektóre wartości spektaklu były błędne i zostały poprawione
still-sounding = Zatrzymaj dźwięk, aby otworzyć inny spektakl
action-skip = Przejdź do następnego  { $key }
action-find-file = Znajdź plik…
action-retry = Spróbuj ponownie
action-send-elsewhere = Wyślij do innego wyjścia
devices-none = Nie ma innego urządzenia

## Outputs
outputs-title = Spektakl i wyjścia
field-show-name = Nazwa spektaklu
show-no-place = Trzymany w folderze aplikacji. „Zapisz jako…” nada mu miejsce.
outputs-text = Każde wyjście spektaklu wychodzi przez wybrane kanały. Wybór zostaje na tym komputerze: w innym miejscu wystarczy przypisać wyjścia spektaklu.
output-add = Dodaj wyjście
output-named = Wyjście { $n }
output-remove = Usuń
output-delay = Urządzenie dodaje około { $ms } ms do każdego GO
output-delay-much = Karta dźwiękowa na kablu, przez jej bezpośrednią lub wyłączną pozycję, jeśli jest, reaguje szybciej.
field-output-name = Nazwa wyjścia
field-layout = Kanały
layout-mono = Mono
layout-stereo = Stereo
field-device = Urządzenie
device-system = Wyjście systemu
device-default = Nieprzypisane: urządzenie systemu
devices-refresh = Szukaj urządzeń ponownie
devices-drift = Są wyjścia na kilku urządzeniach. Każde ma własny zegar: dwa długie dźwięki mogą się rozjechać. To, co ma być razem, powinno używać jednego urządzenia.
channel = Kanał
channel-left = Lewy
channel-right = Prawy

## Settings
settings-title = Ustawienia
settings-general = Ogólne
settings-meters = Mierniki i ostrzeżenia
set-language = Język
language-system = Język systemu
settings-keys = Klawisze
settings-keys-more = Naciśnij klawisz na liście, aby go zmienić.
key-go = GO
key-stop = Wycisz i zatrzymaj wszystko (dwa razy: zatrzymaj teraz)
key-next = Przejdź o jeden cue dalej
key-previous = Przejdź o jeden cue wstecz
key-pause = Wstrzymaj wszystko albo wznów
key-press = Naciśnij klawisz…
settings-show = GO i czasy
set-go-interval = Ignoruj drugie GO w ciągu
set-stop-fade = Wyciszanie przy zatrzymaniu
set-pause-fade = Wyciszenie przy wstrzymaniu
set-early-fade = Wyciszenie powtarzanego cue, gdy drugie GO wprowadza następny
set-clock-guard = Jak długo GO jest ignorowane, gdy zegar uruchomi następny cue
set-clock-late = Z jakim opóźnieniem zegar może uruchomić cue, który nie był gotowy
set-undo = Kroki, które można cofnąć
settings-files = Pliki
set-preload = Cue trzymane w gotowości
set-panel = Cue panelu trzymane w gotowości
set-memory = Pamięć na nie
set-backups = Zachowywane wcześniejsze wersje spektaklu
settings-sound = Dźwięk
settings-sound-more = Zadziała przy następnym uruchomieniu aplikacji.
set-rate = Częstotliwość próbkowania
set-buffer = Bufor, w próbkach

## About
about-version = Wersja { $version }
about-licence = Wolne oprogramowanie na Powszechnej Licencji Publicznej GNU, w wersji 3 lub nowszej.
about-warranty = Bez żadnej gwarancji; korzystasz z niego na własne ryzyko.
about-ai = Program, jego dokumentacja i tłumaczenia powstają ze znaczną pomocą narzędzi AI.
about-family = RODZINA FAUSTE
about-notices = INFORMACJE PRAWNE
about-libraries = Biblioteki innych autorów

## Closing
closing-title = Coś jeszcze brzmi
closing-text = Zamknięcie zatrzyma dźwięk.
closing-cancel = Anuluj
closing-stop = Zatrzymaj i zamknij

## The check
bar-check = Sprawdź
check-title = Sprawdzenie przed spektaklem
check-good = Wszystko jest gotowe
check-look = { $n ->
    [one] Nic by nie zawiodło, a { $n } rzecz warto obejrzeć
    [few] Nic by nie zawiodło, a { $n } rzeczy warto obejrzeć
    [many] Nic by nie zawiodło, a { $n } rzeczy warto obejrzeć
   *[other] Nic by nie zawiodło, a { $n } rzeczy warto obejrzeć
}
check-fails = { $n ->
    [one] { $n } rzecz zawiodłaby w tym spektaklu
    [few] { $n } rzeczy zawiodłyby w tym spektaklu
    [many] { $n } rzeczy zawiodłoby w tym spektaklu
   *[other] { $n } rzeczy zawiodłoby w tym spektaklu
}
check-fails-more = Spektakl trwa bez nich
check-to-look = DO OBEJRZENIA
check-read = Przeczytaj każdy plik do końca
check-read-help = Znajduje uszkodzenia, których nie widać na początku pliku. Może to potrwać kilka minut
check-read-done = { $n ->
    [one] Przeczytano { $n } plik
    [few] Przeczytano { $n } pliki
    [many] Przeczytano { $n } plików
   *[other] Przeczytano { $n } pliku
}
check-reading = Czytanie: { $done } z { $total }
check-stop = Przerwij czytanie
check-lost = brak jego urządzenia
check-unassigned = nieprzypisane, trafia do urządzenia domyślnego
check-muted = wyciszone w mikserze tego komputera
check-broken = jego pliku brakuje lub nie da się go odczytać
check-damaged = jego plik jest uszkodzony
check-short = jego plik jest ucięty: kończy się na { $secs }, a powinien sięgać { $says }
check-no-target = działa na cue, którego nie ma
check-empty-group = grupa nie ma czego uruchomić
check-blocked = jakiś cue grupy nigdy by nie zabrzmiał: wcześniejszy się nie kończy albo sam jest grupą po kolei
check-no-output = nie ma wyjścia
check-channels = niektórych jego kanałów nie ma w pliku i są ignorowane
check-part = niektóre momenty jego fragmentu nie mieszczą się w pliku i są ignorowane
check-outside = jego plik nie jest w folderze spektaklu
check-circle = prowadzi do samego siebie, więc jest pomijany
check-off = jest wyłączony
check-idle = nic po nim nie następuje, więc niczego nie opóźnia
check-no-screen = Są obrazy lub wideo, a nie ma ekranu, na którym je wyświetlić
check-no-video = Są wideo, a na tym komputerze nie ma programu FFmpeg, który je odczytuje
action-check = Zobacz je
locked = Spektakl jest zablokowany. Przejdź do Próby, aby go edytować

## The show with its media
menu-save-portable = Zapisz z jego mediami…
menu-sheet = Zapisz listę cue…
sheet-page = Strona do druku
sheet-table = Tabela (CSV)
sheet-chain = PRZED I PO
portable-title = Zapisz z jego mediami
portable-progress = Kopia
portable-going = Spektakl i jego media są kopiowane do nowego folderu. Otwarty spektakl się nie zmienia i można dalej pracować
portable-stop = Przerwij kopiowanie
portable-done = Spektakl jest w { $folder }
portable-done-more = Ten folder działa na każdym komputerze. Otwarty jest nadal poprzedni spektakl
portable-missing = { $n ->
    [one] Nie udało się skopiować { $n } pliku:
    [few] Nie udało się skopiować { $n } plików:
    [many] Nie udało się skopiować { $n } plików:
   *[other] Nie udało się skopiować { $n } pliku:
}
portable-stopped = Kopiowanie przerwano i nic z kopii nie zostało
portable-failed = Nie udało się wykonać kopii

## The report of the show
menu-reports = Raporty ze spektakli
report-time = Czas
report-what = Co
report-number = Nr
report-cue = Cue
report-more = Szczegół
report-show-starts = Początek trybu spektaklu
report-show-ends = Koniec trybu spektaklu
report-standby = Ustawiono następny
report-next = Przejście o jeden dalej
report-previous = Przejście o jeden wstecz
report-stop-cue = Zatrzymanie jednego cue
report-press = Przycisk panelu
report-leave = Wyjście z pętli
report-repeat = Powtórzenie raz
report-repeat-off = Powtórzenie cofnięte
report-next-in = Do następnego cue grupy
report-pause-cue = Wstrzymano
report-resume-cue = Wznowiono
report-starts = Zaczyna się
report-fades = Zmienia poziom
report-stops = Zatrzymuje się
report-ends = Kończy się
report-shows = Na ekranie
report-sends = Komunikat uruchomiony
report-dark = Ekran jest czarny
report-not-seen = Niewidoczny na ekranie
report-not-sent = Komunikat niewysłany
report-projection-back = Projekcja wróciła
report-enters = Wejdzie na końcu przebiegu
report-enters-now = Wprowadzony przed końcem przebiegu
report-broken = Nie może zabrzmieć
report-loading = Jeszcze się ładuje: zacznie się, gdy będzie gotowy
report-at-time = Uruchomiony o swojej godzinie
report-missed = Nieuruchomiony o swojej godzinie
report-just-fired = GO zignorowane: zegar właśnie go uruchomił
report-cancel-time = Jego godzinę anulowano na dziś
report-restore-time = Przywrócono jego godzinę
report-no-target = Nic nie zrobił: jego cel nie brzmi
report-too-many = Nie zaczął się: brzmi ich zbyt wiele
report-lost = Utracono urządzenie
report-back = Urządzenie wróciło
report-file = Jego plik zawiódł
refused = Tego wyboru nie można użyć
shows-title = Spektakle
shows-bring = Wczytaj spektakl…
shows-bring-more = Wybierz folder, który „Zapisz z jego mediami” utworzyło na innym komputerze. Zostanie tu skopiowany w całości.
shows-open = Otwórz
shows-open-show = Otwórz { $show }
shows-open-now = teraz otwarty
shows-delete = Usuń
shows-delete-show = Usuń { $show }
shows-delete-sure = Spektakl i jego pliki audio zostaną usunięte na zawsze.
sound-taken = Inna aplikacja przejęła dźwięk urządzenia
sound-taken-more = Spektakl trwa, ale może być słychać obie
may-sleep = Komputer może sam przejść w stan uśpienia
may-sleep-more = System nie pozwala aplikacji temu zapobiec. Wyłącz usypianie w jego ustawieniach.

listen-stop = Zatrzymaj
listen-more = Odsłuchaj w słuchawkach
listen-stop-long = Zakończ odsłuch w słuchawkach
listen-on = w słuchawkach
listen-title = Twoje słuchawki
listen-text = Aby odsłuchać cue bez wiedzy publiczności. Wybierz urządzenie lub jego kanały, których nie używa żadne wyjście spektaklu. Dotyczy to każdego spektaklu na tym komputerze.
listen-no-device = Brak
listen-none = Wybierz słuchawki w Wyjściach, aby odsłuchać cue
listen-shared = Spektakl używa kanałów słuchawek: wybierz inne w Wyjściach
listen-lost = Słuchawki nie są podłączone

settings-control = Sterowanie z zewnątrz
control-midi = Słuchaj kontrolerów MIDI: pedałów, padów, klawiatur
control-inputs = Słucha: { $names }
control-no-input = Nie podłączono żadnego wejścia MIDI
control-nothing = Nic
control-press = Naciśnij na kontrolerze…
control-move = Przesuń z dołu do góry…
control-forget = Zapomnij sterowanie { $name }
control-panel = Panel { $place } { $name }
control-level = Poziom: { $place } { $name }
control-mute = Wyciszenie: { $place } { $name }
trigger-note = Nuta { $number }, kanał { $channel }
trigger-controller = Kontroler { $number }, kanał { $channel }
trigger-program = Program { $number }, kanał { $channel }
control-osc = Słuchaj OSC z innych programów
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1 oraz /fauste/standby z numerem cue.
control-port = Port UDP
control-network = Także z innych urządzeń w sieci
control-network-more = Każdy w tej sieci może uruchamiać spektakl. Użyj takiej, którą kontrolujesz tylko Ty.
settings-destinations = Komunikaty do innych urządzeń
settings-destinations-more = Dokąd trafiają cue z komunikatami z tego komputera: światła, mikser, inny program. Spektakl zawiera tylko ich nazwy.
destination-add-osc = Dodaj cel OSC
destination-add-midi = Dodaj cel MIDI
destination-named = Cel { $n }
destination-name = Nazwa celu
destination-host = Adres IP
destination-bad-host = To nie jest adres IP, taki jak 192.168.1.20
destination-port = Wyjście MIDI
destination-remove = Usuń
destination-remove-named = Usuń cel { $name }
input-lost = Kontroler { $name } jest odłączony
input-lost-more = Jego przyciski nic nie robią. Klawisze i mysz nadal działają.
input-back = Kontroler { $name } jest znów podłączony
osc-refused = Nie można odbierać OSC:
not-seen = { $cue } nie jest widoczny na ekranie
not-sent = { $cue } nie zostaje wysłany do { $to }
not-sent-late = nie zdążył wyjść na czas, a spóźniony by zaszkodził
destination-lost = Cel { $name } jest odłączony
destination-lost-more = Jego komunikaty nie są wysyłane. Dźwięk gra dalej.
destination-back = Cel { $name } jest znów podłączony
projection-lost = Nie ma ekranu projekcji
projection-lost-more = Sprawdź kabel. Obraz wróci sam razem z nim. Dźwięk gra dalej.
projection-fallen = Projekcja ciągle zawodzi
projection-fallen-more = Nie jest już uruchamiana. Dźwięk gra dalej. Aby spróbować ponownie, zmień w ustawieniach miejsce projekcji.

menu-remote = Steruj innym komputerem…
settings-remote = Sterowanie z innego urządzenia
remote-on = Pozwól telefonowi lub innemu komputerowi sterować tym spektaklem
remote-on-more = Na drugim urządzeniu, w menu: „Steruj innym komputerem”. Oba muszą być w tej samej sieci.
remote-address = Adres
remote-others = Także pod { $addresses }
remote-code = Kod
remote-renew = Nowy kod
remote-port = Port TCP
remote-no-network = Ten komputer nie jest w żadnej sieci
remote-nobody = Żadne urządzenie nie jest połączone
remote-devices = Połączone: { $names }
remote-refused = Inne urządzenia nie mogą wejść:
remote-title = Steruj innym komputerem
remote-how = Na drugim komputerze otwórz Ustawienia i włącz „Sterowanie z innego urządzenia”. Wpisz tutaj to, co pokazuje.
remote-connect = Połącz
remote-sounds = Coś tu brzmi. Najpierw to zatrzymaj.
remote-waits = Szukanie…
remote-bad-address = To nie jest adres.
remote-no-answer = Nikt tam nie odpowiada. Sprawdź adres, czy oba są w tej samej sieci, oraz zaporę komputera.
remote-bad-code = To nie ten kod.
remote-full = Ma już tyle urządzeń, ile przyjmuje.
remote-version = Ma wersję { $version }. Oba potrzebują tej samej.
remote-controls = Sterowanie: { $name }
remote-play-here = Odtwarzaj tutaj
remote-lost = Brak połączenia z drugim komputerem
remote-lost-more = Jego spektakl trwa. To, co teraz naciśniesz, nie zostanie wykonane, nawet później.
device-entered = { $name } steruje tym spektaklem
device-left = { $name } już nie steruje tym spektaklem
too-late = Polecenie dotarło za późno i nie zostało wykonane
too-late-more = Sieć jest wolna. Spójrz na listę, zanim znów naciśniesz.

## Trim silences and match levels
menu-trim = Przytnij ciszę we wszystkich
menu-match = Wyrównaj poziomy wszystkich
scene-sound = Jej dźwięki
trim-cue = Przytnij ciszę
trim-cue-more = Początek i koniec trafiają tam, gdzie plik brzmi
trim-done = { $n ->
    [0] Nie było ciszy do przycięcia
    [one] Przycięto jeden cue. „Cofnij” przywraca poprzedni stan
    [few] Przycięto { $n } cue. „Cofnij” przywraca poprzedni stan
    [many] Przycięto { $n } cue. „Cofnij” przywraca poprzedni stan
   *[other] Przycięto { $n } cue. „Cofnij” przywraca poprzedni stan
}
match-cue = Wyrównaj poziom
match-cue-more = Poziom trafia tam, gdzie brzmi tak głośno jak inne
match-going = Pomiar głośności: { $done } z { $total }
match-stop = Zatrzymaj
match-done = { $n ->
    [0] Poziomy były już dobre
    [one] Zmieniono poziom jednego cue. „Cofnij” przywraca poprzedni stan
    [few] Zmieniono poziomy { $n } cue. „Cofnij” przywraca poprzedni stan
    [many] Zmieniono poziomy { $n } cue. „Cofnij” przywraca poprzedni stan
   *[other] Zmieniono poziomy { $n } cue. „Cofnij” przywraca poprzedni stan
}
propose-left = { $n ->
    [one] Jednego nie dało się zmierzyć
    [few] { $n } nie dało się zmierzyć
    [many] { $n } nie dało się zmierzyć
   *[other] { $n } nie dało się zmierzyć
}
set-loudness = Wyrównany poziom, poniżej pełnej skali (LUFS)
set-peak = Odstęp szczytów od pełnej skali
set-match-new = Wyrównuj poziom dodawanych plików audio
set-silence = Ciszą jest to, co leży tak daleko od pełnej skali
set-margin = Cisza zostawiana z każdej strony
settings-analysis = Przycinanie i wyrównywanie

## The end of a cue, the meters and the tone
voice-ending = zaraz się skończy
meter-highest = Najwyższy szczyt { $output }: { $level } dB. Naciśnij, aby wyczyścić
meter-over = { $output } przekroczyło pełną skalę: { $level } dB. Naciśnij, aby wyczyścić
output-level = Poziom na tym komputerze
mixer-text = Te poziomy należą do tego komputera i działają ponad poziomami każdego cue. Nie ma ich w spektaklu.
mixer-level = Poziom: { $output }
mixer-mute = Wycisz
mixer-mute-output = Wycisz { $output }
tone-try = Wypróbuj
tone-try-output = Wypróbuj { $output } sygnałem
tone-stop = Zatrzymaj sygnał
tone-stop-output = Zatrzymaj sygnał { $output }
tone-more = W tym wyjściu brzmi sygnał, najpierw z lewej, potem z prawej. Tylko podczas próby
settings-levels = Poziom i wyjścia
settings-projection = Projekcja
set-projection = Obrazy i wideo są widoczne na
place-none = Żaden ekran
place-window = Okno, na próbę
place-this = tu jest to okno
place-gone = niepodłączony
set-seen-height = Największa wysokość wideo, w liniach
projection-no-video = Aby oglądać wideo, zainstaluj FFmpeg na tym komputerze. Obrazy go nie potrzebują.
settings-fades = Wyciszenia
settings-times = Oczekiwanie przed i to, co następuje
settings-others = Co robi z innymi
settings-colour = Kolor
settings-paste = Wklej
set-end-warning = Ostrzegaj przed końcem cue (0: nigdy)
set-peak-hold = Miernik trzyma szczyt przez
set-tone-level = Sygnał próbny wyjścia, poniżej pełnej skali
set-tone-length = Jak długo brzmi z każdej strony

## The pages of the panel
page-named = Strona { $n }
page-new = Nowa strona
page-of = Strona panelu: { $page }
page-sounding = Strona panelu: { $page }, brzmi
page-rename = Zmień nazwę strony
page-remove = Usuń stronę i jej przyciski
key-page-next = Następna strona panelu
key-page-previous = Poprzednia strona panelu
page-name = Nazwa strony
field-page = Strona
panel-border = Szerokość panelu
