# Archivos y ajustes

## El espectáculo

El espectáculo es un archivo `.fauste-live`. No contiene el audio: sabe dónde está cada
archivo. Los que están en la carpeta del espectáculo, o dentro de ella, se encuentran
aunque se mueva la carpeta entera.
[Guardar con sus archivos…](show.md#a-otro-ordenador) los reúne todos.

Se guarda solo un segundo después de cada cambio. Las diez versiones anteriores están a
su lado, de `.bak1` (la más nueva) a `.bak10`. Si el archivo está dañado, se abre la más
nueva que esté bien, y un aviso lo dice.

Un espectáculo nuevo se guarda en la carpeta de la aplicación hasta que **Guardar como…**
le da un sitio.

## Las carpetas de la aplicación

| Sistema | Datos, informes y registros | Ajustes |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | la misma |

Con la variable de entorno `FAUSTE_LIVE_HOME`, todo está en la carpeta que esta indique.

## Archivos de audio

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD y otros. Un
archivo con más de dos canales se reduce a estéreo, o
[eliges sus canales](sound.md#archivos-con-más-de-dos-canales).

Para una función, lo que menos trabajo da al ordenador es WAV o FLAC a la frecuencia de tu
tarjeta de sonido (normalmente 48 000 Hz).

## Teclas

| Tecla | |
|---|---|
| Espacio | GO |
| Escape | Fundir y parar todo; dos veces, parar ya |
| ↑ ↓ | Cambiar el cue preparado |
| Ctrl+Z, Ctrl+Mayús+Z | Deshacer, rehacer |
| Ctrl+O, Ctrl+N | Abrir un espectáculo, espectáculo nuevo |
| Supr | Borrar lo que está seleccionado |

En macOS, ⌘ ocupa el lugar de Ctrl. Mientras escribes en un campo, las teclas escriben en
él: Escape sale primero del campo. Las cuatro primeras se pueden cambiar en **Ajustes**.

## Ajustes

- **Idioma:** el del sistema, inglés o español.
- **Ignorar un segundo GO antes de:** la protección contra una doble pulsación.
- **Fundido de las paradas:** cuánto tarda **Fundir y parar todo**.
- **Cues que se tienen listos**, y la **memoria** para ellos: con más, es más seguro si los
  discos son lentos, y se usa más memoria.
- **Frecuencia de muestreo** y **Búfer:** un búfer más pequeño responde antes y exige más
  al ordenador. Tienen efecto la próxima vez que abras el programa.
