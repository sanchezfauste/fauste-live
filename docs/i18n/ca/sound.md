# La part d'un so

Als detalls d'un cue d'àudio, **Configura…** n'obre la finestra, amb la seva forma d'ona.
Arrossega les marques o escriu els temps. La roda, o dos dits en una pantalla tàctil, acosta la forma d'ona, i **Mostra-la sencera**
la torna a allunyar.

![La finestra d'un cue d'àudio: un bucle sobre la forma d'ona, i la línia del seu nivell](../../images/guide/cue-window.png)

## Inici, final i fosos {#start-end-and-fades}

- **Inici** i **Final** trien què se sent del fitxer. El fitxer no canvia mai.
- El **Fos d'entrada** compta des de l'inici, i el **Fos de sortida** acaba al final.

Si el cue ja sona, els canvis se senten la propera vegada que es llança.

## El nivell dins d'un so {#the-level-inside-a-sound}

Amb punts sobre la forma d'ona, el nivell segueix l'escena sense més cues: la música baixa
mentre parlen i puja després.

- Fes **doble clic** a la forma d'ona, o prem **Afegeix un punt**, i arrossega'l. A dalt són 0
  dB i a baix és silenci.
- A sota, cada punt té el seu moment i el seu nivell en xifres, i la creu el treu.
- Entre dos punts el nivell va en línia recta. Abans del primer i després de l'últim es queda
  com ells: un sol punt abaixa tot el so.

Només baixa des del nivell del cue, així que el que vas [igualar](#match-levels) continua sent
segur. Els punts són del fitxer: en un bucle, cada passada els torna a tenir.

## Bucles {#loops}

**Afegir un bucle** repeteix el que hi ha entre el seu inici i el seu final, sense cap tall, un
nombre de passades o **fins que se'n surti**.

Un cue pot tenir uns quants bucles, l'un darrere l'altre: l'estrofa fins que entra l'actor, i
després la tornada fins que seu. El primer bucle ocupa tota la part, així que escurça'l abans
d'afegir-ne un altre. S'escolten en ordre i cap no passa per sobre d'un altre. Un cue en toca
fins a 16.

Per sortir-ne, prem **Surt del bucle** al cue, a sota, a la part del que sona, o prepara un cue
de **Sortida del bucle** perquè el llanci GO. La passada en curs acaba i el so continua amb el
que ve després del bucle, fins al següent si n'hi ha un altre. Cada ordre surt d'un bucle: el
que sona, o el següent. Així la música espera un actor i, tot i això, acaba tal com es va
compondre. Per fer entrar el cue següent amb el mateix GO, fes servir [la repetició fins al
GO](cues.md#music-that-waits).

Un cue que repeteix tota la seva part no té fos al final de cada passada, perquè enllaci amb el seu
inici.

## Retallar silencis {#trim-silences}

**Retalla els silencis** mou l'inici i el final a on sona el fitxer. És als detalls d'un cue d'àudio
i a la seva part, als detalls d'una escena per a tots els seus cues, i al menú de
l'espectacle per a tots. Només fa la part més curta i no talla mai un bucle.
**Desfés** ho torna a deixar com estava, també tots alhora.

## Igualar nivells {#match-levels}

**Iguala el nivell**, als mateixos llocs, dona a cada cue el nivell amb què sona tan fort com
els altres, tal com se sent la sonoritat i no com en mesuren els pics. El que compta és la
part que el cue reprodueix. Cap pic no passa del màxim digital, així que un cue amb pics
alts pot quedar més baix. Un so de menys de 0,4 segons, o silenciós, es deixa com està.

Els àudios que **afegeixes** s'igualen sols, a Assaig, un moment després d'entrar. No es toca un
nivell que ja vas triar, ni els cues d'un espectacle que obres. Per afegir-los a 0 dB,
desactiva-ho a **Configuració**.

És un punt de partida: un tro i un xiuxiueig no haurien de sonar igual de fort. Iguala'ls,
i després abaixa d'oïda els que han d'anar al darrere. Com de fort, i què compta com a
silenci, és a **Configuració**.

![La configuració del que es retalla i s'iguala](../../images/guide/matching.png)

## Els faders {#the-faders}

Arrossega el comandament, des de qualsevol punt del fader: es mou amb tu des d'on era, i una
pulsació sola no canvia res. S'atura als extrems i a 0 dB. **Ctrl** o **Maj** el fan deu vegades
més fi, dos clics al comandament el tornen a 0 dB, i la xifra del costat es pot escriure.

## Fitxers amb més de dos canals {#files-with-more-than-two-channels}

Una gravació pot tenir cada instrument en un canal propi. A la finestra del cue, a **Nivell i
sortides**, marca **Tria els canals del fitxer** i digues quins van a l'**Esquerre** i quins al
**Dret**. Per sentir-ne un al mig, marca'l als dos costats. Si n'hi ha diversos en un costat se
sumen, així que abaixa el nivell del cue si és massa.

Sense triar res, el fitxer es redueix a estèreo. Per enviar cada canal a la seva sortida,
afegeix el fitxer una vegada per a cada una, tria el canal i la sortida de cada cue, i
llança'ls junts amb un grup.

## Abaixar els altres {#lowering-the-others}

Per a una veu sobre una música, obre la finestra del cue que **parla** i marca **Abaixa els altres
mentre sona**, a **Què fa amb els altres**. Digues quant, quant triguen a baixar i quant a tornar.

Afecta tot el que sona i tot el que comença mentrestant, i s'acaba quan el cue acaba o
s'atura. Dos cues que abaixen no s'abaixen l'un a l'altre, i si n'hi ha diversos alhora
compta el que més abaixa. Els fosos de la música continuen per sota.

## Escoltar mentre prepares {#listening-while-you-prepare}

En mode **Assaig**, un clic a la forma d'ona, o al progrés d'un cue que sona,
l'hi porta.
