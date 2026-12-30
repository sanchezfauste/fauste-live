# Dane i kopie zapasowe

## Spektakl {#the-show}

Spektakl to jeden plik `.fshow` (`.fauste-live` do wersji 0.2.0: te nadal się otwierają i są
zapisywane tam, gdzie są). W systemie Windows, a w Linuksie z pakietem `.deb` lub `.rpm`,
dwukrotne kliknięcie go otwiera aplikację z tym spektaklem. Otwiera się w trybie Próba i gdy nic
nie brzmi, więc nigdy nie zatrzymuje przedstawienia. Nie zawiera dźwięku: wie, gdzie jest każdy
plik. Pliki w folderze spektaklu lub wewnątrz niego zostają odnalezione, gdy przeniesie się cały
folder. [Zapisz z jego mediami…](show.md#to-another-computer) zbiera je wszystkie.

Zapisuje się sam sekundę po każdej zmianie. Dziesięć wcześniejszych wersji leży obok, od `.bak1` (najnowsza) do `.bak10`. Jeśli plik jest uszkodzony, otwiera się najnowsza dobra, a powiadomienie o tym mówi.

Nowy spektakl jest trzymany w folderze aplikacji, dopóki **Zapisz jako…** nie nada mu miejsca.

## Foldery aplikacji {#the-folders-of-the-application}

| System | Dane spektakli, raporty i dzienniki | Ustawienia |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | ten sam |

Ze zmienną środowiskową `FAUSTE_LIVE_HOME` wszystko jest w folderze, który ona wskazuje.

Folder `analysis`, z przebiegami, można usunąć w każdej chwili: zostaną zrobione od nowa. Przy starcie aplikacji nigdy nie zajmuje więcej niż 512 MB.

## Obrazy i wideo {#pictures-and-videos}

Zobacz, [co można wyświetlać](projection.md#adding-them). **Zapisz z jego mediami…** kopiuje także je.

## Pliki audio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD i inne. Plik z więcej niż dwoma kanałami jest sprowadzany do stereo albo
[wybierasz jego kanały](sound.md#files-with-more-than-two-channels).

Na spektakl WAV lub FLAC o częstotliwości twojej karty dźwiękowej (zwykle 48 000 Hz) to najmniej pracy dla komputera.

Jeśli zmienisz plik innym programem, aplikacja weźmie nowy kilka sekund po tym, jak przestanie się zmieniać. W trybie Spektakl gotowe cue zachowują to, co miały, aż wrócisz do Próby, aby nic nie wstrzymało GO.
