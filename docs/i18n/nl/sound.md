# Het deel van een geluid

In de details van een audiocue opent **Deel, fades en loop…** zijn golfvorm. Sleep de markeringen of typ de tijden. Het wiel brengt de golfvorm
dichterbij, en **Geheel tonen** zet hem terug.

## Begin, einde en fades {#start-end-and-fades}

- **Begin** en **Einde** kiezen wat er van het bestand te horen is. Het bestand verandert nooit.
- De **Fade-in** telt vanaf het begin, en de **Fade-out** eindigt aan het einde.

Als de cue al klinkt, zijn de wijzigingen te horen als hij de volgende keer wordt gestart.

## Het niveau binnen een geluid {#the-level-inside-a-sound}

Met punten op de golfvorm volgt het niveau de scène zonder meer cues: de muziek zakt terwijl er
gesproken wordt en komt daarna weer op.

- **Dubbelklik** op de golfvorm, of druk op **Punt toevoegen**, en versleep het punt. Bovenaan
  is 0 dB en onderaan is stilte.
- Daaronder heeft elk punt zijn moment en zijn niveau in cijfers, en het kruis verwijdert het.
- Tussen twee punten loopt het niveau in een rechte lijn. Voor het eerste en na het laatste
  blijft het zoals daar: één punt alleen verlaagt het hele geluid.

Het gaat alleen omlaag vanaf het niveau van de cue, dus wat je [gelijkmaakte](#match-levels)
blijft veilig. De punten horen bij het bestand: in een loop heeft elke doorgang ze opnieuw.

## Loops {#loops}

**Loop toevoegen** herhaalt wat tussen zijn begin en zijn einde ligt, zonder gat, een aantal
doorgangen of **tot hij wordt verlaten**.

Een cue kan meer loops hebben, de een na de ander: het couplet tot de acteur opkomt, en dan het
refrein tot die gaat zitten. De eerste loop neemt het hele deel in, dus maak hem korter voor je
er nog een toevoegt. Ze klinken op volgorde en geen enkele overlapt een andere. Een cue speelt
er tot 16.

Druk om hem te verlaten op **Loop verlaten** bij de cue onderaan, in wat er klinkt, of bereid
een cue **Uit de loop** voor die GO start. De lopende doorgang eindigt en het geluid gaat
verder met wat op de loop volgt, tot de volgende als er nog een is. Elke opdracht verlaat één
loop: die er klinkt, of de volgende. Zo wacht muziek op een acteur en eindigt ze toch zoals ze
is gecomponeerd. Gebruik [het herhalen tot GO](cues.md#music-that-waits) om met dezelfde GO de
volgende cue te laten beginnen.

Een cue die zijn hele deel herhaalt heeft geen fade-out aan het einde van elke doorgang, zodat hij op zijn begin aansluit.

## Stiltes bijsnijden {#trim-silences}

**Stiltes bijsnijden** verplaatst het begin en het einde naar waar het bestand klinkt. Het staat in de details van een audiocue en bij zijn deel,
in de details van een scène voor al haar cues, en in het menu van de show voor allemaal. Het maakt een deel alleen korter en snijdt nooit in
een loop. **Ongedaan maken** draait het terug, ook voor allemaal tegelijk.

## Niveaus gelijkmaken {#match-levels}

**Niveau gelijkmaken**, op dezelfde plekken, geeft elke cue het niveau waarop hij even luid is als de andere, zoals luidheid wordt gehoord en niet
zoals zijn pieken meten. Wat telt is het deel dat de cue speelt. Geen piek gaat over volle schaal, dus een cue met hoge pieken kan zachter
blijven. Een geluid korter dan 0,4 seconden, of stil, blijft zoals het is.

Het is een beginpunt: donder en gefluister horen niet even luid te zijn. Maak ze gelijk, en verlaag dan op het gehoor wat naar de achtergrond
hoort. Hoe luid, en wat als stilte telt, staat in **Instellingen**.

## Bestanden met meer dan twee kanalen {#files-with-more-than-two-channels}

Een opname kan elk instrument in een eigen kanaal hebben. Vink in de details van de cue **Kanalen van het bestand kiezen** aan en geef aan welke naar
**Links** en welke naar **Rechts** gaan. Om er een in het midden te horen, vink je hem aan beide kanten aan. Meerdere aan één
kant tellen op, dus verlaag het niveau van de cue als het te veel is.

Zonder keuze wordt het bestand teruggebracht tot stereo. Om elk kanaal naar zijn eigen uitgang te sturen, voeg je het bestand voor elk een keer
toe, kies je in elke cue het kanaal en de uitgang, en start je ze samen met een groep.

## De andere verlagen {#lowering-the-others}

Voor een stem over muziek open je de details van de cue die **spreekt** en vink je **De andere verlagen terwijl hij klinkt** aan. Geef aan hoeveel, hoe lang ze doen over
het zakken en hoe lang over het terugkeren.

Het werkt op alles wat klinkt en alles wat intussen start, en eindigt als de cue eindigt of wordt gestopt. Twee cues die verlagen verlagen
elkaar niet, en bij meerdere tegelijk telt de diepste. De fades van de muziek lopen eronder door.

## Beluisteren tijdens het voorbereiden {#listening-while-you-prepare}

In de modus **Repetitie** brengt een klik op de golfvorm, of op de voortgang van een cue die klinkt, hem daarheen.
