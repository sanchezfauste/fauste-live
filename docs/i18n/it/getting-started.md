# Primi passi

## Installazione {#installing}

I file sono nella
[pagina delle versioni](https://github.com/sanchezfauste/fauste-live/releases).

| Sistema | File | Come |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Altri Linux | AppImage | Permetti che venga eseguito come programma e aprilo. Richiede FUSE |
| Windows 10 e 11 | `.msi` | Aprilo |
| macOS 11 o successivo | `.dmg` | Trascina l'applicazione in *Applicazioni* |
| Android 10 o successivo | `.apk`, quando la versione ce l'ha | Aprilo sul telefono e permetti l'installazione. Vedi [Su un telefono o un tablet](phone.md) |

Per uno spettacolo, su Linux preferisci il `.deb` o l'`.rpm` all'AppImage: ci sono meno parti che
possono guastarsi.

I programmi di installazione non sono ancora firmati, quindi il sistema avvisa la prima volta:

- **Windows:** scegli *Ulteriori informazioni* e poi *Esegui comunque*.
- **macOS:** apri *Impostazioni di Sistema*, *Privacy e sicurezza*, e scegli *Apri comunque*.

Il programma non si aggiorna mai da solo. Non installare una versione nuova il giorno di uno
spettacolo.

## Un primo spettacolo {#a-first-show}

1. Apri Fauste Live. C'è uno spettacolo vuoto, in modalità **Prova**.
2. Premi **Aggiungi**, **File audio…** e scegline alcuni. Puoi anche trascinarli sulla lista.
   Ognuno è un cue.
3. Il primo cue è in **standby**, in verde. Premi **GO**, o la barra spaziatrice: suona, e il
   successivo va in standby.
4. **Sfuma e ferma tutto**, o Esc, sfuma tutto e lo ferma. Esc due volte ferma all'istante.
   Ogni cue che suona ha il suo arresto, con il simbolo di ciò che farà: prima sfuma e, mentre
   sfuma, un quadrato che lo taglia. Una banda sul pulsante mostra quanto resta della
   dissolvenza.
5. Nel menu con il nome dello spettacolo, **Salva con nome…** gli dà un posto. Da quel momento
   viene salvato da solo dopo ogni modifica.

Poi: [I cue e GO](cues.md).
