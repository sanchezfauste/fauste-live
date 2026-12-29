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

## I tipi di cue {#the-kinds-of-cue}

Premi **Aggiungi**:

| Cue | Che cosa fa |
|---|---|
| **File audio…** | Riproduce un file. Possono suonarne diversi insieme |
| **Dissolvenza** | Alza o abbassa un altro cue fino a un livello, in un tempo. Può fermarlo alla fine |
| **Arresto** | Ferma un cue, o tutto |
| **Uscita dal loop** | Fa uscire un cue dal suo [loop](sound.md#loops) alla fine del passaggio |
| **Attesa** | Dura un certo tempo e non fa nulla |
| **Gruppo** | Lancia diversi cue insieme |

Seleziona un cue per vedere i suoi dettagli: numero, nome, note, colore, livello, e quanto ne va a
ogni [uscita](outputs.md). Le note del cue in standby si vedono accanto a GO: scrivici quando
premerlo.

## Cue che lanciano cue {#cues-that-fire-cues}

In **Prima e dopo**, ogni cue ha:

- **Attesa prima:** il tempo da GO fino a quando parte.
- **Dopo:** niente; **Continua**, che lancia il cue successivo contando dall'inizio di
  questo; o **Segui**, contando dalla sua fine.

Un segno unisce le righe di una catena. GO mette in standby il primo cue che nessun altro
lancerà. Ciò che deve arrivare si vede sotto, in **IN ATTESA**, con il tempo che manca e un
pulsante per annullarlo. Se fermi un cue, ciò che lo seguiva non viene lanciato.

Un cue di una catena che non può suonare viene escluso, con un avviso, e la catena prosegue.

Un **gruppo** lancia i suoi cue insieme, ognuno con la sua attesa. GO non li rilancia quando
scende lungo la lista.

## Scene {#scenes}

Una **scena** è un titolo che contiene i cue che ha sotto, e altre scene: atto 1, scena 1.2. Il
triangolo la comprime. GO non vede le scene: va di cue in cue.

Un cue nuovo prende il numero successivo della sua scena. I numeri che esistono non cambiano mai da
soli, perché possono essere nel tuo copione. **Rinumera** li cambia quando lo chiedi.

## Annullare {#undo}

Ctrl+Z (⌘Z su macOS) annulla, e Ctrl+Maiusc+Z ripete. Toccano solo le modifiche: mai GO, un arresto
o ciò che suona. Un cue che suona non si può eliminare.
