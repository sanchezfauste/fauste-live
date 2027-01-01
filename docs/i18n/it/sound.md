# La parte di un suono

Nei dettagli di un cue audio, **Configura…** apre la sua finestra, con la sua forma d'onda.
Trascina i segni o scrivi i tempi. La rotella, o due dita su uno schermo tattile, ingrandisce la forma d'onda, e **Vedila intera** la
riporta com'era.

![La finestra di un cue audio: un loop sulla forma d'onda, e la linea del suo livello](../../images/guide/cue-window.png)

## Inizio, fine e dissolvenze {#start-end-and-fades}

- **Inizio** e **Fine** scelgono che cosa si sente del file. Il file non cambia mai.
- La **Dissolvenza in entrata** conta dall'inizio, e la **Dissolvenza in uscita** finisce alla fine.

Se il cue sta già suonando, le modifiche si sentono la prossima volta che viene lanciato.

## Il livello dentro un suono {#the-level-inside-a-sound}

Con dei punti sulla forma d'onda, il livello segue la scena senza altri cue: la musica scende
mentre parlano e risale dopo.

- Fai **doppio clic** sulla forma d'onda, o premi **Aggiungi un punto**, e trascinalo. In alto
  sono 0 dB e in basso è silenzio.
- Sotto, ogni punto ha il suo momento e il suo livello in cifre, e la croce lo toglie.
- Tra due punti il livello va in linea retta. Prima del primo e dopo l'ultimo resta come loro:
  un solo punto abbassa tutto il suono.

Scende soltanto dal livello del cue, quindi ciò che hai [uniformato](#match-levels) resta
sicuro. I punti sono del file: in un loop, ogni passaggio li ha di nuovo.

## Loop {#loops}

**Aggiungi un loop** ripete ciò che sta tra il suo inizio e la sua fine, senza interruzioni, un
numero di passaggi o **finché non se ne esce**.

Un cue può avere più loop, uno dopo l'altro: la strofa finché l'attore non entra, e poi il
ritornello finché non si siede. Il primo loop occupa tutta la parte, quindi accorcialo prima di
aggiungerne un altro. Si sentono in ordine e nessuno si sovrappone a un altro. Un cue ne suona
fino a 16.

Per uscirne, premi **Esci dal loop** sul cue, in basso, in ciò che suona, o prepara un cue di
**Uscita dal loop** che GO lancerà. Il passaggio in corso finisce e il suono prosegue con ciò
che segue il loop, fino al successivo se ce n'è un altro. Ogni ordine esce da un loop: quello
che suona, o il successivo. È così che la musica aspetta un attore e finisce comunque com'è
stata composta. Per far entrare il cue successivo con lo stesso GO, usa [la ripetizione fino al
GO](cues.md#music-that-waits).

Un cue che ripete tutta la sua parte non ha dissolvenza alla fine di ogni passaggio, così si unisce al suo
inizio.

## Tagliare i silenzi {#trim-silences}

**Taglia i silenzi** sposta l'inizio e la fine dove il file suona. È nei dettagli di un cue audio e nella
sua parte, nei dettagli di una scena per tutti i suoi cue, e nel menu dello spettacolo per tutti.
Accorcia soltanto la parte e non taglia mai un loop. **Annulla** riporta tutto com'era, anche
per tutti insieme.

## Uniformare i livelli {#match-levels}

**Uniforma il livello**, negli stessi posti, dà a ogni cue il livello con cui suona forte quanto gli altri,
come si sente il volume e non come misurano i suoi picchi. Conta la parte che il cue riproduce.
Nessun picco supera il fondo scala, quindi un cue con picchi alti può restare più basso. Un suono
più corto di 0,4 secondi, o silenzioso, resta com'è.

Gli audio che **aggiungi** vengono pareggiati da soli, in Prova, un momento dopo che sono entrati.
Un livello che hai già scelto non viene toccato, e nemmeno i cue di uno spettacolo che apri. Per
aggiungerli a 0 dB, disattivalo in **Impostazioni**.

È un punto di partenza: un tuono e un sussurro non dovrebbero suonare ugualmente forti. Uniformali,
e poi abbassa a orecchio quelli che devono stare dietro. Quanto forte, e che cosa conta come
silenzio, è in **Impostazioni**.

![Le impostazioni di ciò che si taglia e si pareggia](../../images/guide/matching.png)

## I fader {#the-faders}

Trascina il cursore, da qualsiasi punto del fader: si muove con te da dov'era, e una semplice
pressione non cambia nulla. Si ferma agli estremi e a 0 dB. **Ctrl** o **Maiusc** lo rendono dieci
volte più fine, due clic sul cursore lo riportano a 0 dB, e la cifra accanto si può scrivere.

## File con più di due canali {#files-with-more-than-two-channels}

Una registrazione può tenere ogni strumento in un canale suo. Nella finestra del cue, in **Livello
e uscite**, spunta **Scegli i canali del file** e di' quali vanno a **Sinistro** e quali a
**Destro**. Per sentirne uno al centro, spuntalo su entrambi i lati. Diversi su un lato si
sommano, quindi abbassa il livello del cue se è troppo.

Senza una scelta, il file viene ridotto a stereo. Per inviare ogni canale alla sua uscita, aggiungi
il file una volta per ognuna, scegli il canale e l'uscita in ogni cue, e lanciali insieme con un
gruppo.

## Abbassare gli altri {#lowering-the-others}

Per una voce sopra una musica, apri la finestra del cue che **parla** e spunta **Abbassa gli altri
mentre suona**, in **Che cosa fa agli altri**. Di' di quanto, quanto tempo impiegano a scendere e
quanto a risalire.

Vale per tutto ciò che suona e tutto ciò che parte nel frattempo, e finisce quando il cue finisce o
viene fermato. Due cue che abbassano non si abbassano a vicenda, e con diversi insieme conta quello
che abbassa di più. Le dissolvenze della musica proseguono sotto.

## Ascoltare mentre prepari {#listening-while-you-prepare}

In modalità **Prova**, un clic sulla forma d'onda, o sull'avanzamento di un cue che
suona, lo porta lì.
