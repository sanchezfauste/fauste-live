# Los cues y GO

## GO y el cue preparado {#go-and-standby}

GO lanza el cue **preparado** y prepara el siguiente. Las flechas arriba y abajo
eligen otro, igual que **Preparar** en sus detalles. Cambiar el cue preparado nunca
cambia lo que suena.
La lista lo sigue, así que siempre ves lo que viene después.

GO está hecho para no dar sorpresas:

- Una segunda pulsación sin querer, antes de 0,3 segundos, se ignora.
- Si el cue no puede sonar, GO no hace nada y el cue sigue ahí, por muchas veces que
  pulses. Un aviso dice por qué. Para seguir, prepara el siguiente con la flecha.
- Si el cue aún se está cargando, suena en cuanto está listo.

## Lo que dice una fila {#what-a-row-says}

Junto al nombre de cada cue están sus notas, hasta donde caben, o solo el signo de una hoja si
no hay sitio. Después van los signos de lo que hace: su espera, sus [bucles](sound.md#loops)
con sus pasadas (∞ hasta que salgas de él) y lo que viene después.

![La lista: el cue rojo suena, y el verde está preparado](../../images/guide/list.png)

## Los tipos de cue {#the-kinds-of-cue}

Pulsa **Añadir**:

| Cue | Qué hace |
|---|---|
| **Audios…** | Reproduce un archivo. Pueden sonar varios a la vez |
| **Imágenes y vídeos…**, **Texto en la pantalla**, **Pantalla en negro** | Lo que muestra el [proyector](projection.md) |
| **Fundido** | Lleva otro cue hasta un nivel, o [de una salida a otra](outputs.md#moving-a-sound), en un tiempo. Puede pararlo al terminar |
| **Parada** | Para un cue, o todo |
| **Salir del bucle** | Deja que un cue salga de su [bucle](sound.md#loops) al acabar la vuelta |
| **Espera** | Dura un tiempo y no hace nada |
| **Grupo** | Lanza varios cues, a la vez o uno detrás de otro |
| **Mensaje a otro equipo** | Dice a las [luces o a otro programa](messages.md) qué hacer |
| **Ir a** | Lleva el cue preparado a otro punto de la lista |

Un fundido, una parada o una salida de bucle nuevos actúan sobre el cue que tienes seleccionado, y
van justo detrás de él, o de su grupo. **Actúa sobre**, en sus detalles, lo cambia; también se
puede elegir un grupo, y entonces llega a todos sus cues. Sin ningún cue seleccionado, una parada
lo calla todo. En la fila, si pulsas el nombre de la derecha vas a ese cue.

El menú de un cue, con el botón derecho, añade estos cues justo debajo de él.

![El menú de un cue](../../images/guide/cue-menu.png)

Una **espera** retrasa el cue que tiene detrás: GO, cinco segundos, y entra el siguiente. Para
retrasar un solo cue es más sencilla su propia **Espera antes de empezar**.

Selecciona un cue para ver sus detalles: número, nombre, notas, color, nivel, y cuánto
va a cada [salida](outputs.md). Las notas del cue preparado se ven al lado de GO:
escribe ahí cuándo hay que pulsarlo.

![Los detalles de un cue](../../images/guide/details.png)

**Configurar…** abre la ventana de un cue de audio: su [forma de onda](sound.md), su nivel y sus
salidas, su imagen si es un vídeo, y qué hace con los demás. Muévela o hazla más grande: nunca
tapa GO ni lo que suena, y las teclas siguen funcionando. Selecciona otro cue y la ventana muestra
ese.

## Cues que lanzan cues {#cues-that-fire-cues}

En **Antes y después**, cada cue tiene:

- **Espera antes de empezar:** el tiempo desde el GO hasta que empieza.
- **Después:** nada; **Continuar**, que lanza el siguiente cue contando desde el
  inicio de este; **Seguir**, contando desde su final; o, en un cue de audio, **Al GO**,
  que [lo repite hasta el GO](#music-that-waits).

La lista tiene una columna para cada tiempo: **Antes**, **Duración** y **Después**. El que está
corriendo se va llenando, con el tiempo que ha pasado dentro. La flecha de **Después** dice si el
siguiente cue entra contando desde el inicio de este (↓) o desde su final (⤓).

GO prepara el primer cue que nadie va a lanzar. Lo que está por venir se ve con lo que suena, con
el tiempo que falta y un botón para cancelarlo. Si paras un cue, lo que iba detrás no se lanza.

![Lo que suena: una imagen en la pantalla, la música y el cue que empezará solo](../../images/guide/sounding.png)

Un cue de una cadena que no puede sonar se salta, con un aviso, y la cadena sigue.

## Grupos {#groups}

Un **grupo** lanza varios cues con un solo GO. Sus cues son las filas que tiene debajo, unidas por
una línea a la izquierda, y al bajar por la lista GO no los vuelve a lanzar.

Para hacer uno, [selecciona varios cues](#scenes) y pulsa **Agrupar**. Después:

- Arrastra un cue entre los del grupo y está dentro; arrástralo fuera y ya no lo está. **Sacar del
  grupo** hace lo mismo.
- Con el grupo seleccionado, lo que añades va dentro.
- La flecha de su fila lo pliega, para ver una lista larga de un vistazo. Plegado, dice cuántos
  cues contiene y si alguno suena.
- **Desagrupar** deja los cues en la lista. **Borrar el grupo con sus cues** no.

En sus detalles, elige cómo los lanza GO. La fila del grupo lleva el signo de cada manera:

- **Todos a la vez:** cada uno con su espera. Para un trueno con su lluvia.
- **Uno detrás de otro:** cada cue entra cuando acaba el anterior. Para la música de antes de
  abrir puertas. Puede tener un **fundido cruzado** entre dos sonidos, y repetirse un número de
  veces o hasta que lo pares. En lo que suena, el grupo tiene su propia fila, con un botón para
  pasar a su siguiente cue y otro para pararlo.

![Los detalles de un grupo](../../images/guide/group.png)

En un espectáculo hecho con la versión 0.2.0 o anterior, los cues de un grupo pueden estar en otra
parte de la lista. Los detalles del grupo lo dicen, y **Traer sus cues dentro** los pone debajo de
él.

**Añadir un cue al grupo**, en sus detalles, también admite los botones del panel, que se quedan
allí.

## Música que espera {#music-that-waits}

Con **Al GO** en **Después**, el cue da vueltas a su último [bucle](sound.md#loops), o a toda
su parte si no tiene, hasta que pulsas GO. Entonces:

1. Acaba la vuelta que está sonando, con lo que hay después del bucle. Si quedan más bucles,
   cada uno se oye una vez.
2. Entra el cue preparado, en la muestra siguiente si es un sonido sin espera.

Mientras tanto, GO dice que hará entrar ya el siguiente cue, y el cue preparado muestra cuánto
falta. Si la escena no puede esperar, vuelve a pulsar GO: el siguiente entra al momento y la
música se funde. En los dos casos se lanza una sola vez. Mover el cue preparado cancela su
entrada, pero no el final del bucle.

## Una música en lugar de otra {#one-music-in-place-of-another}

**Parar los demás cuando empieza**, en la ventana de un cue de audio, funde el resto de la lista
cuando entra. El panel no se toca, salvo que lo marques.

## Pausar {#pausing}

**Pausar todo**, o la tecla P, deja todo donde está, también lo que espera para empezar. El
mismo botón lo reanuda. Cada cue que suena tiene su propia pausa en su fila. Mientras haya algo
en pausa, un aviso lo dice, y GO sigue lanzando el siguiente cue. Nada se reanuda solo.

Si la escena dura más que la música, pulsa **una vez más** (las flechas con un 1) en lo que suena:
al llegar al final vuelve a empezar, sin hueco, y el botón se desmarca solo. Púlsalo otra vez
antes del final si ya no hace falta.

## Hoy no {#not-tonight}

Pulsa **Desactivar** en los detalles de un cue y se queda en su sitio, atenuado, pero GO pasa de
largo. Si estaba en una cadena, los tiempos de los demás no cambian. **Comprobar** nombra los
cues desactivados, para que no se olvide ninguno.

## Saltos {#jumps}

Cuando el cue preparado iba a ser uno de **Ir a**, pasa a ser su destino. No necesita GO. Así
vuelve a empezar una parte de la lista. La flecha abajo pasa por encima sin seguirlo, para
continuar con el espectáculo.

## A una hora del día {#at-a-time-of-the-day}

El reloj del ordenador puede lanzar un cue: marca **Lanzarlo a una hora del día** en sus
detalles. Ocurre una vez al día y solo en **Función**.

- El próximo se ve siempre con lo que suena, con el tiempo que falta y un botón para cancelarlo
  ese día.
- Si es el cue preparado, se prepara el siguiente. Un GO en los dos segundos posteriores se
  ignora, porque ibas a pulsarlo tú.
- Uno que GO ya lanzó ese día no se vuelve a lanzar.
- **Nunca se lanza tarde.** Si su archivo no estaba listo, todo estaba en pausa o el ordenador
  dormía, un aviso lo dice y decides tú.
- Si abres un espectáculo que ya está en Función, un aviso pregunta antes de activar las horas.

## Escenas {#scenes}

Una **escena** es un título que contiene los cues que tiene debajo, y otras escenas:
acto 1, escena 1.2. El triángulo la pliega. GO no ve las escenas: va de cue en cue.

Un cue nuevo toma el número siguiente de su escena. Los números que ya existen nunca
cambian solos, porque pueden estar en tu guion. **Renumerar** los cambia cuando tú lo
pides.

## Menos pasos {#fewer-steps}

- **Varios cues a la vez:** Ctrl+clic (⌘ en macOS) añade un cue a la selección, Mayús+clic
  añade todos los que hay hasta él y Ctrl+A selecciona todos los que se ven. Después puedes
  moverlos, duplicarlos, desactivarlos, darles color o borrarlos juntos, recortar e igualar sus
  sonidos o pegar ajustes en todos. Cada acción se deshace en un solo paso. Si uno de ellos
  suena, no se borra ninguno. Al copiar un sonido con su fundido, el fundido nuevo actúa sobre
  el sonido nuevo. **Seleccionar varios**, en el menú de una fila, lo hace sin el teclado.
- **Duplicar**, o Ctrl+D, pone una copia después del cue seleccionado. La copia no tiene hora
  del día.
- **Copiar sus ajustes** guarda los de un cue. En los detalles de otro cue, o de una escena para
  todos los suyos, elige cuáles pegar, como el nivel o los fundidos.
- **Buscar**, o Ctrl+F, mira en los números, nombres, notas y archivos, de la lista y del panel.
  Nunca mueve el cue preparado.

## Deshacer {#undo}

Ctrl+Z (⌘Z en macOS) deshace, y Ctrl+Mayús+Z rehace. Solo tocan la edición: nunca un
GO, una parada o lo que suena. Un cue que suena no se puede borrar.
