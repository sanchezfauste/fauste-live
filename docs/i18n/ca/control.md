# Pedals, pads i altres programes

L'espectacle es pot llançar des de fora del teclat de l'ordinador. Està apagat fins que ho
actives a **Configuració**, a **Control des de fora**, i també funciona amb la finestra
tancada.

## MIDI {#midi}

1. Marca **Escolta controladors MIDI**. A sota surten els noms dels que estan connectats.
2. Prem el botó del costat del que vols fer, i després el pedal, el pad o la tecla del
   controlador. Mentre espera, aquesta premuda no fa res a l'espectacle.

Cada botó del [panell](panel.md) pot tenir el seu. Un missatge fa una sola cosa: si
l'ensenyes de nou en un altre lloc, deixa el primer.

Si es desendolla un controlador, un avís ho diu. Torna'l a endollar i funciona a l'instant.

## OSC {#osc}

Marca **Escolta OSC d'altres programes** i envia al port UDP que mostra:

| Adreça | Què fa |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fos i atura-ho tot |
| `/fauste/panic` | ATURA ARA |
| `/fauste/black` | Deixa la [pantalla](projection.md) en negre. El so continua |
| `/fauste/pause`, `/fauste/resume` | Pausa-ho tot, i reprèn |
| `/fauste/next`, `/fauste/previous` | Prepara el cue següent o l'anterior |
| `/fauste/standby` amb un número, com `2.1` | Prepara aquell cue |
| `/fauste/panel/1` | El primer botó del panell, i així successivament |

Un primer argument de 0 és un botó que es deixa anar, i no fa res.

Només s'escolten els programes d'aquest ordinador. **També des d'altres dispositius de la xarxa** ho obre a tots,
sense contrasenya: fes servir una xarxa que només controlis tu.

A l'inrevés, un cue pot [enviar missatges](messages.md) a altres equips.

## El que no poden fer {#what-they-cannot-do}

El que arriba de fora segueix les mateixes regles que tu: dos GO massa seguits són un, i un
cue que no està a punt no fa llançar el següent. No pot canviar l'espectacle. Una ordre que
arriba amb més d'un segon de retard es descarta, tret que sigui una que atura.
