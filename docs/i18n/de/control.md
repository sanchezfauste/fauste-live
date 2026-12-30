# Pedale, Pads und andere Programme

Die Show lässt sich von außerhalb der Computertastatur auslösen. Das ist aus, bis Sie es in den **Einstellungen** unter
**Steuerung von außen** einschalten, und es funktioniert auch bei geschlossenem Fenster.

## MIDI {#midi}

1. **Auf MIDI-Controller hören** ankreuzen. Die angeschlossenen stehen darunter.
2. Die Schaltfläche neben dem drücken, was Sie tun möchten, und dann das Pedal, das Pad oder die Taste Ihres Controllers. Solange sie
   wartet, tut dieser Druck nichts an der Show.

Jede Schaltfläche des [Panels](panel.md) kann ihre eigene haben. Eine Nachricht tut eines: Wird sie anderswo neu angelernt, verlässt sie
die erste Stelle.

Wird ein Controller abgezogen, sagt es ein Hinweis. Wieder anstecken, und er funktioniert sofort.

## OSC {#osc}

**Auf OSC anderer Programme hören** ankreuzen und an den angezeigten UDP-Port senden:

| Adresse | Was sie tut |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Ausblenden und alles stoppen |
| `/fauste/panic` | JETZT STOPPEN |
| `/fauste/black` | Macht die [Leinwand](projection.md) schwarz. Der Ton geht weiter |
| `/fauste/pause`, `/fauste/resume` | Alles anhalten und fortsetzen |
| `/fauste/next`, `/fauste/previous` | Bewegen den Standby |
| `/fauste/standby` mit einer Nummer, etwa `2.1` | Setzt diesen Cue auf Standby |
| `/fauste/panel/1` | Die erste Schaltfläche des Panels, und so weiter |
| `/fauste/output/1/level` mit einer Zahl wie `-6.0` | Pegel des ersten Ausgangs, in Dezibel. -60 oder weniger ist Stille |
| `/fauste/output/1/fader` mit einer Zahl von 0 bis 1 | Dasselbe, als Stellung des Faders |
| `/fauste/output/1/mute` mit 1 oder 0 | Schaltet den ersten Ausgang stumm oder wieder ein. Ohne Zahl wechselt es |

Ein erstes Argument von 0 ist eine losgelassene Taste und tut nichts. Bei den Ausgängen ist es ein
Wert.

Gehört werden nur Programme auf diesem Computer. **Auch von anderen Geräten im Netzwerk** öffnet es für alle, ohne Passwort: Nutzen Sie ein Netzwerk, das nur
Sie kontrollieren.

## Das Mischpult {#the-mixer}

Jeder Ausgang hat zwei Zeilen unter **Steuerung von außen**: seinen **Pegel**, für einen Fader
oder Drehregler, und seine **Stummschaltung**, für eine Taste. Um einen Fader anzulernen, die
Schaltfläche seiner Zeile drücken und ihn von unten nach oben bewegen.

Der Fader des Controllers steht vielleicht nicht dort, wo der Pegel ist, weil Sie ihn auf dem
Bildschirm bewegt oder eine andere Show geöffnet haben. Damit der Ton nicht springt, tut er
nichts, bis er am vorhandenen Pegel vorbeikommt. Von da an gehen beide zusammen.

## An andere Geräte {#to-other-devices}

Umgekehrt kann ein Cue [Nachrichten](messages.md) an andere Geräte senden.

## Was sie nicht können {#what-they-cannot-do}

Was von außen kommt, folgt denselben Regeln wie Sie: Zwei zu schnelle GO sind eines, und ein Cue, der nicht bereit ist, startet nicht den
nächsten. Es kann die Show nicht ändern. Ein Befehl, der mehr als eine Sekunde zu spät kommt, wird verworfen, es sei denn, er stoppt etwas.
