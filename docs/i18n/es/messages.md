# Luces y otros equipos

Un cue puede enviar un mensaje a otro equipo: una mesa de luces, una mesa de sonido u otro
programa. Así, un solo GO trae el sonido, la imagen y la luz.

Fauste Live no controla las luces. Le dice a tu mesa qué hacer, como pasar a su siguiente cue,
y tu mesa tiene que estar preparada para oírlo por **MIDI** u **OSC**. Su manual dice qué
mensajes admite.

## Decir adónde van {#say-where-they-go}

En **Ajustes**, en **Mensajes a otros equipos**:

- **Añadir un destino OSC**, para un equipo de la red: escribe su dirección IP, como
  `192.168.1.20`, y el puerto donde escucha.
- **Añadir un destino MIDI**, para uno conectado a este ordenador, y elige su salida.

Pon un nombre a cada uno, como *Luces*. El espectáculo solo guarda el nombre, así que en otro
ordenador dices una vez dónde está *Luces* y todos los cues quedan bien.

![Un destino en los ajustes](../../images/guide/destinations.png)

## Añadir un mensaje {#add-a-message}

Pulsa **Añadir**, **Mensaje a otro equipo**. En sus detalles elige:

- **Qué se envía.** Por OSC, una dirección como `/cue/1/start` y, si los necesita, sus
  argumentos. Por MIDI, una nota, un cambio de control, un cambio de programa, o un mensaje
  entero en hexadecimal, que es como se escribe el control de espectáculos.
- **Destino:** uno de los tuyos.

![Los detalles de un cue de mensaje](../../images/guide/message.png)

**Enviar ahora** lo prueba sin tocar la lista. Solo está en Ensayo.

Es un cue como los demás: puede esperar, estar en un [grupo](cues.md#cues-that-fire-cues) con
un sonido, seguir a otro cue, estar en el [panel](panel.md) o tener una hora del día. Para
lanzar la luz con la música, pon **Continuar** en el primero de los dos.

## Cuando no se envía {#when-it-is-not-sent}

El sonido nunca espera a un mensaje, y GO siempre sigue. Si uno no se puede enviar, un aviso
dice cuál y por qué, y también el [informe](show.md#the-report). El que no pudo salir en un
segundo no se envía tarde.

**Comprobar** dice qué mensajes están mal escritos, no tienen destino en este ordenador, o van
a una salida MIDI que no está conectada.

Lo que no puede saber es si el otro equipo lo oyó. OSC viaja sin respuesta, así que prueba
todos los mensajes en el ensayo, con la mesa de verdad.

## Lo que no envía {#what-does-not-send}

**PARAR YA** y **Fundir y parar todo** no envían nada: la luz se queda como está. Si necesitas
otra cosa, prepárale un cue en el panel.

En [Android](phone.md) no se envían mensajes. **Comprobar** lo dice.
