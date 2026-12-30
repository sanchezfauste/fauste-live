# Licht und andere Geräte

Ein Cue kann eine Nachricht an ein anderes Gerät senden: ein Lichtpult, ein Mischpult oder ein
anderes Programm. Ein einziges GO bringt dann den Ton, das Bild und das Licht.

Fauste Live steuert das Licht nicht. Es sagt Ihrem Pult, was es tun soll, etwa zu seinem
nächsten Cue zu gehen, und Ihr Pult muss darauf eingerichtet sein, es über **MIDI** oder
**OSC** zu hören. Sein Handbuch sagt, welche Nachrichten es annimmt.

## Sagen, wohin sie gehen {#say-where-they-go}

In **Einstellungen**, unter **Nachrichten an andere Geräte**:

- **OSC-Ziel hinzufügen**, für ein Gerät im Netzwerk: Schreiben Sie seine IP-Adresse, etwa
  `192.168.1.20`, und den Port, an dem es hört.
- **MIDI-Ziel hinzufügen**, für eines, das an diesen Computer angeschlossen ist, und wählen Sie
  seinen Ausgang.

Geben Sie jedem einen Namen, etwa *Licht*. Die Show speichert nur den Namen. Auf einem anderen
Computer sagen Sie also einmal, wo *Licht* ist, und alle Cues stimmen.

![Ein Ziel in den Einstellungen](../../images/guide/destinations.png)

## Eine Nachricht hinzufügen {#add-a-message}

Drücken Sie **Hinzufügen**, **Nachricht an ein anderes Gerät**. Wählen Sie in den Details:

- **Was gesendet wird.** Über OSC eine Adresse wie `/cue/1/start` und, falls nötig, ihre
  Argumente. Über MIDI eine Note, ein Controllerwechsel, ein Programmwechsel oder eine ganze
  Nachricht in Hexadezimal, so wie Show-Steuerung geschrieben wird.
- **Ziel:** eines von Ihren.

![Die Details eines Nachrichten-Cues](../../images/guide/message.png)

**Jetzt senden** probiert sie aus, ohne die Liste zu berühren. Das gibt es nur im Modus Probe.

Es ist ein Cue wie jeder andere: Er kann warten, mit einem Ton in einer
[Gruppe](cues.md#cues-that-fire-cues) sein, einem anderen Cue folgen, im [Panel](panel.md) sein
oder eine Uhrzeit haben. Um das Licht mit der Musik zu starten, setzen Sie **Weiter** beim
ersten der beiden.

## Wenn sie nicht gesendet wird {#when-it-is-not-sent}

Der Ton wartet nie auf eine Nachricht, und GO geht immer weiter. Kann eine nicht gesendet
werden, sagt ein Hinweis, welche und warum, und der [Bericht](show.md#the-report) auch. Eine,
die nicht innerhalb einer Sekunde hinausgehen konnte, wird nicht verspätet gesendet.

**Prüfen** sagt, welche Nachrichten falsch geschrieben sind, auf diesem Computer kein Ziel
haben oder an einen MIDI-Ausgang gehen, der nicht angeschlossen ist.

Was es nicht wissen kann, ist, ob das andere Gerät sie gehört hat. OSC reist ohne Antwort.
Probieren Sie also jede Nachricht bei der Probe aus, mit dem echten Pult.

## Was nichts sendet {#what-does-not-send}

**JETZT STOPPEN** und **Ausblenden und alles stoppen** senden nichts: Das Licht bleibt, wie es
ist. Wenn Sie etwas anderes brauchen, bereiten Sie dafür einen Cue im Panel vor.

Auf [Android](phone.md) werden keine Nachrichten gesendet. **Prüfen** sagt es.
