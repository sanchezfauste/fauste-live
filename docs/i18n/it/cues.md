# I cue e GO

## GO e lo standby {#go-and-standby}

GO lancia il cue in **standby** e ci mette il successivo. Le frecce su e giù ne scelgono un altro,
e **Metti in standby**, nei suoi dettagli, fa lo stesso. Cambiare lo standby non cambia mai ciò
che suona.

GO è fatto per non dare sorprese:

- Una seconda pressione involontaria, a meno di 0,3 secondi, viene ignorata.
- Se il cue non può suonare, GO non fa nulla e il cue resta lì, per quante volte tu prema. Un
  avviso dice perché. Per proseguire, sposta lo standby in giù.
- Se il cue è ancora in caricamento, suona appena è pronto.

## Che cosa dice una riga {#what-a-row-says}

Accanto al nome di ogni cue ci sono le sue note, fin dove c'è posto, o solo il segno di un
foglio se non ce n'è. Poi vengono i segni di ciò che fa: la sua attesa, i suoi
[loop](sound.md#loops) con le loro ripetizioni (∞ finché non ne esci) e ciò che viene dopo.

## I tipi di cue {#the-kinds-of-cue}

Premi **Aggiungi**:

| Cue | Che cosa fa |
|---|---|
| **File audio…** | Riproduce un file. Possono suonarne diversi insieme |
| **Immagini e video…**, **Testo sullo schermo**, **Schermo nero** | Ciò che mostra il [proiettore](projection.md) |
| **Dissolvenza** | Porta un altro cue a un livello, o [da un'uscita a un'altra](outputs.md#moving-a-sound), in un tempo. Può fermarlo alla fine |
| **Arresto** | Ferma un cue, o tutto |
| **Uscita dal loop** | Fa uscire un cue dal suo [loop](sound.md#loops) alla fine del passaggio |
| **Attesa** | Dura un certo tempo e non fa nulla |
| **Gruppo** | Lancia diversi cue, insieme o uno dopo l'altro |
| **Messaggio a un altro dispositivo** | Dice alle [luci o a un altro programma](messages.md) che cosa fare |
| **Vai a** | Porta lo standby a un altro punto della lista |

Seleziona un cue per vedere i suoi dettagli: numero, nome, note, colore, livello, e quanto ne va a
ogni [uscita](outputs.md). Le note del cue in standby si vedono accanto a GO: scrivici quando
premerlo.

## Cue che lanciano cue {#cues-that-fire-cues}

In **Prima e dopo**, ogni cue ha:

- **Attesa prima:** il tempo da GO fino a quando parte.
- **Dopo:** niente; **Continua**, che lancia il cue successivo contando dall'inizio di
  questo; **Segui**, contando dalla sua fine; o, in un cue audio, **Al GO**, che
  [lo ripete fino al GO](#music-that-waits).

Un segno unisce le righe di una catena. GO mette in standby il primo cue che nessun altro
lancerà. Ciò che deve arrivare si vede sotto, in **IN ATTESA**, con il tempo che manca e un
pulsante per annullarlo. Se fermi un cue, ciò che lo seguiva non viene lanciato.

Un cue di una catena che non può suonare viene escluso, con un avviso, e la catena prosegue.

Un **gruppo** lancia i suoi cue insieme, ognuno con la sua attesa. GO non li rilancia quando
scende lungo la lista.

Segna **Uno dopo l'altro** nei dettagli del gruppo e ogni cue entra quando finisce il precedente: la
musica prima di aprire le porte. Può avere una **dissolvenza incrociata** tra due suoni, e ripetersi un
numero di volte o finché non lo fermi. La freccia accanto a ogni cue cambia l'ordine. In ciò che suona,
il gruppo ha una riga propria, con un pulsante per passare al suo cue successivo e un altro per fermarlo.

## Musica che aspetta {#music-that-waits}

Con **Al GO** in **Dopo**, il cue gira nel suo ultimo [loop](sound.md#loops), o in tutta la sua
parte se non ne ha, finché non premi GO. Allora:

1. Finisce il passaggio in corso, con ciò che segue il loop. Se restano altri loop, ognuno si
   sente una volta.
2. Entra il cue in standby, al campione successivo se è un suono senza attesa.

Intanto GO dice che farà entrare subito il prossimo cue, e lo standby mostra quanto manca. Se la scena non
può aspettare, premi ancora GO: il successivo entra subito e la musica sfuma. In entrambi i casi viene
lanciato una volta sola. Spostare lo standby annulla la sua entrata, ma non la fine del loop.

## Una musica al posto di un'altra {#one-music-in-place-of-another}

**Ferma gli altri quando inizia**, nei dettagli di un cue audio, sfuma il resto della lista quando entra.
Il pannello non viene toccato, a meno che tu lo segni.

## Mettere in pausa {#pausing}

**Pausa tutto**, o il tasto P, lascia tutto dov'è, anche ciò che aspetta di iniziare. Lo stesso pulsante
fa riprendere. Ogni cue che suona ha la sua pausa nella sua riga. Finché qualcosa è in pausa un avviso lo
dice, e GO lancia comunque il cue successivo. Nulla riprende da solo.

## Stasera no {#not-tonight}

Premi **Disattiva** nei dettagli di un cue e resta al suo posto, attenuato, ma GO lo salta. Se era in una
catena, i tempi degli altri non cambiano. **Verifica** nomina i cue disattivati, così nessuno viene
dimenticato.

## Salti {#jumps}

Quando lo standby arriverebbe a un cue **Vai a**, va alla sua destinazione. Non serve un GO. È così che una
parte della lista ricomincia. La freccia giù lo oltrepassa senza seguirlo, per andare avanti con lo
spettacolo.

## A un'ora del giorno {#at-a-time-of-the-day}

L'orologio del computer può lanciare un cue: segna **Lancialo a un'ora del giorno** nei suoi dettagli.
Succede una volta al giorno e solo in **Spettacolo**.

- Il prossimo si vede sempre in basso, con il tempo che manca e un pulsante per annullarlo quel giorno.
- Se è il cue in standby, lo standby va avanti. Un GO nei due secondi successivi viene ignorato, perché
  stavi per premerlo.
- Uno che GO ha già lanciato quel giorno non viene rilanciato.
- **Non viene mai lanciato in ritardo.** Se il suo file non era pronto, tutto era in pausa o il computer
  dormiva, un avviso lo dice, e decidi tu.
- Se apri uno spettacolo che è già in Spettacolo, un avviso chiede prima di attivare gli orari.

## Scene {#scenes}

Una **scena** è un titolo che contiene i cue che ha sotto, e altre scene: atto 1, scena 1.2. Il
triangolo la comprime. GO non vede le scene: va di cue in cue.

Un cue nuovo prende il numero successivo della sua scena. I numeri che esistono non cambiano mai da
soli, perché possono essere nel tuo copione. **Rinumera** li cambia quando lo chiedi.

## Meno passaggi {#fewer-steps}

- **Più cue insieme:** Ctrl+clic (⌘ su macOS) aggiunge un cue alla selezione, Maiusc+clic
  aggiunge tutti quelli fino a esso e Ctrl+A seleziona tutti quelli che si vedono. Poi puoi
  spostarli, duplicarli, disattivarli, colorarli o eliminarli insieme, tagliare e uniformare i
  loro suoni o incollare impostazioni su tutti. Ogni azione si annulla in un solo passo. Se uno
  di essi suona, non ne viene eliminato nessuno. Copiando un suono con la sua dissolvenza, la
  nuova dissolvenza agisce sul nuovo suono. **Selezionane più di uno**, nel menu di una riga,
  lo fa senza tastiera.
- **Duplica**, o Ctrl+D, mette una copia dopo il cue selezionato. La copia non ha un'ora del giorno.
- **Copia le sue impostazioni** conserva quelle di un cue. Nei dettagli di un altro cue, o di una scena per
  tutti i suoi, scegli quali incollare, come il livello o le dissolvenze.
- **Cerca**, o Ctrl+F, guarda nei numeri, nomi, note e file, della lista e del pannello. Non sposta mai lo
  standby.

## Annullare {#undo}

Ctrl+Z (⌘Z su macOS) annulla, e Ctrl+Maiusc+Z ripete. Toccano solo le modifiche: mai GO, un arresto
o ciò che suona. Un cue che suona non si può eliminare.
