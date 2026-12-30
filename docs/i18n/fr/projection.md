# Images et vidéos

Avec un projecteur, un seul GO amène le son et l'image. Les images, les vidéos et le noir sont des cues de la même liste,
avec le même cue prêt, les mêmes attentes, chaînes, groupes et [panneau](panel.md).

## Avant de commencer {#before-you-start}

1. Branchez le projecteur. Dans les réglages du système, utilisez-le comme **un autre écran**, pas comme une copie du vôtre.
2. Dans **Paramètres**, **Projection**, choisissez cet écran. S'il n'y en a qu'un, choisissez **Une fenêtre, pour répéter**.
3. Pour les vidéos, l'ordinateur a besoin de [FFmpeg](https://ffmpeg.org/download.html), un programme libre qui les lit. Les
   paramètres disent s'il manque. Les images n'en ont pas besoin.

| Système | Comment installer FFmpeg |
|---|---|
| Debian, Ubuntu | Il vient avec le `.deb`. Sinon, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` dans un terminal |
| macOS | `brew install ffmpeg`, avec [Homebrew](https://brew.sh) |

L'écran est propre à chaque ordinateur, et ne voyage pas avec le spectacle. Rien n'est projeté tant que vous n'en avez pas
choisi un. La projection le couvre entièrement, sans pointeur et sans avis.

![Les paramètres de la projection](../../images/guide/projection.png)

## Les ajouter {#adding-them}

**Ajouter**, **Images et vidéos…**, ou déposez les fichiers sur la liste.

| Cue | Ce qu'il fait |
|---|---|
| **Image** | Reste à l'écran jusqu'à ce qu'autre chose prenne sa place. PNG, JPEG, WebP, TIFF, BMP, ou la première image d'un GIF |
| **Vidéo** | Son image à l'écran, et son son par les [sorties](outputs.md). MP4, MKV, MOV, WebM et beaucoup d'autres |
| **Texte à l'écran** | Des mots sur du noir : un titre, une date, ce que dit une chanson |
| **Écran noir** | Laisse l'écran noir |

Une vidéo est un son avec une image : sa [partie, ses fondus et ses boucles](sound.md), son niveau, la pause, **Au GO** et
**Baisser les autres pendant qu'il sonne** fonctionnent de la même façon, et l'image suit. Sans **Projeter son image**, il ne
reste que le son.

Chacun a dans ses détails :

- **À l'écran :** entière, avec du noir autour, ou couvrant l'écran en perdant ses bords.
- **Fondu de l'image :** le temps qu'elle met à entrer par-dessus ce qui était là. Avec 0, elle coupe.
- **À la fin il reste**, dans une vidéo : du noir, ou sa dernière image.

![Les détails d'une image](../../images/guide/picture.png)

### Textes {#texts}

**Ajouter**, **Texte à l'écran**. Écrivez **Ce qu'il dit**, sur autant de lignes que vous
voulez, et choisissez la hauteur des lettres et leur place : en haut, au milieu ou en bas.

- Un texte prend la place de ce qui était à l'écran, sur du noir : il ne se met pas sur une
  image ni sur une vidéo.
- S'il ne tient pas, il est réduit, jamais coupé.
- Pour des titres qui se suivent, utilisez un cue pour chacun et GO. Avec un **fondu**, ils se
  croisent.
- Il est écrit avec les lettres de l'application : latines, grecques et cyrilliques. Essayez-en
  d'autres avant le spectacle.

On ne voit qu'une chose à la fois. La nouvelle n'entre pas avant d'être prête, et ce qui était là reste en attendant.

Un exemple : une image pendant l'entrée du public, une vidéo pour l'orage, et du noir.

1. Image `Forêt.png`.
2. Vidéo `Orage.mp4`, avec un fondu de 2 secondes, qui laisse du noir à la fin.
3. Audio `Pluie.wav`, sans rien à l'écran.
4. Image `Forêt.png`, avec un fondu de 4 secondes.

## Pendant le spectacle {#during-the-show}

Ce qui est projeté est toujours écrit avec ce qui sonne, avec le bouton **Noir**. Le noir n'arrête
pas le son.

**Fondu et arrêt général** et **ARRÊT IMMÉDIAT** laissent aussi l'écran noir. Pour ne finir que la
musique, arrêtez son cue depuis ce qui sonne.

Si quelque chose échoue, le son continue :

| Ce que vous voyez | Ce qui se passe |
|---|---|
| **… n'apparaît pas à l'écran** | Ce qui y était reste. GO continue comme toujours |
| **L'écran de la projection n'est pas là** | Il a été débranché. L'image revient toute seule avec lui, et ne va jamais sur votre écran |
| L'image disparaît un instant et revient | La projection a échoué et a redémarré |

Après une panne de tout le programme, une image revient à l'écran. Une vidéo, non : appuyez sur GO.

## Pour que tout se passe bien {#so-that-it-goes-well}

- Répétez avec le vrai projecteur et son câble.
- Utilisez des vidéos pas plus grandes que le projecteur : 1080 lignes suffisent pour presque tous. **Hauteur maximale d'une
  vidéo**, dans les paramètres, réduit les plus grandes, mais il faut quand même les lire.
- Dans les réglages du système, désactivez les notifications et l'écran de veille.
- Les touches du spectacle marchent aussi dans la projection, si le clavier s'y retrouve.

Sur un téléphone ou une tablette, rien n'est projeté : une vidéo ne fait que sonner.
