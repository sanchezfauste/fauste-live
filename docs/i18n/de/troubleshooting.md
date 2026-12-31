# Fehlerbehebung

Nach einem Fehler spielt nichts von selbst. Der Weg zurück ist nie das, sondern GO.
Die einzige Ausnahme ist ein Cue mit einer [Uhrzeit](cues.md#at-a-time-of-the-day), wenn Sie vorher zur Vorstellung gewechselt hatten.

| Was Sie sehen | Was geschieht | Was zu tun ist |
|---|---|---|
| **Ein Gerät ist nicht da** | Die Show geht ohne Ton darauf weiter. GO funktioniert wie immer | Wieder anschließen. Der Ton kehrt dorthin zurück, wo er sein soll. Oder im Hinweis **An einen anderen Ausgang senden** drücken |
| **Das Fenster schließt sich von selbst** | Der Ton geht weiter. Gleich öffnet sich ein neues Fenster | Nichts |
| **Das Fenster antwortet nicht** | Der Ton geht weiter | Fauste Live erneut öffnen: Das neue Fenster nimmt seinen Platz ein |
| **Die Tonmaschine wurde beendet** | Was erklang, verstummt. Eine neue startet, mit der Show, wie sie war, und demselben Cue auf Standby | GO drücken, oder in der Probe den Cue an seine Stelle bringen |
| **Ein Cue kann nicht erklingen** | GO tut bei ihm nichts | Den Standby nach unten bewegen, um ihn zu überspringen, oder seine Datei über den Hinweis suchen |
| **GO tut nichts, und was erklingt, ist angehalten** | GO startet den Cue auf Standby. Es setzt nicht fort, was angehalten ist | **Fortsetzen** drücken |
| **Ein Cue wurde nicht zu seiner Uhrzeit gestartet** | Er war nicht bereit, alles war angehalten, oder die Uhr sprang darüber | GO auf ihm drücken, wenn er noch gebraucht wird |
| **Die Leinwand der Projektion ist nicht da** | Der Ton geht weiter. Das Bild geht nie auf einen anderen Bildschirm | Das Kabel ansehen. Das Bild kommt von selbst zurück |
| **Die Projektion fällt immer wieder aus** | Sie wird nicht mehr gestartet. Der Ton geht weiter | In den **Einstellungen** ihren Bildschirm erneut wählen und den Treiber der Grafikkarte prüfen |
| **… ist auf der Leinwand nicht zu sehen** | Was dort war, bleibt | Nachsehen, ob sich die Datei in einem anderen Programm öffnet. Für Videos in den **Einstellungen** nach [FFmpeg](projection.md#before-you-start) sehen |
| **Eine Nachricht wird nicht gesendet** an ihr Ziel | Der Ton und die Liste gehen weiter. Das andere Gerät hat diese Nachricht nicht gehört | Tun Sie es an jenem Gerät von Hand. Prüfen Sie sein Kabel und sein Ziel in **Einstellungen** |
| **Die Show wird nicht gespeichert** | Die Show geht weiter, und eine Kopie liegt in einem anderen Ordner | Platz schaffen oder das Laufwerk anschließen. Es versucht es von selbst erneut |

## Kein Ton {#no-sound}

1. Steht etwas unter **ES ERKLINGEN**, und bewegt sich seine Anzeige? Wenn nicht, den Pegel des Cues ansehen.
2. Bewegt sich die Anzeige des Ausgangs? Steht dort **stummgeschaltet**, das **Mischpult** öffnen
   und **Stumm** drücken. Wenn nicht, geht der Cue nicht an diesen Ausgang, oder sein Fader ist
   unten.
3. Wenn sie sich bewegt, das Gerät und die Kanäle unter **Ausgänge** ansehen, dann die Lautstärke des Systems, das Kabel und das Mischpult.

## Knacken oder Aussetzer {#clicks-or-gaps}

Andere Programme schließen und in den **Einstellungen** den **Puffer** auf 512 oder 1024 erhöhen. Das wirkt beim nächsten Öffnen des Programms. GO antwortet
etwas später.

Sagt ein Hinweis, dass das System dem Ton keinen Vorrang gibt, braucht Ihr Benutzer unter Linux die Erlaubnis für Echtzeit: `rtkit` zu installieren reicht auf den
meisten Desktops.

## Dem Autor Bescheid geben {#telling-the-author}

Ein [Issue](https://github.com/sanchezfauste/fauste-live/issues) öffnen mit dem, was Sie getan haben, was geschehen ist, und den Dateien des Ordners `logs`
([wo](data-and-backups.md#the-folders-of-the-application)). Sie enthalten die Namen Ihrer Cues und Dateien: Sehen Sie sie an, bevor Sie sie senden. Nichts wird je
von selbst gesendet.
