# Cues en GO

## GO en stand-by {#go-and-standby}

GO start de cue die **stand-by** staat en zet de volgende daar. De pijlen omhoog en omlaag kiezen een andere, en
**Stand-by zetten** in de details doet hetzelfde. De stand-by veranderen verandert nooit wat er klinkt.

GO is gemaakt om niet te verrassen:

- Een tweede druk per ongeluk, binnen 0,3 seconden, wordt genegeerd.
- Als de cue niet kan klinken, doet GO niets en blijft de cue daar, hoe vaak je ook drukt. Een melding zegt waarom. Verplaats de
  stand-by omlaag om verder te gaan.
- Als de cue nog laadt, klinkt hij zodra hij klaar is.

## De soorten cues {#the-kinds-of-cue}

Druk op **Toevoegen**:

| Cue | Wat hij doet |
|---|---|
| **Audiobestanden…** | Speelt een bestand af. Er kunnen er meerdere tegelijk klinken |
| **Fade** | Brengt een andere cue omhoog of omlaag naar een niveau, in een tijd. Hij kan hem aan het einde stoppen |
| **Stop** | Stopt één cue, of alles |
| **Uit de loop** | Laat een cue zijn [loop](sound.md#loops) verlaten aan het einde van de doorgang |
| **Wachten** | Duurt een tijd en doet niets |
| **Groep** | Start meerdere cues tegelijk |

Selecteer een cue om zijn details te zien: nummer, naam, notities, kleur, niveau, en hoeveel ervan naar elke [uitgang](outputs.md)
gaat. De notities van de cue die stand-by staat zie je naast GO: schrijf daar wanneer je moet drukken.

## Cues die cues starten {#cues-that-fire-cues}

In **Ervoor en erna** heeft elke cue:

- **Wachten ervoor:** de tijd van GO tot hij start.
- **Erna:** niets; **Doorgaan**, dat de volgende cue start, geteld vanaf het begin van deze; of **Volgen**, geteld vanaf zijn
  einde.

Een teken verbindt de rijen van een keten. GO zet de eerste cue stand-by die niemand anders zal starten. Wat nog komt zie je onderaan,
bij **WACHT**, met de resterende tijd en een knop om het te annuleren. Als je een cue stopt, wordt wat erop volgde niet gestart.

Een cue van een keten die niet kan klinken wordt weggelaten, met een melding, en de keten gaat door.

Een **groep** start zijn cues tegelijk, elk met zijn eigen wachttijd. GO start ze niet nog eens op zijn weg door de lijst.

## Scènes {#scenes}

Een **scène** is een titel die de cues eronder bevat, en andere scènes: akte 1, scène 1.2. Het driehoekje klapt hem in. GO ziet geen
scènes: het gaat van cue naar cue.

Een nieuwe cue krijgt het volgende nummer van zijn scène. Bestaande nummers veranderen nooit vanzelf, want ze kunnen in je script staan.
**Hernummeren** verandert ze als je daarom vraagt.

## Ongedaan maken {#undo}

Ctrl+Z (⌘Z op macOS) maakt ongedaan, en Ctrl+Shift+Z doet het opnieuw. Ze raken alleen het bewerken: nooit GO, een stop of wat er klinkt.
Een cue die klinkt kan niet worden verwijderd.
