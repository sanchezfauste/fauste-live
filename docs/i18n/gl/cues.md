# Os cues e GO

## GO e o cue preparado {#go-and-standby}

GO dispara o cue **preparado** e prepara o seguinte. As frechas arriba e abaixo escollen
outro, e **Preparar**, nos seus detalles, fai o mesmo. Cambiar o cue preparado nunca
cambia o que soa.

GO está feito para non dar sorpresas:

- Unha segunda pulsación sen querer, a menos de 0,3 segundos, ignórase.
- Se o cue non pode soar, GO non fai nada e o cue queda aí, premas as veces que premas. Un
  aviso di por que. Para seguir, prepara o seguinte coa frecha abaixo.
- Se o cue aínda está cargando, soa en canto está listo.

## Os tipos de cue {#the-kinds-of-cue}

Preme **Engadir**:

| Cue | Que fai |
|---|---|
| **Ficheiros de audio…** | Reproduce un ficheiro. Poden soar varios á vez |
| **Fundido** | Sobe ou baixa outro cue ata un nivel, nun tempo. Pode paralo ao final |
| **Parada** | Para un cue, ou todo |
| **Saída do bucle** | Deixa que un cue saia do seu [bucle](sound.md#loops) ao final da pasada |
| **Espera** | Dura un tempo e non fai nada |
| **Grupo** | Dispara varios cues á vez |

Selecciona un cue para ver os seus detalles: número, nome, notas, cor, nivel, e canto del vai
a cada [saída](outputs.md). As notas do cue preparado vense ao lado de GO: escribe aí cando
premelo.

## Cues que disparan cues {#cues-that-fire-cues}

En **Antes e despois**, cada cue ten:

- **Espera antes:** o tempo desde GO ata que empeza.
- **Despois:** nada; **Continuar**, que dispara o cue seguinte contando desde o inicio
  deste; ou **Seguir**, contando desde o seu final.

Un signo une as filas dunha cadea. GO prepara o primeiro cue que ninguén máis vai disparar. O
que está por vir vese abaixo, en **EN ESPERA**, co tempo que falta e un botón para cancelalo.
Se paras un cue, o que o seguía non se dispara.

Un cue dunha cadea que non pode soar queda fóra, cun aviso, e a cadea segue.

Un **grupo** dispara os seus cues á vez, cada un coa súa espera. GO non os volve disparar ao
baixar pola lista.

## Escenas {#scenes}

Unha **escena** é un título que contén os cues que ten debaixo, e outras escenas: acto 1,
escena 1.2. O triángulo prégaa. GO non ve as escenas: vai de cue en cue.

Un cue novo colle o número seguinte da súa escena. Os números que xa existen nunca cambian
sós, porque poden estar no teu guión. **Renumerar** cámbiaos cando o pides.

## Desfacer {#undo}

Ctrl+Z (⌘Z en macOS) desfai, e Ctrl+Maiús+Z vólveo facer. Só afectan á edición: nunca a GO, a
unha parada ou ao que soa. Un cue que soa non se pode eliminar.
