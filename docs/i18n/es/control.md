# Pedales, pads y otros programas

El espectáculo se puede lanzar sin tocar el teclado del ordenador. Está apagado hasta que
lo enciendas en **Ajustes**, en **Control desde fuera**, y funciona también con la ventana
cerrada.

## MIDI {#midi}

1. Marca **Escuchar controladores MIDI**. Debajo salen los que están conectados.
2. Pulsa el botón que hay junto a lo que quieres hacer y después el pedal, el pad o la
   tecla de tu controlador. Mientras espera, esa pulsación no hace nada al espectáculo.

Cada botón del [panel](panel.md) puede tener el suyo. Un mensaje hace una sola cosa: si lo
enseñas en otro sitio, deja el primero.

Si un controlador se desconecta, un aviso lo dice. Vuelve a enchufarlo y funciona al
momento.

## OSC {#osc}

Marca **Escuchar OSC de otros programas** y envía al puerto UDP que se muestra:

| Dirección | Qué hace |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fundir y parar todo |
| `/fauste/panic` | PARAR YA |
| `/fauste/black` | Deja la [pantalla](projection.md) en negro. El sonido sigue |
| `/fauste/pause`, `/fauste/resume` | Pausar todo, y reanudar |
| `/fauste/next`, `/fauste/previous` | Mueven el cue en espera |
| `/fauste/standby` con un número, como `2.1` | Pone ese cue en espera |
| `/fauste/panel/1` | El primer botón del panel, y así los demás |
| `/fauste/output/1/level` con un número, como `-6.0` | Nivel de la primera salida, en decibelios. -60 o menos es silencio |
| `/fauste/output/1/fader` con un número de 0 a 1 | Lo mismo, como posición del fader |
| `/fauste/output/1/mute` con 1 o 0 | Silencia la primera salida, o deja de hacerlo. Sin número, cambia |

Un primer argumento de 0 es un botón que se suelta, y no hace nada. En las salidas es un valor.

Solo se escuchan los programas de este ordenador. **También desde otros dispositivos de la
red** lo abre a todos ellos, sin contraseña: usa una red que solo controles tú.

## El mezclador {#the-mixer}

Cada salida tiene dos líneas en **Control desde fuera**: su **nivel**, para un fader o un
potenciómetro, y su **silencio**, para un botón. Para enseñar un fader, pulsa el botón de su línea
y muévelo de abajo arriba.

Puede que el fader del controlador no esté donde está el nivel, porque lo moviste en la pantalla o
abriste otro espectáculo. Para que el sonido no dé un salto, no hace nada hasta que pasa por el
nivel que hay. A partir de ahí van juntos.

## Hacia otros equipos {#to-other-devices}

Al revés, un cue puede [enviar mensajes](messages.md) a otros equipos.

## Lo que no pueden hacer {#what-they-cannot-do}

Lo que llega de fuera sigue las mismas reglas que tú: dos GO demasiado juntos son uno, y
un cue que no está listo no lanza el siguiente. No puede cambiar el espectáculo. Una orden
que llega más de un segundo tarde se descarta, salvo las que paran.
