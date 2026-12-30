# Imágenes y vídeos

Con un proyector, un solo GO trae el sonido y la imagen. Las imágenes, los vídeos y el negro son
cues de la misma lista, con el mismo cue preparado, las mismas esperas, cadenas, grupos y
[panel](panel.md).

## Antes de empezar {#before-you-start}

1. Conecta el proyector. En los ajustes del sistema, úsalo como **otra pantalla**, no como copia
   de la tuya.
2. En **Ajustes**, **Proyección**, elige esa pantalla. Si solo hay una, elige **Una ventana, para
   ensayar**.
3. Para los vídeos, el ordenador necesita [FFmpeg](https://ffmpeg.org/download.html), un programa
   libre que los lee. Los ajustes dicen si falta. Las imágenes no lo necesitan.

| Sistema | Cómo instalar FFmpeg |
|---|---|
| Debian, Ubuntu | Viene con el `.deb`. Si no, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` en un terminal |
| macOS | `brew install ffmpeg`, con [Homebrew](https://brew.sh) |

La pantalla es de cada ordenador, y no viaja con el espectáculo. No se proyecta nada hasta que
eliges una. La proyección la cubre entera, sin puntero y sin avisos.

![Los ajustes de la proyección](../../images/guide/projection.png)

## Añadirlos {#adding-them}

**Añadir**, **Imágenes y vídeos…**, o suelta los archivos en la lista.

| Cue | Qué hace |
|---|---|
| **Imagen** | Se queda en la pantalla hasta que otra cosa ocupa su lugar. PNG, JPEG, WebP, TIFF, BMP, o la primera imagen de un GIF |
| **Vídeo** | Su imagen en la pantalla, y su sonido por las [salidas](outputs.md). MP4, MKV, MOV, WebM y muchos otros |
| **Texto en la pantalla** | Palabras sobre negro: un título, una fecha, lo que dice una canción |
| **Pantalla en negro** | Deja la pantalla en negro |

Un vídeo es un sonido con imagen: su [parte, sus fundidos y sus bucles](sound.md), su nivel, la
pausa, **Al GO** y **Bajar los demás mientras suena** funcionan igual, y la imagen los sigue. Sin
**Proyectar su imagen** solo queda su sonido.

Cada uno tiene en sus detalles:

- **En la pantalla:** entera, con negro alrededor, o cubriendo la pantalla y perdiendo los bordes.
- **Fundido de la imagen:** cuánto tarda en entrar sobre lo que había. Con 0, corta.
- **Al acabar queda**, en un vídeo: negro, o su última imagen.

![Los detalles de una imagen](../../images/guide/picture.png)

### Textos {#texts}

**Añadir**, **Texto en la pantalla**. Escribe **Lo que dice**, en tantas líneas como quieras, y
elige la altura de las letras y dónde va: arriba, en el centro o abajo.

- Un texto ocupa el lugar de lo que había en la pantalla, sobre negro: no va encima de una
  imagen ni de un vídeo.
- Si no cabe, se hace más pequeño; nunca se corta.
- Para títulos que van uno detrás de otro, usa un cue para cada uno y GO. Con un **fundido** se
  cruzan.
- Se escribe con las letras de la aplicación: latinas, griegas y cirílicas. Prueba otras antes
  de la función.

Se ve una sola cosa a la vez. La nueva no entra hasta que está lista, y mientras tanto se queda
lo que había.

Un ejemplo: una imagen mientras entra el público, un vídeo para la tormenta, y negro.

1. Imagen `Bosque.png`.
2. Vídeo `Tormenta.mp4`, con un fundido de 2 segundos, que al acabar deja negro.
3. Audio `Lluvia.wav`, sin nada en la pantalla.
4. Imagen `Bosque.png`, con un fundido de 4 segundos.

## Durante la función {#during-the-show}

Lo que se proyecta está siempre escrito con lo que suena, con el botón **Negro**. El negro no para
el sonido.

**Fundir y parar todo** y **PARAR YA** también dejan la pantalla en negro. Para acabar solo la
música, para su cue desde lo que suena.

Si algo falla, el sonido sigue:

| Lo que ves | Qué pasa |
|---|---|
| **… no se ve en la pantalla** | Se queda lo que había. GO sigue como siempre |
| **No está la pantalla de la proyección** | Se desconectó. La imagen vuelve sola con ella, y nunca pasa a tu pantalla |
| La imagen se va un instante y vuelve | La proyección falló y arrancó otra vez |

Después de un fallo de todo el programa, una imagen vuelve a la pantalla. Un vídeo no: pulsa GO.

## Para que vaya bien {#so-that-it-goes-well}

- Ensaya con el proyector de verdad y su cable.
- Usa vídeos no más grandes que el proyector: 1080 líneas bastan para casi todos. **Altura máxima
  de un vídeo**, en los ajustes, reduce los mayores, pero igualmente hay que leerlos.
- En los ajustes del sistema, apaga las notificaciones y el salvapantallas.
- Las teclas del espectáculo también funcionan en la proyección, si el teclado acaba ahí.

En un teléfono o una tableta no se proyecta nada: un vídeo solo suena.
