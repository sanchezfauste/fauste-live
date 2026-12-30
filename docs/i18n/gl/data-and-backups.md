# Datos e copias de seguridade

## O espectáculo {#the-show}

O espectáculo é un só ficheiro `.fshow` (`.fauste-live` ata a versión 0.2.0: eses séguense abrindo
e gárdanse onde están). En Windows, e en Linux co paquete `.deb` ou `.rpm`, un dobre clic sobre el
abre a aplicación con ese espectáculo. Ábrese en Ensaio e mentres non soa nada, así que nunca
detén unha función. Non contén o audio: sabe onde está cada ficheiro. Os ficheiros do cartafol do
espectáculo, ou de dentro del, atópanse de novo cando se move todo o cartafol. [Gardar cos seus
ficheiros…](show.md#to-another-computer) reúneos todos.

Gárdase só un segundo despois de cada cambio. As dez versións anteriores están ao seu lado, de
`.bak1` (a máis nova) a `.bak10`. Se o ficheiro está danado, ábrese a máis nova que estea ben
e un aviso dío.

Un espectáculo novo gárdase no cartafol da aplicación ata que **Gardar como…** lle dá un
lugar.

## Os cartafoles da aplicación {#the-folders-of-the-application}

| Sistema | Datos, informes e rexistros | Configuración |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | o mesmo |

Coa variable de contorno `FAUSTE_LIVE_HOME`, todo está no cartafol que ela di.

O cartafol `analysis`, coas formas de onda, pódese eliminar en calquera momento: fanse de
novo. Nunca ocupa máis de 512 MB cando se inicia a aplicación.

## Imaxes e vídeos {#pictures-and-videos}

Mira [que se pode proxectar](projection.md#adding-them). **Gardar cos seus ficheiros…** tamén os
copia.

## Ficheiros de audio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD e outros. Un
ficheiro con máis de dúas canles redúcese a estéreo, ou
[escolles as súas canles](sound.md#files-with-more-than-two-channels).

Para unha función, WAV ou FLAC á frecuencia da túa tarxeta de son (normalmente 48 000 Hz) é o
que menos traballo lle dá ao ordenador.

Se cambias un ficheiro con outro programa, a aplicación colle o novo uns segundos despois de
que deixe de cambiar. En modo Función, os cues que están listos manteñen o que tiñan ata que
volves a Ensaio, para que nada deteña un GO.
