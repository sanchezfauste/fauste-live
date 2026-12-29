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

## Els tipus de cue {#the-kinds-of-cue}

Prem **Afegeix**:

| Cue | Què fa |
|---|---|
| **Fitxers d'àudio…** | Reprodueix un fitxer. En poden sonar diversos alhora |
| **Fos** | Puja o abaixa un altre cue fins a un nivell, en un temps. El pot aturar al final |
| **Atura** | Atura un cue, o tot |
| **Sortida del bucle** | Deixa que un cue surti del seu [bucle](sound.md#loops) al final de la passada |
| **Espera** | Dura un temps i no fa res |
| **Grup** | Llança diversos cues alhora |

Selecciona un cue per veure'n els detalls: número, nom, notes, color, nivell, i quant en
va a cada [sortida](outputs.md). Les notes del cue preparat es veuen al costat de GO:
escriu-hi quan l'has de prémer.

## Cues que llancen cues {#cues-that-fire-cues}

A **Abans i després**, cada cue té:

- **Espera abans:** el temps des de GO fins que comença.
- **Després:** res; **Continua**, que llança el cue següent comptant des de l'inici
  d'aquest; o **Segueix**, comptant des del seu final.

Un signe uneix les files d'una cadena. GO prepara el primer cue que ningú més no llançarà.
El que ha de venir es veu a sota, a **EN ESPERA**, amb el temps que falta i un botó per
cancel·lar-ho. Si atures un cue, el que el seguia no es llança.

Un cue d'una cadena que no pot sonar es deixa fora, amb un avís, i la cadena continua.

Un **grup** llança els seus cues alhora, cadascun amb la seva espera. GO no els torna a
llançar quan baixa per la llista.

## Escenes {#scenes}

Una **escena** és un títol que conté els cues que té a sota, i altres escenes: acte 1,
escena 1.2. El triangle la plega. GO no veu les escenes: va de cue en cue.

Un cue nou agafa el número següent de la seva escena. Els números que ja existeixen no
canvien mai sols, perquè poden ser al teu guió. **Renumera** els canvia quan ho demanes.

## Desfer {#undo}

Ctrl+Z (⌘Z a macOS) desfà, i Ctrl+Maj+Z ho torna a fer. Només afecten l'edició: mai GO,
una aturada o el que sona. Un cue que sona no es pot suprimir.
