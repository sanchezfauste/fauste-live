# As saídas

Um espetáculo tem uma ou mais **saídas** com um nome: *Principal*, *Efeitos*, *Palco*. Um
espetáculo novo tem uma, em estéreo. **Saídas**, na barra, adiciona-as e atribui-as.

- Nos detalhes de cada cue escolhe quanto dele vai para cada saída.
- Em **Saídas** escolhe por que dispositivo e canais sai cada saída **neste
  computador**.

Assim o espetáculo não depende da placa de som. Noutro teatro só tem de atribuir de novo as
saídas, e os cues ficam como estão. Para usar uma mesa de mistura com a música e os efeitos em
canais diferentes, faça duas saídas e atribua-as aos canais 1–2 e 3–4 da placa.

Uma saída não atribuída soa no dispositivo do sistema, por isso um espetáculo abre em qualquer
lado e nada se perde.

![As saídas de um espetáculo](../../images/guide/outputs.png)

## Um cue em várias saídas {#a-cue-in-several-outputs}

Nos detalhes de um cue de áudio, escolha as suas saídas. Cada uma tem:

- o seu **nível**, quando o espetáculo tem mais do que uma;
- o seu **balanço**, se tiver dois lados: para um lado, o outro baixa. Com dois cliques volta
  ao centro.

![O nível e as saídas de um cue](../../images/guide/cue-outputs.png)

## Mover um som {#moving-a-sound}

Um cue de **Fade** também pode mudar as **saídas** de um cue que soa, cada uma com o seu nível
e o seu balanço: um carro que atravessa o palco, ou uma música que vai da sala para um rádio do
cenário.

1. Adicione um **Fade** para o som e escolha a sua duração.
2. Em **Saídas que mudam**, escolha as que se movem. Para levar o som de um sítio para outro,
   ponha a primeira a -∞ e a segunda a 0 dB.
3. Desmarque **Alterar o nível do cue** se só mudarem as saídas, e **Pará-lo no fim** se
   continuar a soar.

![Os detalhes de um fade](../../images/guide/fade.png)

O que não escolher fica como está. Com **Potência constante** o som é tão forte pelo caminho
como nos dois extremos.

## O nível de uma saída, e testá-la {#the-level-of-an-output-and-trying-it}

Cada saída tem um **nível neste computador**, por cima do de cada cue. Baixe todo o espetáculo,
ou só os efeitos, sem tocar num cue: não está no espetáculo, por isso outro teatro tem o seu.
Também pode ser mudado durante o espetáculo, enquanto soa.

É o mesmo nível que o do misturador.

**Testar** faz soar um tom nessa saída, à esquerda e depois à direita: assim sabe que cada
altifalante está onde deve. Funciona no ensaio, e qualquer das paragens termina-o. O seu nível e
a sua duração estão em **Definições**.

## O misturador {#the-mixer}

**Misturador**, na barra, abre uma tira para cada saída, lado a lado como numa mesa de mistura:

- o seu **fader**, com a escala em decibéis. Arraste-o, prima-o duas vezes para voltar a 0 dB ou
  escreva o número que tem por baixo;
- o seu **medidor**, e por cima o pico mais alto até agora. Prima esse número para recomeçar;
- **Silenciar**, que cala a saída e mantém o seu nível. Enquanto está silenciada, a parte de baixo
  da janela di-lo, e **Verificar** também.

![O misturador, com duas saídas](../../images/guide/mixer.png)

É uma janela que pode mover, e o GO e as teclas continuam a funcionar. Pode ser usada em
Espetáculo. Os níveis e os silêncios são deste computador, mantêm-se ao fechar e não estão no
espetáculo.

Os faders e os silêncios também podem ser [movidos a partir de um controlador MIDI ou por
OSC](control.md#the-mixer).

## Os medidores {#the-meters}

Em baixo, na janela, cada saída tem o seu nível, em decibéis abaixo do máximo digital, sobre uma
régua com tantos mais números quanto mais espaço há. A marca branca mantém o último pico, e o
número é o mais alto até agora. Se ficar vermelho, a soma dos cues passou do máximo e o som foi
cortado: baixe essa saída, ou os cues que soam juntos, e prima o número para recomeçar.

## Ouvir nos auscultadores {#listening-in-your-headphones}

Para ouvir um cue antes do público, escolha **Os seus auscultadores** no fim de **Saídas**: outro
dispositivo, ou canais da placa que nenhuma saída use, como 3–4. Depois prima os auscultadores
nos detalhes de um cue, ou por baixo da sua forma de onda, onde um clique leva os auscultadores
para outro momento. Funciona nos dois modos, e não move nada do espetáculo.

A aplicação nunca o envia para onde soa uma saída, nem para outro dispositivo se os
auscultadores forem desligados. **PARAR JÁ** também o silencia; **Fade e parar tudo** não.

A mesma placa pode aparecer duas vezes na lista, uma através do sistema e outra diretamente, e a
aplicação não pode saber que é a mesma. Teste antes de o público entrar.

## Vários dispositivos {#several-devices}

As saídas podem estar em dispositivos diferentes ao mesmo tempo. Cada dispositivo tem o seu
relógio, por isso dois sons longos podem afastar-se. O que tem de ficar junto deve usar um só
dispositivo.

## Que dispositivo escolher {#which-device-to-choose}

O sistema de som do computador acrescenta um atraso aos seus dispositivos partilhados, e o
Bluetooth acrescenta muito mais. **Saídas** diz quanto cada um acrescenta ao GO, em âmbar
se for muito. Para o GO responder de imediato, use uma placa de som com cabo e, se a lista a
oferecer, a sua entrada direta ou exclusiva.
