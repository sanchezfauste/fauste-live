# Fragment dźwięku

W szczegółach cue audio **Konfiguruj…** otwiera jego okno z przebiegiem. Przeciągnij znaczniki
albo wpisz czasy. Kółko albo dwa palce na ekranie dotykowym przybliżają przebieg, a **Pokaż w całości** przywraca całość.

![Okno cue audio: pętla na przebiegu i linia jego poziomu](../../images/guide/cue-window.png)

## Początek, koniec i przejścia {#start-end-and-fades}

- **Początek** i **Koniec** wybierają, co słychać z pliku. Plik nigdy się nie zmienia.
- **Narastanie** liczy się od początku, a **Wyciszanie** kończy się na końcu.

Jeśli cue już brzmi, zmiany słychać przy następnym uruchomieniu.

## Poziom wewnątrz dźwięku {#the-level-inside-a-sound}

Dzięki punktom na przebiegu fali poziom podąża za sceną bez dodatkowych cue: muzyka cichnie,
gdy mówią, i potem wraca.

- **Kliknij dwukrotnie** przebieg fali albo naciśnij **Dodaj punkt** i przeciągnij go. Góra to
  0 dB, a dół to cisza.
- Poniżej każdy punkt ma swój moment i swój poziom w liczbach, a krzyżyk go usuwa.
- Między dwoma punktami poziom biegnie po linii prostej. Przed pierwszym i za ostatnim zostaje
  taki jak one: jeden punkt ścisza cały dźwięk.

Tylko obniża poziom cue, więc to, co [wyrównano](#match-levels), pozostaje bezpieczne. Punkty
należą do pliku: w pętli każde powtórzenie ma je znowu.

## Pętle {#loops}

**Dodaj pętlę** powtarza to, co leży między początkiem a końcem pętli, bez przerwy, podaną
liczbę powtórzeń albo **aż do wyjścia z niej**.

Cue może mieć kilka pętli, jedną po drugiej: zwrotkę, aż wejdzie aktor, a potem refren, aż
usiądzie. Pierwsza pętla zajmuje cały fragment, więc skróć ją, zanim dodasz następną. Słychać
je po kolei i żadna nie nachodzi na inną. Cue gra ich do 16.

Aby z niej wyjść, naciśnij **Opuść pętlę** przy cue na dole, w tym, co brzmi, albo przygotuj
cue **Wyjście z pętli**, który uruchomi GO. Bieżące powtórzenie dobiega końca, a dźwięk idzie
dalej tym, co jest po pętli, aż do następnej, jeśli jest jeszcze jakaś. Każde polecenie
opuszcza jedną pętlę: tę, która brzmi, albo następną. Tak muzyka czeka na aktora i mimo to
kończy się tak, jak ją skomponowano. Aby tym samym GO wprowadzić następny cue, użyj
[powtarzania aż do GO](cues.md#music-that-waits).

Cue, który powtarza cały swój fragment, nie wycisza się na końcu każdego powtórzenia, żeby łączyć się ze swoim początkiem.

## Przycinanie ciszy {#trim-silences}

**Przytnij ciszę** przesuwa początek i koniec tam, gdzie plik brzmi. Jest w szczegółach cue audio i przy jego fragmencie, w szczegółach sceny dla
wszystkich jej cue, oraz w menu spektaklu dla wszystkich. Tylko skraca fragment i nigdy nie przecina pętli. **Cofnij** przywraca poprzedni
stan, także dla wszystkich naraz.

## Wyrównywanie poziomów {#match-levels}

**Wyrównaj poziom**, w tych samych miejscach, nadaje każdemu cue poziom, przy którym jest tak głośny jak inne, tak jak głośność się słyszy, a nie jak
mierzą się jego szczyty. Liczy się fragment, który cue odtwarza. Żaden szczyt nie przekracza pełnej skali, więc cue o wysokich szczytach może
zostać cichszy. Dźwięk krótszy niż 0,4 sekundy albo cisza zostają bez zmian.

Dźwięki, które **dodajesz**, są wyrównywane same, w trybie Próba, chwilę po dodaniu. Poziom, który
już wybrano, nie jest zmieniany, podobnie jak cue otwieranego spektaklu. Aby dodawać je z 0 dB,
wyłącz to w **Ustawienia**.

To punkt wyjścia: grzmot i szept nie powinny być równie głośne. Wyrównaj je, a potem na słuch ścisz te, które mają być w tle. Jak głośno, i co
liczy się jako cisza, jest w **Ustawienia**.

![Ustawienia przycinania i wyrównywania](../../images/guide/matching.png)

## Suwaki {#the-faders}

Przeciągnij gałkę z dowolnego miejsca suwaka: porusza się z tobą od miejsca, w którym była, a samo
naciśnięcie nic nie zmienia. Zatrzymuje się na końcach i na 0 dB. **Ctrl** lub **Shift** daje
dziesięć razy większą dokładność, dwa kliknięcia gałki przywracają 0 dB, a liczbę obok można
wpisać.

## Pliki z więcej niż dwoma kanałami {#files-with-more-than-two-channels}

Nagranie może mieć każdy instrument we własnym kanale. W oknie cue, w **Poziom i wyjścia**,
zaznacz **Wybierz kanały pliku** i wskaż, które idą na **Lewy**, a które na **Prawy**. Aby słyszeć
jeden pośrodku, zaznacz go po obu stronach. Kilka po jednej stronie się sumuje, więc ścisz cue,
jeśli to za dużo.

Bez wyboru plik jest sprowadzany do stereo. Aby wysłać każdy kanał do osobnego wyjścia, dodaj plik raz dla każdego, wybierz w każdym cue jego kanał i
wyjście, i uruchom je razem grupą.

## Ściszanie pozostałych {#lowering-the-others}

Dla głosu na tle muzyki otwórz okno cue, który **mówi**, i zaznacz **Ścisz pozostałe, gdy brzmi**,
w **Co robi z innymi**. Podaj, o ile, jak długo się ściszają i jak długo wracają.

Działa na wszystko, co brzmi i co w tym czasie się zacznie, i kończy się, gdy cue się skończy lub zostanie zatrzymany. Dwa cue, które ściszają, nie
ściszają siebie nawzajem, a przy kilku naraz liczy się najgłębsze. Przejścia muzyki trwają pod spodem.

## Słuchanie podczas przygotowań {#listening-while-you-prepare}

W trybie **Próba** kliknięcie na przebiegu albo na postępie cue, który brzmi, przenosi go w to miejsce.
