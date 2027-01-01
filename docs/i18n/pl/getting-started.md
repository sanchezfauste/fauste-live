# Pierwsze kroki

## Instalacja {#installing}

Pliki są na
[stronie wydań](https://github.com/sanchezfauste/fauste-live/releases).

| System | Plik | Jak |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Inny Linux | AppImage | Zezwól na uruchamianie jako program i otwórz. Wymaga FUSE |
| Windows 10 i 11 | `.msi` | Otwórz |
| macOS 11 lub nowszy | `.dmg` | Przeciągnij aplikację do *Aplikacji* |
| Android 10 lub nowszy | `.apk`, gdy wydanie go ma | Otwórz na telefonie i zezwól na instalację. Zobacz [Na telefonie lub tablecie](phone.md) |

Na spektakl w Linuksie lepszy jest `.deb` lub `.rpm` niż AppImage: jest mniej części, które mogą zawieść.

Instalatory nie są jeszcze podpisane, więc za pierwszym razem system ostrzega:

- **Windows:** wybierz *Więcej informacji*, a potem *Uruchom mimo to*.
- **macOS:** otwórz *Ustawienia systemowe*, *Prywatność i ochrona*, i wybierz *Otwórz mimo to*.

Program nigdy nie aktualizuje się sam. Nie instaluj nowej wersji w dniu spektaklu.

## Pierwszy spektakl {#a-first-show}

1. Otwórz Fauste Live. Jest pusty spektakl, w trybie **Próba**.
2. Naciśnij **Dodaj**, **Pliki audio…** i wybierz kilka plików. Możesz też upuścić je na listę. Każdy jest jednym cue.
3. Pierwszy cue jest **następny**, na zielono. Naciśnij **GO** albo spację: zabrzmi, a kolejny stanie się następnym.
4. **Wycisz i zatrzymaj wszystko**, czyli Escape, wycisza wszystko i zatrzymuje. Escape dwa razy zatrzymuje od razu.
   Każde cue, które brzmi, ma własne zatrzymanie ze znakiem tego, co zrobi: najpierw wycisza, a
   podczas wyciszania kwadrat je ucina. Pas na przycisku pokazuje, ile wyciszania zostało.
5. W menu z nazwą spektaklu **Zapisz jako…** nada mu miejsce. Od tej chwili zapisuje się sam po każdej zmianie.

Dalej: [Cue i GO](cues.md).
