# Cues und GO

## GO und Standby {#go-and-standby}

GO startet den Cue auf **Standby** und setzt den nächsten dorthin. Die Pfeile nach oben und unten wählen einen anderen, und
**Auf Standby setzen** in seinen Details tut dasselbe. Den Standby zu ändern, ändert nie, was erklingt.

GO ist so gemacht, dass es nicht überrascht:

- Ein versehentlicher zweiter Druck innerhalb von 0,3 Sekunden wird ignoriert.
- Kann der Cue nicht erklingen, tut GO nichts, und der Cue bleibt dort, wie oft Sie auch drücken. Ein Hinweis sagt, warum.
  Um weiterzumachen, den Standby nach unten bewegen.
- Lädt der Cue noch, erklingt er, sobald er bereit ist.

## Was eine Zeile sagt {#what-a-row-says}

Neben dem Namen jedes Cues stehen seine Notizen, soweit sie passen, oder nur das Zeichen eines
Blatts, wenn kein Platz ist. Danach kommen die Zeichen für das, was er tut: seine Wartezeit,
seine [Loops](sound.md#loops) mit ihren Durchgängen (∞ bis zum Verlassen) und was danach kommt.

## Die Arten von Cues {#the-kinds-of-cue}

**Hinzufügen** drücken:

| Cue | Was er tut |
|---|---|
| **Audiodateien…** | Spielt eine Datei. Mehrere können gleichzeitig erklingen |
| **Bilder und Videos…**, **Text auf der Leinwand**, **Schwarze Leinwand** | Was der [Projektor](projection.md) zeigt |
| **Blende** | Bringt einen anderen Cue in einer bestimmten Zeit auf einen Pegel oder [von einem Ausgang zu einem anderen](outputs.md#moving-a-sound). Er kann ihn am Ende stoppen |
| **Stopp** | Stoppt einen Cue oder alles |
| **Loop-Ausstieg** | Lässt einen Cue seinen [Loop](sound.md#loops) am Ende des Durchgangs verlassen |
| **Warten** | Dauert eine Zeit und tut nichts |
| **Gruppe** | Startet mehrere Cues, gleichzeitig oder nacheinander |
| **Nachricht an ein anderes Gerät** | Sagt dem [Licht oder einem anderen Programm](messages.md), was es tun soll |
| **Springen zu** | Bringt den Standby zu einem anderen Cue der Liste |

Einen Cue auswählen, um seine Details zu sehen: Nummer, Name, Notizen, Farbe, Pegel und wie viel davon an jeden
[Ausgang](outputs.md) geht. Die Notizen des Cues auf Standby stehen neben GO: Schreiben Sie dort hin, wann zu drücken ist.

## Cues, die Cues starten {#cues-that-fire-cues}

Unter **Davor und danach** hat jeder Cue:

- **Davor warten:** die Zeit von GO bis zu seinem Start.
- **Danach:** nichts; **Weiter**, das den nächsten Cue ab dem Start dieses Cues gezählt startet; **Folgen**, ab
  seinem Ende gezählt; oder, bei einem Audio-Cue, **Bei GO**, das [ihn bis GO wiederholt](#music-that-waits).

Ein Zeichen verbindet die Zeilen einer Kette. GO setzt den ersten Cue auf Standby, den sonst niemand startet. Was noch kommt,
steht unten unter **WARTEN**, mit der verbleibenden Zeit und einer Schaltfläche zum Abbrechen. Wird ein Cue gestoppt, startet
nicht, was auf ihn folgte.

Ein Cue einer Kette, der nicht erklingen kann, wird mit einem Hinweis ausgelassen, und die Kette geht weiter.

Eine **Gruppe** startet ihre Cues gleichzeitig, jeden mit seiner eigenen Wartezeit. GO startet sie auf dem Weg durch die Liste
nicht noch einmal.

Mit **Nacheinander** in den Details der Gruppe setzt jeder Cue ein, wenn der vorige endet: die Musik vor dem Einlass. Zwischen zwei
Klängen kann eine **Überblendung** liegen, und die Gruppe kann sich mehrmals wiederholen oder bis sie gestoppt wird. Der Pfeil neben
jedem Cue ändert die Reihenfolge. Bei dem, was erklingt, hat die Gruppe eine eigene Zeile, mit einer Schaltfläche für ihren nächsten
Cue und einer zum Stoppen.

## Musik, die wartet {#music-that-waits}

Mit **Bei GO** unter **Danach** läuft der Cue in seinem letzten [Loop](sound.md#loops), oder in
seinem ganzen Ausschnitt, wenn er keinen hat, bis Sie GO drücken. Dann:

1. Der laufende Durchgang endet, mit dem, was auf den Loop folgt. Gibt es noch weitere Loops,
   erklingt jeder einmal.
2. Der Cue auf Standby setzt ein, beim allernächsten Sample, wenn er ein Klang ohne Wartezeit ist.

Währenddessen sagt GO, dass es den nächsten Cue jetzt einsetzen lässt, und der Standby zeigt, wie lange es noch dauert. Kann die Bühne
nicht warten, noch einmal GO drücken: Der nächste setzt sofort ein und die Musik wird ausgeblendet. So oder so startet er nur einmal. Den
Standby zu bewegen bricht seinen Einsatz ab, aber nicht das Ende des Loops.

## Eine Musik statt einer anderen {#one-music-in-place-of-another}

**Die anderen stoppen, wenn er startet**, in den Details eines Audio-Cues, blendet den Rest der Liste aus, wenn er einsetzt. Das Panel
bleibt unberührt, wenn Sie es nicht ankreuzen.

## Anhalten {#pausing}

**Alles anhalten**, oder die Taste P, lässt alles, wo es ist, auch was auf seinen Start wartet. Dieselbe Schaltfläche setzt es fort. Jeder
Cue, der erklingt, hat in seiner Zeile seine eigene Pause. Solange etwas angehalten ist, sagt es ein Hinweis, und GO startet weiterhin den
nächsten Cue. Nichts läuft von selbst weiter.

## Heute nicht {#not-tonight}

**Ausschalten** in den Details eines Cues lässt ihn gedimmt an seinem Platz, aber GO übergeht ihn. War er in einer Kette, ändern sich die
Zeiten der anderen nicht. **Prüfen** nennt die ausgeschalteten Cues, damit keiner vergessen wird.

## Sprünge {#jumps}

Käme der Standby auf einen Cue **Springen zu**, geht er zu dessen Ziel. Ein GO braucht es nicht. So beginnt ein Teil der Liste von vorn. Der
Pfeil nach unten geht über ihn hinweg, ohne ihm zu folgen, um mit der Show weiterzumachen.

## Zu einer Uhrzeit {#at-a-time-of-the-day}

Die Uhr des Computers kann einen Cue starten: **Zu einer Uhrzeit starten** in seinen Details ankreuzen. Das geschieht einmal am Tag und nur in
der **Vorstellung**.

- Was als Nächstes kommt, steht immer unten, mit der verbleibenden Zeit und einer Schaltfläche, um es für diesen Tag abzubrechen.
- Ist es der Cue auf Standby, rückt der Standby weiter. Ein GO in den zwei Sekunden danach wird ignoriert, weil Sie es gerade drücken
  wollten.
- Einer, den GO an diesem Tag schon gestartet hat, startet nicht noch einmal.
- **Er startet nie zu spät.** War seine Datei nicht bereit, alles angehalten oder der Computer im Ruhezustand, sagt es ein Hinweis, und Sie
  entscheiden.
- Öffnen Sie eine Show, die schon in der Vorstellung ist, fragt ein Hinweis, bevor die Uhrzeiten gelten.

## Szenen {#scenes}

Eine **Szene** ist ein Titel, der die Cues darunter und weitere Szenen enthält: Akt 1, Szene 1.2. Das Dreieck klappt sie ein.
GO sieht keine Szenen: Es geht von Cue zu Cue.

Ein neuer Cue bekommt die nächste Nummer seiner Szene. Vorhandene Nummern ändern sich nie von selbst, denn sie könnten in Ihrem
Regiebuch stehen. **Neu nummerieren** ändert sie, wenn Sie es verlangen.

## Weniger Schritte {#fewer-steps}

- **Mehrere Cues zugleich:** Strg+Klick (⌘ unter macOS) nimmt einen Cue zur Auswahl hinzu,
  Umschalt+Klick alle bis zu ihm, und Strg+A wählt alle sichtbaren aus. Dann lassen sie sich
  gemeinsam verschieben, duplizieren, ausschalten, färben oder löschen, ihre Klänge kürzen und
  angleichen oder Einstellungen bei allen einfügen. Jede Aktion ist ein einziger Schritt zum
  Rückgängigmachen. Wenn einer davon klingt, wird keiner gelöscht. In der Kopie eines Klangs
  mit seiner Blende wirkt die neue Blende auf den neuen Klang. **Mehrere auswählen** im Menü
  einer Zeile macht es ohne Tastatur.
- **Duplizieren**, oder Strg+D, legt eine Kopie hinter den ausgewählten Cue. Die Kopie hat keine Uhrzeit.
- **Seine Einstellungen kopieren** merkt sich die eines Cues. In den Details eines anderen Cues, oder einer Szene für alle ihre Cues, wählen Sie,
  welche eingefügt werden, etwa der Pegel oder die Blenden.
- **Suchen**, oder Strg+F, sieht in den Nummern, Namen, Notizen und Dateien nach, in der Liste und im Panel. Es bewegt nie den Standby.

## Rückgängig machen {#undo}

Strg+Z (⌘Z unter macOS) macht rückgängig, und Strg+Umschalt+Z stellt wieder her. Beide betreffen nur das Bearbeiten: nie GO,
einen Stopp oder das, was erklingt. Ein Cue, der erklingt, kann nicht gelöscht werden.
