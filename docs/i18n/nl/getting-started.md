# Eerste stappen

## Installeren {#installing}

De bestanden staan op de
[pagina met versies](https://github.com/sanchezfauste/fauste-live/releases).

| Systeem | Bestand | Hoe |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Andere Linux | AppImage | Sta toe dat het als programma wordt uitgevoerd en open het. Het heeft FUSE nodig |
| Windows 10 en 11 | `.msi` | Open het |
| macOS 11 of later | `.dmg` | Sleep de toepassing naar *Programma's* |
| Android 10 of later | `.apk`, als de versie die heeft | Open het op de telefoon en sta de installatie toe. Zie [Op een telefoon of tablet](phone.md) |

Kies voor een voorstelling op Linux liever de `.deb` of de `.rpm` dan de AppImage: er zijn minder onderdelen die kunnen falen.

De installatiebestanden zijn nog niet ondertekend, dus het systeem waarschuwt de eerste keer:

- **Windows:** kies *Meer informatie* en dan *Toch uitvoeren*.
- **macOS:** open *Systeeminstellingen*, *Privacy en beveiliging*, en kies *Open toch*.

Het programma werkt zichzelf nooit bij. Installeer geen nieuwe versie op de dag van een voorstelling.

## Een eerste show {#a-first-show}

1. Open Fauste Live. Er is een lege show, in de modus **Repetitie**.
2. Druk op **Toevoegen**, **Audiobestanden…** en kies er een paar. Je kunt ze ook op de lijst neerzetten. Elk ervan is een cue.
3. De eerste cue staat **stand-by**, in het groen. Druk op **GO**, of op de spatiebalk: hij klinkt, en de volgende gaat stand-by.
4. **Uitfaden en alles stoppen**, of Escape, fadet alles uit en stopt het. Tweemaal Escape stopt meteen.
   Elke cue die klinkt heeft zijn eigen stop, met het teken van wat die zal doen: eerst een fade
   en, tijdens de fade, een vierkant dat hem afkapt. Een band over de knop toont hoeveel er van
   de fade over is.
5. In het menu met de naam van de show geeft **Opslaan als…** hem een plek. Vanaf dan wordt hij na elke wijziging vanzelf
   opgeslagen.

Verder: [Cues en GO](cues.md).
