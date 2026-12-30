# Gegevens en back-ups

## De show {#the-show}

De show is één `.fshow`-bestand (`.fauste-live` tot versie 0.2.0: die gaan nog steeds open en
worden opgeslagen waar ze staan). Op Windows, en op Linux met het pakket `.deb` of `.rpm`, opent
een dubbelklik erop de toepassing met die show. Hij opent in Repetitie en terwijl er niets klinkt,
dus hij stopt nooit een voorstelling. Het bevat de audio niet: het weet waar elk bestand is.
Bestanden in de map van de show, of daarbinnen, worden teruggevonden als de hele map verhuist.
[Opslaan met zijn media…](show.md#to-another-computer) brengt ze allemaal bijeen.

Hij wordt vanzelf opgeslagen, een seconde na elke wijziging. De tien versies ervoor staan ernaast, van `.bak1` (de nieuwste) tot `.bak10`. Als het bestand beschadigd is, opent de nieuwste goede en
zegt een melding dat.

Een nieuwe show blijft in de map van de toepassing tot **Opslaan als…** hem een plek geeft.

## De mappen van de toepassing {#the-folders-of-the-application}

| Systeem | Showgegevens, verslagen en logboeken | Instellingen |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | dezelfde |

Met de omgevingsvariabele `FAUSTE_LIVE_HOME` staat alles in de map die zij noemt.

De map `analysis`, met de golfvormen, kan op elk moment worden verwijderd: ze worden opnieuw gemaakt. Bij het starten van de toepassing neemt hij nooit meer dan 512 MB in.

## Beelden en video's {#pictures-and-videos}

Zie [wat er geprojecteerd kan worden](projection.md#adding-them). **Opslaan met zijn media…** kopieert ze ook.

## Audiobestanden {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD en andere. Een bestand met meer dan twee kanalen wordt teruggebracht tot stereo, of je
[kiest zijn kanalen](sound.md#files-with-more-than-two-channels).

Voor een voorstelling is WAV of FLAC met de frequentie van je geluidskaart (meestal 48 000 Hz) het minste werk voor de computer.

Als je een bestand met een ander programma wijzigt, neemt de toepassing het nieuwe over enkele seconden nadat het niet meer verandert. In Voorstelling houden de cues die klaar zijn wat ze hadden tot je
teruggaat naar Repetitie, zodat niets een GO ophoudt.
