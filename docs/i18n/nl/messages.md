# Licht en andere apparaten

Een cue kan een bericht sturen naar een ander apparaat: een lichttafel, een mengtafel of een
ander programma. Eén GO brengt dan het geluid, het beeld en het licht.

Fauste Live bestuurt het licht niet. Het vertelt je tafel wat die moet doen, zoals naar de
volgende cue gaan, en je tafel moet klaarstaan om het te horen via **MIDI** of **OSC**. De
handleiding ervan zegt welke berichten hij aanneemt.

## Zeggen waar ze heen gaan {#say-where-they-go}

In **Instellingen**, onder **Berichten naar andere apparaten**:

- **OSC-bestemming toevoegen**, voor een apparaat in het netwerk: schrijf het IP-adres, zoals
  `192.168.1.20`, en de poort waarop het luistert.
- **MIDI-bestemming toevoegen**, voor een apparaat dat op deze computer is aangesloten, en kies
  de uitgang.

Geef elke bestemming een naam, zoals *Licht*. De show bewaart alleen de naam, dus op een andere
computer zeg je één keer waar *Licht* is en alle cues kloppen.

![Een bestemming in de instellingen](../../images/guide/destinations.png)

## Een bericht toevoegen {#add-a-message}

Druk op **Toevoegen**, **Bericht naar een ander apparaat**. Kies in de details:

- **Wat er wordt verzonden.** Via OSC een adres zoals `/cue/1/start` en, als het die nodig
  heeft, de argumenten. Via MIDI een noot, een controllerwijziging, een programmawijziging, of
  een heel bericht in hexadecimaal, zoals showbesturing wordt geschreven.
- **Bestemming:** een van die van jou.

![De details van een berichtcue](../../images/guide/message.png)

**Nu verzenden** probeert het uit zonder de lijst aan te raken. Dit is er alleen in Repetitie.

Het is een cue als elke andere: hij kan wachten, met een geluid in een
[groep](cues.md#cues-that-fire-cues) zitten, een andere cue volgen, in het [paneel](panel.md)
staan of een tijdstip hebben. Om het licht met de muziek te starten, zet je **Doorgaan** bij de
eerste van de twee.

## Als het niet wordt verzonden {#when-it-is-not-sent}

Het geluid wacht nooit op een bericht, en GO gaat altijd door. Als er een niet kan worden
verzonden, zegt een melding welke en waarom, en het [verslag](show.md#the-report) ook. Een
bericht dat niet binnen een seconde weg kon, wordt niet te laat verzonden.

**Controle** zegt welke berichten niet goed geschreven zijn, geen bestemming hebben op deze
computer, of naar een MIDI-uitgang gaan die niet is aangesloten.

Wat het niet kan weten, is of het andere apparaat het heeft gehoord. OSC reist zonder antwoord,
dus probeer elk bericht in de repetitie, met de echte tafel.

## Wat niets verzendt {#what-does-not-send}

**NU STOPPEN** en **Uitfaden en alles stoppen** verzenden niets: het licht blijft zoals het is.
Heb je iets anders nodig, maak er dan een cue voor in het paneel.

Op [Android](phone.md) worden geen berichten verzonden. **Controle** zegt het.
