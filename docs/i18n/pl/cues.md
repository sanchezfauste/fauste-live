# Cue i GO

## GO i następny cue {#go-and-standby}

GO uruchamia **następny** cue i ustawia kolejny na jego miejscu. Strzałki w górę i w dół wybierają inny, a **Ustaw jako następny** w jego
szczegółach robi to samo. Zmiana następnego cue nigdy nie zmienia tego, co brzmi.
Lista za nim podąża, więc zawsze widać, co będzie dalej.

GO jest zrobione tak, by nie zaskakiwać:

- Drugie przypadkowe naciśnięcie, w ciągu 0,3 sekundy, jest ignorowane.
- Jeśli cue nie może zabrzmieć, GO nic nie robi, a cue zostaje tam, niezależnie od liczby naciśnięć. Powiadomienie mówi dlaczego. Aby iść dalej,
  przejdź strzałką w dół.
- Jeśli cue jeszcze się ładuje, zabrzmi, gdy tylko będzie gotowy.

## Co mówi wiersz {#what-a-row-says}

Obok nazwy każdego cue są jego notatki, o ile się mieszczą, albo tylko znak kartki, gdy nie ma
miejsca. Dalej są znaki tego, co robi: jego oczekiwanie, jego [pętle](sound.md#loops) z liczbą
powtórzeń (∞ do opuszczenia) i to, co następuje po nim.

![Lista: czerwony cue brzmi, a zielony jest następny](../../images/guide/list.png)

## Rodzaje cue {#the-kinds-of-cue}

Naciśnij **Dodaj**:

| Cue | Co robi |
|---|---|
| **Pliki audio…** | Odtwarza plik. Kilka może brzmieć naraz |
| **Obrazy i wideo…**, **Tekst na ekranie**, **Czarny ekran** | To, co pokazuje [projektor](projection.md) |
| **Przejście** | Podgłaśnia lub ścisza inny cue do poziomu albo przenosi go [z jednego wyjścia na inne](outputs.md#moving-a-sound), w danym czasie. Może go na końcu zatrzymać |
| **Stop** | Zatrzymuje jeden cue albo wszystko |
| **Wyjście z pętli** | Pozwala cue opuścić [pętlę](sound.md#loops) na końcu powtórzenia |
| **Czekanie** | Trwa jakiś czas i nic nie robi |
| **Grupa** | Uruchamia kilka cue, naraz albo jeden po drugim |
| **Komunikat do innego urządzenia** | Mówi [światłom lub innemu programowi](messages.md), co mają zrobić |
| **Przejdź do** | Ustawia jako następny inny cue z listy |

Nowe przejście, zatrzymanie lub wyjście z pętli działa na zaznaczony cue i trafia zaraz za niego
albo za jego grupę. **Działa na**, w jego szczegółach, to zmienia; można też wybrać grupę, a wtedy
obejmuje wszystkie jej cue. Gdy żaden cue nie jest zaznaczony, zatrzymanie ucisza wszystko. W
wierszu naciśnięcie nazwy po prawej prowadzi do tego cue.

Menu cue, pod prawym przyciskiem, dodaje te cue zaraz pod nim.

![Menu cue](../../images/guide/cue-menu.png)

**Czekanie** opóźnia cue, który jest po nim: GO, pięć sekund i wchodzi następny. Aby opóźnić jeden
cue, prostsze jest jego własne **Czekanie przed**.

Zaznacz cue, aby zobaczyć jego szczegóły: numer, nazwę, notatki, kolor, poziom i ile z niego trafia do każdego [wyjścia](outputs.md). Notatki
następnego cue widać obok GO: zapisz tam, kiedy nacisnąć.

![Szczegóły cue](../../images/guide/details.png)

**Konfiguruj…** otwiera okno cue audio: jego [przebieg](sound.md), poziom i wyjścia, obraz, jeśli
to wideo, i to, co robi z innymi. Przesuń je lub powiększ: nigdy nie zasłania GO ani tego, co
brzmi, a klawisze nadal działają. Zaznacz inny cue, a okno pokaże właśnie jego.

## Cue uruchamiające cue {#cues-that-fire-cues}

W **Przed i po** każdy cue ma:

- **Czekanie przed:** czas od GO do jego początku.
- **Po nim:** nic; **Kontynuuj**, które uruchamia następny cue, licząc od początku tego; **Podążaj**, licząc od jego końca; albo,
  w cue audio, **Przy GO**, które [powtarza go aż do GO](#music-that-waits).

Lista ma kolumnę dla każdego czasu: **Przed**, **Czas** i **Po**. Ten, który biegnie, stopniowo
się wypełnia, z upływającym czasem w środku. Strzałka w kolumnie **Po** mówi, czy następny cue
wchodzi licząc od początku tego (↓), czy od jego końca (⤓).

GO ustawia jako następny pierwszy cue, którego nikt inny nie uruchomi. To, co ma nadejść, widać
razem z tym, co brzmi, z pozostałym czasem i przyciskiem do anulowania. Jeśli zatrzymasz cue, to,
co po nim następowało, nie zostanie uruchomione.

![Co brzmi: obraz na ekranie, muzyka i cue, który zacznie się sam](../../images/guide/sounding.png)

Cue z łańcucha, który nie może zabrzmieć, zostaje pominięty, z powiadomieniem, a łańcuch trwa dalej.

## Grupy {#groups}

**Grupa** uruchamia kilka cue jednym GO. Jej cue to wiersze pod nią, połączone linią po lewej, i
GO nie uruchamia ich ponownie, idąc w dół listy.

Aby ją utworzyć, [zaznacz kilka cue](#scenes) i naciśnij **Zgrupuj**. Potem:

- Przeciągnij cue między cue grupy, a będzie w środku; wyciągnij go na zewnątrz, a już go tam nie
  będzie. **Wyjmij z grupy** robi to samo.
- Gdy grupa jest zaznaczona, to, co dodajesz, trafia do niej.
- Strzałka w jej wierszu zwija ją, aby zobaczyć długą listę jednym spojrzeniem. Zwinięta mówi, ile
  cue zawiera i czy któryś z nich brzmi.
- **Rozgrupuj** zostawia cue na liście. **Usuń grupę z jej cue** już nie.

W jej szczegółach wybierz, jak GO je uruchamia. Wiersz grupy ma znak każdego sposobu:

- **Wszystkie naraz:** każdy z własnym czekaniem. Dla grzmotu z deszczem.
- **Jeden po drugim:** każdy cue wchodzi, gdy kończy się poprzedni. Dla muzyki przed otwarciem
  drzwi. Między dwoma dźwiękami może być **przenikanie**, a grupa może się powtarzać podaną liczbę
  razy albo do zatrzymania. W tym, co brzmi, grupa ma własny wiersz, z przyciskiem przejścia do
  jej następnego cue i drugim do zatrzymania.

![Szczegóły grupy](../../images/guide/group.png)

W spektaklu utworzonym w wersji 0.2.0 lub wcześniejszej cue grupy mogą być w innej części listy.
Szczegóły grupy o tym mówią, a **Przenieś jego cue do środka** umieszcza je pod nią.

**Dodaj cue do grupy**, w jej szczegółach, przyjmuje też przyciski panelu, które tam pozostają.

## Muzyka, która czeka {#music-that-waits}

Z **Przy GO** w **Po nim** cue krąży w swojej ostatniej [pętli](sound.md#loops), albo w całym
swoim fragmencie, jeśli jej nie ma, dopóki nie naciśniesz GO. Wtedy:

1. Kończy się bieżące powtórzenie, razem z tym, co jest po pętli. Jeśli zostały inne pętle,
   każdą słychać raz.
2. Wchodzi następny cue, dokładnie od kolejnej próbki, jeśli to dźwięk bez czekania.

Tymczasem GO mówi, że wprowadzi następny cue teraz, a przy następnym cue widać, ile zostało. Jeśli scena nie może czekać, naciśnij GO jeszcze raz: następny
wejdzie od razu, a muzyka się wyciszy. W obu przypadkach zostanie uruchomiony tylko raz. Zmiana następnego cue anuluje jego wejście, ale nie koniec
pętli.

## Jedna muzyka zamiast drugiej {#one-music-in-place-of-another}

**Zatrzymaj inne, gdy się zaczyna**, w oknie cue audio, wycisza resztę listy, gdy ten wchodzi.
Panel pozostaje nietknięty, chyba że go zaznaczysz.

## Wstrzymywanie {#pausing}

**Wstrzymaj wszystko** albo klawisz P zostawia wszystko tam, gdzie jest, także to, co czeka na początek. Ten sam przycisk wznawia. Każdy cue, który brzmi, ma
w swoim wierszu własną pauzę. Dopóki coś jest wstrzymane, mówi o tym powiadomienie, a GO nadal uruchamia następny cue. Nic nie wznawia się samo.

Jeśli scena trwa dłużej niż muzyka, naciśnij **jeszcze raz** (strzałki z cyfrą 1) w tym, co brzmi:
po dojściu do końca zaczyna się od nowa, bez przerwy, a przycisk sam wraca do poprzedniego stanu.
Naciśnij go ponownie przed końcem, jeśli nie jest już potrzebny.

## Nie dziś {#not-tonight}

Naciśnij **Wyłącz** w szczegółach cue, a zostanie na swoim miejscu, przygaszony, ale GO go ominie. Jeśli był w łańcuchu, czasy pozostałych się nie zmieniają.
**Sprawdź** wymienia wyłączone cue, żeby o żadnym nie zapomnieć.

## Skoki {#jumps}

Gdy następnym miałby być cue **Przejdź do**, staje się nim jego cel. Nie potrzeba GO. Tak część listy zaczyna się od nowa. Strzałka w dół przechodzi nad nim, nie
podążając za nim, żeby iść dalej ze spektaklem.

## O danej godzinie {#at-a-time-of-the-day}

Zegar komputera może uruchomić cue: zaznacz **Uruchom o danej godzinie** w jego szczegółach. Dzieje się to raz dziennie i tylko w trybie **Spektakl**.

- To, co nadchodzi, zawsze widać razem z tym, co brzmi, z pozostałym czasem i przyciskiem do
  anulowania na ten dzień.
- Jeśli to następny cue, wybierany jest kolejny. GO w ciągu dwóch sekund potem jest ignorowane, bo właśnie miało być naciśnięte.
- Cue, który GO już tego dnia uruchomiło, nie jest uruchamiany ponownie.
- **Nigdy nie jest uruchamiany z opóźnieniem.** Jeśli jego plik nie był gotowy, wszystko było wstrzymane albo komputer spał, mówi o tym powiadomienie i decyzja
  należy do ciebie.
- Jeśli otworzysz spektakl, który już jest w trybie Spektakl, powiadomienie zapyta, zanim godziny zaczną działać.

## Sceny {#scenes}

**Scena** to tytuł, który zawiera cue pod nim i inne sceny: akt 1, scena 1.2. Trójkąt ją zwija. GO nie widzi scen: idzie od cue do cue.

Nowy cue dostaje następny numer swojej sceny. Istniejące numery nigdy nie zmieniają się same, bo mogą być w twoim scenariuszu. Zmienia je
dopiero polecenie **Przenumeruj**.

## Mniej kroków {#fewer-steps}

- **Kilka cue naraz:** Ctrl+kliknięcie (⌘ w macOS) dodaje cue do zaznaczenia, Shift+kliknięcie
  wszystkie aż do niego, a Ctrl+A zaznacza wszystkie widoczne. Potem można je razem przenieść,
  zduplikować, wyłączyć, pokolorować lub usunąć, przyciąć i wyrównać ich dźwięki albo wkleić
  ustawienia do wszystkich. Każde działanie cofa się jednym krokiem. Jeśli któreś z nich gra,
  żadne nie zostanie usunięte. W kopii dźwięku z jego przejściem nowe przejście działa na nowy
  dźwięk. **Zaznacz kilka** w menu wiersza robi to bez klawiatury.
- **Duplikuj** albo Ctrl+D umieszcza kopię za zaznaczonym cue. Kopia nie ma godziny.
- **Kopiuj jego ustawienia** zapamiętuje ustawienia cue. W szczegółach innego cue, albo sceny dla wszystkich jej cue, wybierz, które wkleić, na przykład poziom lub
  przejścia.
- **Szukaj** albo Ctrl+F przegląda numery, nazwy, notatki i pliki, na liście i w panelu. Nigdy nie zmienia następnego cue.

## Cofanie {#undo}

Ctrl+Z (⌘Z w macOS) cofa, a Ctrl+Shift+Z ponawia. Dotyczą tylko edycji: nigdy GO, zatrzymania ani tego, co brzmi. Cue, który brzmi, nie można
usunąć.
