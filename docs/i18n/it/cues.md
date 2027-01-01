# I cue e GO

## GO e lo standby {#go-and-standby}

GO lancia il cue in **standby** e ci mette il successivo. Le frecce su e giù ne scelgono un altro,
e **Metti in standby**, nei suoi dettagli, fa lo stesso. Cambiare lo standby non cambia mai ciò
che suona.
La lista lo segue, così vedi sempre ciò che viene dopo.

GO è fatto per non dare sorprese:

- Una seconda pressione involontaria, a meno di 0,3 secondi, viene ignorata.
- Se il cue non può suonare, GO non fa nulla e il cue resta lì, per quante volte tu prema. Un
  avviso dice perché. Per proseguire, sposta lo standby in giù.
- Se il cue è ancora in caricamento, suona appena è pronto.

## Che cosa dice una riga {#what-a-row-says}

Accanto al nome di ogni cue ci sono le sue note, fin dove c'è posto, o solo il segno di un
foglio se non ce n'è. Poi vengono i segni di ciò che fa: la sua attesa, i suoi
[loop](sound.md#loops) con le loro ripetizioni (∞ finché non ne esci) e ciò che viene dopo.

![La lista: il cue rosso suona, e quello verde è in standby](../../images/guide/list.png)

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

Una nuova dissolvenza, un arresto o un'uscita dal loop agiscono sul cue che hai selezionato, e
vanno subito dopo di esso, o dopo il suo gruppo. **Agisce su**, nei suoi dettagli, lo cambia; si
può scegliere anche un gruppo, e allora arriva a tutti i suoi cue. Senza nessun cue selezionato,
un arresto fa tacere tutto. Nella riga, premendo il nome a destra vai a quel cue.

Il menu di un cue, con il tasto destro, aggiunge questi cue subito sotto di esso.

![Il menu di un cue](../../images/guide/cue-menu.png)

Un'**attesa** ritarda il cue che la segue: GO, cinque secondi, ed entra il successivo. Per
ritardare un solo cue è più semplice la sua **Attesa prima**.

Seleziona un cue per vedere i suoi dettagli: numero, nome, note, colore, livello, e quanto ne va a
ogni [uscita](outputs.md). Le note del cue in standby si vedono accanto a GO: scrivici quando
premerlo.

![I dettagli di un cue](../../images/guide/details.png)

**Configura…** apre la finestra di un cue audio: la sua [forma d'onda](sound.md), il livello e le
uscite, l'immagine se è un video, e che cosa fa agli altri. Spostala o ingrandiscila: non copre
mai GO né ciò che suona, e i tasti continuano a funzionare. Seleziona un altro cue e la finestra
mostra quello.

## Cue che lanciano cue {#cues-that-fire-cues}

In **Prima e dopo**, ogni cue ha:

- **Attesa prima:** il tempo da GO fino a quando parte.
- **Dopo:** niente; **Continua**, che lancia il cue successivo contando dall'inizio di
  questo; **Segui**, contando dalla sua fine; o, in un cue audio, **Al GO**, che
  [lo ripete fino al GO](#music-that-waits).

La lista ha una colonna per ogni tempo: **Prima**, **Durata** e **Dopo**. Quello in corso si
riempie man mano, con il tempo trascorso all'interno. La freccia in **Dopo** dice se il cue
successivo entra contando dall'inizio di questo (↓) o dalla sua fine (⤓).

GO mette in standby il primo cue che nessun altro lancerà. Ciò che deve arrivare si vede con ciò
che suona, con il tempo che manca e un pulsante per annullarlo. Se fermi un cue, ciò che lo
seguiva non viene lanciato.

![Ciò che suona: un'immagine sullo schermo, la musica e il cue che partirà da solo](../../images/guide/sounding.png)

Un cue di una catena che non può suonare viene escluso, con un avviso, e la catena prosegue.

## Gruppi {#groups}

Un **gruppo** lancia diversi cue con un solo GO. I suoi cue sono le righe sotto di esso, unite da
una linea a sinistra, e GO non li rilancia quando scende lungo la lista.

Per farne uno, [seleziona diversi cue](#scenes) e premi **Raggruppa**. Poi:

- Trascina un cue tra quelli del gruppo ed è dentro; trascinalo fuori e non lo è più. **Togli dal
  gruppo** fa lo stesso.
- Con il gruppo selezionato, ciò che aggiungi va al suo interno.
- La freccia della sua riga lo chiude, per vedere una lista lunga a colpo d'occhio. Chiuso, dice
  quanti cue contiene e se uno di loro suona.
- **Separa** lascia i cue nella lista. **Elimina il gruppo con i suoi cue** no.

Nei suoi dettagli, scegli come GO li lancia. La riga del gruppo ha il segno di ciascun modo:

- **Tutti insieme:** ognuno con la sua attesa. Per un tuono con la sua pioggia.
- **Uno dopo l'altro:** ogni cue entra quando finisce il precedente. Per la musica prima di aprire
  le porte. Può avere una **dissolvenza incrociata** tra due suoni, e ripetersi un numero di volte
  o finché non lo fermi. In ciò che suona, il gruppo ha una riga propria, con un pulsante per
  passare al suo cue successivo e un altro per fermarlo.

![I dettagli di un gruppo](../../images/guide/group.png)

In uno spettacolo fatto con la versione 0.2.0 o precedente, i cue di un gruppo possono essere in
un'altra parte della lista. I dettagli del gruppo lo dicono, e **Porta dentro i suoi cue** li
mette sotto di esso.

**Aggiungi un cue al gruppo**, nei suoi dettagli, accetta anche i pulsanti del pannello, che
restano lì.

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

**Ferma gli altri quando inizia**, nella finestra di un cue audio, sfuma il resto della lista
quando entra. Il pannello non viene toccato, a meno che tu lo segni.

## Mettere in pausa {#pausing}

**Pausa tutto**, o il tasto P, lascia tutto dov'è, anche ciò che aspetta di iniziare. Lo stesso pulsante
fa riprendere. Ogni cue che suona ha la sua pausa nella sua riga. Finché qualcosa è in pausa un avviso lo
dice, e GO lancia comunque il cue successivo. Nulla riprende da solo.

Se la scena dura più della musica, premi **ancora una volta** (le frecce con un 1) in ciò che
suona: quando arriva alla fine ricomincia, senza interruzioni, e il pulsante torna da solo
com'era. Premilo di nuovo prima della fine se non serve più.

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

- Il prossimo si vede sempre con ciò che suona, con il tempo che manca e un pulsante per
  annullarlo quel giorno.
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
