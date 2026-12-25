# Solución de problemas

Nada suena solo después de un fallo. Lo que hace seguir la función es siempre GO.

| Lo que ves | Qué pasa | Qué hacer |
|---|---|---|
| **Un dispositivo no está** | La función sigue sin sonido en él. GO funciona como siempre | Vuelve a conectarlo. El sonido vuelve donde debería estar. O pulsa **Enviar a otra salida** en el aviso |
| **La ventana se cierra sola** | El sonido sigue. Enseguida se abre otra | Nada |
| **La ventana no responde** | El sonido sigue | Abre Fauste Live otra vez: la ventana nueva ocupa su lugar |
| **El motor de sonido ha terminado** | Lo que sonaba se para. Arranca otro, con el espectáculo como estaba y el mismo cue preparado | Pulsa GO, o en Ensayo lleva el cue a su sitio |
| **Un cue no puede sonar** | GO no hace nada con él | Prepara el siguiente para saltarlo, o busca su archivo desde el aviso |
| **El espectáculo no se está guardando** | La función sigue, y se guarda una copia en otra carpeta | Haz sitio o conecta el disco. Se vuelve a intentar solo |

## No hay sonido {#no-sound}

1. ¿Hay algo en **SONANDO**, y se mueve su medidor? Si no, mira el nivel del cue.
2. ¿Se mueve el medidor de la salida? Si no, el cue no va a esa salida.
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
