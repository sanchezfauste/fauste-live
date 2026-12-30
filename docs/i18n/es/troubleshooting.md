# Solución de problemas

Nada suena solo después de un fallo. Lo que hace seguir la función es siempre GO.
La única
excepción es un cue con una [hora del día](cues.md#at-a-time-of-the-day), si antes habías pasado
a Función.

| Lo que ves | Qué pasa | Qué hacer |
|---|---|---|
| **Un dispositivo no está** | La función sigue sin sonido en él. GO funciona como siempre | Vuelve a conectarlo. El sonido vuelve donde debería estar. O pulsa **Enviar a otra salida** en el aviso |
| **La ventana se cierra sola** | El sonido sigue. Enseguida se abre otra | Nada |
| **La ventana no responde** | El sonido sigue | Abre Fauste Live otra vez: la ventana nueva ocupa su lugar |
| **El motor de sonido ha terminado** | Lo que sonaba se para. Arranca otro, con el espectáculo como estaba y el mismo cue preparado | Pulsa GO, o en Ensayo lleva el cue a su sitio |
| **Un cue no puede sonar** | GO no hace nada con él | Prepara el siguiente para saltarlo, o busca su archivo desde el aviso |
| **GO no hace nada, y lo que suena está en pausa** | GO lanza el cue preparado. No reanuda lo que está en pausa | Pulsa **Reanudar** |
| **Un cue no se lanzó a su hora** | No estaba listo, todo estaba en pausa o el reloj saltó por encima | Pulsa GO sobre él si todavía hace falta |
| **No está la pantalla de la proyección** | El sonido sigue. La imagen nunca pasa a otra pantalla | Mira el cable. La imagen vuelve sola |
| **La proyección falla una y otra vez** | Ya no se vuelve a arrancar. El sonido sigue | Elige otra vez su pantalla en **Ajustes**, y revisa el controlador de la tarjeta gráfica |
| **… no se ve en la pantalla** | Se queda lo que había | Mira si el archivo se abre en otro programa. Para los vídeos, busca [FFmpeg](projection.md#before-you-start) en **Ajustes** |
| **Un mensaje no se envía** a su destino | El sonido y la lista siguen. El otro equipo no oyó ese mensaje | Hazlo a mano en ese equipo. Mira su cable, y su destino en **Ajustes** |
| **El espectáculo no se está guardando** | La función sigue, y se guarda una copia en otra carpeta | Haz sitio o conecta el disco. Se vuelve a intentar solo |

## No hay sonido {#no-sound}

1. ¿Hay algo en **SONANDO**, y se mueve su medidor? Si no, mira el nivel del cue.
2. ¿Se mueve el medidor de la salida? Si dice **silenciada**, abre el **Mezclador** y pulsa
   **Silenciar**. Si no, el cue no va a esa salida, o su fader está bajado.
3. Si se mueve, mira el dispositivo y los canales en **Salidas**, y después el volumen
   del sistema, el cable y la mesa.

## Chasquidos o cortes {#clicks-or-gaps}

Cierra otros programas, y en **Ajustes** sube el **Búfer** a 512 o 1024. Tiene efecto la
próxima vez que abras el programa. GO responde un poco más tarde.

Si un aviso dice que el sistema no da prioridad al sonido, en Linux tu usuario necesita
permiso de tiempo real: en la mayoría de los escritorios basta con instalar `rtkit`.

## Decírselo al autor {#telling-the-author}

Abre una [incidencia](https://github.com/sanchezfauste/fauste-live/issues) con lo que
hiciste, lo que pasó y los archivos de la carpeta `logs` ([dónde](data-and-backups.md#the-folders-of-the-application)). Tienen los
nombres de tus cues y archivos: míralos antes de enviarlos. Nada se envía nunca solo.
