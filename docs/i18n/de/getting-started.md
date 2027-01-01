# Erste Schritte

## Installation {#installing}

Die Dateien liegen auf der
[Seite der Versionen](https://github.com/sanchezfauste/fauste-live/releases).

| System | Datei | Wie |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Andere Linux-Systeme | AppImage | Als Programm ausführbar machen und öffnen. Es braucht FUSE |
| Windows 10 und 11 | `.msi` | Öffnen |
| macOS 11 oder neuer | `.dmg` | Die Anwendung in *Programme* ziehen |
| Android 10 oder neuer | `.apk`, wenn die Version es enthält | Auf dem Telefon öffnen und die Installation erlauben. Siehe [Auf einem Telefon oder Tablet](phone.md) |

Für eine Vorstellung sind unter Linux `.deb` oder `.rpm` dem AppImage vorzuziehen: Es gibt weniger Teile, die versagen
können.

Die Installationsdateien sind noch nicht signiert, daher warnt das System beim ersten Mal:

- **Windows:** *Weitere Informationen* und dann *Trotzdem ausführen* wählen.
- **macOS:** *Systemeinstellungen*, *Datenschutz & Sicherheit* öffnen und *Dennoch öffnen* wählen.

Das Programm aktualisiert sich nie von selbst. Installieren Sie keine neue Version am Tag einer Vorstellung.

## Eine erste Show {#a-first-show}

1. Fauste Live öffnen. Es gibt eine leere Show im Modus **Probe**.
2. **Hinzufügen**, **Audiodateien…** drücken und einige wählen. Sie lassen sich auch auf der Liste ablegen. Jede ist ein Cue.
3. Der erste Cue ist auf **Standby**, in Grün. **GO** oder die Leertaste drücken: Er erklingt, und der nächste geht auf
   Standby.
4. **Ausblenden und alles stoppen** oder Escape blendet alles aus und stoppt es. Zweimal Escape stoppt sofort.
   Jeder Cue, der erklingt, hat seinen eigenen Stopp mit dem Zeichen dessen, was er tun wird:
   zuerst blendet er aus, und während der Blende schneidet ein Quadrat ihn ab. Ein Band über der
   Schaltfläche zeigt, wie viel von der Blende noch bleibt.
5. Im Menü mit dem Namen der Show gibt **Speichern unter…** ihr einen Ort. Von da an wird sie nach jeder Änderung von selbst
   gespeichert.

Weiter: [Cues und GO](cues.md).
