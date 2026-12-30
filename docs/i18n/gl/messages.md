# Luces e outros equipos

Un cue pode enviar unha mensaxe a outro equipo: unha mesa de luces, unha mesa de son ou outro
programa. Así, un só GO trae o son, a imaxe e a luz.

Fauste Live non controla as luces. Dille á túa mesa que facer, como pasar ao seu seguinte cue,
e a túa mesa ten que estar preparada para oílo por **MIDI** ou **OSC**. O seu manual di que
mensaxes admite.

## Dicir onde van {#say-where-they-go}

En **Configuración**, en **Mensaxes a outros equipos**:

- **Engadir un destino OSC**, para un equipo da rede: escribe o seu enderezo IP, como
  `192.168.1.20`, e o porto onde escoita.
- **Engadir un destino MIDI**, para un conectado a este ordenador, e escolle a súa saída.

Ponlle un nome a cada un, como *Luces*. O espectáculo só garda o nome, así que noutro ordenador
dis unha vez onde está *Luces* e todos os cues quedan ben.

![Un destino na configuración](../../images/guide/destinations.png)

## Engadir unha mensaxe {#add-a-message}

Preme **Engadir**, **Mensaxe a outro equipo**. Nos seus detalles escolle:

- **Que se envía.** Por OSC, un enderezo como `/cue/1/start` e, se os precisa, os seus
  argumentos. Por MIDI, unha nota, un cambio de control, un cambio de programa, ou unha mensaxe
  enteira en hexadecimal, que é como se escribe o control de espectáculos.
- **Destino:** un dos teus.

![Os detalles dun cue de mensaxe](../../images/guide/message.png)

**Enviar agora** próbaa sen tocar a lista. Só está en Ensaio.

É un cue coma os demais: pode esperar, estar nun [grupo](cues.md#cues-that-fire-cues) cun son,
seguir a outro cue, estar no [panel](panel.md) ou ter unha hora do día. Para disparar a luz coa
música, pon **Continuar** no primeiro dos dous.

## Cando non se envía {#when-it-is-not-sent}

O son nunca agarda por unha mensaxe, e GO sempre segue. Se unha non se pode enviar, un aviso di
cal e por que, e tamén o [informe](show.md#the-report). A que non puido saír nun segundo non se
envía tarde.

**Comprobar** di que mensaxes están mal escritas, non teñen destino neste ordenador, ou van a
unha saída MIDI que non está conectada.

O que non pode saber é se o outro equipo a oíu. OSC viaxa sen resposta, así que proba todas as
mensaxes no ensaio, coa mesa de verdade.

## O que non envía {#what-does-not-send}

**PARAR XA** e **Fundido e parar todo** non envían nada: a luz queda como está. Se precisas
outra cousa, prepáralle un cue no panel.

En [Android](phone.md) non se envían mensaxes. **Comprobar** dío.
