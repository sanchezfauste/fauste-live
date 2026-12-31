# Datos y copias de seguridad

## El espectáculo {#the-show}

El espectáculo es un archivo `.fshow` (`.fauste-live` hasta la versión 0.2.0: esos se siguen
abriendo y se guardan donde están). En Windows, y en Linux con el paquete `.deb` o `.rpm`, un
doble clic sobre él abre la aplicación con ese espectáculo. Se abre en Ensayo y mientras no suena
nada, así que nunca detiene una función. No contiene el audio: sabe dónde está cada archivo. Los
que están en la carpeta del espectáculo, o dentro de ella, se encuentran aunque se mueva la
carpeta entera. [Guardar con sus archivos…](show.md#to-another-computer) los reúne todos.

Se guarda solo un segundo después de cada cambio. Las diez versiones anteriores están a
su lado, de `.bak1` (la más nueva) a `.bak10`. Si el archivo está dañado, se abre la más
nueva que esté bien, y un aviso lo dice.

Un espectáculo nuevo se guarda en la carpeta de la aplicación hasta que **Guardar como…**
le da un sitio.

## Las carpetas de la aplicación {#the-folders-of-the-application}

| Sistema | Datos, informes y registros | Ajustes |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | la misma |

Con la variable de entorno `FAUSTE_LIVE_HOME`, todo está en la carpeta que esta indique.

La carpeta `analysis`, con las formas de onda, se puede borrar en cualquier momento: se
vuelven a hacer. Nunca ocupa más de 512 MB al arrancar la aplicación.

## Imágenes y vídeos {#pictures-and-videos}

Consulta [qué se puede proyectar](projection.md#adding-them). **Guardar con sus archivos…**
también los copia.

## Archivos de audio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD y otros. Un
archivo con más de dos canales se reduce a estéreo, o
[eliges sus canales](sound.md#files-with-more-than-two-channels).

Para una función, lo que menos trabajo da al ordenador es WAV o FLAC a la frecuencia de tu
tarjeta de sonido (normalmente 48 000 Hz).

Si cambias un archivo con otro programa, la aplicación toma el nuevo unos segundos después
de que deje de cambiar. En Función, los cues que están listos conservan lo que tenían hasta
que vuelvas a Ensayo, para que nada retenga un GO.
