# Cue i GO

## GO i następny cue {#go-and-standby}

GO uruchamia **następny** cue i ustawia kolejny na jego miejscu. Strzałki w górę i w dół wybierają inny, a **Ustaw jako następny** w jego
szczegółach robi to samo. Zmiana następnego cue nigdy nie zmienia tego, co brzmi.

GO jest zrobione tak, by nie zaskakiwać:

- Drugie przypadkowe naciśnięcie, w ciągu 0,3 sekundy, jest ignorowane.
- Jeśli cue nie może zabrzmieć, GO nic nie robi, a cue zostaje tam, niezależnie od liczby naciśnięć. Powiadomienie mówi dlaczego. Aby iść dalej,
  przejdź strzałką w dół.
- Jeśli cue jeszcze się ładuje, zabrzmi, gdy tylko będzie gotowy.

## Rodzaje cue {#the-kinds-of-cue}

Naciśnij **Dodaj**:

| Cue | Co robi |
|---|---|
| **Pliki audio…** | Odtwarza plik. Kilka może brzmieć naraz |
| **Przejście** | Podgłaśnia lub ścisza inny cue do poziomu, w danym czasie. Może go na końcu zatrzymać |
| **Stop** | Zatrzymuje jeden cue albo wszystko |
| **Wyjście z pętli** | Pozwala cue opuścić [pętlę](sound.md#loops) na końcu powtórzenia |
| **Czekanie** | Trwa jakiś czas i nic nie robi |
| **Grupa** | Uruchamia kilka cue naraz |

Zaznacz cue, aby zobaczyć jego szczegóły: numer, nazwę, notatki, kolor, poziom i ile z niego trafia do każdego [wyjścia](outputs.md). Notatki
następnego cue widać obok GO: zapisz tam, kiedy nacisnąć.

## Cue uruchamiające cue {#cues-that-fire-cues}

W **Przed i po** każdy cue ma:

- **Czekanie przed:** czas od GO do jego początku.
- **Po nim:** nic; **Kontynuuj**, które uruchamia następny cue, licząc od początku tego; albo **Podążaj**, licząc od jego końca.

Znak łączy wiersze łańcucha. GO ustawia jako następny pierwszy cue, którego nikt inny nie uruchomi. To, co ma nadejść, widać na dole, w
**CZEKA**, z pozostałym czasem i przyciskiem do anulowania. Jeśli zatrzymasz cue, to, co po nim następowało, nie zostanie uruchomione.

Cue z łańcucha, który nie może zabrzmieć, zostaje pominięty, z powiadomieniem, a łańcuch trwa dalej.

**Grupa** uruchamia swoje cue naraz, każdy z własnym czekaniem. GO nie uruchamia ich ponownie, idąc w dół listy.

## Sceny {#scenes}

**Scena** to tytuł, który zawiera cue pod nim i inne sceny: akt 1, scena 1.2. Trójkąt ją zwija. GO nie widzi scen: idzie od cue do cue.

Nowy cue dostaje następny numer swojej sceny. Istniejące numery nigdy nie zmieniają się same, bo mogą być w twoim scenariuszu. Zmienia je
dopiero polecenie **Przenumeruj**.

## Cofanie {#undo}

Ctrl+Z (⌘Z w macOS) cofa, a Ctrl+Shift+Z ponawia. Dotyczą tylko edycji: nigdy GO, zatrzymania ani tego, co brzmi. Cue, który brzmi, nie można
usunąć.
