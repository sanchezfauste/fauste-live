# Irteerak

Ikuskizun batek izena duten **irteera** bat edo gehiago ditu: *Nagusia*, *Efektuak*, *Agertokia*. Ikuskizun berri batek bat du, estereoan. **Irteerak** botoiak, barran, gehitu eta esleitu egiten ditu.

- Cue bakoitzaren xehetasunetan aukeratzen duzu zenbat doan irteera bakoitzera.
- **Irteerak** atalean aukeratzen duzu zein gailutatik eta kanaletatik ateratzen den irteera bakoitza **ordenagailu honetan**.

Horrela, ikuskizuna ez dago soinu-txartelaren mende. Beste antzoki batean irteerak berriro esleitu besterik ez duzu egin behar, eta cueak dauden bezala geratzen dira. Nahasketa-mahai bat musika eta efektuak kanal desberdinetan dituela erabiltzeko, egin bi irteera eta
esleitu txartelaren 1–2 eta 3–4 kanaletara.

Esleitu gabeko irteera batek sistemaren gailuan jotzen du; beraz, ikuskizun bat edonon irekitzen da eta ez da ezer galtzen.

![Ikuskizun baten irteerak](../../images/guide/outputs.png)

## Cue bat hainbat irteeratan {#a-cue-in-several-outputs}

Audio cue baten xehetasunetan, aukeratu haren irteerak. Bakoitzak hau du:

- bere **maila**, ikuskizunak bat baino gehiago dituenean;
- bere **balantzea**, bi alde baditu: alde baterantz, bestea jaitsi egiten da. Bi klikekin
  erdira itzultzen da.

![Cue baten maila eta irteerak](../../images/guide/cue-outputs.png)

## Soinu bat mugitzea {#moving-a-sound}

**Itzaltzea** cue batek jotzen ari den cue baten **irteerak** ere alda ditzake, bakoitza bere
maila eta balantzearekin: eszenatokia zeharkatzen duen auto bat, edo aretotik dekoratuko irrati
batera doan musika.

1. Gehitu **Itzaltzea** bat soinuarentzat, eta aukeratu haren iraupena.
2. **Aldatzen diren irteerak** atalean, aukeratu mugitzen direnak. Soinua leku batetik bestera
   eramateko, jarri lehena -∞ balioan eta bigarrena 0 dB-tan.
3. Kendu **Aldatu cuearen maila** aukeraren marka irteerak soilik aldatzen badira, eta
   **Gelditu amaieran** aukerarena jotzen jarraitzen badu.

![Itzaltze baten xehetasunak](../../images/guide/fade.png)

Aukeratzen ez duzuna dagoen bezala geratzen da. **Potentzia berdina** aukerarekin, soinua
bidean bi muturretan bezain indartsua da.

## Irteera baten maila, eta probatzea {#the-level-of-an-output-and-trying-it}

Irteera bakoitzak **maila bat du ordenagailu honetan**, cue bakoitzarenaren gainetik. Jaitsi ikuskizun osoa, edo efektuak soilik, cue bat ere ukitu gabe: ez dago ikuskizunean; beraz, beste antzoki batek berea du. Emanaldian ere alda daiteke, jotzen ari den bitartean.

Nahasgailukoaren maila bera da.

**Probatu** botoiak tonu bat jotzen du irteera horretan, ezkerrean eta gero eskuinean: horrela dakizu bozgorailu bakoitza dagokion lekuan dagoela. Entseguan funtzionatzen du, eta gelditzeetako edozeinek amaitzen du. Haren maila eta iraupena **Ezarpenak** atalean daude.

## Nahasgailua {#the-mixer}

**Nahasgailua** aukerak, barran, zerrenda bat irekitzen du irteera bakoitzeko, bata bestearen
ondoan nahasketa-mahai batean bezala:

- haren **faderra**, dezibeletako eskalarekin. Arrastatu, sakatu bi aldiz 0 dB-ra itzultzeko, edo
  idatzi azpian duen zenbakia;
- haren **neurgailua**, eta gainean orain arteko gailurrik altuena. Sakatu zenbaki hori berriro
  hasteko;
- **Isilarazi**, irteera isiltzen duena eta haren maila gordetzen duena. Isilarazita dagoen
  bitartean, leihoaren behealdeak esaten du, eta **Egiaztatu** aukerak ere bai.

![Nahasgailua, bi irteerarekin](../../images/guide/mixer.png)

Mugi dezakezun leiho bat da, eta GOk eta teklek funtzionatzen jarraitzen dute. Emanaldian erabil
daiteke. Mailak eta isilarazteak ordenagailu honenak dira, ixtean gorde egiten dira eta ez daude
ikuskizunean.

Faderrak eta isilarazteak [MIDI kontroladore batetik edo OSC bidez ere mugi
daitezke](control.md#the-mixer).

## Neurgailuak {#the-meters}

Leihoaren behealdean, irteera bakoitzak bere maila du, eskala osoaren azpiko dezibeletan, zenbat
eta leku gehiago, orduan eta zenbaki gehiago dituen erregela baten gainean. Marka zuriak azken
gailurrari eusten dio, eta zenbakia orain arteko altuena da. Gorri jartzen bada, cueen batura
eskala osotik pasatu da eta soinua moztu egin da: jaitsi irteera hori, edo batera jotzen duten
cueak, eta sakatu zenbakia berriro hasteko.

## Zure aurikularretan entzutea {#listening-in-your-headphones}

Cue bat publikoak baino lehen entzuteko, aukeratu **Zure aurikularrak** **Irteerak** atalaren amaieran: beste gailu bat, edo irteera batek ere erabiltzen ez dituen txarteleko kanalak, 3–4 adibidez. Gero sakatu aurikularrak cue baten xehetasunetan, edo haren uhin-formaren azpian; han, klik
batek aurikularrak beste une batera eramaten ditu. Bi moduetan funtzionatzen du, eta ez du ikuskizunaren ezer mugitzen.

Aplikazioak ez du inoiz bidaltzen irteera batek jotzen duen lekura, ezta beste gailu batera ere aurikularrak deskonektatzen badira. **GELDITU ORAIN** botoiak hori ere isiltzen du; **Itzali eta gelditu dena** botoiak ez.

Txartel bera bi aldiz ager daiteke zerrendan, bat sistemaren bidez eta bestea zuzenean, eta aplikazioak ezin du jakin bera denik. Probatu publikoa sartu aurretik.

## Hainbat gailu {#several-devices}

Irteerak gailu desberdinetan egon daitezke aldi berean. Gailu bakoitzak bere erlojua du; beraz, bi soinu luze elkarrengandik urrun daitezke. Batera joan behar duenak gailu bakarra erabili beharko luke.

## Zein gailu aukeratu {#which-device-to-choose}

Ordenagailuaren soinu-sistemak atzerapen bat gehitzen die bere gailu partekatuei, eta Bluetooth-ek askoz gehiago. **Irteerak** atalak esaten du bakoitzak zenbat gehitzen dion GOri, anbar kolorez asko bada. GOk berehala erantzun dezan, erabili kabledun soinu-txartel bat eta, zerrendak eskaintzen badu,
haren sarrera zuzena edo esklusiboa.
