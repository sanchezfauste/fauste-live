# Le uscite

Uno spettacolo ha una o più **uscite** con un nome: *Principale*, *Effetti*, *Palco*. Uno spettacolo
nuovo ne ha una, in stereo. **Uscite**, nella barra, le aggiunge e le assegna.

- Nei dettagli di ogni cue scegli quanto ne va a ogni uscita.
- In **Uscite** scegli da quale dispositivo e da quali canali esce ogni uscita **su questo
  computer**.

Così lo spettacolo non dipende dalla scheda audio. In un altro teatro devi solo assegnare di nuovo
le uscite, e i cue restano come sono. Per usare un mixer con musica ed effetti su canali diversi, fai
due uscite e assegnale ai canali 1–2 e 3–4 della scheda.

Un'uscita non assegnata suona sul dispositivo del sistema, così uno spettacolo si apre ovunque e non
si perde nulla.

![Le uscite di uno spettacolo](../../images/guide/outputs.png)

## Un cue in più uscite {#a-cue-in-several-outputs}

Nei dettagli di un cue audio, scegli le sue uscite. Ognuna ha:

- il suo **livello**, quando lo spettacolo ne ha più di una;
- il suo **bilanciamento**, se ha due lati: verso un lato, l'altro si abbassa. Con due clic
  torna al centro.

![Il livello e le uscite di un cue](../../images/guide/cue-outputs.png)

## Spostare un suono {#moving-a-sound}

Un cue di **Dissolvenza** può anche cambiare le **uscite** di un cue che suona, ognuna con il
suo livello e il suo bilanciamento: un'auto che attraversa il palco, o una musica che va dalla
sala a una radio in scena.

1. Aggiungi una **Dissolvenza** per il suono e scegli la sua durata.
2. In **Uscite che cambiano**, scegli quelle che si muovono. Per portare il suono da un posto a
   un altro, metti la prima a -∞ e la seconda a 0 dB.
3. Togli la spunta da **Cambia il livello del cue** se cambiano solo le uscite, e da **Fermalo
   alla fine** se continua a suonare.

![I dettagli di una dissolvenza](../../images/guide/fade.png)

Ciò che non scegli resta com'è. Con **Potenza costante** il suono è forte lungo il percorso
quanto ai due estremi.

## Il livello di un'uscita, e provarla {#the-level-of-an-output-and-trying-it}

Ogni uscita ha un **livello su questo computer**, sopra quello di ogni cue. Abbassa tutto lo
spettacolo, o solo gli effetti, senza toccare un cue: non è nello spettacolo, quindi un altro teatro
ha il suo. Si può cambiare anche durante lo spettacolo, mentre suona.

È lo stesso livello di quello del mixer.

**Provala** fa suonare un tono in quell'uscita, a sinistra e poi a destra: così sai che ogni
altoparlante è dove deve essere. Funziona in prova, e qualsiasi arresto lo termina. Il suo livello e
la sua durata sono in **Impostazioni**.

## Il mixer {#the-mixer}

**Mixer**, nella barra, apre una striscia per ogni uscita, una accanto all'altra come in un banco
di missaggio:

- il suo **fader**, con la scala in decibel. Trascinalo, premilo due volte per tornare a 0 dB o
  scrivi la cifra che ha sotto;
- il suo **indicatore**, e sopra il picco più alto finora. Premi quella cifra per ricominciare;
- **Muto**, che fa tacere l'uscita e ne conserva il livello. Finché è silenziata lo dice la parte
  bassa della finestra, e anche **Verifica**.

![Il mixer, con due uscite](../../images/guide/mixer.png)

È una finestra che puoi spostare, e GO e i tasti continuano a funzionare. Si può usare durante lo
spettacolo. I livelli e i muti sono di questo computer, restano quando chiudi e non sono nello
spettacolo.

I fader e i muti si possono anche [muovere da un controller MIDI o via OSC](control.md#the-mixer).

## Gli indicatori {#the-meters}

In basso, nella finestra, ogni uscita ha il suo livello, in decibel sotto il fondo scala, sopra un
righello con tante più cifre quanto più spazio c'è. Il segno bianco mantiene l'ultimo picco, e la
cifra è il più alto finora. Se diventa rossa, la somma dei cue ha superato il fondo scala e il
suono è stato tagliato: abbassa quell'uscita, o i cue che suonano insieme, e premi la cifra per
ricominciare.

## Ascoltare in cuffia {#listening-in-your-headphones}

Per sentire un cue prima del pubblico, scegli **Le tue cuffie** alla fine di **Uscite**: un
altro dispositivo, o canali della scheda che nessuna uscita usa, come 3–4. Poi premi le cuffie nei
dettagli di un cue, o sotto la sua forma d'onda, dove un clic porta le cuffie a un altro momento.
Funziona in entrambe le modalità, e non muove nulla dello spettacolo.

L'applicazione non lo invia mai dove suona un'uscita, né a un altro dispositivo se si staccano le
cuffie. Anche **FERMA ORA** lo silenzia; **Sfuma e ferma tutto** no.

La stessa scheda può comparire due volte nella lista, una attraverso il sistema e una direttamente, e
l'applicazione non può sapere che è la stessa. Provalo prima che entri il pubblico.

## Più dispositivi {#several-devices}

Le uscite possono essere su dispositivi diversi allo stesso tempo. Ogni dispositivo ha il suo
orologio, quindi due suoni lunghi possono separarsi. Ciò che deve restare insieme dovrebbe usare un
solo dispositivo.

## Quale dispositivo scegliere {#which-device-to-choose}

Il sistema audio del computer aggiunge un ritardo ai suoi dispositivi condivisi, e il Bluetooth ne
aggiunge molto di più. **Uscite** dice quanto ciascuno aggiunge a GO, in ambra se è molto.
Perché GO risponda subito, usa una scheda audio con cavo e, se la lista la offre, la sua voce diretta
o esclusiva.
