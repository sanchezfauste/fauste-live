# As saídas

Un espectáculo ten unha ou máis **saídas** cun nome: *Principal*, *Efectos*, *Escenario*. Un
espectáculo novo ten unha, en estéreo. **Saídas**, na barra, engádeas e asígnaas.

- Nos detalles de cada cue escolles canto del vai a cada saída.
- En **Saídas** escolles por que dispositivo e canles sae cada saída **neste
  ordenador**.

Así o espectáculo non depende da tarxeta de son. Noutro teatro só tes que asignar de novo as
saídas, e os cues quedan como están. Para usar unha mesa de mesturas coa música e os efectos
en canles distintas, fai dúas saídas e asígnaas ás canles 1–2 e 3–4 da tarxeta.

Unha saída sen asignar soa no dispositivo do sistema, así que un espectáculo ábrese en
calquera sitio e non se perde nada.

![As saídas dun espectáculo](../../images/guide/outputs.png)

## Un cue en varias saídas {#a-cue-in-several-outputs}

Nos detalles dun cue de audio, elixe as súas saídas. Cada unha ten:

- o seu **nivel**, cando o espectáculo ten máis dunha;
- o seu **balance**, se ten dous lados: cara a un lado, o outro baixa. Con dous clics volve ao
  centro.

![O nivel e as saídas dun cue](../../images/guide/cue-outputs.png)

## Mover un son {#moving-a-sound}

Un cue de **Fundido** tamén pode cambiar as **saídas** dun cue que soa, cada unha co seu nivel
e o seu balance: un coche que cruza o escenario, ou unha música que vai da sala a unha radio do
decorado.

1. Engade un **Fundido** para o son e elixe a súa duración.
2. En **Saídas que cambian**, elixe as que se moven. Para levar o son dun sitio a outro, pon a
   primeira a -∞ e a segunda a 0 dB.
3. Desmarca **Cambiar o nivel do cue** se só cambian as saídas, e **Paralo ao final** se segue
   soando.

![Os detalles dun fundido](../../images/guide/fade.png)

O que non elixes queda como está. Con **Potencia constante** o son é igual de forte polo camiño
ca nos dous extremos.

## O nivel dunha saída, e probala {#the-level-of-an-output-and-trying-it}

Cada saída ten un **nivel neste ordenador**, por riba do de cada cue. Baixa todo o
espectáculo, ou só os efectos, sen tocar ningún cue: non está no espectáculo, así que outro
teatro ten o seu. Tamén se pode cambiar durante a función, mentres soa.

É o mesmo nivel que o do mesturador.

**Probala** fai soar un ton nesa saída, á esquerda e despois á dereita: así sabes que cada
altofalante está onde debe. Funciona no ensaio, e calquera das paradas remátao. O seu nivel e
a súa duración están en **Configuración**.

## O mesturador {#the-mixer}

**Mesturador**, na barra, abre unha tira por cada saída, unha ao lado doutra como nunha mesa de
mesturas:

- o seu **fader**, coa escala en decibelios. Arrástrao, prémeo dúas veces para volver a 0 dB ou
  escribe a cifra que ten debaixo;
- o seu **medidor**, e enriba o pico máis alto ata agora. Preme esa cifra para empezar de novo;
- **Silenciar**, que cala a saída e conserva o seu nivel. Mentres está silenciada dio a parte de
  abaixo da xanela, e tamén **Comprobar**.

![O mesturador, con dúas saídas](../../images/guide/mixer.png)

É unha xanela que podes mover, e GO e as teclas seguen funcionando. Pódese usar en Función. Os
niveis e os silencios son deste ordenador, consérvanse ao pechar e non están no espectáculo.

Os faders e os silencios tamén se poden [mover desde un controlador MIDI ou por
OSC](control.md#the-mixer).

## Os medidores {#the-meters}

Abaixo, na xanela, cada saída ten o seu nivel, en decibelios por debaixo do máximo dixital, sobre
unha regra con máis cifras canto máis espazo hai. A marca branca mantén o último pico, e a cifra é
o máis alto ata agora. Se se pon vermella, a suma dos cues pasou do máximo e o son recortouse:
baixa esa saída, ou os cues que soan xuntos, e preme a cifra para empezar de novo.

## Escoitar nos auriculares {#listening-in-your-headphones}

Para oír un cue antes que o público, escolle **Os teus auriculares** ao final de
**Saídas**: outro dispositivo, ou canles da tarxeta que ningunha saída use, como 3–4.
Despois preme os auriculares nos detalles dun cue, ou debaixo da súa forma de onda, onde un
clic leva os auriculares a outro momento. Funciona nos dous modos, e non move nada do
espectáculo.

A aplicación nunca o envía a onde soa unha saída, nin a outro dispositivo se se desenchufan os
auriculares. **PARAR XA** tamén o silencia; **Fundido e parar todo** non.

A mesma tarxeta pode aparecer dúas veces na lista, unha a través do sistema e outra
directamente, e a aplicación non pode saber que é a mesma. Próbao antes de que entre o
público.

## Varios dispositivos {#several-devices}

As saídas poden estar en dispositivos distintos á vez. Cada dispositivo ten o seu reloxo, así
que dous sons longos poden separarse. O que teña que ir xunto debe usar un só dispositivo.

## Que dispositivo escoller {#which-device-to-choose}

O sistema de son do ordenador engade un atraso aos seus dispositivos compartidos, e o
Bluetooth engade moito máis. **Saídas** di canto engade cada un a GO, en ámbar se é
moito. Para que GO responda no instante, usa unha tarxeta de son con cable e, se a lista a
ofrece, a súa entrada directa ou exclusiva.
