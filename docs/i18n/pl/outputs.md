# Wyjścia

Spektakl ma jedno lub więcej **wyjść** z nazwą: *Główne*, *Efekty*, *Scena*. Nowy spektakl ma jedno, stereo. **Wyjścia**, na pasku, dodaje je i
przypisuje.

- W szczegółach każdego cue wybierasz, ile z niego trafia do każdego wyjścia.
- W **Wyjścia** wybierasz, którym urządzeniem i kanałami wychodzi każde wyjście **na tym komputerze**.

Dzięki temu spektakl nie zależy od karty dźwiękowej. W innym teatrze tylko przypisujesz wyjścia od nowa, a cue zostają bez zmian. Aby użyć stołu mikserskiego z
muzyką i efektami na różnych kanałach, utwórz dwa wyjścia i przypisz je do kanałów 1–2 i 3–4 karty.

Nieprzypisane wyjście brzmi na urządzeniu systemu, więc spektakl otwiera się wszędzie i nic nie ginie.

![Wyjścia spektaklu](../../images/guide/outputs.png)

## Cue w kilku wyjściach {#a-cue-in-several-outputs}

W szczegółach cue audio wybierz jego wyjścia. Każde ma:

- swój **poziom**, gdy spektakl ma więcej niż jedno;
- swój **balans**, jeśli ma dwie strony: w jedną stronę druga cichnie. Dwa kliknięcia
  przywracają środek.

![Poziom i wyjścia cue](../../images/guide/cue-outputs.png)

## Przenoszenie dźwięku {#moving-a-sound}

Cue **Przejście** może też zmieniać **wyjścia** brzmiącego cue, każde z własnym poziomem i
balansem: samochód, który przejeżdża przez scenę, albo muzyka, która przechodzi z sali do radia
w scenografii.

1. Dodaj **Przejście** dla dźwięku i wybierz czas trwania.
2. W **Wyjścia, które się zmieniają** wybierz te, które się zmieniają. Aby przenieść dźwięk z
   jednego miejsca w drugie, ustaw pierwsze na -∞, a drugie na 0 dB.
3. Odznacz **Zmień poziom cue**, jeśli zmieniają się tylko wyjścia, i **Zatrzymaj na końcu**,
   jeśli gra dalej.

![Szczegóły przejścia](../../images/guide/fade.png)

To, czego nie wybierzesz, zostaje bez zmian. Z **Stała moc** dźwięk jest po drodze tak samo
silny jak na obu końcach.

## Poziom wyjścia i jego wypróbowanie {#the-level-of-an-output-and-trying-it}

Każde wyjście ma **poziom na tym komputerze**, ponad poziomem każdego cue. Ścisz cały spektakl albo tylko efekty, nie dotykając cue: nie ma go w spektaklu, więc
inny teatr ma własny. Można go też zmieniać w trakcie spektaklu, gdy brzmi.

To ten sam poziom, co w mikserze.

**Wypróbuj** odtwarza sygnał w tym wyjściu, najpierw z lewej, potem z prawej: tak wiesz, że każdy głośnik jest tam, gdzie powinien. Działa podczas próby, a
kończy go każde z zatrzymań. Jego poziom i długość są w **Ustawienia**.

## Mikser {#the-mixer}

**Mikser**, na pasku, otwiera pasek kanału dla każdego wyjścia, jeden obok drugiego jak na stole
mikserskim:

- jego **suwak**, ze skalą w decybelach. Przeciągnij go, naciśnij dwa razy, aby wrócić do 0 dB,
  albo wpisz liczbę pod nim;
- jego **miernik**, a nad nim najwyższy dotychczasowy szczyt. Naciśnij tę liczbę, aby zacząć od
  nowa;
- **Wycisz**, które ucisza wyjście i zachowuje jego poziom. Dopóki jest wyciszone, mówi o tym dół
  okna, a także **Sprawdź**.

![Mikser z dwoma wyjściami](../../images/guide/mixer.png)

To okno, które można przesuwać, a GO i klawisze nadal działają. Można go używać w trybie Spektakl.
Poziomy i wyciszenia należą do tego komputera, pozostają po zamknięciu i nie są częścią spektaklu.

Suwaki i wyciszenia można też [przesuwać z kontrolera MIDI lub przez OSC](control.md#the-mixer).

## Mierniki {#the-meters}

Na dole okna każde wyjście ma swój poziom w decybelach poniżej pełnej skali, nad podziałką, która
ma tym więcej liczb, im więcej jest miejsca. Biały znacznik trzyma ostatni szczyt, a liczba to
najwyższy dotychczasowy. Jeśli zrobi się czerwona, suma cue przekroczyła pełną skalę i dźwięk
został obcięty: ścisz to wyjście albo cue brzmiące razem, i naciśnij liczbę, aby zacząć od nowa.

## Odsłuch w słuchawkach {#listening-in-your-headphones}

Aby usłyszeć cue przed publicznością, wybierz **Twoje słuchawki** na końcu **Wyjścia**: inne urządzenie albo kanały karty, których nie używa żadne wyjście, na
przykład 3–4. Potem naciśnij słuchawki w szczegółach cue albo pod jego przebiegiem, gdzie kliknięcie przenosi słuchawki w inne miejsce. Działa w obu trybach i niczego w
spektaklu nie przesuwa.

Aplikacja nigdy nie wysyła go tam, gdzie brzmi wyjście, ani do innego urządzenia, gdy słuchawki zostaną odłączone. **ZATRZYMAJ TERAZ** ucisza także je; **Wycisz i zatrzymaj wszystko** nie.

Ta sama karta może pojawić się na liście dwa razy, raz przez system, a raz bezpośrednio, i aplikacja nie może wiedzieć, że to ta sama. Wypróbuj to, zanim wejdzie
publiczność.

## Kilka urządzeń {#several-devices}

Wyjścia mogą być na różnych urządzeniach naraz. Każde urządzenie ma własny zegar, więc dwa długie dźwięki mogą się rozjechać. To, co ma być razem, powinno używać jednego
urządzenia.

## Które urządzenie wybrać {#which-device-to-choose}

System dźwięku komputera dodaje opóźnienie do swoich współdzielonych urządzeń, a Bluetooth dodaje znacznie większe. **Wyjścia** mówi, ile każde dodaje do GO, na
bursztynowo, jeśli dużo. Aby GO odpowiadało od razu, użyj karty dźwiękowej na kablu i, jeśli lista ją oferuje, jej bezpośredniej lub wyłącznej pozycji.
