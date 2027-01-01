# Der Ausschnitt eines Klangs

In den Details eines Audio-Cues öffnet **Einrichten…** sein Fenster mit seiner Wellenform. Die
Marken ziehen oder die Zeiten eingeben. Das Mausrad, oder zwei Finger auf einem Touchscreen, vergrößert die Wellenform, und **Ganz
anzeigen** stellt sie zurück.

![Das Fenster eines Audio-Cues: ein Loop über der Wellenform und die Linie seines Pegels](../../images/guide/cue-window.png)

## Start, Ende und Blenden {#start-end-and-fades}

- **Start** und **Ende** bestimmen, was von der Datei zu hören ist. Die Datei ändert sich nie.
- **Einblenden** zählt ab dem Start, und **Ausblenden** endet am Ende.

Erklingt der Cue schon, sind die Änderungen beim nächsten Start zu hören.

## Der Pegel in einem Klang {#the-level-inside-a-sound}

Mit Punkten auf der Wellenform folgt der Pegel der Szene ohne weitere Cues: Die Musik wird
leiser, während gesprochen wird, und danach wieder lauter.

- Auf die Wellenform **doppelklicken** oder **Punkt hinzufügen** drücken und ihn ziehen. Oben
  sind 0 dB, unten ist Stille.
- Darunter hat jeder Punkt seinen Moment und seinen Pegel in Zahlen, und das Kreuz entfernt
  ihn.
- Zwischen zwei Punkten verläuft der Pegel gerade. Vor dem ersten und nach dem letzten bleibt
  er wie dort: Ein einzelner Punkt senkt den ganzen Klang.

Er senkt nur, ausgehend vom Pegel des Cues, sodass, was [angeglichen](#match-levels) wurde,
sicher bleibt. Die Punkte gehören zur Datei: In einem Loop hat sie jeder Durchgang wieder.

## Loops {#loops}

**Loop hinzufügen** wiederholt lückenlos, was zwischen seinem Start und seinem Ende liegt, eine
Anzahl von Durchgängen oder **bis zum Verlassen**.

Ein Cue kann mehrere Loops haben, einen nach dem anderen: die Strophe, bis der Schauspieler
auftritt, und dann den Refrain, bis er sich setzt. Der erste Loop nimmt den ganzen Ausschnitt
ein, also vor dem Hinzufügen eines weiteren kürzen. Sie erklingen der Reihe nach, und keiner
überlappt einen anderen. Ein Cue spielt bis zu 16.

Um ihn zu verlassen, unten bei dem, was erklingt, **Loop verlassen** am Cue drücken, oder einen
Cue **Loop-Ausstieg** vorbereiten, den GO startet. Der laufende Durchgang endet, und der Klang
geht mit dem weiter, was auf den Loop folgt, bis zum nächsten, falls es noch einen gibt. Jeder
Befehl verlässt einen Loop: den, der erklingt, oder den nächsten. So wartet Musik auf einen
Schauspieler und endet trotzdem so, wie sie komponiert wurde. Um mit demselben GO den nächsten
Cue einsetzen zu lassen, dient [die Wiederholung bis GO](cues.md#music-that-waits).

Ein Cue, der seinen ganzen Ausschnitt wiederholt, hat am Ende der Durchgänge keine Ausblendung, damit er an seinen Start anschließt.

## Stille kürzen {#trim-silences}

**Stille kürzen** rückt den Start und das Ende dorthin, wo die Datei erklingt. Es steht in den Details eines Audio-Cues und bei
seinem Ausschnitt, in den Details einer Szene für alle ihre Cues und im Menü der Show für alle. Es macht einen Ausschnitt nur
kürzer und schneidet nie in einen Loop. **Rückgängig** nimmt es zurück, auch für alle auf einmal.

## Pegel angleichen {#match-levels}

**Pegel angleichen**, an denselben Stellen, gibt jedem Cue den Pegel, bei dem er so laut ist wie die anderen, so wie Lautheit gehört
wird und nicht, wie seine Spitzen messen. Es zählt der Ausschnitt, den der Cue spielt. Keine Spitze geht über Vollaussteuerung,
daher kann ein Cue mit hohen Spitzen leiser bleiben. Ein Klang, der kürzer als 0,4 Sekunden oder still ist, bleibt, wie er ist.

Die Audiodateien, die Sie **hinzufügen**, werden von selbst angeglichen, in der Probe, einen
Moment nach dem Hinzufügen. Ein Pegel, den Sie schon gewählt haben, wird nicht angerührt, auch
nicht die Cues einer Show, die Sie öffnen. Um sie mit 0 dB hinzuzufügen, schalten Sie es in den
**Einstellungen** aus.

Es ist ein Ausgangspunkt: Donner und Flüstern sollten nicht gleich laut sein. Gleichen Sie an und senken Sie dann nach Gehör, was
in den Hintergrund gehört. Wie laut, und was als Stille gilt, steht in den **Einstellungen**.

![Die Einstellungen für das Kürzen und Angleichen](../../images/guide/matching.png)

## Die Fader {#the-faders}

Den Knopf ziehen, von jeder Stelle des Faders aus: Er bewegt sich mit Ihnen von dort, wo er war,
und ein Druck allein ändert nichts. Er hält an den Enden und bei 0 dB. **Strg** oder **Umschalt**
machen ihn zehnmal feiner, zwei Klicks auf den Knopf bringen ihn auf 0 dB zurück, und die Zahl
daneben lässt sich eintippen.

## Dateien mit mehr als zwei Kanälen {#files-with-more-than-two-channels}

Eine Aufnahme kann jedes Instrument in einem eigenen Kanal haben. Im Fenster des Cues unter
**Pegel und Ausgänge** **Kanäle der Datei wählen** ankreuzen und angeben, welche nach **Links**
und welche nach **Rechts** gehen. Um einen in der Mitte zu hören, ihn auf beiden Seiten ankreuzen.
Mehrere auf einer Seite addieren sich, also den Pegel des Cues senken, wenn es zu viel ist.

Ohne Wahl wird die Datei auf Stereo reduziert. Um jeden Kanal an seinen eigenen Ausgang zu senden, die Datei einmal für jeden
hinzufügen, in jedem Cue Kanal und Ausgang wählen und sie mit einer Gruppe zusammen starten.

## Die anderen absenken {#lowering-the-others}

Für eine Stimme über Musik das Fenster des Cues öffnen, der **spricht**, und **Die anderen
absenken, solange er erklingt** ankreuzen, unter **Was er mit den anderen macht**. Angeben, um wie
viel, wie lange sie zum Absenken brauchen und wie lange zum Zurückkehren.

Es wirkt auf alles, was erklingt und was inzwischen beginnt, und endet, wenn der Cue endet oder gestoppt wird. Zwei Cues, die
absenken, senken einander nicht ab, und bei mehreren zugleich zählt der stärkste. Die Blenden der Musik laufen darunter weiter.

## Anhören beim Vorbereiten {#listening-while-you-prepare}

Im Modus **Probe** bringt ein Klick auf die Wellenform oder auf den Verlauf eines Cues, der erklingt, ihn dorthin.
