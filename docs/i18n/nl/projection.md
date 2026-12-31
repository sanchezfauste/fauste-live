# Beelden en video's

Met een projector brengt één GO het geluid en het beeld. Beelden, video's en zwart zijn cues van dezelfde lijst, met dezelfde stand-by, wachttijden,
ketens, groepen en hetzelfde [paneel](panel.md).

## Voordat je begint {#before-you-start}

1. Sluit de projector aan. Gebruik hem in de instellingen van het systeem als **een ander scherm**, niet als kopie van het jouwe.
2. Kies dat scherm in **Instellingen**, **Projectie**. Is er maar één scherm, kies dan **Een venster, om te repeteren**.
3. Voor video's heeft de computer [FFmpeg](https://ffmpeg.org/download.html) nodig, een vrij programma dat ze leest. De instellingen zeggen of het ontbreekt.
   Beelden hebben het niet nodig.

| Systeem | Hoe je FFmpeg installeert |
|---|---|
| Debian, Ubuntu | Het komt mee met de `.deb`. Zo niet, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` in een terminal |
| macOS | `brew install ffmpeg`, met [Homebrew](https://brew.sh) |

Het scherm hoort bij elke computer, en reist niet mee met de show. Er wordt niets geprojecteerd tot je er een kiest. De projectie bedekt het helemaal, zonder
aanwijzer en zonder meldingen.

![De instellingen van de projectie](../../images/guide/projection.png)

## Ze toevoegen {#adding-them}

**Toevoegen**, **Beelden en video's…**, of sleep de bestanden naar de lijst.

| Cue | Wat hij doet |
|---|---|
| **Beeld** | Blijft op het scherm tot iets anders zijn plaats inneemt. PNG, JPEG, WebP, TIFF, BMP, of het eerste beeld van een GIF |
| **Video** | Zijn beeld op het scherm, en zijn geluid via de [uitgangen](outputs.md). MP4, MKV, MOV, WebM en vele andere |
| **Tekst op het scherm** | Woorden op zwart: een titel, een datum, wat een lied zegt |
| **Zwart scherm** | Maakt het scherm zwart |

Een video is een geluid met een beeld: zijn [deel, fades en loops](sound.md), zijn niveau, het pauzeren, **Bij GO** en **De andere verlagen terwijl hij klinkt**
werken hetzelfde, en het beeld volgt. Zonder **Het beeld projecteren** blijft alleen zijn geluid over.

Elk heeft in zijn details:

- **Op het scherm:** helemaal, met zwart eromheen, of het hele scherm bedekkend, met verlies van zijn randen.
- **Fade van het beeld:** hoelang het erover doet om over het vorige heen te komen. Met 0 is het een harde overgang.
- **Aan het einde blijft**, bij een video: zwart, of zijn laatste beeld.

![De details van een beeld](../../images/guide/picture.png)

### Teksten {#texts}

**Toevoegen**, **Tekst op het scherm**. Schrijf **Wat er staat**, op zoveel regels als je wilt,
en kies de hoogte van de letters en waar hij komt: bovenaan, in het midden of onderaan.

- Een tekst komt op zwart in de plaats van wat op het scherm stond: hij gaat niet over een
  beeld of een video heen.
- Past hij niet, dan wordt hij kleiner gemaakt, nooit afgesneden.
- Gebruik voor titels die elkaar opvolgen een cue per titel en GO. Met een **fade** vloeien ze
  in elkaar over.
- Hij wordt geschreven met de letters van de toepassing: Latijn, Grieks en Cyrillisch. Probeer
  andere vóór de show.

Er is één ding tegelijk te zien. Het nieuwe komt pas als het klaar is, en tot dan blijft staan wat er was.

Een voorbeeld: een beeld terwijl het publiek binnenkomt, een video voor het onweer, en zwart.

1. Beeld `Bos.png`.
2. Video `Onweer.mp4`, met een fade van 2 seconden, die aan het einde zwart achterlaat.
3. Audio `Regen.wav`, met niets op het scherm.
4. Beeld `Bos.png`, met een fade van 4 seconden.

## Tijdens de voorstelling {#during-the-show}

Wat er geprojecteerd wordt staat altijd bij wat er klinkt, met de knop **Zwart**. Zwart stopt het
geluid niet.

**Uitfaden en alles stoppen** en **NU STOPPEN** maken het scherm ook zwart. Om alleen de muziek te
beëindigen, stop je haar cue in wat er klinkt.

Als er iets misgaat, gaat het geluid door:

| Wat je ziet | Wat er gebeurt |
|---|---|
| **… is niet te zien op het scherm** | Wat er was blijft staan. GO gaat door zoals altijd |
| **Het scherm van de projectie is er niet** | Het is losgekoppeld. Het beeld komt er vanzelf mee terug, en gaat nooit naar jouw scherm |
| Het beeld is even weg en komt terug | De projectie viel uit en is opnieuw gestart |

Na een storing van het hele programma keert een beeld terug op het scherm. Een video niet: druk op GO.

## Zodat het goed gaat {#so-that-it-goes-well}

- Repeteer met de echte projector en zijn kabel.
- Gebruik video's die niet groter zijn dan de projector: 1080 lijnen zijn genoeg voor bijna alle. **Grootste hoogte van een video** in de instellingen verkleint de
  grotere, maar ze moeten nog steeds gelezen worden.
- Zet in de instellingen van het systeem de meldingen en de schermbeveiliging uit.
- De toetsen van de show werken ook in de projectie, als het toetsenbord daar terechtkomt.

Op een telefoon of tablet wordt niets geprojecteerd: een video klinkt alleen.
