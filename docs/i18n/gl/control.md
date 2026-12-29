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

Un primeiro argumento de 0 é un botón que se solta, e non fai nada.

Só se escoitan os programas deste ordenador. **Tamén desde outros dispositivos da rede** ábreo a todos, sen
contrasinal: usa unha rede que só controles ti.

Ao revés, un cue pode [enviar mensaxes](messages.md) a outros equipos.

## O que non poden facer {#what-they-cannot-do}

O que chega de fóra segue as mesmas regras ca ti: dous GO demasiado xuntos son un, e un cue
que non está listo non fai disparar o seguinte. Non pode cambiar o espectáculo. Unha orde que
chega con máis dun segundo de atraso descártase, salvo que sexa unha que para.
