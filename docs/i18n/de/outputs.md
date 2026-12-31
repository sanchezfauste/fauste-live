# Die Ausgänge

Eine Show hat einen oder mehrere **Ausgänge** mit einem Namen: *Haupt*, *Effekte*, *Bühne*. Eine neue Show hat einen, in Stereo.
**Ausgänge** in der Leiste fügt sie hinzu und weist sie zu.

- In den Details jedes Cues wählen Sie, wie viel davon an jeden Ausgang geht.
- Unter **Ausgänge** wählen Sie, über welches Gerät und welche Kanäle jeder Ausgang **auf diesem Computer** geht.

So hängt die Show nicht von der Soundkarte ab. In einem anderen Theater weisen Sie nur die Ausgänge neu zu, und die Cues bleiben, wie
sie sind. Für ein Mischpult mit Musik und Effekten auf verschiedenen Kanälen zwei Ausgänge anlegen und sie den Kanälen 1–2 und 3–4 der
Karte zuweisen.

Ein nicht zugewiesener Ausgang erklingt auf dem Gerät des Systems, daher öffnet sich eine Show überall, und nichts geht verloren.

![Die Ausgänge einer Show](../../images/guide/outputs.png)

## Ein Cue in mehreren Ausgängen {#a-cue-in-several-outputs}

In den Details eines Audio-Cues seine Ausgänge wählen. Jeder hat:

- seinen **Pegel**, wenn die Show mehr als einen hat;
- seine **Balance**, wenn er zwei Seiten hat: zur einen Seite hin wird die andere leiser. Zwei
  Klicks bringen sie zurück in die Mitte.

![Der Pegel und die Ausgänge eines Cues](../../images/guide/cue-outputs.png)

## Einen Klang bewegen {#moving-a-sound}

Ein Cue **Blende** kann auch die **Ausgänge** eines Cues ändern, der erklingt, jeden mit seinem
Pegel und seiner Balance: ein Auto, das die Bühne überquert, oder Musik, die vom Saal in ein
Radio im Bühnenbild wandert.

1. Eine **Blende** für den Klang hinzufügen und ihre Dauer wählen.
2. Unter **Ausgänge, die sich ändern** die wählen, die sich bewegen. Um den Klang von einem Ort
   zum anderen zu bringen, den ersten auf -∞ und den zweiten auf 0 dB stellen.
3. **Pegel des Cues ändern** abwählen, wenn sich nur die Ausgänge ändern, und **Am Ende
   stoppen**, wenn er weitergeht.

![Die Details eines Fades](../../images/guide/fade.png)

Was nicht gewählt wird, bleibt, wie es ist. Mit **Gleiche Leistung** ist der Klang unterwegs so
stark wie an beiden Enden.

## Der Pegel eines Ausgangs, und ihn testen {#the-level-of-an-output-and-trying-it}

Jeder Ausgang hat einen **Pegel auf diesem Computer**, über dem jedes Cues. Senken Sie die ganze Show oder nur die Effekte, ohne einen
Cue anzufassen: Er steht nicht in der Show, also hat ein anderes Theater seinen eigenen. Er lässt sich auch in der Vorstellung ändern,
während es erklingt.

Es ist derselbe Pegel wie der im Mischpult.

**Testen** spielt einen Ton in diesem Ausgang, erst links und dann rechts: So wissen Sie, dass jeder Lautsprecher dort ist, wo er
sein soll. Es geht in der Probe, und jeder der Stopps beendet es. Sein Pegel und seine Länge stehen in den **Einstellungen**.

## Das Mischpult {#the-mixer}

**Mischpult** in der Leiste öffnet einen Streifen für jeden Ausgang, nebeneinander wie an einem
echten Pult:

- seinen **Fader** mit der Skala in Dezibel. Ziehen Sie ihn, drücken Sie zweimal darauf, um auf 0
  dB zurückzugehen, oder tippen Sie die Zahl darunter ein;
- seine **Anzeige**, und darüber die bisher höchste Spitze. Diese Zahl drücken, um neu zu
  beginnen;
- **Stumm**, das den Ausgang zum Schweigen bringt und seinen Pegel behält. Solange er
  stummgeschaltet ist, sagt es der untere Rand des Fensters, und **Prüfen** auch.

![Das Mischpult mit zwei Ausgängen](../../images/guide/mixer.png)

Es ist ein Fenster, das sich verschieben lässt, und GO und die Tasten wirken weiter. Es lässt sich
in der Vorstellung benutzen. Die Pegel und Stummschaltungen gehören zu diesem Computer, bleiben
beim Schließen erhalten und sind nicht in der Show.

Die Fader und Stummschaltungen lassen sich auch [von einem MIDI-Controller oder per OSC
bewegen](control.md#the-mixer).

## Die Pegelanzeigen {#the-meters}

Unten im Fenster hat jeder Ausgang seinen Pegel in Dezibel unter Vollaussteuerung, über einem
Lineal mit umso mehr Zahlen, je mehr Platz da ist. Die weiße Marke hält die letzte Spitze, und die
Zahl ist die bisher höchste. Wird sie rot, ging die Summe der Cues über Vollaussteuerung und der
Ton wurde beschnitten: diesen Ausgang oder die gemeinsam erklingenden Cues senken und die Zahl
drücken, um neu zu beginnen.

## Im Kopfhörer anhören {#listening-in-your-headphones}

Um einen Cue vor dem Publikum zu hören, **Eigener Kopfhörer** am Ende von **Ausgänge** wählen: ein anderes Gerät oder Kanäle der
Karte, die kein Ausgang nutzt, etwa 3–4. Dann den Kopfhörer in den Details eines Cues drücken oder unter seiner Wellenform, wo ein Klick
den Kopfhörer an eine andere Stelle bringt. Es geht in beiden Modi und bewegt nichts an der Show.

Die Anwendung sendet es nie dorthin, wo ein Ausgang erklingt, und auch nicht an ein anderes Gerät, wenn der Kopfhörer abgezogen wird.
**JETZT STOPPEN** bringt auch ihn zum Schweigen; **Ausblenden und alles stoppen** nicht.

Dieselbe Karte kann zweimal in der Liste stehen, einmal über das System und einmal direkt, und die Anwendung kann nicht wissen, dass es
dieselbe ist. Probieren Sie es aus, bevor das Publikum kommt.

## Mehrere Geräte {#several-devices}

Ausgänge können gleichzeitig auf verschiedenen Geräten liegen. Jedes Gerät hat seine eigene Uhr, daher können zwei lange Klänge
auseinanderlaufen. Was zusammenbleiben muss, sollte ein Gerät nutzen.

## Welches Gerät wählen {#which-device-to-choose}

Das Tonsystem des Computers verzögert seine gemeinsam genutzten Geräte, und Bluetooth verzögert noch viel mehr. **Ausgänge** sagt,
was jedes zu GO hinzufügt, in Bernstein, wenn es viel ist. Damit GO sofort antwortet, eine Soundkarte mit Kabel nutzen und, wenn die Liste
ihn anbietet, ihren direkten oder exklusiven Eintrag.
