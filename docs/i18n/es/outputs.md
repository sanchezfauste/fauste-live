# Las salidas

Un espectáculo tiene una o más **salidas** con nombre: *Principal*, *Efectos*,
*Escenario*. Uno nuevo tiene una, en estéreo. **Salidas**, en la barra, las añade
y las asigna.

- En los detalles de cada cue eliges cuánto va a cada salida.
- En **Salidas** eliges por qué dispositivo y canales sale cada una **en este
  ordenador**.

Así el espectáculo no depende de la tarjeta de sonido. En otro teatro solo hay que
volver a asignar las salidas, y los cues se quedan como están. Para tener la
música y los efectos en canales distintos de una mesa, crea dos salidas y
asígnalas a los canales 1–2 y 3–4 de la tarjeta.

Una salida sin asignar suena por el dispositivo del sistema, así que un
espectáculo se abre en cualquier sitio y no se pierde nada.

![Las salidas de un espectáculo](../../images/guide/outputs.png)

## Un cue en varias salidas {#a-cue-in-several-outputs}

En los detalles de un cue de audio, elige sus salidas. Cada una tiene:

- su **nivel**, cuando el espectáculo tiene más de una;
- su **balance**, si tiene dos lados: hacia un lado, el otro baja. Con dos clics vuelve al
  centro.

![El nivel y las salidas de un cue](../../images/guide/cue-outputs.png)

## Mover un sonido {#moving-a-sound}

Un cue de **Fundido** también puede cambiar las **salidas** de un cue que suena, cada una con
su nivel y su balance: un coche que cruza el escenario, o una música que va de la sala a una
radio del decorado.

1. Añade un **Fundido** para el sonido y elige su duración.
2. En **Salidas que cambian**, elige las que se mueven. Para llevar el sonido de un sitio a
   otro, pon la primera a -∞ y la segunda a 0 dB.
3. Desmarca **Cambiar el nivel del cue** si solo cambian las salidas, y **Pararlo al terminar**
   si sigue sonando.

![Los detalles de un fundido](../../images/guide/fade.png)

Lo que no eliges se queda como está. Con **Potencia constante** el sonido es igual de fuerte
por el camino que en los dos extremos.

## El nivel de una salida, y probarla {#the-level-of-an-output-and-trying-it}

Cada salida tiene un **nivel en este ordenador**, por encima del de cada cue. Baja todo el
espectáculo, o solo los efectos, sin tocar un cue: no está en el espectáculo, así que otro teatro
tiene el suyo. También se puede cambiar durante la función, mientras suena.

Es el mismo nivel que el del mezclador.

**Probar** reproduce un tono en esa salida, primero a la izquierda y luego a la derecha: así sabes
que cada altavoz está donde debe. Funciona en Ensayo, y cualquiera de las paradas lo termina. Su
nivel y su duración están en **Ajustes**.

## El mezclador {#the-mixer}

**Mezclador**, en la barra, abre una tira por cada salida, una al lado de otra como en una mesa de
mezclas:

- su **fader**, con la escala en decibelios. Arrástralo, púlsalo dos veces para volver a 0 dB o
  escribe la cifra que tiene debajo;
- su **medidor**, y encima el pico más alto hasta ahora. Pulsa esa cifra para volver a empezar;
- **Silenciar**, que calla la salida y conserva su nivel. Mientras está silenciada lo dice la
  parte de abajo de la ventana, y también **Comprobar**.

![El mezclador, con dos salidas](../../images/guide/mixer.png)

Es una ventana que puedes mover, y GO y las teclas siguen funcionando. Se puede usar en Función.
Los niveles y los silencios son de este ordenador, se conservan al cerrar y no están en el
espectáculo.

Los faders y los silencios también se pueden [mover desde un controlador MIDI o por
OSC](control.md#the-mixer).

## Los medidores {#the-meters}

Abajo, en la ventana, cada salida tiene su nivel, en decibelios por debajo de la escala completa,
sobre una regla con más cifras cuanto más espacio hay. La marca blanca mantiene el último pico, y
el número es el más alto hasta ahora. Si se pone rojo, la suma de los cues pasó de la escala
completa y el sonido se recortó: baja esa salida, o los cues que suenan juntos, y pulsa el número
para volver a empezar.

## Escuchar en tus auriculares {#listening-in-your-headphones}

Para oír un cue antes que el público, elige **Tus auriculares** al final de **Salidas**:
otro dispositivo, o canales de la tarjeta que no use ninguna salida, como 3–4. Después
pulsa los auriculares en los detalles de un cue, o bajo su forma de onda, donde un clic lleva
los auriculares a otro momento. Funciona en los dos modos y no mueve nada del espectáculo.

La aplicación nunca lo envía donde suena una salida, ni a otro dispositivo si se
desenchufan los auriculares. **PARAR YA** también lo calla; **Fundir y parar todo**, no.

La misma tarjeta puede salir dos veces en la lista, una a través del sistema y otra
directa, y la aplicación no puede saber que es la misma. Pruébalo antes de que entre el
público.

## Varios dispositivos {#several-devices}

Las salidas pueden estar en dispositivos distintos a la vez. Cada uno tiene su
propio reloj, y dos sonidos largos pueden separarse. Lo que deba ir junto debería
usar un solo dispositivo.

## Qué dispositivo elegir {#which-device-to-choose}

El sistema de sonido del ordenador añade un retardo a los dispositivos que
comparte, y el Bluetooth añade mucho más. **Salidas** dice cuánto añade cada uno,
en ámbar si es mucho. Para que GO responda al momento, usa una tarjeta de sonido
con cable y, si la lista la ofrece, su entrada directa o exclusiva.
