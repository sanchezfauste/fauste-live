# Risoluzione dei problemi

Nulla suona da solo dopo un guasto. Non è mai quello il modo di riprendere: è GO.

| Che cosa vedi | Che cosa succede | Che cosa fare |
|---|---|---|
| **Un dispositivo non c'è** | Lo spettacolo continua senza suono su quel dispositivo. GO funziona come sempre | Ricollegalo. Il suono torna dove deve. Oppure premi **Invia a un'altra uscita** nell'avviso |
| **La finestra si chiude da sola** | Il suono continua. Se ne apre un'altra in un momento | Niente |
| **La finestra non risponde** | Il suono continua | Apri di nuovo Fauste Live: la nuova finestra prende il suo posto |
| **Il motore audio è terminato** | Ciò che suonava si ferma. Se ne avvia un altro, con lo spettacolo com'era e lo stesso cue in standby | Premi GO, o in prova porta il cue al suo posto |
| **Un cue non può suonare** | GO non fa nulla su di esso | Sposta lo standby in giù per saltarlo, o trova il suo file dall'avviso |
| **Lo spettacolo non viene salvato** | Lo spettacolo continua, e se ne tiene una copia in un'altra cartella | Fai spazio o collega l'unità. Riprova da solo |

## Nessun suono {#no-sound}

1. C'è qualcosa in **IN RIPRODUZIONE**, e il suo indicatore si muove? Se no, guarda il livello del cue.
2. L'indicatore dell'uscita si muove? Se no, il cue non va a quell'uscita.
3. Se si muove, guarda il dispositivo e i canali in **Uscite**, e poi il volume del sistema, il
   cavo e il mixer.

## Schiocchi o interruzioni {#clicks-or-gaps}

Chiudi gli altri programmi, e in **Impostazioni** alza il **buffer** a 512 o 1024. Ha effetto la
prossima volta che apri il programma. GO risponde un po' più tardi.

Se un avviso dice che il sistema non dà priorità al suono, su Linux il tuo utente ha bisogno del permesso
per il tempo reale: installare `rtkit` basta nella maggior parte degli ambienti desktop.

## Dirlo all'autore {#telling-the-author}

Apri una [segnalazione](https://github.com/sanchezfauste/fauste-live/issues) con ciò che hai fatto, ciò
che è successo, e i file della cartella `logs`
([dov'è](data-and-backups.md#the-folders-of-the-application)). Contengono i nomi dei tuoi cue e file:
guardali prima di inviarli. Nulla viene mai inviato da solo.
