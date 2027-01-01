# A parte de um som

Nos detalhes de um cue de áudio, **Configurar…** abre a sua janela, com a sua forma de onda.
Arraste as marcas ou escreva os tempos. A roda, ou dois dedos num ecrã tátil, aproxima a forma de onda, e **Ver inteira**
repõe-na.

![A janela de um cue de áudio: um loop sobre a forma de onda, e a linha do seu nível](../../images/guide/cue-window.png)

## Início, fim e fades {#start-end-and-fades}

- **Início** e **Fim** escolhem o que se ouve do ficheiro. O ficheiro nunca muda.
- O **Fade de entrada** conta a partir do início, e o **Fade de saída** acaba no fim.

Se o cue já está a soar, as alterações ouvem-se da próxima vez que for disparado.

## O nível dentro de um som {#the-level-inside-a-sound}

Com pontos sobre a forma de onda, o nível segue a cena sem mais cues: a música baixa enquanto
falam e sobe depois.

- Faça **duplo clique** na forma de onda, ou prima **Adicionar um ponto**, e arraste-o. Em cima
  são 0 dB e em baixo é silêncio.
- Por baixo, cada ponto tem o seu momento e o seu nível em números, e a cruz remove-o.
- Entre dois pontos o nível vai em linha reta. Antes do primeiro e depois do último fica como
  eles: um só ponto baixa todo o som.

Só baixa a partir do nível do cue, por isso o que [igualou](#match-levels) continua seguro. Os
pontos são do ficheiro: num loop, cada passagem volta a tê-los.

## Loops {#loops}

**Adicionar um loop** repete o que está entre o seu início e o seu fim, sem falhas, um número
de passagens ou **até se sair dele**.

Um cue pode ter vários loops, um a seguir ao outro: a estrofe até o ator entrar, e depois o
refrão até ele se sentar. O primeiro loop ocupa toda a parte, por isso encurte-o antes de
adicionar outro. Ouvem-se por ordem e nenhum se sobrepõe a outro. Um cue toca até 16.

Para sair, prima **Sair do loop** no cue, em baixo, no que soa, ou prepare um cue de **Saída do
loop** para o GO disparar. A passagem em curso acaba e o som continua com o que vem depois do
loop, até ao seguinte se houver outro. Cada ordem sai de um loop: o que soa, ou o seguinte. É
assim que a música espera por um ator e mesmo assim acaba como foi composta. Para fazer entrar
o próximo cue com o mesmo GO, use [a repetição até ao GO](cues.md#music-that-waits).

Um cue que repete toda a sua parte não tem fade no fim de cada passagem, para se ligar ao seu início.

## Aparar silêncios {#trim-silences}

**Aparar silêncios** move o início e o fim para onde o ficheiro soa. Está nos detalhes de um cue de
áudio e na sua parte, nos detalhes de uma cena para todos os seus cues, e no menu do espetáculo
para todos. Só torna a parte mais curta e nunca corta um loop. **Anular** repõe tudo,
também todos de uma vez.

## Igualar níveis {#match-levels}

**Igualar o nível**, nos mesmos sítios, dá a cada cue o nível com que soa tão alto como os outros,
tal como se ouve o volume e não como medem os seus picos. O que conta é a parte que o cue
reproduz. Nenhum pico passa do máximo digital, por isso um cue com picos altos pode ficar mais
baixo. Um som com menos de 0,4 segundos, ou em silêncio, fica como está.

Os áudios que **adiciona** são igualados sozinhos, em Ensaio, um momento depois de entrarem. Um
nível que já escolheu não é mudado, nem os cues de um espetáculo que abre. Para os adicionar a 0
dB, desative-o em **Definições**.

É um ponto de partida: um trovão e um sussurro não deviam soar igualmente alto. Iguale-os, e
depois baixe de ouvido os que devem ficar atrás. Quão alto, e o que conta como silêncio, está em
**Definições**.

![As definições do que se apara e se iguala](../../images/guide/matching.png)

## Os faders {#the-faders}

Arraste o botão, a partir de qualquer ponto do fader: move-se consigo a partir de onde estava, e
premir sem arrastar não muda nada. Para nos extremos e em 0 dB. **Ctrl** ou **Shift** tornam-no
dez vezes mais fino, dois cliques no botão levam-no de volta a 0 dB, e o número ao lado pode ser
escrito.

## Ficheiros com mais de dois canais {#files-with-more-than-two-channels}

Uma gravação pode ter cada instrumento num canal próprio. Na janela do cue, em **Nível e saídas**,
marque **Escolher os canais do ficheiro** e diga quais vão para o **Esquerdo** e quais para o
**Direito**. Para ouvir um ao meio, marque-o dos dois lados. Vários num lado somam-se, por isso
baixe o nível do cue se for demasiado.

Sem escolha, o ficheiro é reduzido a estéreo. Para enviar cada canal para a sua saída, adicione
o ficheiro uma vez por cada uma, escolha o canal e a saída em cada cue, e dispare-os juntos com
um grupo.

## Baixar os outros {#lowering-the-others}

Para uma voz sobre uma música, abra a janela do cue que **fala** e marque **Baixar os outros
enquanto soa**, em **O que faz aos outros**. Diga quanto, quanto demoram a baixar, e quanto a
voltar.

Afeta tudo o que soa e tudo o que começar entretanto, e acaba quando o cue acaba ou é parado.
Dois cues que baixam não se baixam um ao outro, e com vários ao mesmo tempo conta o que baixa
mais. Os fades da música continuam por baixo.

## Ouvir enquanto prepara {#listening-while-you-prepare}

Em modo **Ensaio**, um clique na forma de onda, ou no progresso de um cue que soa,
leva-o até lá.
