# Pedalen, pads en andere programma's

De show kan van buiten het toetsenbord van de computer worden gestart. Het staat uit tot je het aanzet in **Instellingen**, onder **Bediening van buitenaf**, en het werkt ook
met het venster gesloten.

## MIDI {#midi}

1. Vink **Naar MIDI-controllers luisteren** aan. De aangesloten controllers staan eronder.
2. Druk op de knop naast wat je wilt doen, en dan op het pedaal, de pad of de toets van je controller. Zolang hij wacht, doet die druk niets met de show.

Elke knop van het [paneel](panel.md) kan zijn eigen hebben. Eén bericht doet één ding: leer je het ergens anders opnieuw aan, dan verlaat het de eerste plek.

Als een controller wordt losgekoppeld, zegt een melding dat. Sluit hem weer aan en hij werkt meteen.

## OSC {#osc}

Vink **Naar OSC van andere programma's luisteren** aan en stuur naar de UDP-poort die wordt getoond:

| Adres | Wat het doet |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Uitfaden en alles stoppen |
| `/fauste/panic` | NU STOPPEN |
| `/fauste/black` | Maakt het [scherm](projection.md) zwart. Het geluid gaat door |
| `/fauste/pause`, `/fauste/resume` | Alles pauzeren, en hervatten |
| `/fauste/next`, `/fauste/previous` | Verplaatsen de stand-by |
| `/fauste/standby` met een nummer, zoals `2.1` | Zet die cue stand-by |
| `/fauste/panel/1` | De eerste knop van het paneel, enzovoort |
| `/fauste/output/1/level` met een getal, zoals `-6.0` | Niveau van de eerste uitgang, in decibel. -60 of minder is stilte |
| `/fauste/output/1/fader` met een getal van 0 tot 1 | Hetzelfde, als stand van de fader |
| `/fauste/output/1/mute` met 1 of 0 | Dempt de eerste uitgang, of niet meer. Zonder getal wisselt het |

Een eerste argument van 0 is een knop die wordt losgelaten, en doet niets. Bij de uitgangen is het
een waarde.

Alleen programma's op deze computer worden gehoord. **Ook vanaf andere apparaten in het netwerk** opent het voor allemaal, zonder wachtwoord: gebruik een netwerk dat alleen jij beheert.

## De mixer {#the-mixer}

Elke uitgang heeft twee regels in **Bediening van buitenaf**: zijn **niveau**, voor een fader of
een draaiknop, en zijn **demping**, voor een knop. Om een fader aan te leren, druk je op de knop
van zijn regel en beweeg je hem van beneden naar boven.

De fader van de controller staat misschien niet waar het niveau is, omdat je het op het scherm
hebt verplaatst of een andere show hebt geopend. Om te voorkomen dat het geluid springt, doet hij
niets tot hij langs het huidige niveau komt. Vanaf dan gaan ze samen.

## Naar andere apparaten {#to-other-devices}

Andersom kan een cue [berichten sturen](messages.md) naar andere apparaten.

## Wat ze niet kunnen {#what-they-cannot-do}

Wat van buiten komt volgt dezelfde regels als jij: twee GO's te dicht op elkaar zijn er één, en een cue die niet klaar is start niet de volgende. Het kan de show niet wijzigen. Een
opdracht die meer dan een seconde te laat aankomt wordt weggegooid, tenzij het er een is die stopt.
