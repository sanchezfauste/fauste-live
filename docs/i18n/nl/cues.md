# Cues en GO

## GO en stand-by {#go-and-standby}

GO start de cue die **stand-by** staat en zet de volgende daar. De pijlen omhoog en omlaag kiezen een andere, en
**Stand-by zetten** in de details doet hetzelfde. De stand-by veranderen verandert nooit wat er klinkt.
De lijst volgt hem, zodat je altijd ziet wat er hierna komt.

GO is gemaakt om niet te verrassen:

- Een tweede druk per ongeluk, binnen 0,3 seconden, wordt genegeerd.
- Als de cue niet kan klinken, doet GO niets en blijft de cue daar, hoe vaak je ook drukt. Een melding zegt waarom. Verplaats de
  stand-by omlaag om verder te gaan.
- Als de cue nog laadt, klinkt hij zodra hij klaar is.

## Wat een rij zegt {#what-a-row-says}

Naast de naam van elke cue staan zijn notities, voor zover ze passen, of alleen het teken van
een blad als er geen plaats is. Daarna komen de tekens van wat hij doet: zijn wachttijd, zijn
[loops](sound.md#loops) met hun herhalingen (∞ tot je hem verlaat) en wat erna komt.

![De lijst: de rode cue klinkt, en de groene staat stand-by](../../images/guide/list.png)

## De soorten cues {#the-kinds-of-cue}

Druk op **Toevoegen**:

| Cue | Wat hij doet |
|---|---|
| **Audiobestanden…** | Speelt een bestand af. Er kunnen er meerdere tegelijk klinken |
| **Beelden en video's…**, **Tekst op het scherm**, **Zwart scherm** | Wat de [projector](projection.md) laat zien |
| **Fade** | Brengt een andere cue omhoog of omlaag naar een niveau, of [van de ene uitgang naar de andere](outputs.md#moving-a-sound), in een tijd. Hij kan hem aan het einde stoppen |
| **Stop** | Stopt één cue, of alles |
| **Uit de loop** | Laat een cue zijn [loop](sound.md#loops) verlaten aan het einde van de doorgang |
| **Wachten** | Duurt een tijd en doet niets |
| **Groep** | Start meerdere cues, tegelijk of na elkaar |
| **Bericht naar een ander apparaat** | Vertelt het [licht of een ander programma](messages.md) wat het moet doen |
| **Ga naar** | Brengt de stand-by naar een andere cue van de lijst |

Een nieuwe fade, stop of loop-uitgang werkt op de cue die je hebt geselecteerd, en komt er direct
achter, of achter zijn groep. **Werkt op**, in de details, wijzigt dat; je kunt ook een groep
kiezen, en dan bereikt hij al haar cues. Zonder geselecteerde cue legt een stop alles het zwijgen
op. In de rij brengt een druk op de naam rechts je naar die cue.

Het menu van een cue, met de rechtermuisknop, voegt deze cues er direct onder toe.

![Het menu van een cue](../../images/guide/cue-menu.png)

Een **wachttijd** vertraagt de cue erna: GO, vijf seconden, en de volgende komt binnen. Om één cue
te vertragen is zijn eigen **Wachten ervoor** eenvoudiger.

Selecteer een cue om zijn details te zien: nummer, naam, notities, kleur, niveau, en hoeveel ervan naar elke [uitgang](outputs.md)
gaat. De notities van de cue die stand-by staat zie je naast GO: schrijf daar wanneer je moet drukken.

![De details van een cue](../../images/guide/details.png)

**Instellen…** opent het venster van een audiocue: zijn [golfvorm](sound.md), zijn niveau en
uitgangen, zijn beeld als het een video is, en wat hij met de andere doet. Verplaats het of maak
het groter: het bedekt nooit GO of wat er klinkt, en de toetsen blijven werken. Selecteer een
andere cue en het venster toont die.

## Cues die cues starten {#cues-that-fire-cues}

In **Ervoor en erna** heeft elke cue:

- **Wachten ervoor:** de tijd van GO tot hij start.
- **Erna:** niets; **Doorgaan**, dat de volgende cue start, geteld vanaf het begin van deze; **Volgen**, geteld vanaf zijn
  einde; of, bij een audiocue, **Bij GO**, dat [hem herhaalt tot GO](#music-that-waits).

De lijst heeft een kolom voor elke tijd: **Vooraf**, **Duur** en **Daarna**. Die welke loopt vult
zich gaandeweg, met de verstreken tijd erin. De pijl in **Daarna** zegt of de volgende cue
binnenkomt geteld vanaf het begin van deze (↓) of vanaf zijn einde (⤓).

GO zet de eerste cue stand-by die niemand anders zal starten. Wat nog komt zie je bij wat er
klinkt, met de resterende tijd en een knop om het te annuleren. Als je een cue stopt, wordt wat
erop volgde niet gestart.

![Wat er klinkt: een beeld op het scherm, de muziek en de cue die vanzelf begint](../../images/guide/sounding.png)

Een cue van een keten die niet kan klinken wordt weggelaten, met een melding, en de keten gaat door.

## Groepen {#groups}

Een **groep** start meerdere cues met één GO. Haar cues zijn de rijen eronder, links verbonden
door een lijn, en GO start ze niet nog eens op zijn weg door de lijst.

Om er een te maken, [selecteer je meerdere cues](#scenes) en druk je op **Groeperen**. Daarna:

- Sleep een cue tussen die van de groep en hij hoort erbij; sleep hem eruit en hij hoort er niet
  meer bij. **Uit de groep halen** doet hetzelfde.
- Als de groep geselecteerd is, komt wat je toevoegt erin.
- De pijl van haar rij klapt haar in, om een lange lijst in één oogopslag te zien. Ingeklapt zegt
  ze hoeveel cues ze bevat en of er een klinkt.
- **Groep opheffen** laat de cues in de lijst. **Groep met zijn cues verwijderen** niet.

Kies in de details hoe GO ze start. De rij van de groep heeft het teken van elke manier:

- **Allemaal tegelijk:** elk met zijn eigen wachttijd. Voor donder met zijn regen.
- **Na elkaar:** elke cue begint als de vorige eindigt. Voor de muziek voordat de deuren opengaan.
  Er kan een **crossfade** tussen twee geluiden zitten, en de groep kan zich een aantal keer
  herhalen of tot je haar stopt. In wat er klinkt heeft de groep een eigen rij, met een knop om
  naar haar volgende cue te gaan en een om haar te stoppen.

![De details van een groep](../../images/guide/group.png)

In een show die met versie 0.2.0 of eerder is gemaakt, kunnen de cues van een groep ergens anders
in de lijst staan. De details van de groep zeggen het, en **Zijn cues naar binnen halen** zet ze
eronder.

**Een cue aan de groep toevoegen**, in de details, neemt ook de knoppen van het paneel, die daar
blijven.

## Muziek die wacht {#music-that-waits}

Met **Bij GO** in **Erna** draait de cue rond in zijn laatste [loop](sound.md#loops), of in
zijn hele deel als hij er geen heeft, tot je op GO drukt. Dan:

1. De lopende doorgang eindigt, met wat op de loop volgt. Als er nog meer loops zijn, klinkt
   elk ervan één keer.
2. De cue die stand-by staat begint, op de eerstvolgende sample als het een geluid zonder wachttijd is.

Ondertussen zegt GO dat het de volgende cue nu laat beginnen, en de stand-by toont hoelang het nog duurt. Als het toneel niet kan wachten, druk
dan nog eens op GO: de volgende begint meteen en de muziek fadet uit. Hoe dan ook wordt hij maar één keer gestart. De stand-by verplaatsen
annuleert zijn begin, maar niet het einde van de loop.

## De ene muziek in plaats van de andere {#one-music-in-place-of-another}

**De andere stoppen als hij begint**, in het venster van een audiocue, fadet de rest van de lijst
uit als hij begint. Het paneel blijft ongemoeid, tenzij je het aanvinkt.

## Pauzeren {#pausing}

**Alles pauzeren**, of de toets P, laat alles waar het is, ook wat nog moet beginnen. Dezelfde knop hervat het. Elke cue die klinkt heeft in zijn rij
een eigen pauze. Zolang er iets gepauzeerd is zegt een melding dat, en GO start nog steeds de volgende cue. Niets gaat vanzelf verder.

Duurt de scène langer dan de muziek, druk dan op **nog een keer** (de pijlen met een 1) in wat er
klinkt: aan het einde begint hij opnieuw, zonder onderbreking, en de knop springt vanzelf terug.
Druk er voor het einde nog eens op als het niet meer nodig is.

## Vanavond niet {#not-tonight}

Druk op **Uitschakelen** in de details van een cue en hij blijft gedimd op zijn plek, maar GO slaat hem over. Zat hij in een keten, dan veranderen de
tijden van de andere niet. **Controle** noemt de uitgeschakelde cues, zodat er geen wordt vergeten.

## Sprongen {#jumps}

Als de stand-by bij een cue **Ga naar** zou komen, gaat hij naar het doel daarvan. Er is geen GO voor nodig. Zo begint een stuk van de lijst opnieuw. De
pijl omlaag gaat eroverheen zonder hem te volgen, om verder te gaan met de show.

## Op een tijdstip {#at-a-time-of-the-day}

De klok van de computer kan een cue starten: vink **Op een tijdstip starten** aan in zijn details. Het gebeurt één keer per dag en alleen in
**Voorstelling**.

- Wat er komt zie je altijd bij wat er klinkt, met de resterende tijd en een knop om het voor die
  dag te annuleren.
- Is het de cue die stand-by staat, dan schuift de stand-by door. Een GO in de twee seconden erna wordt genegeerd, omdat je er net op wilde drukken.
- Een cue die GO die dag al heeft gestart, wordt niet opnieuw gestart.
- **Hij wordt nooit te laat gestart.** Was zijn bestand niet klaar, alles gepauzeerd of sliep de computer, dan zegt een melding dat, en beslis jij.
- Open je een show die al in Voorstelling staat, dan vraagt een melding het voordat de tijden gelden.

## Scènes {#scenes}

Een **scène** is een titel die de cues eronder bevat, en andere scènes: akte 1, scène 1.2. Het driehoekje klapt hem in. GO ziet geen
scènes: het gaat van cue naar cue.

Een nieuwe cue krijgt het volgende nummer van zijn scène. Bestaande nummers veranderen nooit vanzelf, want ze kunnen in je script staan.
**Hernummeren** verandert ze als je daarom vraagt.

## Minder stappen {#fewer-steps}

- **Meerdere cues tegelijk:** Ctrl+klik (⌘ op macOS) voegt een cue toe aan de selectie,
  Shift+klik alle cues tot daar, en Ctrl+A selecteert alles wat zichtbaar is. Daarna kun je ze
  samen verplaatsen, dupliceren, uitschakelen, kleuren of verwijderen, hun geluiden bijsnijden
  en gelijkmaken of instellingen op allemaal plakken. Elke actie is één stap om ongedaan te
  maken. Als een ervan klinkt, wordt er geen verwijderd. In een kopie van een geluid met zijn
  fade werkt de nieuwe fade op het nieuwe geluid. **Meerdere selecteren**, in het menu van een
  rij, doet het zonder toetsenbord.
- **Dupliceren**, of Ctrl+D, zet een kopie na de geselecteerde cue. De kopie heeft geen tijdstip.
- **Zijn instellingen kopiëren** onthoudt die van een cue. Kies in de details van een andere cue, of van een scène voor al haar cues, welke je plakt, zoals het
  niveau of de fades.
- **Zoeken**, of Ctrl+F, kijkt in de nummers, namen, notities en bestanden, van de lijst en van het paneel. Het verplaatst nooit de stand-by.

## Ongedaan maken {#undo}

Ctrl+Z (⌘Z op macOS) maakt ongedaan, en Ctrl+Shift+Z doet het opnieuw. Ze raken alleen het bewerken: nooit GO, een stop of wat er klinkt.
Een cue die klinkt kan niet worden verwijderd.
