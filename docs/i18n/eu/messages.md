# Argiak eta beste gailuak

Cue batek mezu bat bidal diezaioke beste gailu bati: argi-mahai bati, soinu-mahai bati edo
beste programa bati. Orduan GO bakar batek soinua, irudia eta argia dakartza.

Fauste Livek ez ditu argiak kontrolatzen. Zure mahaiari zer egin esaten dio, hala nola bere
hurrengo cuera joatea, eta zure mahaiak prest egon behar du **MIDI** edo **OSC** bidez
entzuteko. Haren eskuliburuak dio zein mezu onartzen dituen.

## Esan nora doazen {#say-where-they-go}

**Ezarpenak** atalean, **Mezuak beste gailu batzuei** azpian:

- **Gehitu OSC helmuga bat**, sareko gailu baterako: idatzi haren IP helbidea, `192.168.1.20`
  adibidez, eta entzuten duen ataka.
- **Gehitu MIDI helmuga bat**, ordenagailu honetara konektatutako baterako, eta aukeratu haren
  irteera.

Jarri izen bat bakoitzari, *Argiak* adibidez. Ikuskizunak izena bakarrik gordetzen du; beraz,
beste ordenagailu batean behin esaten duzu non dagoen *Argiak*, eta cue guztiak ondo daude.

![Helmuga bat ezarpenetan](../../images/guide/destinations.png)

## Gehitu mezu bat {#add-a-message}

Sakatu **Gehitu**, **Mezua beste gailu bati**. Haren xehetasunetan aukeratu:

- **Zer bidaltzen den.** OSC bidez, helbide bat, `/cue/1/start` adibidez, eta, behar baditu,
  haren argumentuak. MIDI bidez, nota bat, kontrol-aldaketa bat, programa-aldaketa bat, edo
  mezu oso bat hamaseitarrean, horrela idazten baita ikuskizunen kontrola.
- **Helmuga:** zureetako bat.

![Mezu-cue baten xehetasunak](../../images/guide/message.png)

**Bidali orain** botoiak zerrenda ukitu gabe probatzen du. Entsegua moduan bakarrik dago.

Beste edozein bezalako cuea da: itxaron dezake, soinu batekin
[talde](cues.md#cues-that-fire-cues) batean egon, beste cue bati jarraitu, [panelean](panel.md)
egon edo eguneko ordu bat izan. Argia musikarekin jaurtitzeko, jarri **Jarraitu** bietako
lehenengoan.

## Bidaltzen ez denean {#when-it-is-not-sent}

Soinuak ez dio inoiz mezu bati itxaroten, eta GOk beti aurrera jarraitzen du. Bat ezin bada
bidali, ohar batek esaten du zein eta zergatik, eta [txostenak](show.md#the-report) ere bai.
Segundo batean irten ezin izan dena ez da berandu bidaltzen.

**Egiaztatu** aginduak esaten du zein mezu dauden gaizki idatzita, zeinek ez duten helmugarik
ordenagailu honetan, edo zein doazen konektatuta ez dagoen MIDI irteera batera.

Ezin duena jakin da beste gailuak entzun duen. OSC erantzunik gabe doa; beraz, probatu mezu
guztiak entseguan, benetako mahaiarekin.

## Bidaltzen ez duena {#what-does-not-send}

**GELDITU ORAIN** eta **Itzali eta gelditu dena** aginduek ez dute ezer bidaltzen: argia dagoen
bezala geratzen da. Beste zerbait behar baduzu, prestatu horretarako cue bat panelean.

[Androiden](phone.md) ez da mezurik bidaltzen. **Egiaztatu** aginduak esaten du.
