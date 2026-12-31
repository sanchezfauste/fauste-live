# Daten und Sicherungen

## Die Show {#the-show}

Die Show ist eine einzige Datei `.fshow` (`.fauste-live` bis Version 0.2.0: Diese lassen sich
weiterhin öffnen und werden dort gespeichert, wo sie sind). Unter Windows, und unter Linux mit dem
Paket `.deb` oder `.rpm`, öffnet ein Doppelklick darauf die Anwendung mit dieser Show. Sie öffnet
sich in der Probe und solange nichts erklingt, sie stoppt also nie eine Vorstellung. Sie enthält
den Ton nicht: Sie weiß, wo jede Datei ist. Dateien im Ordner der Show oder darin werden
wiedergefunden, wenn der ganze Ordner umzieht. [Mit ihren Medien
speichern…](show.md#to-another-computer) sammelt sie alle.

Sie wird eine Sekunde nach jeder Änderung von selbst gespeichert. Die zehn Versionen davor liegen daneben, von `.bak1` (der neuesten) bis `.bak10`. Ist die
Datei beschädigt, öffnet sich die neueste gute, und ein Hinweis sagt es.

Eine neue Show liegt im Ordner der Anwendung, bis **Speichern unter…** ihr einen Ort gibt.

## Die Ordner der Anwendung {#the-folders-of-the-application}

| System | Daten der Shows, Berichte und Protokolle | Einstellungen |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | derselbe |

Mit der Umgebungsvariable `FAUSTE_LIVE_HOME` liegt alles in dem Ordner, den sie nennt.

Der Ordner `analysis` mit den Wellenformen kann jederzeit gelöscht werden: Sie werden neu erstellt. Beim Start der Anwendung belegt er nie mehr als 512 MB.

## Bilder und Videos {#pictures-and-videos}

Siehe, [was projiziert werden kann](projection.md#adding-them). **Mit ihren Medien speichern…** kopiert auch sie.

## Audiodateien {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD und andere. Eine Datei mit mehr als zwei Kanälen wird auf Stereo reduziert, oder Sie
[wählen ihre Kanäle](sound.md#files-with-more-than-two-channels).

Für eine Vorstellung macht WAV oder FLAC mit der Rate Ihrer Soundkarte (meist 48 000 Hz) dem Computer am wenigsten Arbeit.

Ändern Sie eine Datei mit einem anderen Programm, übernimmt die Anwendung die neue einige Sekunden, nachdem sie sich nicht mehr ändert. In der Vorstellung
behalten die bereiten Cues, was sie hatten, bis Sie zur Probe zurückkehren, damit nichts ein GO aufhält.
