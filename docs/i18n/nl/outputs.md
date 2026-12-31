# De uitgangen

Een show heeft een of meer **uitgangen** met een naam: *Hoofd*, *Effecten*, *Podium*. Een nieuwe show heeft er een, in stereo. **Uitgangen**, in de
balk, voegt ze toe en wijst ze toe.

- In de details van elke cue kies je hoeveel ervan naar elke uitgang gaat.
- In **Uitgangen** kies je via welk apparaat en welke kanalen elke uitgang naar buiten gaat **op deze computer**.

Zo hangt de show niet af van de geluidskaart. In een ander theater wijs je alleen de uitgangen opnieuw toe, en de cues blijven zoals ze zijn. Voor een
mengtafel met muziek en effecten op verschillende kanalen maak je twee uitgangen en wijs je ze toe aan kanaal 1–2 en 3–4 van de kaart.

Een uitgang die niet is toegewezen klinkt op het apparaat van het systeem, dus een show opent overal en er gaat niets verloren.

![De uitgangen van een show](../../images/guide/outputs.png)

## Een cue in meer uitgangen {#a-cue-in-several-outputs}

Kies in de details van een audiocue zijn uitgangen. Elk heeft:

- zijn **niveau**, als de show er meer dan één heeft;
- zijn **balans**, als hij twee kanten heeft: naar de ene kant wordt de andere zachter. Twee
  klikken brengen hem terug naar het midden.

![Het niveau en de uitgangen van een cue](../../images/guide/cue-outputs.png)

## Een geluid verplaatsen {#moving-a-sound}

Een cue **Fade** kan ook de **uitgangen** veranderen van een cue die klinkt, elk met zijn
niveau en zijn balans: een auto die over het toneel rijdt, of muziek die van de zaal naar een
radio in het decor gaat.

1. Voeg een **Fade** toe voor het geluid en kies zijn duur.
2. Kies bij **Uitgangen die veranderen** de uitgangen die bewegen. Zet, om het geluid van de
   ene plek naar de andere te brengen, de eerste op -∞ en de tweede op 0 dB.
3. Vink **Niveau van de cue wijzigen** uit als alleen de uitgangen veranderen, en **Aan het
   einde stoppen** als het doorgaat.

![De details van een fade](../../images/guide/fade.png)

Wat je niet kiest blijft zoals het is. Met **Gelijk vermogen** is het geluid onderweg even
sterk als aan beide uiteinden.

## Het niveau van een uitgang, en hem testen {#the-level-of-an-output-and-trying-it}

Elke uitgang heeft een **niveau op deze computer**, boven op dat van elke cue. Verlaag de hele show, of alleen de effecten, zonder een cue aan te raken: het
staat niet in de show, dus een ander theater heeft zijn eigen niveau. Je kunt het ook tijdens de voorstelling wijzigen, terwijl het klinkt.

Het is hetzelfde niveau als dat van de mixer.

**Testen** speelt een toon in die uitgang, eerst links en dan rechts: zo weet je dat elke luidspreker is waar hij hoort. Het werkt in de repetitie, en elk van
de stops beëindigt het. Het niveau en de lengte staan in **Instellingen**.

## De mixer {#the-mixer}

**Mixer**, in de balk, opent een strook voor elke uitgang, naast elkaar zoals op een mengtafel:

- zijn **fader**, met de schaal in decibel. Sleep hem, druk er twee keer op om terug te gaan naar
  0 dB, of typ het cijfer eronder;
- zijn **meter**, en daarboven de hoogste piek tot nu toe. Druk op dat cijfer om opnieuw te
  beginnen;
- **Dempen**, dat de uitgang het zwijgen oplegt en zijn niveau bewaart. Zolang hij gedempt is,
  zegt de onderkant van het venster het, en **Controle** ook.

![De mixer, met twee uitgangen](../../images/guide/mixer.png)

Het is een venster dat je kunt verplaatsen, en GO en de toetsen blijven werken. Je kunt het in
Voorstelling gebruiken. De niveaus en dempingen zijn van deze computer, blijven bewaard als je
afsluit en staan niet in de show.

De faders en dempingen kunnen ook [vanaf een MIDI-controller of via OSC worden
bewogen](control.md#the-mixer).

## De meters {#the-meters}

Onderaan het venster heeft elke uitgang zijn niveau, in decibel onder volle schaal, boven een
liniaal met meer cijfers naarmate er meer ruimte is. De witte streep houdt de laatste piek vast,
en het cijfer is de hoogste tot nu toe. Wordt het rood, dan ging de som van de cues over volle
schaal en is het geluid afgekapt: verlaag die uitgang, of de cues die samen klinken, en druk op
het cijfer om opnieuw te beginnen.

## Beluisteren in je koptelefoon {#listening-in-your-headphones}

Om een cue eerder dan het publiek te horen, kies je **Je koptelefoon** onderaan **Uitgangen**: een ander apparaat, of kanalen van de kaart die geen uitgang
gebruikt, zoals 3–4. Druk dan op de koptelefoon in de details van een cue, of onder zijn golfvorm, waar een klik de koptelefoon naar een ander moment brengt. Het werkt in
beide modi, en verplaatst niets van de show.

De toepassing stuurt het nooit naar waar een uitgang klinkt, en ook niet naar een ander apparaat als de koptelefoon wordt losgekoppeld. **NU STOPPEN** legt ook die stil;
**Uitfaden en alles stoppen** niet.

Dezelfde kaart kan twee keer in de lijst staan, een keer via het systeem en een keer rechtstreeks, en de toepassing kan niet weten dat het dezelfde is. Test het voordat het
publiek binnenkomt.

## Meerdere apparaten {#several-devices}

Uitgangen kunnen tegelijk op verschillende apparaten zitten. Elk apparaat heeft zijn eigen klok, dus twee lange geluiden kunnen uit elkaar lopen. Wat samen moet blijven,
hoort één apparaat te gebruiken.

## Welk apparaat te kiezen {#which-device-to-choose}

Het geluidssysteem van de computer voegt een vertraging toe aan zijn gedeelde apparaten, en Bluetooth voegt er veel meer toe. **Uitgangen** zegt wat elk toevoegt aan GO,
in amber als het veel is. Gebruik, om GO meteen te laten antwoorden, een geluidskaart met kabel en, als de lijst die biedt, de directe of exclusieve ingang ervan.
