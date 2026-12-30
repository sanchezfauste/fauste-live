# Immagini e video

Con un proiettore, un solo GO porta il suono e l'immagine. Immagini, video e nero sono cue della stessa
lista, con lo stesso standby, le stesse attese, catene, gruppi e [pannello](panel.md).

## Prima di iniziare {#before-you-start}

1. Collega il proiettore. Nelle impostazioni del sistema, usalo come **un altro schermo**, non come copia del
   tuo.
2. In **Impostazioni**, **Proiezione**, scegli quello schermo. Se ce n'è uno solo, scegli **Una finestra, per
   provare**.
3. Per i video, al computer serve [FFmpeg](https://ffmpeg.org/download.html), un programma libero che li legge.
   Le impostazioni dicono se manca. Le immagini non ne hanno bisogno.

| Sistema | Come installare FFmpeg |
|---|---|
| Debian, Ubuntu | Arriva con il `.deb`. Altrimenti, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` in un terminale |
| macOS | `brew install ffmpeg`, con [Homebrew](https://brew.sh) |

Lo schermo è di ogni computer, e non viaggia con lo spettacolo. Non si proietta nulla finché non ne scegli uno.
La proiezione lo copre tutto, senza puntatore e senza avvisi.

![Le impostazioni della proiezione](../../images/guide/projection.png)

## Aggiungerli {#adding-them}

**Aggiungi**, **Immagini e video…**, o trascina i file sulla lista.

| Cue | Che cosa fa |
|---|---|
| **Immagine** | Resta sullo schermo finché qualcos'altro prende il suo posto. PNG, JPEG, WebP, TIFF, BMP, o la prima immagine di una GIF |
| **Video** | La sua immagine sullo schermo, e il suo suono dalle [uscite](outputs.md). MP4, MKV, MOV, WebM e molti altri |
| **Testo sullo schermo** | Parole su nero: un titolo, una data, ciò che dice una canzone |
| **Schermo nero** | Lascia lo schermo nero |

Un video è un suono con un'immagine: la sua [parte, le dissolvenze e i loop](sound.md), il livello, la pausa,
**Al GO** e **Abbassa gli altri mentre suona** funzionano allo stesso modo, e l'immagine li segue. Senza
**Proietta la sua immagine** resta solo il suono.

Ognuno ha nei suoi dettagli:

- **Sullo schermo:** tutta, con il nero attorno, o a coprire lo schermo perdendo i bordi.
- **Dissolvenza dell'immagine:** quanto impiega a entrare su ciò che c'era. Con 0, stacca.
- **Alla fine resta**, in un video: nero, o la sua ultima immagine.

![I dettagli di un'immagine](../../images/guide/picture.png)

### Testi {#texts}

**Aggiungi**, **Testo sullo schermo**. Scrivi **Che cosa dice**, su tutte le righe che vuoi, e
scegli l'altezza delle lettere e dove va: in alto, al centro o in basso.

- Un testo prende il posto di ciò che era sullo schermo, su nero: non va sopra un'immagine o un
  video.
- Se non ci sta, viene rimpicciolito, mai tagliato.
- Per titoli che si susseguono, usa un cue per ognuno e GO. Con una **dissolvenza** si
  incrociano.
- È scritto con le lettere dell'applicazione: latine, greche e cirilliche. Provane altre prima
  dello spettacolo.

Si vede una cosa sola alla volta. Quella nuova non entra finché non è pronta, e intanto resta ciò che c'era.

Un esempio: un'immagine mentre entra il pubblico, un video per il temporale, e nero.

1. Immagine `Bosco.png`.
2. Video `Temporale.mp4`, con una dissolvenza di 2 secondi, che alla fine lascia nero.
3. Audio `Pioggia.wav`, senza nulla sullo schermo.
4. Immagine `Bosco.png`, con una dissolvenza di 4 secondi.

## Durante lo spettacolo {#during-the-show}

Ciò che si proietta è sempre scritto con ciò che suona, con il pulsante **Nero**. Il nero non
ferma il suono.

Anche **Sfuma e ferma tutto** e **FERMA ORA** lasciano lo schermo nero. Per finire solo la musica,
ferma il suo cue da ciò che suona.

Se qualcosa non funziona, il suono continua:

| Che cosa vedi | Che cosa succede |
|---|---|
| **… non si vede sullo schermo** | Resta ciò che c'era. GO continua come sempre |
| **Lo schermo della proiezione non c'è** | È stato scollegato. L'immagine torna da sola con esso, e non passa mai al tuo schermo |
| L'immagine sparisce un istante e torna | La proiezione si è interrotta ed è ripartita |

Dopo un guasto di tutto il programma, un'immagine torna sullo schermo. Un video no: premi GO.

## Perché vada bene {#so-that-it-goes-well}

- Prova con il proiettore vero e il suo cavo.
- Usa video non più grandi del proiettore: 1080 righe bastano per quasi tutti. **Altezza massima di un video**,
  nelle impostazioni, riduce i più grandi, ma vanno comunque letti.
- Nelle impostazioni del sistema, spegni le notifiche e il salvaschermo.
- I tasti dello spettacolo funzionano anche nella proiezione, se la tastiera finisce lì.

Su un telefono o un tablet non si proietta nulla: un video suona soltanto.
