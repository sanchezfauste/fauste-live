# Pedais, pads e outros programas

O espetáculo pode ser disparado de fora do teclado do computador. Está desligado até o ativar
em **Definições**, em **Controlo a partir de fora**, e também funciona com a janela fechada.

## MIDI {#midi}

1. Marque **Ouvir controladores MIDI**. Os que estão ligados aparecem por baixo.
2. Prima o botão ao lado do que quer fazer, e depois o pedal, o pad ou a tecla do controlador.
   Enquanto espera, essa pressão não faz nada ao espetáculo.

Cada botão do [painel](panel.md) pode ter o seu. Uma mensagem faz uma só coisa: se a ensinar de
novo noutro sítio, deixa o primeiro.

Se um controlador for desligado, um aviso di-lo. Ligue-o de novo e funciona de imediato.

## OSC {#osc}

Marque **Ouvir OSC de outros programas** e envie para a porta UDP que mostra:

| Endereço | O que faz |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fade e parar tudo |
| `/fauste/panic` | PARAR JÁ |
| `/fauste/black` | Deixa o [ecrã](projection.md) a preto. O som continua |
| `/fauste/pause`, `/fauste/resume` | Pausar tudo, e retomar |
| `/fauste/next`, `/fauste/previous` | Avança ou recua o próximo cue |
| `/fauste/standby` com um número, como `2.1` | Põe esse cue como próximo |
| `/fauste/panel/1` | O primeiro botão do painel, e assim por diante |
| `/fauste/output/1/level` com um número, como `-6.0` | Nível da primeira saída, em decibéis. -60 ou menos é silêncio |
| `/fauste/output/1/fader` com um número de 0 a 1 | O mesmo, como posição do fader |
| `/fauste/output/1/mute` com 1 ou 0 | Silencia a primeira saída, ou deixa de o fazer. Sem número, muda |

Um primeiro argumento de 0 é um botão que se larga, e não faz nada. Nas saídas é um valor.

Só são ouvidos os programas deste computador. **Também de outros dispositivos da rede** abre-o a todos, sem
palavra-passe: use uma rede que só você controle.

## O misturador {#the-mixer}

Cada saída tem duas linhas em **Controlo a partir de fora**: o seu **nível**, para um fader ou um
potenciómetro, e o seu **silêncio**, para um botão. Para ensinar um fader, prima o botão da sua
linha e mova-o de baixo para cima.

O fader do controlador pode não estar onde está o nível, porque o moveu no ecrã ou abriu outro
espetáculo. Para que o som não dê um salto, não faz nada até passar pelo nível que há. A partir
daí andam juntos.

## Para outros equipamentos {#to-other-devices}

Ao contrário, um cue pode [enviar mensagens](messages.md) para outros equipamentos.

## O que não podem fazer {#what-they-cannot-do}

O que chega de fora segue as mesmas regras: dois GO demasiado próximos são um, e um cue que não
está pronto não faz disparar o seguinte. Não pode alterar o espetáculo. Uma ordem que chega com
mais de um segundo de atraso é descartada, a não ser que seja uma que para.
