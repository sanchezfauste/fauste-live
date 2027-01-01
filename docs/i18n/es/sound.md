# La parte de un sonido

En los detalles de un cue de audio, **Configurar…** abre su ventana, con su forma de onda.
Arrastra las marcas o escribe los tiempos. La rueda, o dos dedos en una pantalla táctil, acerca la forma de onda, y **Verla entera** la
vuelve a mostrar completa.

![La ventana de un cue de audio: un bucle sobre la forma de onda, y la línea de su nivel](../../images/guide/cue-window.png)

## Inicio, fin y fundidos {#start-end-and-fades}

- **Inicio** y **Fin** eligen qué se oye del archivo. El archivo no cambia nunca.
- **Fundido de entrada** cuenta desde el inicio, y **Fundido de salida** acaba en el
  fin.

Si el cue ya suena, los cambios se oyen la próxima vez que se lance.

## El nivel dentro de un sonido {#the-level-inside-a-sound}

Con puntos sobre la forma de onda, el nivel sigue la escena sin más cues: la música baja
mientras hablan y sube después.

- Haz **doble clic** en la forma de onda, o pulsa **Añadir un punto**, y arrástralo. Arriba son
  0 dB y abajo es silencio.
- Debajo, cada punto tiene su momento y su nivel en cifras, y la cruz lo quita.
- Entre dos puntos el nivel va en línea recta. Antes del primero y después del último se queda
  como ellos: un solo punto baja todo el sonido.

Solo baja desde el nivel del cue, así que lo que [igualaste](#match-levels) sigue siendo
seguro. Los puntos son del archivo: en un bucle, cada vuelta los tiene otra vez.

## Bucles {#loops}

**Añadir un bucle** repite lo que hay entre su inicio y su fin, sin cortes, un número de
vueltas o **hasta que se salga**.

Un cue puede tener varios bucles, uno detrás de otro: la estrofa hasta que entra el actor, y
luego el estribillo hasta que se sienta. El primer bucle ocupa toda la parte, así que acórtalo
antes de añadir otro. Se oyen en orden y ninguno pasa por encima de otro. Un cue toca hasta 16.

Para salir, pulsa **Salir del bucle** en el cue, abajo, donde se ve lo que suena; o prepara un
cue **Salir del bucle** para lanzarlo con GO. Termina la vuelta que suena y el sonido sigue con
lo que hay después del bucle, hasta el siguiente si hay otro. Cada orden sale de un bucle: el
que suena, o el siguiente. Así la música espera a un actor y aun así acaba como se compuso.
Para que entre el siguiente cue con el mismo GO, usa [la repetición hasta el
GO](cues.md#music-that-waits).

Un cue que repite toda su parte no tiene fundido al final de cada vuelta, para que enlace con su
inicio.

## Recortar silencios {#trim-silences}

**Recortar silencios** lleva el inicio y el fin a donde suena el archivo. Está en los detalles
de un cue de audio y con su parte, en los detalles de una escena para todos sus cues, y en el
menú del espectáculo para todos. Solo acorta una parte, y nunca corta un bucle. **Deshacer** lo
devuelve, también para todos a la vez.

## Igualar niveles {#match-levels}

**Igualar nivel**, en los mismos sitios, da a cada cue el nivel con el que suena tan fuerte como
los demás, tal como se oye el volumen y no como miden sus picos. Lo que cuenta es la parte que
reproduce el cue. Ningún pico pasa de la escala completa, así que un cue con picos altos puede
quedar más bajo. Un sonido de menos de 0,4 segundos, o en silencio, se queda como está.

Los audios que **añades** se igualan solos, en Ensayo, un momento después de entrar. No se toca un
nivel que ya elegiste, ni los cues de un espectáculo que abres. Para añadirlos a 0 dB, desactívalo
en **Ajustes**.

Es un punto de partida: un trueno y un susurro no deberían sonar igual de fuertes. Iguálalos, y
después baja de oído los que van detrás. Lo fuerte que suenan, y lo que cuenta como silencio,
está en **Ajustes**.

![Los ajustes de lo que se recorta y se iguala](../../images/guide/matching.png)

## Los faders {#the-faders}

Arrastra el mando, desde cualquier punto del fader: se mueve contigo desde donde estaba, y una
pulsación sola no cambia nada. Se detiene en los extremos y en 0 dB. **Ctrl** o **Mayús** lo hacen
diez veces más fino, dos clics en el mando lo devuelven a 0 dB, y la cifra de al lado se puede
escribir.

## Archivos con más de dos canales {#files-with-more-than-two-channels}

Una grabación puede llevar cada instrumento en su propio canal. En la ventana del cue, en **Nivel
y salidas**, marca **Elegir los canales del archivo** e indica cuáles van al lado **Izquierdo** y
cuáles al **Derecho**. Para oír uno en el centro, márcalo en los dos lados. Varios en un mismo
lado se suman, así que baja el nivel del cue si es demasiado.

Si no eliges, el archivo se reduce a estéreo. Para enviar cada canal a su propia salida,
añade el archivo una vez por canal, elige en cada cue su canal y su salida, y lánzalos
juntos con un grupo.

## Bajar los demás {#lowering-the-others}

Para una voz sobre una música, abre la ventana del cue que **habla** y marca **Bajar los demás
mientras suena**, en **Qué hace con los demás**. Di cuánto, cuánto tardan en bajar y cuánto en
volver.

Alcanza a todo lo que suena y a todo lo que empiece mientras tanto, y termina cuando el
cue acaba o se detiene. Dos cues que bajan a los demás no se bajan entre sí, y si hay
varios a la vez cuenta el que más baja. Los fundidos de la música siguen por debajo.

## Escuchar mientras preparas {#listening-while-you-prepare}

En modo **Ensayo**, un clic en la forma de onda, o en la barra de un cue que suena, lo
lleva a ese momento.
