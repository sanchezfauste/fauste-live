# Resolução de problemas

Nada soa sozinho depois de uma falha. Nunca é essa a forma de voltar: é o GO.
A única exceção é um cue com uma [hora do dia](cues.md#at-a-time-of-the-day), se antes tinha passado a
Espetáculo.

| O que vê | O que acontece | O que fazer |
|---|---|---|
| **Um dispositivo não está presente** | O espetáculo continua sem som nele. O GO funciona como sempre | Ligue-o de novo. O som volta para onde deve. Ou prima **Enviar para outra saída** no aviso |
| **A janela fecha-se sozinha** | O som continua. Abre-se outra num instante | Nada |
| **A janela não responde** | O som continua | Abra de novo o Fauste Live: a janela nova toma o seu lugar |
| **O motor de som terminou** | O que soava para. Inicia outro, com o espetáculo como estava e o mesmo próximo cue | Prima GO, ou no ensaio leve o cue ao seu lugar |
| **Um cue não pode soar** | O GO não faz nada nele | Avance com a seta para baixo para o saltar, ou procure o seu ficheiro a partir do aviso |
| **O GO não faz nada, e o que soa está em pausa** | O GO dispara o próximo cue. Não retoma o que está em pausa | Prima **Retomar** |
| **Um cue não foi disparado à sua hora** | Não estava pronto, tudo estava em pausa ou o relógio saltou por cima | Prima GO nele, se ainda fizer falta |
| **O ecrã da projeção não está ligado** | O som continua. A imagem nunca passa para outro ecrã | Veja o cabo. A imagem volta sozinha |
| **A projeção falha repetidamente** | Já não é iniciada. O som continua | Escolha outra vez o ecrã em **Definições**, e veja o controlador da placa gráfica |
| **… não se vê no ecrã** | Fica o que lá estava | Veja se o ficheiro abre noutro programa. Para os vídeos, procure o [FFmpeg](projection.md#before-you-start) em **Definições** |
| **Uma mensagem não é enviada** para o seu destino | O som e a lista continuam. O outro equipamento não ouviu essa mensagem | Faça-o à mão nesse equipamento. Veja o cabo, e o destino em **Definições** |
| **O espetáculo não está a ser guardado** | O espetáculo continua, e fica uma cópia noutra pasta | Liberte espaço ou ligue a unidade. Tenta de novo sozinho |

## Sem som {#no-sound}

1. Há algo em **A SOAR**, e o seu medidor mexe-se? Se não, veja o nível do cue.
2. O medidor da saída mexe-se? Se disser **silenciada**, abra o **Misturador** e prima
   **Silenciar**. Se não, o cue não vai para essa saída, ou o seu fader está em baixo.
3. Se se mexe, veja o dispositivo e os canais em **Saídas**, e depois o volume do sistema,
   o cabo e a mesa.

## Estalidos ou falhas {#clicks-or-gaps}

Feche outros programas, e em **Definições** suba o **buffer** para 512 ou 1024. Tem efeito
da próxima vez que abrir o programa. O GO responde um pouco mais tarde.

Se um aviso disser que o sistema não dá prioridade ao som, no Linux o seu utilizador precisa de
permissão para tempo real: instalar o `rtkit` chega na maioria dos ambientes de trabalho.

## Contar ao autor {#telling-the-author}

Abra um [issue](https://github.com/sanchezfauste/fauste-live/issues) com o que fez, o que
aconteceu, e os ficheiros da pasta `logs`
([onde está](data-and-backups.md#the-folders-of-the-application)). Têm os nomes dos seus cues e
ficheiros: veja-os antes de os enviar. Nada é enviado sozinho.
