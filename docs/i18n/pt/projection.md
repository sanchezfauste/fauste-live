# Imagens e vídeos

Com um projetor, um só GO traz o som e a imagem. As imagens, os vídeos e o preto são cues da mesma lista,
com o mesmo próximo cue, as mesmas esperas, cadeias, grupos e [painel](panel.md).

## Antes de começar {#before-you-start}

1. Ligue o projetor. Nas definições do sistema, use-o como **outro ecrã**, não como cópia do seu.
2. Em **Definições**, **Projeção**, escolha esse ecrã. Se só houver um, escolha **Uma janela, para
   ensaiar**.
3. Para os vídeos, o computador precisa do [FFmpeg](https://ffmpeg.org/download.html), um programa livre
   que os lê. As definições dizem se falta. As imagens não precisam dele.

| Sistema | Como instalar o FFmpeg |
|---|---|
| Debian, Ubuntu | Vem com o `.deb`. Se não, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` num terminal |
| macOS | `brew install ffmpeg`, com o [Homebrew](https://brew.sh) |

O ecrã é de cada computador, e não viaja com o espetáculo. Nada é projetado até escolher um. A projeção
cobre-o todo, sem ponteiro e sem avisos.

![As definições da projeção](../../images/guide/projection.png)

## Adicioná-los {#adding-them}

**Adicionar**, **Imagens e vídeos…**, ou largue os ficheiros na lista.

| Cue | O que faz |
|---|---|
| **Imagem** | Fica no ecrã até outra coisa tomar o seu lugar. PNG, JPEG, WebP, TIFF, BMP, ou a primeira imagem de um GIF |
| **Vídeo** | A sua imagem no ecrã, e o seu som pelas [saídas](outputs.md). MP4, MKV, MOV, WebM e muitos outros |
| **Texto no ecrã** | Palavras sobre preto: um título, uma data, o que diz uma canção |
| **Ecrã a preto** | Deixa o ecrã a preto |

Um vídeo é um som com imagem: a sua [parte, os fades e os loops](sound.md), o nível, a pausa, **No GO** e
**Baixar os outros enquanto soa** funcionam da mesma forma, e a imagem acompanha. Sem **Projetar a sua
imagem** fica só o seu som.

Cada um tem nos seus detalhes:

- **No ecrã:** inteira, com preto à volta, ou a cobrir o ecrã e a perder as margens.
- **Fade da imagem:** quanto demora a entrar sobre o que lá estava. Com 0, corta.
- **No fim fica**, num vídeo: preto, ou a sua última imagem.

![Os detalhes de uma imagem](../../images/guide/picture.png)

### Textos {#texts}

**Adicionar**, **Texto no ecrã**. Escreva **O que diz**, em tantas linhas quantas quiser, e
escolha a altura das letras e onde fica: em cima, no centro ou em baixo.

- Um texto toma o lugar do que estava no ecrã, sobre preto: não fica por cima de uma imagem nem
  de um vídeo.
- Se não couber, fica mais pequeno; nunca é cortado.
- Para títulos que se seguem uns aos outros, use um cue para cada um e GO. Com um **fade**
  cruzam-se.
- Escreve-se com as letras da aplicação: latinas, gregas e cirílicas. Experimente outras antes
  do espetáculo.

Vê-se uma só coisa de cada vez. A nova não entra até estar pronta, e entretanto fica o que lá estava.

Um exemplo: uma imagem enquanto o público entra, um vídeo para a tempestade, e preto.

1. Imagem `Floresta.png`.
2. Vídeo `Tempestade.mp4`, com um fade de 2 segundos, que no fim deixa preto.
3. Áudio `Chuva.wav`, sem nada no ecrã.
4. Imagem `Floresta.png`, com um fade de 4 segundos.

## Durante o espetáculo {#during-the-show}

O que é projetado está sempre escrito com o que soa, com o botão **Preto**. O preto não para o
som.

**Fade e parar tudo** e **PARAR JÁ** também deixam o ecrã a preto. Para acabar só a música, pare o
seu cue a partir do que soa.

Se algo falhar, o som continua:

| O que vê | O que acontece |
|---|---|
| **… não se vê no ecrã** | Fica o que lá estava. O GO continua como sempre |
| **O ecrã da projeção não está ligado** | Foi desligado. A imagem volta sozinha com ele, e nunca passa para o seu ecrã |
| A imagem desaparece um instante e volta | A projeção falhou e iniciou de novo |

Depois de uma falha de todo o programa, uma imagem volta ao ecrã. Um vídeo não: prima GO.

## Para que corra bem {#so-that-it-goes-well}

- Ensaie com o projetor verdadeiro e o seu cabo.
- Use vídeos que não sejam maiores do que o projetor: 1080 linhas chegam para quase todos. **Altura máxima
  de um vídeo**, nas definições, reduz os maiores, mas é preciso lê-los na mesma.
- Nas definições do sistema, desligue as notificações e a proteção de ecrã.
- As teclas do espetáculo também funcionam na projeção, se o teclado lá for parar.

Num telefone ou num tablet nada é projetado: um vídeo só soa.
