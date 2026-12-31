# Arazoak konpontzea

Huts egite baten ondoren ezerk ez du bere kabuz jotzen. Hori ez da inoiz itzultzeko bidea: GO da.
Salbuespen bakarra [eguneko ordu bat](cues.md#at-a-time-of-the-day) duen cue bat da, lehenago Emanaldira pasatu bazinen.

| Zer ikusten duzun | Zer gertatzen den | Zer egin |
|---|---|---|
| **Gailu bat ez dago** | Ikuskizunak aurrera jarraitzen du han soinurik gabe. GOk beti bezala funtzionatzen du | Konektatu berriro. Soinua behar duen lekura itzultzen da. Edo sakatu **Bidali beste irteera batera** abisuan |
| **Leihoa bere kabuz ixten da** | Soinuak aurrera jarraitzen du. Beste leiho bat irekitzen da berehala | Ezer ez |
| **Leihoak ez du erantzuten** | Soinuak aurrera jarraitzen du | Ireki berriro Fauste Live: leiho berriak haren lekua hartzen du |
| **Soinu-motorra amaitu da** | Jotzen ari zena gelditzen da. Beste bat abiarazten da, ikuskizuna zegoen bezala eta cue bera prest | Sakatu GO, edo entseguan eraman cuea bere lekura |
| **Cue batek ezin du jo** | GOk ez du ezer egiten harekin | Jarri prest hurrengoa behera geziarekin saltatzeko, edo bilatu haren fitxategia abisutik |
| **GOk ez du ezer egiten, eta jotzen ari dena pausatuta dago** | GOk prest dagoen cuea jaurtitzen du. Ez du jarrarazten pausatuta dagoena | Sakatu **Jarraitu** |
| **Cue bat ez da bere orduan jaurti** | Ez zegoen prest, dena pausatuta zegoen, edo erlojuak gainetik salto egin zuen | Sakatu GO haren gainean oraindik behar bada |
| **Proiekzioaren pantaila ez dago** | Soinuak aurrera jarraitzen du. Irudia ez da inoiz beste pantaila batera joaten | Begiratu kablea. Irudia bere kabuz itzultzen da |
| **Proiekzioak behin eta berriz huts egiten du** | Ez da berriro abiarazten. Soinuak aurrera jarraitzen du | Aukeratu berriro haren pantaila **Ezarpenak** atalean, eta begiratu txartel grafikoaren kontrolatzailea |
| **… ez da pantailan ikusten** | Zegoena geratzen da | Begiratu fitxategia beste programa batean irekitzen den. Bideoetarako, bilatu [FFmpeg](projection.md#before-you-start) **Ezarpenak** atalean |
| **Mezu bat ez da bidaltzen** bere helmugara | Soinuak eta zerrendak aurrera jarraitzen dute. Beste gailuak ez du mezu hori entzun | Egin eskuz gailu horretan. Begiratu haren kablea, eta haren helmuga **Ezarpenak** atalean |
| **Ikuskizuna ez da gordetzen ari** | Ikuskizunak aurrera jarraitzen du, eta kopia bat beste karpeta batean gordetzen da | Egin lekua edo konektatu unitatea. Bere kabuz saiatzen da berriro |

## Soinurik ez {#no-sound}

1. Badago zerbait **JOTZEN** atalean, eta mugitzen da haren neurgailua? Ez bada, begiratu cuearen maila.
2. Mugitzen da irteeraren neurgailua? **Isilarazita** badio, ireki **Nahasgailua** eta sakatu
   **Isilarazi**. Ez bada, cuea ez doa irteera horretara, edo haren faderra behean dago.
3. Mugitzen bada, begiratu gailua eta kanalak **Irteerak** atalean, eta gero sistemaren bolumena, kablea eta mahaia.

## Klaskak edo etenak {#clicks-or-gaps}

Itxi beste programak, eta **Ezarpenak** atalean igo **bufferra** 512ra edo 1024ra. Programa hurrengoan irekitzean hartzen du eragina. GOk pixka bat geroago erantzuten du.

Abisu batek sistemak soinuari lehentasunik ematen ez diola esaten badu, Linux-en zure erabiltzaileak denbora errealerako baimena behar du: `rtkit` instalatzea nahikoa da mahaigain gehienetan.

## Egileari esatea {#telling-the-author}

Ireki [arazo bat](https://github.com/sanchezfauste/fauste-live/issues) egin zenuenarekin, gertatu zenarekin eta `logs` karpetako fitxategiekin ([non](data-and-backups.md#the-folders-of-the-application)). Zure cueen eta fitxategien izenak dituzte: begiratu bidali aurretik. Ezer ez da inoiz bere kabuz
bidaltzen.
