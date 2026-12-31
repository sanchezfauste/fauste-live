# Luzes e outros equipamentos

Um cue pode enviar uma mensagem para outro equipamento: uma mesa de luz, uma mesa de som ou
outro programa. Assim, um só GO traz o som, a imagem e a luz.

O Fauste Live não controla as luzes. Diz à sua mesa o que fazer, como passar ao cue seguinte
dela, e a sua mesa tem de estar preparada para o ouvir por **MIDI** ou **OSC**. O manual dela
diz que mensagens aceita.

## Dizer para onde vão {#say-where-they-go}

Em **Definições**, em **Mensagens para outros equipamentos**:

- **Adicionar um destino OSC**, para um equipamento da rede: escreva o seu endereço IP, como
  `192.168.1.20`, e a porta onde escuta.
- **Adicionar um destino MIDI**, para um ligado a este computador, e escolha a sua saída.

Dê um nome a cada um, como *Luzes*. O espetáculo só guarda o nome, por isso noutro computador
diz uma vez onde está *Luzes* e todos os cues ficam certos.

![Um destino nas definições](../../images/guide/destinations.png)

## Adicionar uma mensagem {#add-a-message}

Prima **Adicionar**, **Mensagem para outro equipamento**. Nos seus detalhes escolha:

- **O que é enviado.** Por OSC, um endereço como `/cue/1/start` e, se precisar deles, os seus
  argumentos. Por MIDI, uma nota, uma mudança de controlo, uma mudança de programa, ou uma
  mensagem inteira em hexadecimal, que é como se escreve o controlo de espetáculos.
- **Destino:** um dos seus.

![Os detalhes de um cue de mensagem](../../images/guide/message.png)

**Enviar agora** testa-a sem mexer na lista. Só existe em Ensaio.

É um cue como os outros: pode esperar, estar num [grupo](cues.md#cues-that-fire-cues) com um
som, seguir outro cue, estar no [painel](panel.md) ou ter uma hora do dia. Para disparar a luz
com a música, ponha **Continuar** no primeiro dos dois.

## Quando não é enviada {#when-it-is-not-sent}

O som nunca espera por uma mensagem, e o GO continua sempre. Se uma não puder ser enviada, um
aviso diz qual e porquê, e também o [relatório](show.md#the-report). A que não conseguiu sair
num segundo não é enviada tarde.

**Verificar** diz que mensagens estão mal escritas, não têm destino neste computador, ou vão
para uma saída MIDI que não está ligada.

O que não pode saber é se o outro equipamento a ouviu. O OSC viaja sem resposta, por isso teste
todas as mensagens no ensaio, com a mesa verdadeira.

## O que não envia {#what-does-not-send}

**PARAR JÁ** e **Fade e parar tudo** não enviam nada: a luz fica como está. Se precisar de
outra coisa, prepare-lhe um cue no painel.

No [Android](phone.md) não são enviadas mensagens. **Verificar** di-lo.
