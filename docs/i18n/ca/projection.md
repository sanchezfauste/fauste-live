# Imatges i vídeos

Amb un projector, un sol GO porta el so i la imatge. Les imatges, els vídeos i el negre són cues de
la mateixa llista, amb el mateix cue preparat, les mateixes esperes, cadenes, grups i
[panell](panel.md).

## Abans de començar {#before-you-start}

1. Connecta el projector. A la configuració del sistema, fes-lo servir com **una altra pantalla**, no
   com a còpia de la teva.
2. A **Configuració**, **Projecció**, tria aquella pantalla. Si només n'hi ha una, tria **Una
   finestra, per assajar**.
3. Per als vídeos, l'ordinador necessita [FFmpeg](https://ffmpeg.org/download.html), un programa
   lliure que els llegeix. La configuració diu si falta. Les imatges no el necessiten.

| Sistema | Com s'instal·la FFmpeg |
|---|---|
| Debian, Ubuntu | Ve amb el `.deb`. Si no, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` en un terminal |
| macOS | `brew install ffmpeg`, amb [Homebrew](https://brew.sh) |

La pantalla és de cada ordinador, i no viatja amb l'espectacle. No es projecta res fins que en tries
una. La projecció la cobreix tota, sense punter i sense avisos.

![La configuració de la projecció](../../images/guide/projection.png)

## Afegir-ne {#adding-them}

**Afegeix**, **Imatges i vídeos…**, o deixa anar els fitxers a la llista.

| Cue | Què fa |
|---|---|
| **Imatge** | Es queda a la pantalla fins que una altra cosa n'ocupa el lloc. PNG, JPEG, WebP, TIFF, BMP, o la primera imatge d'un GIF |
| **Vídeo** | La seva imatge a la pantalla, i el seu so per les [sortides](outputs.md). MP4, MKV, MOV, WebM i molts altres |
| **Text a la pantalla** | Paraules sobre negre: un títol, una data, el que diu una cançó |
| **Pantalla en negre** | Deixa la pantalla en negre |

Un vídeo és un so amb imatge: la seva [part, els fosos i els bucles](sound.md), el nivell, la pausa,
**Al GO** i **Abaixa els altres mentre sona** funcionen igual, i la imatge els segueix. Sense
**Projecta'n la imatge** només en queda el so.

Cadascun té als seus detalls:

- **A la pantalla:** sencera, amb negre al voltant, o cobrint la pantalla i perdent-ne les vores.
- **Fos de la imatge:** quant triga a entrar sobre el que hi havia. Amb 0, talla.
- **En acabar hi queda**, en un vídeo: negre, o la seva última imatge.

![Els detalls d'una imatge](../../images/guide/picture.png)

### Textos {#texts}

**Afegeix**, **Text a la pantalla**. Escriu **El que diu**, en tantes línies com vulguis, i
tria l'alçada de les lletres i on va: a dalt, al mig o a baix.

- Un text ocupa el lloc del que hi havia a la pantalla, sobre negre: no va a sobre d'una imatge
  ni d'un vídeo.
- Si no hi cap, es fa més petit; mai no es talla.
- Per a títols que van l'un darrere l'altre, fes servir un cue per a cadascun i GO. Amb un
  **fos** es creuen.
- S'escriu amb les lletres de l'aplicació: llatines, gregues i ciríl·liques. Prova'n d'altres
  abans de la funció.

Es veu una sola cosa alhora. La nova no entra fins que està a punt, i mentrestant s'hi queda el que
hi havia.

Un exemple: una imatge mentre entra el públic, un vídeo per a la tempesta, i negre.

1. Imatge `Bosc.png`.
2. Vídeo `Tempesta.mp4`, amb un fos de 2 segons, que en acabar deixa negre.
3. Àudio `Pluja.wav`, sense res a la pantalla.
4. Imatge `Bosc.png`, amb un fos de 4 segons.

## Durant la funció {#during-the-show}

El que es projecta està sempre escrit amb el que sona, amb el botó **Negre**. El negre no atura el
so.

**Fos i atura-ho tot** i **ATURA ARA** també deixen la pantalla en negre. Per acabar només la
música, atura el seu cue des del que sona.

Si alguna cosa falla, el so continua:

| Què veus | Què passa |
|---|---|
| **… no es veu a la pantalla** | S'hi queda el que hi havia. GO continua com sempre |
| **No hi ha la pantalla de la projecció** | S'ha desconnectat. La imatge hi torna sola, i no va mai a la teva pantalla |
| La imatge marxa un instant i torna | La projecció ha fallat i s'ha tornat a engegar |

Després d'una fallada de tot el programa, una imatge torna a la pantalla. Un vídeo no: prem GO.

## Perquè vagi bé {#so-that-it-goes-well}

- Assaja amb el projector de debò i el seu cable.
- Fes servir vídeos no més grans que el projector: 1080 línies n'hi ha prou per a gairebé tots.
  **Alçada màxima d'un vídeo**, a la configuració, redueix els més grans, però igualment s'han de
  llegir.
- A la configuració del sistema, apaga les notificacions i l'estalvi de pantalla.
- Les tecles de l'espectacle també funcionen a la projecció, si el teclat hi va a parar.

En un telèfon o una tauleta no es projecta res: un vídeo només sona.
