# Pedais, pads e outros programas

O espectáculo pódese disparar desde fóra do teclado do ordenador. Está apagado ata que o
actives en **Configuración**, en **Control desde fóra**, e tamén funciona coa xanela
pechada.

## MIDI {#midi}

1. Marca **Escoitar controladores MIDI**. Debaixo saen os nomes dos que están conectados.
2. Preme o botón que hai ao lado do que queres facer, e despois o pedal, o pad ou a tecla do
   controlador. Mentres espera, esa pulsación non lle fai nada ao espectáculo.

Cada botón do [panel](panel.md) pode ter o seu. Unha mensaxe fai unha soa cousa: se a ensinas
de novo noutro sitio, deixa o primeiro.

Se se desenchufa un controlador, un aviso dío. Enchúfao de novo e funciona no instante.

## OSC {#osc}

Marca **Escoitar OSC doutros programas** e envía ao porto UDP que mostra:

| Enderezo | Que fai |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fundido e parar todo |
| `/fauste/panic` | PARAR XA |
| `/fauste/black` | Deixa a [pantalla](projection.md) en negro. O son segue |
| `/fauste/pause`, `/fauste/resume` | Pausar todo, e retomar |
| `/fauste/next`, `/fauste/previous` | Prepara o cue seguinte ou o anterior |
| `/fauste/standby` cun número, como `2.1` | Prepara ese cue |
| `/fauste/panel/1` | O primeiro botón do panel, e así sucesivamente |
| `/fauste/output/1/level` cun número, como `-6.0` | Nivel da primeira saída, en decibelios. -60 ou menos é silencio |
| `/fauste/output/1/fader` cun número de 0 a 1 | O mesmo, como posición do fader |
| `/fauste/output/1/mute` con 1 ou 0 | Silencia a primeira saída, ou deixa de facelo. Sen número, cambia |

Un primeiro argumento de 0 é un botón que se solta, e non fai nada. Nas saídas é un valor.

Só se escoitan os programas deste ordenador. **Tamén desde outros dispositivos da rede** ábreo a todos, sen
contrasinal: usa unha rede que só controles ti.

## O mesturador {#the-mixer}

Cada saída ten dúas liñas en **Control desde fóra**: o seu **nivel**, para un fader ou un
potenciómetro, e o seu **silencio**, para un botón. Para ensinar un fader, preme o botón da súa
liña e móveo de abaixo a arriba.

Pode que o fader do controlador non estea onde está o nivel, porque o moviches na pantalla ou
abriches outro espectáculo. Para que o son non dea un salto, non fai nada ata que pasa polo nivel
que hai. A partir de aí van xuntos.

## Cara a outros equipos {#to-other-devices}

Ao revés, un cue pode [enviar mensaxes](messages.md) a outros equipos.

## O que non poden facer {#what-they-cannot-do}

O que chega de fóra segue as mesmas regras ca ti: dous GO demasiado xuntos son un, e un cue
que non está listo non fai disparar o seguinte. Non pode cambiar o espectáculo. Unha orde que
chega con máis dun segundo de atraso descártase, salvo que sexa unha que para.
