# Obrazy i wideo

Z projektorem jedno GO daje dźwięk i obraz. Obrazy, wideo i czerń to cue z tej samej listy, z tym samym następnym cue, tymi samymi czekaniami, łańcuchami, grupami
i [panelem](panel.md).

## Zanim zaczniesz {#before-you-start}

1. Podłącz projektor. W ustawieniach systemu używaj go jako **innego ekranu**, a nie kopii swojego.
2. W **Ustawienia**, **Projekcja**, wybierz ten ekran. Jeśli jest tylko jeden, wybierz **Okno, na próbę**.
3. Do wideo komputer potrzebuje [FFmpeg](https://ffmpeg.org/download.html), wolnego programu, który je czyta. Ustawienia mówią, czy go brakuje. Obrazy go nie
   potrzebują.

| System | Jak zainstalować FFmpeg |
|---|---|
| Debian, Ubuntu | Instaluje się razem z `.deb`. Jeśli nie, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` w terminalu |
| macOS | `brew install ffmpeg`, przez [Homebrew](https://brew.sh) |

Ekran należy do danego komputera i nie podróżuje ze spektaklem. Nic nie jest wyświetlane, dopóki go nie wybierzesz. Projekcja zakrywa go w całości, bez kursora i bez
powiadomień.

![Ustawienia projekcji](../../images/guide/projection.png)

## Dodawanie {#adding-them}

**Dodaj**, **Obrazy i wideo…**, albo upuść pliki na listę.

| Cue | Co robi |
|---|---|
| **Obraz** | Zostaje na ekranie, dopóki coś innego nie zajmie jego miejsca. PNG, JPEG, WebP, TIFF, BMP albo pierwszy obraz pliku GIF |
| **Wideo** | Jego obraz na ekranie, a dźwięk przez [wyjścia](outputs.md). MP4, MKV, MOV, WebM i wiele innych |
| **Tekst na ekranie** | Słowa na czarnym tle: tytuł, data, to, co mówi piosenka |
| **Czarny ekran** | Zostawia czarny ekran |

Wideo to dźwięk z obrazem: jego [fragment, przejścia i pętle](sound.md), poziom, pauza, **Przy GO** i **Ścisz pozostałe, gdy brzmi** działają tak samo, a obraz
podąża za nimi. Bez **Wyświetlaj jego obraz** zostaje tylko dźwięk.

Każdy ma w szczegółach:

- **Na ekranie:** cały, z czernią wokół, albo zakrywający ekran i tracący brzegi.
- **Przenikanie obrazu:** jak długo wchodzi na to, co było. Przy 0 to cięcie.
- **Na końcu zostaje**, w wideo: czerń albo jego ostatni obraz.

![Szczegóły obrazu](../../images/guide/picture.png)

### Teksty {#texts}

**Dodaj**, **Tekst na ekranie**. Wpisz **Treść**, w tylu wierszach, ile chcesz, i wybierz
wysokość liter oraz miejsce: u góry, na środku albo na dole.

- Tekst zajmuje na czarnym tle miejsce tego, co było na ekranie: nie nakłada się na obraz ani
  wideo.
- Jeśli się nie mieści, jest zmniejszany, nigdy ucinany.
- Dla tytułów, które następują po sobie, użyj osobnego cue dla każdego i GO. Z **przejściem**
  przenikają się.
- Jest pisany literami aplikacji: łacińskimi, greckimi i cyrylicą. Inne wypróbuj przed
  spektaklem.

Naraz widać tylko jedną rzecz. Nowa nie wchodzi, dopóki nie jest gotowa, a do tego czasu zostaje to, co było.

Przykład: obraz, gdy wchodzi publiczność, wideo na burzę i czerń.

1. Obraz `Las.png`.
2. Wideo `Burza.mp4`, z przenikaniem 2 sekundy, które na końcu zostawia czerń.
3. Audio `Deszcz.wav`, bez niczego na ekranie.
4. Obraz `Las.png`, z przenikaniem 4 sekundy.

## Podczas spektaklu {#during-the-show}

To, co jest wyświetlane, zawsze widać razem z tym, co brzmi, z przyciskiem **Czerń**. Czerń nie
zatrzymuje dźwięku.

**Wycisz i zatrzymaj wszystko** oraz **ZATRZYMAJ TERAZ** też zostawiają czarny ekran. Aby
zakończyć tylko muzykę, zatrzymaj jej cue w tym, co brzmi.

Jeśli coś zawiedzie, dźwięk trwa:

| Co widzisz | Co się dzieje |
|---|---|
| **… nie jest widoczny na ekranie** | Zostaje to, co było. GO działa jak zawsze |
| **Nie ma ekranu projekcji** | Odłączono go. Obraz wróci sam razem z nim i nigdy nie przejdzie na twój ekran |
| Obraz znika na chwilę i wraca | Projekcja zawiodła i uruchomiła się ponownie |

Po awarii całego programu obraz wraca na ekran. Wideo nie: naciśnij GO.

## Żeby poszło dobrze {#so-that-it-goes-well}

- Zrób próbę z prawdziwym projektorem i jego kablem.
- Używaj wideo nie większych niż projektor: 1080 linii wystarcza prawie wszystkim. **Największa wysokość wideo** w ustawieniach zmniejsza te większe, ale i tak trzeba
  je odczytać.
- W ustawieniach systemu wyłącz powiadomienia i wygaszacz ekranu.
- Klawisze spektaklu działają też w projekcji, jeśli klawiatura tam trafi.

Na telefonie lub tablecie nic nie jest wyświetlane: wideo tylko brzmi.
