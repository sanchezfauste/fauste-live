# Problemen oplossen

Na een storing speelt niets vanzelf. Dat is nooit de weg terug: GO is dat.

| Wat je ziet | Wat er gebeurt | Wat je doet |
|---|---|---|
| **Een apparaat is er niet** | De show gaat door zonder geluid daarop. GO werkt zoals altijd | Sluit het weer aan. Het geluid keert terug waar het hoort. Of druk in de melding op **Naar een andere uitgang sturen** |
| **Het venster sluit vanzelf** | Het geluid gaat door. Er opent zo een ander venster | Niets |
| **Het venster reageert niet** | Het geluid gaat door | Open Fauste Live opnieuw: het nieuwe venster neemt zijn plaats in |
| **De geluidsmotor is gestopt** | Wat klonk stopt. Er start een andere, met de show zoals hij was en dezelfde cue stand-by | Druk op GO, of breng in de repetitie de cue naar zijn plek |
| **Een cue kan niet klinken** | GO doet er niets mee | Verplaats de stand-by omlaag om hem over te slaan, of zoek zijn bestand vanuit de melding |
| **De show wordt niet opgeslagen** | De show gaat door, en er wordt een kopie bewaard in een andere map | Maak ruimte of sluit de schijf aan. Hij probeert het vanzelf opnieuw |

## Geen geluid {#no-sound}

1. Staat er iets bij **KLINKT**, en beweegt zijn meter? Zo niet, kijk dan naar het niveau van de cue.
2. Beweegt de meter van de uitgang? Zo niet, dan gaat de cue niet naar die uitgang.
3. Als hij beweegt, kijk dan naar het apparaat en de kanalen in **Uitgangen**, en daarna naar het volume van het systeem, de kabel en de mengtafel.

## Tikken of haperingen {#clicks-or-gaps}

Sluit andere programma's, en verhoog in **Instellingen** de **buffer** naar 512 of 1024. Het werkt de volgende keer dat je het programma opent. GO antwoordt iets later.

Als een melding zegt dat het systeem het geluid geen voorrang geeft, heeft je gebruiker op Linux toestemming voor realtime nodig: `rtkit` installeren is op de meeste desktops genoeg.

## De auteur inlichten {#telling-the-author}

Open een [issue](https://github.com/sanchezfauste/fauste-live/issues) met wat je deed, wat er gebeurde, en de bestanden van de map `logs`
([waar](data-and-backups.md#the-folders-of-the-application)). Ze bevatten de namen van je cues en bestanden: bekijk ze voordat je ze stuurt. Er wordt nooit iets vanzelf verstuurd.
