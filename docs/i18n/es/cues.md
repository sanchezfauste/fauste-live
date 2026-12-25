# Los cues y GO

## GO y el cue preparado {#go-and-standby}

GO lanza el cue **preparado** y prepara el siguiente. Las flechas arriba y abajo
eligen otro, igual que **Preparar** en sus detalles. Cambiar el cue preparado nunca
cambia lo que suena.

GO está hecho para no dar sorpresas:

- Una segunda pulsación sin querer, antes de 0,3 segundos, se ignora.
- Si el cue no puede sonar, GO no hace nada y el cue sigue ahí, por muchas veces que
  pulses. Un aviso dice por qué. Para seguir, prepara el siguiente con la flecha.
- Si el cue aún se está cargando, suena en cuanto está listo.

## Los tipos de cue {#the-kinds-of-cue}

Pulsa **Añadir**:

| Cue | Qué hace |
|---|---|
| **Audios…** | Reproduce un archivo. Pueden sonar varios a la vez |
| **Fundido** | Lleva otro cue hasta un nivel, en un tiempo. Puede pararlo al terminar |
| **Parada** | Para un cue, o todo |
| **Salir del bucle** | Deja que un cue salga de su [bucle](sound.md#loops) al acabar la vuelta |
| **Espera** | Dura un tiempo y no hace nada |
| **Grupo** | Lanza varios cues a la vez |

Selecciona un cue para ver sus detalles: número, nombre, notas, color, nivel, y cuánto
va a cada [salida](outputs.md). Las notas del cue preparado se ven al lado de GO:
escribe ahí cuándo hay que pulsarlo.

## Cues que lanzan cues {#cues-that-fire-cues}

En **Antes y después**, cada cue tiene:

- **Espera antes de empezar:** el tiempo desde el GO hasta que empieza.
- **Después:** nada; **Continuar**, que lanza el siguiente cue contando desde el
  inicio de este; o **Seguir**, contando desde su final.

Un signo une las filas de una cadena. GO prepara el primer cue que nadie va a lanzar.
Lo que está por venir se ve abajo, en **EN ESPERA**, con el tiempo que falta y un
botón para cancelarlo. Si paras un cue, lo que iba detrás no se lanza.

Un cue de una cadena que no puede sonar se salta, con un aviso, y la cadena sigue.

Un **grupo** lanza sus cues a la vez, cada uno con su espera. Al bajar por la lista, GO
no los vuelve a lanzar.

## Escenas {#scenes}

Una **escena** es un título que contiene los cues que tiene debajo, y otras escenas:
acto 1, escena 1.2. El triángulo la pliega. GO no ve las escenas: va de cue en cue.

Un cue nuevo toma el número siguiente de su escena. Los números que ya existen nunca
cambian solos, porque pueden estar en tu guion. **Renumerar** los cambia cuando tú lo
pides.

## Deshacer {#undo}

Ctrl+Z (⌘Z en macOS) deshace, y Ctrl+Mayús+Z rehace. Solo tocan la edición: nunca un
GO, una parada o lo que suena. Un cue que suena no se puede borrar.
