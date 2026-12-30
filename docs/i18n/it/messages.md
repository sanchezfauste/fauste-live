# Luci e altri dispositivi

Un cue può inviare un messaggio a un altro dispositivo: una console luci, un mixer o un altro
programma. Così un solo GO porta il suono, l'immagine e la luce.

Fauste Live non controlla le luci. Dice alla tua console che cosa fare, come passare al suo cue
successivo, e la tua console deve essere pronta a sentirlo via **MIDI** o **OSC**. Il suo
manuale dice quali messaggi accetta.

## Dire dove vanno {#say-where-they-go}

In **Impostazioni**, sotto **Messaggi ad altri dispositivi**:

- **Aggiungi una destinazione OSC**, per un dispositivo della rete: scrivi il suo indirizzo IP,
  come `192.168.1.20`, e la porta dove ascolta.
- **Aggiungi una destinazione MIDI**, per uno collegato a questo computer, e scegli la sua
  uscita.

Dai un nome a ciascuna, come *Luci*. Lo spettacolo conserva solo il nome, quindi su un altro
computer dici una volta dove sono le *Luci* e tutti i cue sono a posto.

![Una destinazione nelle impostazioni](../../images/guide/destinations.png)

## Aggiungere un messaggio {#add-a-message}

Premi **Aggiungi**, **Messaggio a un altro dispositivo**. Nei suoi dettagli scegli:

- **Che cosa si invia.** Via OSC, un indirizzo come `/cue/1/start` e, se servono, i suoi
  argomenti. Via MIDI, una nota, un cambio di controllo, un cambio di programma, o un messaggio
  intero in esadecimale, che è il modo in cui si scrive il controllo degli spettacoli.
- **Destinazione:** una delle tue.

![I dettagli di un cue di messaggio](../../images/guide/message.png)

**Invia ora** lo prova senza toccare la lista. C'è solo in Prova.

È un cue come gli altri: può aspettare, stare in un [gruppo](cues.md#cues-that-fire-cues) con
un suono, seguire un altro cue, stare nel [pannello](panel.md) o avere un'ora del giorno. Per
lanciare la luce con la musica, metti **Continua** nel primo dei due.

## Quando non viene inviato {#when-it-is-not-sent}

Il suono non aspetta mai un messaggio, e GO continua sempre. Se uno non può essere inviato, un
avviso dice quale e perché, e così il [rapporto](show.md#the-report). Quello che non è riuscito
a partire entro un secondo non viene inviato in ritardo.

**Verifica** dice quali messaggi sono scritti male, non hanno una destinazione su questo
computer, o vanno a un'uscita MIDI che non è collegata.

Quello che non può sapere è se l'altro dispositivo l'ha sentito. OSC viaggia senza risposta,
quindi prova tutti i messaggi in prova, con la console vera.

## Che cosa non invia {#what-does-not-send}

**FERMA ORA** e **Sfuma e ferma tutto** non inviano nulla: la luce resta com'è. Se ti serve
altro, preparagli un cue nel pannello.

Su [Android](phone.md) i messaggi non vengono inviati. **Verifica** lo dice.
