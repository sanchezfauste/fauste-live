# A parte dun son

Nos detalles dun cue de audio, **Configurar…** abre a súa xanela, coa súa forma de onda. Arrastra
as marcas ou escribe os tempos. A roda, ou dous dedos nunha pantalla táctil, achega a forma de onda, e **Vela enteira** devólvea.

![A xanela dun cue de audio: un bucle sobre a forma de onda, e a liña do seu nivel](../../images/guide/cue-window.png)

## Inicio, final e fundidos {#start-end-and-fades}

- **Inicio** e **Final** escollen o que se oe do ficheiro. O ficheiro nunca cambia.
- O **Fundido de entrada** conta desde o inicio, e o **Fundido de saída** remata no final.

Se o cue xa soa, os cambios óense a próxima vez que se dispara.

## O nivel dentro dun son {#the-level-inside-a-sound}

Con puntos sobre a forma de onda, o nivel segue a escena sen máis cues: a música baixa mentres
falan e sobe despois.

- Fai **dobre clic** na forma de onda, ou preme **Engadir un punto**, e arrástrao. Arriba son 0
  dB e abaixo é silencio.
- Debaixo, cada punto ten o seu momento e o seu nivel en cifras, e a cruz quítao.
- Entre dous puntos o nivel vai en liña recta. Antes do primeiro e despois do último queda coma
  eles: un só punto baixa todo o son.

Só baixa desde o nivel do cue, así que o que [igualaches](#match-levels) segue sendo seguro. Os
puntos son do ficheiro: nun bucle, cada pasada tenos outra vez.

## Bucles {#loops}

**Engadir un bucle** repite o que hai entre o seu inicio e o seu final, sen ningún corte, un
número de pasadas ou **ata que se saia del**.

Un cue pode ter varios bucles, un detrás doutro: a estrofa ata que entra o actor, e logo o
retrouso ata que senta. O primeiro bucle ocupa toda a parte, así que acúrtao antes de engadir
outro. Óense en orde e ningún pasa por riba doutro. Un cue toca ata 16.

Para saír, preme **Saír do bucle** no cue, abaixo, no que soa, ou prepara un cue de **Saída do
bucle** para que o dispare GO. A pasada en curso remata e o son segue co que vai despois do
bucle, ata o seguinte se hai outro. Cada orde sae dun bucle: o que soa, ou o seguinte. Así a
música agarda por un actor e aínda así remata como se compuxo. Para que entre o cue seguinte co
mesmo GO, usa [a repetición ata o GO](cues.md#music-that-waits).

Un cue que repite toda a súa parte non ten fundido ao final de cada pasada, para que enlace co seu
inicio.

## Recortar silencios {#trim-silences}

**Recortar silencios** move o inicio e o final a onde soa o ficheiro. Está nos detalles dun cue de
audio e na súa parte, nos detalles dunha escena para todos os seus cues, e no menú do
espectáculo para todos. Só fai a parte máis curta e nunca corta un bucle. **Desfacer**
déixao como estaba, tamén todos á vez.

## Igualar niveis {#match-levels}

**Igualar o nivel**, nos mesmos lugares, dálle a cada cue o nivel co que soa tan forte como os
outros, tal como se oe a sonoridade e non como miden os seus picos. O que conta é a parte que
o cue reproduce. Ningún pico pasa do máximo dixital, así que un cue con picos altos pode
quedar máis baixo. Un son de menos de 0,4 segundos, ou en silencio, déixase como está.

Os audios que **engades** iguálanse sós, en Ensaio, un momento despois de entrar. Non se toca un
nivel que xa escolliches, nin os cues dun espectáculo que abres. Para engadilos a 0 dB, desactívao
en **Configuración**.

É un punto de partida: un trono e un murmurio non deberían soar igual de fortes. Iguálaos, e
despois baixa de oído os que van detrás. Canto de forte, e que conta como silencio, está en
**Configuración**.

![A configuración do que se recorta e se iguala](../../images/guide/matching.png)

## Os faders {#the-faders}

Arrastra o mando, desde calquera punto do fader: móvese contigo desde onde estaba, e unha
pulsación soa non cambia nada. Detense nos extremos e en 0 dB. **Ctrl** ou **Maiús** fano dez
veces máis fino, dous clics no mando devólveno a 0 dB, e a cifra do lado pódese escribir.

## Ficheiros con máis de dúas canles {#files-with-more-than-two-channels}

Unha gravación pode ter cada instrumento nunha canle propia. Na xanela do cue, en **Nivel e
saídas**, marca **Escoller as canles do ficheiro** e di cales van á **Esquerda** e cales á
**Dereita**. Para oír unha no medio, márcaa nos dous lados. Varias nun lado súmanse, así que baixa
o nivel do cue se é demasiado.

Sen escoller nada, o ficheiro redúcese a estéreo. Para enviar cada canle á súa saída, engade o
ficheiro unha vez por cada unha, escolle a canle e a saída de cada cue, e dispáraos xuntos cun
grupo.

## Baixar os outros {#lowering-the-others}

Para unha voz sobre unha música, abre a xanela do cue que **fala** e marca **Baixar os outros
mentres soa**, en **Que fai cos demais**. Di canto, canto tardan en baixar e canto en volver.

Afecta a todo o que soa e a todo o que empece mentres tanto, e remata cando o cue acaba ou se
para. Dous cues que baixan non se baixan un ao outro, e con varios á vez conta o que máis
baixa. Os fundidos da música seguen por debaixo.

## Escoitar mentres preparas {#listening-while-you-prepare}

En modo **Ensaio**, un clic na forma de onda, ou no progreso dun cue que soa, lévao
alí.
