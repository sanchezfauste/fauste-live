# Les sortides

Un espectacle té una o més **sortides** amb un nom: *Principal*, *Efectes*, *Escenari*. Un
espectacle nou en té una, en estèreo. **Sortides**, a la barra, n'afegeix i les
assigna.

- Als detalls de cada cue tries quant en va a cada sortida.
- A **Sortides** tries per quin dispositiu i quins canals surt cada sortida **en
  aquest ordinador**.

Així l'espectacle no depèn de la targeta de so. En un altre teatre només tornes a assignar
les sortides, i els cues es queden com estan. Per fer servir una taula de mescles amb la
música i els efectes en canals diferents, fes dues sortides i assigna-les als canals 1–2 i
3–4 de la targeta.

Una sortida sense assignar sona al dispositiu del sistema, així que un espectacle s'obre a
tot arreu i no es perd res.

![Les sortides d'un espectacle](../../images/guide/outputs.png)

## Un cue en unes quantes sortides {#a-cue-in-several-outputs}

Als detalls d'un cue d'àudio, tria les seves sortides. Cadascuna té:

- el seu **nivell**, quan l'espectacle en té més d'una;
- el seu **balanç**, si té dos costats: cap a un costat, l'altre baixa. Amb dos clics torna al
  centre.

![El nivell i les sortides d'un cue](../../images/guide/cue-outputs.png)

## Moure un so {#moving-a-sound}

Un cue de **Fos** també pot canviar les **sortides** d'un cue que sona, cadascuna amb el seu
nivell i el seu balanç: un cotxe que travessa l'escenari, o una música que va de la sala a una
ràdio de l'escenografia.

1. Afegeix un **Fos** per al so i tria'n la durada.
2. A **Sortides que canvien**, tria les que es mouen. Per portar el so d'un lloc a un altre,
   posa la primera a -∞ i la segona a 0 dB.
3. Desmarca **Canvia el nivell del cue** si només canvien les sortides, i **Atura'l al final**
   si continua sonant.

![Els detalls d'un fos](../../images/guide/fade.png)

El que no tries es queda com està. Amb **Potència constant** el so és igual de fort pel camí
que als dos extrems.

## El nivell d'una sortida, i provar-la {#the-level-of-an-output-and-trying-it}

Cada sortida té un **nivell en aquest ordinador**, per sobre del de cada cue. Abaixa tot
l'espectacle, o només els efectes, sense tocar cap cue: no és a l'espectacle, així que un
altre teatre té el seu. També es pot canviar durant la funció, mentre sona.

És el mateix nivell que el del mesclador.

**Prova-la** fa sonar un to en aquella sortida, a l'esquerra i després a la dreta: així
saps que cada altaveu és on ha de ser. Funciona a l'assaig, i qualsevol de les aturades
l'acaba. El seu nivell i la seva durada són a **Configuració**.

## El mesclador {#the-mixer}

**Mesclador**, a la barra, obre una tira per a cada sortida, l'una al costat de l'altra com en una
taula de mescles:

- el seu **fader**, amb l'escala en decibels. Arrossega'l, prem-lo dues vegades per tornar a 0 dB
  o escriu la xifra que té a sota;
- el seu **mesurador**, i a sobre el pic més alt fins ara. Prem aquesta xifra per tornar a
  començar;
- **Silencia**, que fa callar la sortida i en conserva el nivell. Mentre està silenciada ho diu la
  part de baix de la finestra, i també **Comprova**.

![El mesclador, amb dues sortides](../../images/guide/mixer.png)

És una finestra que pots moure, i GO i les tecles continuen funcionant. Es pot fer servir a
Funció. Els nivells i els silencis són d'aquest ordinador, es conserven en tancar i no són a
l'espectacle.

Els faders i els silencis també es poden [moure des d'un controlador MIDI o per
OSC](control.md#the-mixer).

## Els mesuradors {#the-meters}

A baix, a la finestra, cada sortida té el seu nivell, en decibels per sota del màxim digital,
sobre un regle amb més xifres com més espai hi ha. La marca blanca manté l'últim pic, i la xifra
és el més alt fins ara. Si es torna vermella, la suma dels cues ha passat del màxim i el so s'ha
retallat: abaixa aquella sortida, o els cues que sonen junts, i prem la xifra per tornar a
començar.

## Escoltar als auriculars {#listening-in-your-headphones}

Per sentir un cue abans que el públic, tria **Els teus auriculars** al final de
**Sortides**: un altre dispositiu, o canals de la targeta que no faci servir cap
sortida, com ara 3–4. Després prem els auriculars als detalls d'un cue, o sota la seva
forma d'ona, on un clic porta els auriculars a un altre moment. Funciona en tots dos modes
i no mou res de l'espectacle.

L'aplicació no l'envia mai on sona una sortida, ni a un altre dispositiu si es desendollen
els auriculars. **ATURA ARA** també el silencia; **Fos i atura-ho tot** no.

La mateixa targeta pot sortir dues vegades a la llista, una a través del sistema i una
directament, i l'aplicació no pot saber que és la mateixa. Prova-ho abans que entri el
públic.

## Diversos dispositius {#several-devices}

Les sortides poden ser en dispositius diferents alhora. Cada dispositiu té el seu rellotge,
així que dos sons llargs es poden separar. El que hagi d'anar junt ha d'usar un sol
dispositiu.

## Quin dispositiu triar {#which-device-to-choose}

El sistema de so de l'ordinador afegeix un retard als seus dispositius compartits, i el
Bluetooth n'afegeix molt més. **Sortides** diu quant n'afegeix cadascun a GO, en ambre
si és molt. Perquè GO respongui a l'instant, fes servir una targeta de so amb cable i, si
la llista l'ofereix, la seva entrada directa o exclusiva.
