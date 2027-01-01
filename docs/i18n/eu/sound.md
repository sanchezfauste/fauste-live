# Soinu baten zatia

Audio-cue baten xehetasunetan, **Konfiguratu…** aukerak haren leihoa irekitzen du,
uhin-formarekin. Arrastatu markak edo idatzi denborak. Gurpilak, edo ukipen-pantaila batean bi hatzek, uhin-forma hurbiltzen du, eta
**Ikusi osorik** aukerak lehengora itzultzen du.

![Audio-cue baten leihoa: begizta bat uhin-formaren gainean, eta haren mailaren lerroa](../../images/guide/cue-window.png)

## Hasiera, amaiera eta itzaltzeak {#start-end-and-fades}

- **Hasiera** eta **Amaiera** aukerek erabakitzen dute fitxategitik zer entzuten den. Fitxategia ez da inoiz aldatzen.
- **Sarrerako itzaltzea** hasieratik zenbatzen da, eta **Irteerako itzaltzea** amaieran bukatzen da.

Cuea dagoeneko jotzen ari bada, aldaketak hurrengoan jaurtitzean entzuten dira.

## Soinu baten barruko maila {#the-level-inside-a-sound}

Uhin-formaren gaineko puntuekin, mailak eszenari jarraitzen dio cue gehiagorik gabe: musika
jaitsi egiten da hitz egiten duten bitartean, eta gero igo.

- Egin **klik bikoitza** uhin-forman, edo sakatu **Gehitu puntu bat**, eta arrastatu. Goian 0
  dB da, eta behean isiltasuna.
- Behean, puntu bakoitzak bere unea eta bere maila ditu zenbakitan, eta gurutzeak kendu egiten
  du.
- Bi punturen artean maila lerro zuzenean doa. Lehenengoaren aurretik eta azkenaren ondoren
  haiek bezala geratzen da: puntu bakar batek soinu osoa jaisten du.

Cuearen mailatik behera soilik egiten du; beraz, [berdindu](#match-levels) zenuenak segurua
izaten jarraitzen du. Puntuak fitxategiarenak dira: begizta batean, itzuli bakoitzak berriro
ditu.

## Begiztak {#loops}

**Gehitu begizta bat** aukerak begiztaren hasieraren eta amaieraren artekoa errepikatzen du,
etenik gabe, itzuli kopuru batez edo **irten arte**.

Cue batek hainbat begizta izan ditzake, bata bestearen atzetik: ahapaldia aktorea sartu arte,
eta gero leloa eseri arte. Lehen begiztak zati osoa hartzen du; beraz, laburtu beste bat gehitu
aurretik. Ordenan entzuten dira, eta bat ere ez da beste baten gainetik igarotzen. Cue batek 16
jotzen ditu gehienez.

Irteteko, sakatu **Irten begiztatik** cuean, behean, jotzen ari denean, edo prestatu
**Begiztatik irtetea** cue bat GOk jaurti dezan. Uneko itzulia amaitu eta soinuak begiztaren
ondorengoarekin jarraitzen du, hurrengora arte, beste bat badago. Agindu bakoitza begizta
batetik irteteko da: jotzen ari denetik, edo hurrengotik. Horrela itxaroten dio musikak aktore
bati, eta hala ere konposatu zen bezala amaitzen da. Hurrengo cuea GO berarekin sartzeko,
erabili [GO arteko errepikapena](cues.md#music-that-waits).

Bere zati osoa errepikatzen duen cue batek ez du itzaltzerik itzuli bakoitzaren amaieran, bere hasierarekin lot dadin.

## Isiluneak moztea {#trim-silences}

**Moztu isiluneak** aukerak hasiera eta amaiera fitxategiak jotzen duen lekura eramaten ditu. Audio-cue baten xehetasunetan eta haren zatian dago, eszena baten xehetasunetan haren cue guztientzat, eta ikuskizunaren
menuan guztientzat. Zatia laburtu besterik ez du egiten, eta ez du inoiz begizta bat mozten. **Desegin** aukerak lehengora itzultzen du, baita guztiak batera ere.

## Mailak berdintzea {#match-levels}

**Berdindu maila** aukerak, leku berberetan, cue bakoitzari besteek bezain ozen jotzeko maila ematen dio, ozentasuna entzuten den bezala eta ez gailurrek neurtzen duten bezala. Cueak jotzen duen zatia da kontuan hartzen
dena. Gailur bat ere ez da eskala osotik pasatzen; beraz, gailur altuko cue bat baxuago gera daiteke. 0,4 segundo baino laburragoa den soinu bat, edo isila, dagoen bezala uzten da.

**Gehitzen** dituzun audioak bere kabuz berdintzen dira, Entseguan, sartu eta une batera. Lehendik
aukeratu duzun maila ez da ukitzen, ezta irekitzen duzun ikuskizun bateko cueak ere. 0 dB-tan
gehitzeko, desaktibatu **Ezarpenak** atalean.

Abiapuntua da: trumoi batek eta xuxurla batek ez lukete berdin ozen jo behar. Berdindu, eta gero belarriz jaitsi atzean joan behar dutenak. Zein ozen, eta zer hartzen den isiltasuntzat, **Ezarpenak** atalean dago.

![Mozten eta berdintzen denaren ezarpenak](../../images/guide/matching.png)

## Faderrak {#the-faders}

Arrastatu burua, faderraren edozein puntutatik: zurekin mugitzen da zegoen lekutik, eta sakatze
hutsak ez du ezer aldatzen. Muturretan eta 0 dB-tan gelditzen da. **Ktrl** edo **Maius** teklek
hamar aldiz finago egiten dute, buruan bi klik eginez 0 dB-ra itzultzen da, eta ondoko zenbakia
idatz daiteke.

## Bi kanal baino gehiagoko fitxategiak {#files-with-more-than-two-channels}

Grabazio batek tresna bakoitza bere kanalean eduki dezake. Cuearen leihoan, **Maila eta irteerak**
atalean, markatu **Aukeratu fitxategiaren kanalak** eta esan zein doazen **Ezkerra** aldera eta
zein **Eskuina** aldera. Bat erdian entzuteko, markatu bi aldeetan. Alde batean batzuk badaude
batu egiten dira; beraz, jaitsi cuearen maila gehiegi bada.

Aukerarik egin gabe, fitxategia estereora murrizten da. Kanal bakoitza bere irteerara bidaltzeko, gehitu fitxategia behin bakoitzeko, aukeratu cue bakoitzean kanala eta irteera, eta jaurti batera talde batekin.

## Besteak jaistea {#lowering-the-others}

Musika baten gaineko ahots baterako, ireki **hitz egiten** duen cuearen leihoa eta markatu
**Jaitsi besteak jotzen duen bitartean**, **Besteekin zer egiten duen** atalean. Esan zenbat,
zenbat denbora behar duten jaisteko eta zenbat itzultzeko.

Jotzen ari den guztiari eta bitartean hasten den guztiari eragiten dio, eta cuea amaitzean edo gelditzean bukatzen da. Jaisten duten bi cuek ez dute elkar jaisten, eta batzuk batera badaude gehien jaisten duena hartzen da
kontuan. Musikaren itzaltzeek azpitik jarraitzen dute.

## Prestatu bitartean entzutea {#listening-while-you-prepare}

**Entsegua** moduan, uhin-forman, edo jotzen ari den cue baten aurrerapenean, klik egiteak hara eramaten du.
