# Cueak eta GO

## GO eta prest dagoen cuea {#go-and-standby}

GOk **prest** dagoen cuea jaurtitzen du eta hurrengoa jartzen du prest. Gora eta behera geziek beste bat aukeratzen dute, eta **Jarri prest** aukerak, bere xehetasunetan, gauza
bera egiten du. Prest dagoen cuea aldatzeak ez du inoiz jotzen ari dena aldatzen.

GO ustekaberik ez emateko egina dago:

- Nahi gabeko bigarren sakatze bat, 0,3 segundo baino lehenago, ez da kontuan hartzen.
- Cueak ezin badu jo, GOk ez du ezer egiten eta cuea hor geratzen da, nahi adina aldiz sakatuta ere. Abisu batek zergatia esaten du. Aurrera egiteko, jarri prest hurrengoa behera
  geziarekin.
- Cuea oraindik kargatzen ari bada, prest dagoen bezain laster jotzen du.

## Cue motak {#the-kinds-of-cue}

Sakatu **Gehitu**:

| Cuea | Zer egiten duen |
|---|---|
| **Audio-fitxategiak…** | Fitxategi bat jotzen du. Batzuk batera jo dezakete |
| **Itzaltzea** | Beste cue bat maila bateraino igotzen edo jaisten du, denbora batean. Amaieran geldi dezake |
| **Gelditzea** | Cue bat gelditzen du, edo dena |
| **Begiztatik irtetea** | Cue bati bere [begiztatik](sound.md#loops) irteten uzten dio itzuliaren amaieran |
| **Itxarotea** | Denbora bat irauten du eta ez du ezer egiten |
| **Taldea** | Hainbat cue batera jaurtitzen ditu |

Hautatu cue bat bere xehetasunak ikusteko: zenbakia, izena, oharrak, kolorea, maila, eta zenbat doan [irteera](outputs.md) bakoitzera. Prest dagoen cuearen oharrak GOren ondoan ikusten
dira: idatzi hor noiz sakatu.

## Cueak jaurtitzen dituzten cueak {#cues-that-fire-cues}

**Aurretik eta ondoren** atalean, cue bakoitzak hau du:

- **Aurretik itxaron:** GOtik hasi arteko denbora.
- **Ondoren:** ezer ez; **Jarraitu**, hurrengo cuea jaurtitzen duena honen hasieratik zenbatuta; edo **Segitu**, haren amaieratik zenbatuta.

Zeinu batek kate baten errenkadak lotzen ditu. GOk beste inork jaurtiko ez duen lehen cuea jartzen du prest. Etortzekoa dena behean ikusten da, **ZAIN** atalean, falta den denborarekin eta
bertan behera uzteko botoi batekin. Cue bat gelditzen baduzu, haren ondorengoa ez da jaurtitzen.

Kate bateko cue batek ezin badu jo, kanpoan uzten da, abisu batekin, eta kateak aurrera jarraitzen du.

**Talde** batek bere cueak batera jaurtitzen ditu, bakoitza bere itxaronaldiarekin. GOk ez ditu berriro jaurtitzen zerrendan behera doanean.

## Eszenak {#scenes}

**Eszena** bat azpian dituen cueak eta beste eszena batzuk biltzen dituen titulua da: 1. ekitaldia, 1.2 eszena. Triangeluak tolesten du. GOk ez ditu eszenak ikusten: cuez cue doa.

Cue berri batek bere eszenako hurrengo zenbakia hartzen du. Dauden zenbakiak ez dira inoiz bere kabuz aldatzen, zure gidoian egon daitezkeelako. **Berriz zenbakitu** aukerak eskatzen
duzunean aldatzen ditu.

## Desegitea {#undo}

Ktrl+Z (⌘Z macOS-en) teklek desegin egiten dute, eta Ktrl+Maius+Z teklek berregin. Edizioari soilik eragiten diote: inoiz ez GOri, gelditze bati edo jotzen ari denari. Jotzen ari den cue bat ezin da
ezabatu.
