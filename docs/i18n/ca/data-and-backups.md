# Dades i còpies de seguretat

## L'espectacle {#the-show}

L'espectacle és un sol fitxer `.fshow` (`.fauste-live` fins a la versió 0.2.0: aquests es
continuen obrint i es desen on són). A Windows, i a Linux amb el paquet `.deb` o `.rpm`, un doble
clic al fitxer obre l'aplicació amb aquell espectacle. S'obre a Assaig i mentre no sona res, així
que no atura mai una funció. No conté l'àudio: sap on és cada fitxer. Els fitxers de la carpeta de
l'espectacle, o de dins seu, es tornen a trobar quan es mou tota la carpeta. [Desa amb els seus
fitxers…](show.md#to-another-computer) els reuneix tots.

Es desa sol un segon després de cada canvi. Les deu versions anteriors són al seu costat, de
`.bak1` (la més nova) a `.bak10`. Si el fitxer està malmès, s'obre la més nova que estigui
bé i un avís ho diu.

Un espectacle nou es guarda a la carpeta de l'aplicació fins que **Desa com a…** li dona
un lloc.

## Les carpetes de l'aplicació {#the-folders-of-the-application}

| Sistema | Dades, informes i registres | Configuració |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | la mateixa |

Amb la variable d'entorn `FAUSTE_LIVE_HOME`, tot és a la carpeta que diu.

La carpeta `analysis`, amb les formes d'ona, es pot suprimir en qualsevol moment: es tornen
a fer. Mai no ocupa més de 512 MB quan s'inicia l'aplicació.

## Imatges i vídeos {#pictures-and-videos}

Mira [què es pot projectar](projection.md#adding-them). **Desa amb els seus fitxers…** també els
copia.

## Fitxers d'àudio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD i altres. Un
fitxer amb més de dos canals es redueix a estèreo, o
[en tries els canals](sound.md#files-with-more-than-two-channels).

Per a una funció, WAV o FLAC a la freqüència de la teva targeta de so (normalment 48 000 Hz)
és el que dona menys feina a l'ordinador.

Si canvies un fitxer amb un altre programa, l'aplicació agafa el nou uns segons després que
deixi de canviar. En mode Funció, els cues que estan a punt mantenen el que tenien fins que
tornes a Assaig, perquè res no aturi un GO.
