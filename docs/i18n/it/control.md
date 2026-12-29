# Pedali, pad e altri programmi

Lo spettacolo si può lanciare da fuori della tastiera del computer. È spento finché non lo attivi in
**Impostazioni**, sotto **Controllo dall'esterno**, e funziona anche con la finestra chiusa.

## MIDI {#midi}

1. Spunta **Ascolta i controller MIDI**. Quelli collegati sono elencati sotto.
2. Premi il pulsante accanto a ciò che vuoi fare, e poi il pedale, il pad o il tasto del controller.
   Mentre aspetta, quella pressione non fa nulla allo spettacolo.

Ogni pulsante del [pannello](panel.md) può avere il suo. Un messaggio fa una sola cosa: se lo insegni
di nuovo altrove, lascia il primo posto.

Se un controller viene scollegato, un avviso lo dice. Ricollegalo e funziona subito.

## OSC {#osc}

Spunta **Ascolta l'OSC di altri programmi** e invia alla porta UDP che mostra:

| Indirizzo | Che cosa fa |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Sfuma e ferma tutto |
| `/fauste/panic` | FERMA ORA |
| `/fauste/black` | Lascia lo [schermo](projection.md) nero. Il suono continua |
| `/fauste/pause`, `/fauste/resume` | Pausa tutto, e riprendi |
| `/fauste/next`, `/fauste/previous` | Spostano lo standby |
| `/fauste/standby` con un numero, come `2.1` | Mette quel cue in standby |
| `/fauste/panel/1` | Il primo pulsante del pannello, e così via |

Un primo argomento di 0 è un pulsante che viene rilasciato, e non fa nulla.

Si ascoltano solo i programmi di questo computer. **Anche da altri dispositivi della rete** lo apre a tutti, senza
password: usa una rete che controlli solo tu.

Al contrario, un cue può [inviare messaggi](messages.md) ad altri dispositivi.

## Che cosa non possono fare {#what-they-cannot-do}

Ciò che arriva da fuori segue le tue stesse regole: due GO troppo vicini sono uno, e un cue che non è
pronto non fa partire il successivo. Non può cambiare lo spettacolo. Un ordine che arriva con più di
un secondo di ritardo viene scartato, a meno che sia uno che ferma.
