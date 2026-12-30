# Els cues i GO

## GO i el cue preparat {#go-and-standby}

GO llança el cue **preparat** i en prepara el següent. Les fletxes amunt i avall en trien
un altre, i **Prepara'l**, als seus detalls, fa el mateix. Canviar el cue preparat
no canvia mai el que sona.

GO està fet per no donar sorpreses:

- Una segona premuda sense voler, a menys de 0,3 segons, s'ignora.
- Si el cue no pot sonar, GO no fa res i el cue es queda allà, premis els cops que
  premis. Un avís diu per què. Per continuar, prepara el següent amb la fletxa avall.
- Si el cue encara es carrega, sona tan bon punt està a punt.

## El que diu una fila {#what-a-row-says}

Al costat del nom de cada cue hi ha les seves notes, fins on hi caben, o només el signe d'un
full si no hi ha lloc. Després van els signes del que fa: la seva espera, els seus
[bucles](sound.md#loops) amb les seves passades (∞ fins que en surtis) i el que ve després.

## Els tipus de cue {#the-kinds-of-cue}

Prem **Afegeix**:

| Cue | Què fa |
|---|---|
| **Fitxers d'àudio…** | Reprodueix un fitxer. En poden sonar diversos alhora |
| **Imatges i vídeos…**, **Text a la pantalla**, **Pantalla en negre** | El que mostra el [projector](projection.md) |
| **Fos** | Porta un altre cue fins a un nivell, o [d'una sortida a una altra](outputs.md#moving-a-sound), en un temps. El pot aturar al final |
| **Atura** | Atura un cue, o tot |
| **Sortida del bucle** | Deixa que un cue surti del seu [bucle](sound.md#loops) al final de la passada |
| **Espera** | Dura un temps i no fa res |
| **Grup** | Llança diversos cues, alhora o un darrere l'altre |
| **Missatge a un altre equip** | Diu als [llums o a un altre programa](messages.md) què han de fer |
| **Anar a** | Porta el cue preparat a un altre punt de la llista |

Selecciona un cue per veure'n els detalls: número, nom, notes, color, nivell, i quant en
va a cada [sortida](outputs.md). Les notes del cue preparat es veuen al costat de GO:
escriu-hi quan l'has de prémer.

## Cues que llancen cues {#cues-that-fire-cues}

A **Abans i després**, cada cue té:

- **Espera abans:** el temps des de GO fins que comença.
- **Després:** res; **Continua**, que llança el cue següent comptant des de l'inici
  d'aquest; **Segueix**, comptant des del seu final; o, en un cue d'àudio, **Al GO**, que
  [el repeteix fins al GO](#music-that-waits).

Un signe uneix les files d'una cadena. GO prepara el primer cue que ningú més no llançarà.
El que ha de venir es veu a sota, a **EN ESPERA**, amb el temps que falta i un botó per
cancel·lar-ho. Si atures un cue, el que el seguia no es llança.

Un cue d'una cadena que no pot sonar es deixa fora, amb un avís, i la cadena continua.

Un **grup** llança els seus cues alhora, cadascun amb la seva espera. GO no els torna a
llançar quan baixa per la llista.

Marca **Un darrere l'altre** als detalls del grup i cada cue entra quan acaba l'anterior: la
música d'abans d'obrir portes. Pot tenir un **fos encadenat** entre dos sons, i repetir-se un
nombre de vegades o fins que l'aturis. La fletxa del costat de cada cue canvia l'ordre. A la part
del que sona, el grup té una fila pròpia, amb un botó per passar al cue següent i un altre per
aturar-lo.

## Música que espera {#music-that-waits}

Amb **Al GO** a **Després**, el cue fa voltes al seu últim [bucle](sound.md#loops), o a tota la
seva part si no en té, fins que prems GO. Llavors:

1. Acaba la passada en curs, amb el que ve després del bucle. Si queden més bucles, cadascun
   s'escolta una vegada.
2. Entra el cue preparat, a la mostra següent si és un so sense espera.

Mentrestant, GO diu que farà entrar ara el cue següent, i el cue preparat mostra quant falta. Si
l'escena no pot esperar, torna a prémer GO: el següent entra a l'instant i la música es fon. En
tots dos casos es llança una sola vegada. Canviar el cue preparat en cancel·la l'entrada, però no
el final del bucle.

## Una música en lloc d'una altra {#one-music-in-place-of-another}

**Atura els altres quan comença**, als detalls d'un cue d'àudio, fon la resta de la llista quan
entra. El panell no es toca si no ho marques.

## Pausar {#pausing}

**Pausa-ho tot**, o la tecla P, ho deixa tot on és, també el que espera per començar. El mateix
botó ho reprèn. Cada cue que sona té la seva pausa a la fila. Mentre hi ha res en pausa, un avís
ho diu, i GO continua llançant el cue següent. Res no es reprèn sol.

## Avui no {#not-tonight}

Prem **Desactivar** als detalls d'un cue i es queda al seu lloc, atenuat, però GO hi passa de
llarg. Si era en una cadena, els temps dels altres no canvien. **Comprova** anomena els cues
desactivats, perquè no se n'oblidi cap.

## Salts {#jumps}

Quan el cue preparat hauria de ser un d'**Anar a**, passa a ser-ho la seva destinació. No li cal
cap GO. Així torna a començar una part de la llista. La fletxa avall hi passa per sobre sense
seguir-lo, per continuar l'espectacle.

## A una hora del dia {#at-a-time-of-the-day}

El rellotge de l'ordinador pot llançar un cue: marca **Llança'l a una hora del dia** als seus
detalls. Passa un cop al dia i només a **Funció**.

- El que ve es veu sempre a sota, amb el temps que falta i un botó per cancel·lar-lo aquell dia.
- Si és el cue preparat, es prepara el següent. Un GO en els dos segons posteriors s'ignora,
  perquè estaves a punt de prémer-lo.
- Un que GO ja va llançar aquell dia no es torna a llançar.
- **No es llança mai tard.** Si el fitxer no estava a punt, tot estava en pausa o l'ordinador
  dormia, un avís ho diu i decideixes tu.
- Si obres un espectacle que ja és a Funció, un avís ho pregunta abans d'activar les hores.

## Escenes {#scenes}

Una **escena** és un títol que conté els cues que té a sota, i altres escenes: acte 1,
escena 1.2. El triangle la plega. GO no veu les escenes: va de cue en cue.

Un cue nou agafa el número següent de la seva escena. Els números que ja existeixen no
canvien mai sols, perquè poden ser al teu guió. **Renumera** els canvia quan ho demanes.

## Menys passos {#fewer-steps}

- **Uns quants cues alhora:** Ctrl+clic (⌘ a macOS) afegeix un cue a la selecció, Maj+clic
  afegeix tots els que hi ha fins a ell i Ctrl+A selecciona tots els que es veuen. Després els
  pots moure, duplicar, desactivar, donar-los color o suprimir-los junts, retallar i igualar
  els seus sons o enganxar ajustos a tots. Cada acció es desfà en un sol pas. Si un d'ells
  sona, no se'n suprimeix cap. En copiar un so amb el seu fos, el fos nou actua sobre el so
  nou. **Selecciona'n uns quants**, al menú d'una fila, ho fa sense el teclat.
- **Duplicar**, o Ctrl+D, posa una còpia després del cue seleccionat. La còpia no té hora del dia.
- **Copiar els seus ajustos** guarda els d'un cue. Als detalls d'un altre cue, o d'una escena per a
  tots els seus, tria quins vols enganxar, com el nivell o els fosos.
- **Cerca**, o Ctrl+F, mira als números, noms, notes i fitxers, de la llista i del panell. No mou
  mai el cue preparat.

## Desfer {#undo}

Ctrl+Z (⌘Z a macOS) desfà, i Ctrl+Maj+Z ho torna a fer. Només afecten l'edició: mai GO,
una aturada o el que sona. Un cue que sona no es pot suprimir.
