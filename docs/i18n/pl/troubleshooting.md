# Rozwiązywanie problemów

Po awarii nic nie gra samo. To nigdy nie jest droga powrotu: jest nią GO.
Jedynym wyjątkiem jest cue z [godziną](cues.md#at-a-time-of-the-day), jeśli wcześniej włączono tryb Spektakl.

| Co widzisz | Co się dzieje | Co robić |
|---|---|---|
| **Brak urządzenia** | Spektakl trwa bez dźwięku na nim. GO działa jak zawsze | Podłącz je ponownie. Dźwięk wróci tam, gdzie powinien być. Albo naciśnij w powiadomieniu **Wyślij do innego wyjścia** |
| **Okno samo się zamyka** | Dźwięk trwa. Za chwilę otwiera się inne okno | Nic |
| **Okno nie odpowiada** | Dźwięk trwa | Otwórz Fauste Live ponownie: nowe okno zajmie jego miejsce |
| **Silnik dźwięku zakończył pracę** | To, co brzmiało, cichnie. Uruchamia się nowy, ze spektaklem takim, jaki był, i tym samym następnym cue | Naciśnij GO albo podczas próby przenieś cue w jego miejsce |
| **Cue nie może zabrzmieć** | GO nic z nim nie robi | Przejdź dalej strzałką w dół, aby go pominąć, albo znajdź jego plik z powiadomienia |
| **GO nic nie robi, a to, co brzmi, jest wstrzymane** | GO uruchamia następny cue. Nie wznawia tego, co wstrzymane | Naciśnij **Wznów** |
| **Cue nie został uruchomiony o swojej godzinie** | Nie był gotowy, wszystko było wstrzymane albo zegar ją przeskoczył | Naciśnij na nim GO, jeśli jest jeszcze potrzebny |
| **Nie ma ekranu projekcji** | Dźwięk trwa. Obraz nigdy nie przechodzi na inny ekran | Sprawdź kabel. Obraz wróci sam |
| **Projekcja ciągle zawodzi** | Nie jest już uruchamiana. Dźwięk trwa | Wybierz ponownie jej ekran w **Ustawienia** i sprawdź sterownik karty graficznej |
| **… nie jest widoczny na ekranie** | Zostaje to, co było | Sprawdź, czy plik otwiera się w innym programie. W przypadku wideo poszukaj [FFmpeg](projection.md#before-you-start) w **Ustawienia** |
| **Komunikat nie jest wysyłany** do swojego celu | Dźwięk i lista działają dalej. Drugie urządzenie nie usłyszało tego komunikatu | Zrób to ręcznie na tamtym urządzeniu. Sprawdź jego kabel i jego cel w **Ustawienia** |
| **Spektakl nie jest zapisywany** | Spektakl trwa, a kopia jest trzymana w innym folderze | Zrób miejsce lub podłącz dysk. Próbuje ponownie sam |

## Brak dźwięku {#no-sound}

1. Czy coś jest w **BRZMI** i czy jego miernik się rusza? Jeśli nie, sprawdź poziom cue.
2. Czy rusza się miernik wyjścia? Jeśli pokazuje **wyciszone**, otwórz **Mikser** i naciśnij
   **Wycisz**. Jeśli nie, cue nie trafia do tego wyjścia albo jego suwak jest na dole.
3. Jeśli się rusza, sprawdź urządzenie i kanały w **Wyjścia**, a potem głośność systemu, kabel i stół.

## Trzaski lub przerwy {#clicks-or-gaps}

Zamknij inne programy, a w **Ustawienia** zwiększ **bufor** do 512 lub 1024. Zadziała przy następnym otwarciu programu. GO odpowiada trochę później.

Jeśli powiadomienie mówi, że system nie daje dźwiękowi pierwszeństwa, w Linuksie twój użytkownik potrzebuje zgody na czas rzeczywisty: na większości pulpitów wystarczy zainstalować `rtkit`.

## Powiadomienie autora {#telling-the-author}

Otwórz [zgłoszenie](https://github.com/sanchezfauste/fauste-live/issues) z opisem tego, co było robione, co się stało, i plikami z folderu `logs`
([gdzie jest](data-and-backups.md#the-folders-of-the-application)). Zawierają nazwy twoich cue i plików: obejrzyj je, zanim je wyślesz. Nic nigdy nie jest wysyłane samo.
