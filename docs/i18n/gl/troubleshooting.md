# Resolución de problemas

Nada soa só despois dun fallo. Esa nunca é a maneira de volver: éo GO.

| Que ves | Que pasa | Que facer |
|---|---|---|
| **Un dispositivo non está** | O espectáculo segue sen son nel. GO funciona como sempre | Conéctao de novo. O son volve a onde debe. Ou preme **Enviar a outra saída** no aviso |
| **A xanela péchase soa** | O son segue. Ábrese outra nun momento | Nada |
| **A xanela non responde** | O son segue | Abre de novo Fauste Live: a xanela nova ocupa o seu lugar |
| **O motor de son rematou** | O que soaba para. Iníciase outro, co espectáculo como estaba e o mesmo cue preparado | Preme GO, ou no ensaio leva o cue ao seu lugar |
| **Un cue non pode soar** | GO non fai nada nel | Prepara o seguinte coa frecha abaixo para saltalo, ou busca o seu ficheiro desde o aviso |
| **O espectáculo non se está gardando** | O espectáculo segue, e gárdase unha copia noutro cartafol | Fai sitio ou conecta a unidade. Téntao de novo só |

## Sen son {#no-sound}

1. Hai algo en **SOANDO**, e móvese o seu medidor? Se non, mira o nivel do cue.
2. Móvese o medidor da saída? Se non, o cue non vai a esa saída.
3. Se se move, mira o dispositivo e as canles en **Saídas**, e despois o volume do
   sistema, o cable e a mesa.

## Estalidos ou cortes {#clicks-or-gaps}

Pecha outros programas, e en **Configuración** sobe o **búfer** a 512 ou 1024. Ten efecto a
próxima vez que abres o programa. GO responde un pouco máis tarde.

Se un aviso di que o sistema non lle dá prioridade ao son, en Linux o teu usuario necesita
permiso para o tempo real: instalar `rtkit` é suficiente na maioría dos escritorios.

## Contarllo ao autor {#telling-the-author}

Abre unha [incidencia](https://github.com/sanchezfauste/fauste-live/issues) co que fixeches, o
que pasou, e os ficheiros do cartafol `logs`
([onde está](data-and-backups.md#the-folders-of-the-application)). Teñen os nomes dos teus
cues e ficheiros: míraos antes de envialos. Nunca se envía nada só.
