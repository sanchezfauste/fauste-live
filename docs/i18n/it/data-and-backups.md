# Dati e copie di sicurezza

## Lo spettacolo {#the-show}

Lo spettacolo è un solo file `.fshow` (`.fauste-live` fino alla versione 0.2.0: quelli si aprono
ancora e si salvano dove sono). Su Windows, e su Linux con il pacchetto `.deb` o `.rpm`, un doppio
clic su di esso apre l'applicazione con quello spettacolo. Si apre in Prova e mentre non suona
nulla, quindi non ferma mai uno spettacolo. Non contiene l'audio: sa dov'è ogni file. I file nella
cartella dello spettacolo, o al suo interno, si ritrovano quando si sposta tutta la cartella.
[Salva con i suoi file…](show.md#to-another-computer) li raccoglie tutti.

Viene salvato da solo un secondo dopo ogni modifica. Le dieci versioni precedenti sono accanto, da
`.bak1` (la più recente) a `.bak10`. Se il file è danneggiato, si apre la più recente che sia buona e un
avviso lo dice.

Uno spettacolo nuovo resta nella cartella dell'applicazione finché **Salva con nome…** non gli dà un
posto.

## Le cartelle dell'applicazione {#the-folders-of-the-application}

| Sistema | Dati, rapporti e registri | Impostazioni |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | la stessa |

Con la variabile d'ambiente `FAUSTE_LIVE_HOME`, tutto è nella cartella che indica.

La cartella `analysis`, con le forme d'onda, si può eliminare in qualsiasi momento: vengono rifatte. Non
occupa mai più di 512 MB quando l'applicazione si avvia.

## Immagini e video {#pictures-and-videos}

Vedi [che cosa si può proiettare](projection.md#adding-them). **Salva con i suoi file…** copia anche quelli.

## File audio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD e altri. Un file con più di
due canali viene ridotto a stereo, oppure
[scegli i suoi canali](sound.md#files-with-more-than-two-channels).

Per uno spettacolo, WAV o FLAC alla frequenza della tua scheda audio (di solito 48 000 Hz) è ciò che dà
meno lavoro al computer.

Se modifichi un file con un altro programma, l'applicazione prende il nuovo alcuni secondi dopo che ha
smesso di cambiare. In modalità Spettacolo, i cue pronti mantengono ciò che avevano finché non torni a
Prova, così nulla trattiene un GO.
