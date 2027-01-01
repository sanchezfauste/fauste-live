# Cueak eta GO

## GO eta prest dagoen cuea {#go-and-standby}

GOk **prest** dagoen cuea jaurtitzen du eta hurrengoa jartzen du prest. Gora eta behera geziek beste bat aukeratzen dute, eta **Jarri prest** aukerak, bere xehetasunetan, gauza
bera egiten du. Prest dagoen cuea aldatzeak ez du inoiz jotzen ari dena aldatzen.

GO ustekaberik ez emateko egina dago:
Zerrendak jarraitzen dio, eta horrela beti ikusten duzu hurrengoa.

- Nahi gabeko bigarren sakatze bat, 0,3 segundo baino lehenago, ez da kontuan hartzen.
- Cueak ezin badu jo, GOk ez du ezer egiten eta cuea hor geratzen da, nahi adina aldiz sakatuta ere. Abisu batek zergatia esaten du. Aurrera egiteko, jarri prest hurrengoa behera
  geziarekin.
- Cuea oraindik kargatzen ari bada, prest dagoen bezain laster jotzen du.

## Errenkada batek esaten duena {#what-a-row-says}

Cue bakoitzaren izenaren ondoan haren oharrak daude, sartzen diren neurrian, edo orri baten
ikurra bakarrik, lekurik ez badago. Gero, egiten duenaren ikurrak datoz: haren itxaronaldia,
haren [begiztak](sound.md#loops) beren itzuliekin (∞ bertatik irten arte) eta ondoren
datorrena.

![Zerrenda: cue gorria jotzen ari da, eta berdea prest dago](../../images/guide/list.png)

## Cue motak {#the-kinds-of-cue}

Sakatu **Gehitu**:

| Cuea | Zer egiten duen |
|---|---|
| **Audio-fitxategiak…** | Fitxategi bat jotzen du. Batzuk batera jo dezakete |
| **Irudiak eta bideoak…**, **Testua pantailan**, **Pantaila beltzean** | [Proiektoreak](projection.md) erakusten duena |
| **Itzaltzea** | Beste cue bat maila bateraino eramaten du, edo [irteera batetik bestera](outputs.md#moving-a-sound), denbora batean. Amaieran geldi dezake |
| **Gelditzea** | Cue bat gelditzen du, edo dena |
| **Begiztatik irtetea** | Cue bati bere [begiztatik](sound.md#loops) irteten uzten dio itzuliaren amaieran |
| **Itxarotea** | Denbora bat irauten du eta ez du ezer egiten |
| **Taldea** | Hainbat cue jaurtitzen ditu, batera edo bata bestearen atzetik |
| **Mezua beste gailu bati** | [Argiei edo beste programa bati](messages.md) zer egin esaten die |
| **Joan hona** | Zerrendako beste cue bat jartzen du prest |

Itzaltze, gelditze edo begizta-irteera berri batek hautatuta duzun cuean eragiten du, eta haren
ondo-ondoren jartzen da, edo haren taldearen ondoren. **Honi eragiten dio** aukerak,
xehetasunetan, aldatzen du; talde bat ere aukera daiteke, eta orduan haren cue guztietara iristen
da. Cuerik hautatu gabe, gelditze batek dena isilarazten du. Errenkadan, eskuineko izena sakatuz
gero cue horretara zoaz.

Cue baten menuak, eskuineko botoiarekin, cue hauek gehitzen ditu haren azpi-azpian.

![Cue baten menua](../../images/guide/cue-menu.png)

**Itxaronaldi** batek ondorengo cuea atzeratzen du: GO, bost segundo, eta hurrengoa sartzen da.
Cue bakar bat atzeratzeko, errazagoa da haren **Aurretik itxaron** aukera.

Hautatu cue bat bere xehetasunak ikusteko: zenbakia, izena, oharrak, kolorea, maila, eta zenbat doan [irteera](outputs.md) bakoitzera. Prest dagoen cuearen oharrak GOren ondoan ikusten
dira: idatzi hor noiz sakatu.

![Cue baten xehetasunak](../../images/guide/details.png)

**Konfiguratu…** aukerak audio-cue baten leihoa irekitzen du: haren [uhin-forma](sound.md), maila
eta irteerak, irudia bideo bat bada, eta besteekin zer egiten duen. Mugitu edo handitu: ez ditu
inoiz GO edo jotzen ari dena estaltzen, eta teklek funtzionatzen jarraitzen dute. Hautatu beste
cue bat, eta leihoak hura erakusten du.

## Cueak jaurtitzen dituzten cueak {#cues-that-fire-cues}

**Aurretik eta ondoren** atalean, cue bakoitzak hau du:

- **Aurretik itxaron:** GOtik hasi arteko denbora.
- **Ondoren:** ezer ez; **Jarraitu**, hurrengo cuea jaurtitzen duena honen hasieratik zenbatuta; **Segitu**, haren amaieratik zenbatuta; edo, audio-cue
  batean, **GOrekin**, [GO arte errepikatzen duena](#music-that-waits).

Zerrendak zutabe bat du denbora bakoitzeko: **Aurretik**, **Iraupena** eta **Ondoren**. Martxan
dagoena betez doa, igarotako denbora barruan duela. **Ondoren** zutabeko geziak esaten du hurrengo
cuea honen hasieratik (↓) edo amaieratik (⤓) zenbatuta sartzen den.

GOk beste inork jaurtiko ez duen lehen cuea jartzen du prest. Etortzekoa dena jotzen ari denarekin
batera ikusten da, falta den denborarekin eta bertan behera uzteko botoi batekin. Cue bat
gelditzen baduzu, haren ondorengoa ez da jaurtitzen.

![Jotzen ari dena: irudi bat pantailan, musika eta bere kabuz hasiko den cuea](../../images/guide/sounding.png)

Kate bateko cue batek ezin badu jo, kanpoan uzten da, abisu batekin, eta kateak aurrera jarraitzen du.

## Taldeak {#groups}

**Talde** batek hainbat cue jaurtitzen ditu GO bakar batekin. Haren cueak azpian dituen errenkadak
dira, ezkerrean lerro batez lotuta, eta GOk ez ditu berriro jaurtitzen zerrendan behera doanean.

Bat egiteko, [hautatu hainbat cue](#scenes) eta sakatu **Taldekatu**. Gero:

- Arrastatu cue bat taldekoen artera, eta barruan dago; arrastatu kanpora, eta jada ez dago.
  **Atera taldetik** aukerak gauza bera egiten du.
- Taldea hautatuta dagoela, gehitzen duzuna barrura doa.
- Haren errenkadako geziak tolestu egiten du, zerrenda luze bat begirada batean ikusteko.
  Tolestuta, zenbat cue dituen eta horietakoren bat jotzen ari den esaten du.
- **Banandu taldea** aukerak cueak zerrendan uzten ditu. **Ezabatu taldea bere cueekin** aukerak
  ez.

Xehetasunetan, aukeratu nola jaurtitzen dituen GOk. Taldearen errenkadak modu bakoitzaren zeinua
du:

- **Guztiak batera:** bakoitza bere itxaronaldiarekin. Trumoi baterako bere euriarekin.
- **Bata bestearen atzetik:** cue bakoitza aurrekoa amaitzean sartzen da. Ateak ireki aurreko
  musikarako. Bi soinuren artean **itzaltze gurutzatua** izan dezake, eta hainbat aldiz errepika
  daiteke, edo zuk gelditu arte. Jotzen ari denean, taldeak bere errenkada du, hurrengo cuera
  pasatzeko botoi batekin eta gelditzeko beste batekin.

![Talde baten xehetasunak](../../images/guide/group.png)

0.2.0 bertsioarekin edo lehenagokoarekin egindako ikuskizun batean, talde baten cueak zerrendaren
beste leku batean egon daitezke. Taldearen xehetasunek esaten dute, eta **Ekarri bere cueak
barrura** aukerak haren azpian jartzen ditu.

**Gehitu cue bat taldera** aukerak, xehetasunetan, paneleko botoiak ere hartzen ditu, eta han
geratzen dira.

## Zain dagoen musika {#music-that-waits}

**Ondoren** atalean **GOrekin** hautatuta, cueak bere azken [begiztan](sound.md#loops) jiraka
egiten du, edo bere zati osoan begiztarik ez badu, GO sakatu arte. Orduan:

1. Uneko itzulia amaitzen da, begiztaren ondorengoarekin. Begizta gehiago badaude, bakoitza
   behin entzuten da.
2. Prest dagoen cuea sartzen da, hurrengo laginean bertan, itxaronaldirik gabeko soinua bada.

Bitartean, GOk esaten du hurrengo cuea orain sartuko duela, eta prest dagoen cueak zenbat falta den erakusten du. Eszenak ezin badu itxaron, sakatu GO berriro: hurrengoa berehala sartzen da eta
musika itzali egiten da. Bi kasuetan behin bakarrik jaurtitzen da. Prest dagoen cuea aldatzeak haren sarrera bertan behera uzten du, baina ez begiztaren amaiera.

## Musika bat beste baten ordez {#one-music-in-place-of-another}

**Gelditu besteak hasten denean** aukerak, audio-cue baten leihoan, zerrendako gainerakoa
itzaltzen du hura sartzean. Panela ez da ukitzen, zuk markatzen ez baduzu.

## Pausatzea {#pausing}

**Pausatu dena** aukerak, edo P teklak, dena dagoen lekuan uzten du, baita hasteko zain dagoena ere. Botoi berak jarrarazten du. Jotzen ari den cue bakoitzak bere pausa du errenkadan. Zerbait
pausatuta dagoen bitartean abisu batek esaten du, eta GOk hurrengo cuea jaurtitzen jarraitzen du. Ezerk ez du bere kabuz jarraitzen.

Eszenak musikak baino gehiago irauten badu, sakatu **beste behin** (1 duten geziak) jotzen ari
denean: amaierara iristean berriro hasten da, etenik gabe, eta botoia bere kabuz itzultzen da.
Sakatu berriro amaiera baino lehen, jada behar ez bada.

## Gaur ez {#not-tonight}

Sakatu **Desaktibatu** cue baten xehetasunetan, eta bere lekuan geratzen da, ilunduta, baina GOk gainetik pasatzen du. Kate batean bazegoen, besteen denborak ez dira aldatzen. **Egiaztatu** aukerak
desaktibatutako cueak izendatzen ditu, bat ere ahaztu ez dadin.

## Jauziak {#jumps}

Prest egon behar zuena **Joan hona** cue bat zenean, haren helburua jartzen da prest. Ez du GOrik behar. Horrela hasten da berriro zerrendaren zati bat. Behera geziak gainetik pasatzen du hari jarraitu
gabe, ikuskizunarekin aurrera egiteko.

## Eguneko ordu batean {#at-a-time-of-the-day}

Ordenagailuaren erlojuak cue bat jaurti dezake: markatu **Jaurti eguneko ordu batean** haren xehetasunetan. Egunean behin gertatzen da, eta **Emanaldia** moduan bakarrik.

- Hurrengoa beti ikusten da jotzen ari denarekin batera, falta den denborarekin eta egun
  horretarako bertan behera uzteko botoi batekin.
- Prest dagoen cuea bada, hurrengoa jartzen da prest. Ondorengo bi segundoetako GO bati ez zaio jaramonik egiten, sakatzear zeundelako.
- GOk egun horretan jada jaurti duena ez da berriro jaurtitzen.
- **Ez da inoiz berandu jaurtitzen.** Haren fitxategia prest ez bazegoen, dena pausatuta bazegoen edo ordenagailua lotan bazegoen, abisu batek esaten du, eta zuk erabakitzen duzu.
- Jada Emanaldian dagoen ikuskizun bat irekitzen baduzu, abisu batek galdetzen du orduak aktibatu aurretik.

## Eszenak {#scenes}

**Eszena** bat azpian dituen cueak eta beste eszena batzuk biltzen dituen titulua da: 1. ekitaldia, 1.2 eszena. Triangeluak tolesten du. GOk ez ditu eszenak ikusten: cuez cue doa.

Cue berri batek bere eszenako hurrengo zenbakia hartzen du. Dauden zenbakiak ez dira inoiz bere kabuz aldatzen, zure gidoian egon daitezkeelako. **Berriz zenbakitu** aukerak eskatzen
duzunean aldatzen ditu.

## Urrats gutxiago {#fewer-steps}

- **Hainbat cue batera:** Ktrl+klik (⌘ macOS-en) cue bat gehitzen dio hautapenari, Maius+klik
  hara arteko guztiak, eta Ktrl+A teklek ikusten diren guztiak hautatzen dituzte. Gero, batera
  mugitu, bikoiztu, desaktibatu, koloreztatu edo ezaba ditzakezu, haien soinuak moztu eta
  berdindu, edo ezarpenak guztietan itsatsi. Ekintza bakoitza urrats bakar batean desegiten da.
  Haietako batek jotzen badu, ez da bat ere ezabatzen. Soinu bat bere itzaltzearekin
  kopiatzean, itzaltze berriak soinu berrian eragiten du. **Hautatu hainbat** aukerak,
  errenkada baten menuan, teklaturik gabe egiten du.
- **Bikoiztu** aukerak, edo Ktrl+D teklek, kopia bat jartzen dute hautatutako cuearen ondoren. Kopiak ez du eguneko ordurik.
- **Kopiatu haren ezarpenak** aukerak cue batenak gordetzen ditu. Beste cue baten xehetasunetan, edo eszena batenetan haren cue guztientzat, aukeratu zein itsatsi, hala nola maila edo itzaltzeak.
- **Bilatu** aukerak, edo Ktrl+F teklek, zenbakietan, izenetan, oharretan eta fitxategietan begiratzen dute, zerrendakoetan eta panelekoetan. Ez dute inoiz prest dagoen cuea aldatzen.

## Desegitea {#undo}

Ktrl+Z (⌘Z macOS-en) teklek desegin egiten dute, eta Ktrl+Maius+Z teklek berregin. Edizioari soilik eragiten diote: inoiz ez GOri, gelditze bati edo jotzen ari denari. Jotzen ari den cue bat ezin da
ezabatu.
