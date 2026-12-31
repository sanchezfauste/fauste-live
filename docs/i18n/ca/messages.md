# Llums i altres equips

Un cue pot enviar un missatge a un altre equip: una taula de llums, una taula de so o un altre
programa. Així, un sol GO porta el so, la imatge i la llum.

Fauste Live no controla els llums. Diu a la teva taula què ha de fer, com ara passar al seu cue
següent, i la teva taula ha d'estar preparada per sentir-ho per **MIDI** o **OSC**. El seu
manual diu quins missatges admet.

## Dir on van {#say-where-they-go}

A **Configuració**, a **Missatges a altres equips**:

- **Afegeix una destinació OSC**, per a un equip de la xarxa: escriu la seva adreça IP, com
  `192.168.1.20`, i el port on escolta.
- **Afegeix una destinació MIDI**, per a un de connectat a aquest ordinador, i tria la seva
  sortida.

Posa un nom a cadascun, com *Llums*. L'espectacle només desa el nom, així que en un altre
ordinador dius una vegada on és *Llums* i tots els cues queden bé.

![Una destinació a la configuració](../../images/guide/destinations.png)

## Afegir un missatge {#add-a-message}

Prem **Afegeix**, **Missatge a un altre equip**. Als seus detalls tria:

- **Què s'envia.** Per OSC, una adreça com `/cue/1/start` i, si els necessita, els seus
  arguments. Per MIDI, una nota, un canvi de control, un canvi de programa, o un missatge
  sencer en hexadecimal, que és com s'escriu el control d'espectacles.
- **Destinació:** una de les teves.

![Els detalls d'un cue de missatge](../../images/guide/message.png)

**Envia ara** el prova sense tocar la llista. Només hi és en Assaig.

És un cue com els altres: pot esperar, ser en un [grup](cues.md#cues-that-fire-cues) amb un so,
seguir un altre cue, ser al [panell](panel.md) o tenir una hora del dia. Per llançar la llum
amb la música, posa **Continua** al primer dels dos.

## Quan no s'envia {#when-it-is-not-sent}

El so mai no espera un missatge, i GO sempre continua. Si un no es pot enviar, un avís diu quin
i per què, i també l'[informe](show.md#the-report). El que no ha pogut sortir en un segon no
s'envia tard.

**Comprova** diu quins missatges estan mal escrits, no tenen destinació en aquest ordinador, o
van a una sortida MIDI que no està connectada.

El que no pot saber és si l'altre equip l'ha sentit. OSC viatja sense resposta, així que prova
tots els missatges a l'assaig, amb la taula de debò.

## El que no envia {#what-does-not-send}

**ATURA ARA** i **Fos i atura-ho tot** no envien res: la llum es queda com està. Si necessites
una altra cosa, prepara-li un cue al panell.

A [Android](phone.md) no s'envien missatges. **Comprova** ho diu.
