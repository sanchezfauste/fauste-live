# Imaxes e vídeos

Cun proxector, un só GO trae o son e a imaxe. As imaxes, os vídeos e o negro son cues da mesma lista,
co mesmo cue preparado, as mesmas esperas, cadeas, grupos e [panel](panel.md).

## Antes de empezar {#before-you-start}

1. Conecta o proxector. Na configuración do sistema, úsao como **outra pantalla**, non como copia da
   túa.
2. En **Configuración**, **Proxección**, escolle esa pantalla. Se só hai unha, escolle **Unha xanela,
   para ensaiar**.
3. Para os vídeos, o ordenador precisa [FFmpeg](https://ffmpeg.org/download.html), un programa libre
   que os le. A configuración di se falta. As imaxes non o precisan.

| Sistema | Como instalar FFmpeg |
|---|---|
| Debian, Ubuntu | Vén co `.deb`. Se non, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` nun terminal |
| macOS | `brew install ffmpeg`, con [Homebrew](https://brew.sh) |

A pantalla é de cada ordenador, e non viaxa co espectáculo. Non se proxecta nada ata que escolles
unha. A proxección cóbrea enteira, sen punteiro e sen avisos.

![A configuración da proxección](../../images/guide/projection.png)

## Engadilos {#adding-them}

**Engadir**, **Imaxes e vídeos…**, ou solta os ficheiros na lista.

| Cue | Que fai |
|---|---|
| **Imaxe** | Queda na pantalla ata que outra cousa ocupa o seu lugar. PNG, JPEG, WebP, TIFF, BMP, ou a primeira imaxe dun GIF |
| **Vídeo** | A súa imaxe na pantalla, e o seu son polas [saídas](outputs.md). MP4, MKV, MOV, WebM e moitos outros |
| **Texto na pantalla** | Palabras sobre negro: un título, unha data, o que di unha canción |
| **Pantalla en negro** | Deixa a pantalla en negro |

Un vídeo é un son con imaxe: a súa [parte, os fundidos e os bucles](sound.md), o nivel, a pausa, **Co
GO** e **Baixar os outros mentres soa** funcionan igual, e a imaxe séguea. Sen **Proxectar a súa
imaxe** só queda o seu son.

Cada un ten nos seus detalles:

- **Na pantalla:** enteira, con negro arredor, ou cubrindo a pantalla e perdendo os bordos.
- **Fundido da imaxe:** canto tarda en entrar sobre o que había. Con 0, corta.
- **Ao rematar queda**, nun vídeo: negro, ou a súa última imaxe.

![Os detalles dunha imaxe](../../images/guide/picture.png)

### Textos {#texts}

**Engadir**, **Texto na pantalla**. Escribe **O que di**, en tantas liñas como queiras, e elixe
a altura das letras e onde vai: arriba, no centro ou abaixo.

- Un texto ocupa o lugar do que había na pantalla, sobre negro: non vai enriba dunha imaxe nin
  dun vídeo.
- Se non cabe, faise máis pequeno; nunca se corta.
- Para títulos que van un detrás doutro, usa un cue para cada un e GO. Cun **fundido**
  crúzanse.
- Escríbese coas letras da aplicación: latinas, gregas e cirílicas. Proba outras antes da
  función.

Vese unha soa cousa á vez. A nova non entra ata que está lista, e mentres queda o que había.

Un exemplo: unha imaxe mentres entra o público, un vídeo para a tormenta, e negro.

1. Imaxe `Bosque.png`.
2. Vídeo `Tormenta.mp4`, cun fundido de 2 segundos, que ao rematar deixa negro.
3. Audio `Chuvia.wav`, sen nada na pantalla.
4. Imaxe `Bosque.png`, cun fundido de 4 segundos.

## Durante a función {#during-the-show}

O que se proxecta está sempre escrito co que soa, co botón **Negro**. O negro non para o son.

**Fundido e parar todo** e **PARAR XA** tamén deixan a pantalla en negro. Para rematar só a
música, para o seu cue desde o que soa.

Se algo falla, o son segue:

| Que ves | Que pasa |
|---|---|
| **… non se ve na pantalla** | Queda o que había. GO segue como sempre |
| **Non está a pantalla da proxección** | Desconectouse. A imaxe volve soa con ela, e nunca pasa á túa pantalla |
| A imaxe vaise un instante e volve | A proxección fallou e iniciouse outra vez |

Despois dun fallo de todo o programa, unha imaxe volve á pantalla. Un vídeo non: preme GO.

## Para que vaia ben {#so-that-it-goes-well}

- Ensaia co proxector de verdade e o seu cable.
- Usa vídeos non máis grandes ca o proxector: 1080 liñas abondan para case todos. **Altura máxima dun
  vídeo**, na configuración, reduce os maiores, pero igualmente hai que lelos.
- Na configuración do sistema, apaga as notificacións e o protector de pantalla.
- As teclas do espectáculo tamén funcionan na proxección, se o teclado acaba alí.

Nun teléfono ou nunha tableta non se proxecta nada: un vídeo só soa.
