# Cues und GO

## GO und Standby {#go-and-standby}

GO startet den Cue auf **Standby** und setzt den nächsten dorthin. Die Pfeile nach oben und unten wählen einen anderen, und
**Auf Standby setzen** in seinen Details tut dasselbe. Den Standby zu ändern, ändert nie, was erklingt.

GO ist so gemacht, dass es nicht überrascht:

- Ein versehentlicher zweiter Druck innerhalb von 0,3 Sekunden wird ignoriert.
- Kann der Cue nicht erklingen, tut GO nichts, und der Cue bleibt dort, wie oft Sie auch drücken. Ein Hinweis sagt, warum.
  Um weiterzumachen, den Standby nach unten bewegen.
- Lädt der Cue noch, erklingt er, sobald er bereit ist.

## Die Arten von Cues {#the-kinds-of-cue}

**Hinzufügen** drücken:

| Cue | Was er tut |
|---|---|
| **Audiodateien…** | Spielt eine Datei. Mehrere können gleichzeitig erklingen |
| **Blende** | Hebt oder senkt einen anderen Cue in einer bestimmten Zeit auf einen Pegel. Er kann ihn am Ende stoppen |
| **Stopp** | Stoppt einen Cue oder alles |
| **Loop-Ausstieg** | Lässt einen Cue seinen [Loop](sound.md#loops) am Ende des Durchgangs verlassen |
| **Warten** | Dauert eine Zeit und tut nichts |
| **Gruppe** | Startet mehrere Cues gleichzeitig |

Einen Cue auswählen, um seine Details zu sehen: Nummer, Name, Notizen, Farbe, Pegel und wie viel davon an jeden
[Ausgang](outputs.md) geht. Die Notizen des Cues auf Standby stehen neben GO: Schreiben Sie dort hin, wann zu drücken ist.

## Cues, die Cues starten {#cues-that-fire-cues}

Unter **Davor und danach** hat jeder Cue:

- **Davor warten:** die Zeit von GO bis zu seinem Start.
- **Danach:** nichts; **Weiter**, das den nächsten Cue ab dem Start dieses Cues gezählt startet; oder **Folgen**, ab
  seinem Ende gezählt.

Ein Zeichen verbindet die Zeilen einer Kette. GO setzt den ersten Cue auf Standby, den sonst niemand startet. Was noch kommt,
steht unten unter **WARTEN**, mit der verbleibenden Zeit und einer Schaltfläche zum Abbrechen. Wird ein Cue gestoppt, startet
nicht, was auf ihn folgte.

Ein Cue einer Kette, der nicht erklingen kann, wird mit einem Hinweis ausgelassen, und die Kette geht weiter.

Eine **Gruppe** startet ihre Cues gleichzeitig, jeden mit seiner eigenen Wartezeit. GO startet sie auf dem Weg durch die Liste
nicht noch einmal.

## Szenen {#scenes}

Eine **Szene** ist ein Titel, der die Cues darunter und weitere Szenen enthält: Akt 1, Szene 1.2. Das Dreieck klappt sie ein.
GO sieht keine Szenen: Es geht von Cue zu Cue.

Ein neuer Cue bekommt die nächste Nummer seiner Szene. Vorhandene Nummern ändern sich nie von selbst, denn sie könnten in Ihrem
Regiebuch stehen. **Neu nummerieren** ändert sie, wenn Sie es verlangen.

## Rückgängig machen {#undo}

Strg+Z (⌘Z unter macOS) macht rückgängig, und Strg+Umschalt+Z stellt wieder her. Beide betreffen nur das Bearbeiten: nie GO,
einen Stopp oder das, was erklingt. Ein Cue, der erklingt, kann nicht gelöscht werden.
