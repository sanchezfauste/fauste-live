# Irudiak eta bideoak

Proiektore batekin, GO bakar batek soinua eta irudia dakartza. Irudiak, bideoak eta beltza zerrenda bereko cueak dira, prest dagoen cue berarekin eta itxaronaldi, kate, talde eta [panel](panel.md) berberekin.

## Hasi aurretik {#before-you-start}

1. Konektatu proiektorea. Sistemaren ezarpenetan, erabili **beste pantaila bat** bezala, ez zurearen kopia bezala.
2. **Ezarpenak** atalean, **Proiekzioa** zatian, aukeratu pantaila hori. Bat bakarrik badago, aukeratu **Leiho bat, entseatzeko**.
3. Bideoetarako, ordenagailuak [FFmpeg](https://ffmpeg.org/download.html) behar du, haiek irakurtzen dituen programa libre bat. Ezarpenek esaten dute falta den. Irudiek ez dute behar.

| Sistema | Nola instalatu FFmpeg |
|---|---|
| Debian, Ubuntu | `.deb` fitxategiarekin dator. Bestela, `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` terminal batean |
| macOS | `brew install ffmpeg`, [Homebrew](https://brew.sh) erabiliz |

Pantaila ordenagailu bakoitzarena da, eta ez du ikuskizunarekin bidaiatzen. Ez da ezer proiektatzen bat aukeratu arte. Proiekzioak osorik estaltzen du, erakuslerik eta abisurik gabe.

![Proiekzioaren ezarpenak](../../images/guide/projection.png)

## Gehitzea {#adding-them}

**Gehitu**, **Irudiak eta bideoak…**, edo jaregin fitxategiak zerrendan.

| Cuea | Zer egiten duen |
|---|---|
| **Irudia** | Pantailan geratzen da beste zerbaitek haren lekua hartu arte. PNG, JPEG, WebP, TIFF, BMP, edo GIF baten lehen irudia |
| **Bideoa** | Haren irudia pantailan, eta haren soinua [irteeretatik](outputs.md). MP4, MKV, MOV, WebM eta beste asko |
| **Testua pantailan** | Hitzak beltzaren gainean: izenburu bat, data bat, abesti batek dioena |
| **Pantaila beltzean** | Pantaila beltzean uzten du |

Bideo bat irudia duen soinua da: haren [zatiak, itzaltzeek eta begiztek](sound.md), mailak, pausak, **GOrekin** eta **Jaitsi besteak jotzen duen bitartean** aukerek berdin funtzionatzen dute, eta irudiak
jarraitu egiten die. **Proiektatu bere irudia** gabe, soinua bakarrik geratzen da.

Bakoitzak bere xehetasunetan du:

- **Pantailan:** osorik, inguruan beltza duela, edo pantaila estaliz eta ertzak galduz.
- **Irudiaren itzaltzea:** zenbat behar duen zegoenaren gainean sartzeko. 0 balioarekin, moztu egiten du.
- **Amaitzean gelditzen da**, bideo batean: beltza, edo haren azken irudia.

![Irudi baten xehetasunak](../../images/guide/picture.png)

### Testuak {#texts}

**Gehitu**, **Testua pantailan**. Idatzi **Zer dioen**, nahi adina lerrotan, eta aukeratu
letren altuera eta non doan: goian, erdian edo behean.

- Testu batek pantailan zegoenaren lekua hartzen du, beltzaren gainean: ez doa irudi edo bideo
  baten gainean.
- Sartzen ez bada, txikiagotu egiten da, inoiz ez moztu.
- Elkarren atzetik doazen izenburuetarako, erabili cue bat bakoitzerako eta GO. **Itzaltze**
  batekin gurutzatu egiten dira.
- Aplikazioaren letrekin idazten da: latindarrak, greziarrak eta zirilikoak. Probatu besteak
  emanaldiaren aurretik.

Gauza bakarra ikusten da aldi berean. Berria ez da sartzen prest egon arte, eta bitartean zegoena geratzen da.

Adibide bat: irudi bat publikoa sartzen den bitartean, bideo bat ekaitzerako, eta beltza.

1. `Basoa.png` irudia.
2. `Ekaitza.mp4` bideoa, 2 segundoko itzaltzearekin, amaitzean beltza uzten duena.
3. `Euria.wav` audioa, pantailan ezer gabe.
4. `Basoa.png` irudia, 4 segundoko itzaltzearekin.

## Emanaldian zehar {#during-the-show}

Proiektatzen dena beti dago idatzita jotzen ari denarekin batera, **Beltza** botoiarekin. Beltzak
ez du soinua gelditzen.

**Itzali eta gelditu dena** eta **GELDITU ORAIN** aukerek ere pantaila beltzean uzten dute. Musika
bakarrik amaitzeko, gelditu haren cuea jotzen ari denetik.

Zerbaitek huts egiten badu, soinuak aurrera jarraitzen du:

| Zer ikusten duzun | Zer gertatzen den |
|---|---|
| **… ez da pantailan ikusten** | Zegoena geratzen da. GOk beti bezala jarraitzen du |
| **Proiekzioaren pantaila ez dago** | Deskonektatu egin da. Irudia bere kabuz itzultzen da harekin, eta ez da inoiz zure pantailara joaten |
| Irudia une batez joan eta itzuli egiten da | Proiekzioak huts egin du eta berriro abiarazi da |

Programa osoaren huts egite baten ondoren, irudi bat pantailara itzultzen da. Bideo bat ez: sakatu GO.

## Ondo joan dadin {#so-that-it-goes-well}

- Entseatu benetako proiektorearekin eta haren kablearekin.
- Erabili proiektorea baino handiagoak ez diren bideoak: 1080 lerro nahikoak dira ia guztientzat. Ezarpenetako **Bideo baten gehieneko altuera** aukerak handienak txikitzen ditu, baina hala ere irakurri egin behar dira.
- Sistemaren ezarpenetan, itzali jakinarazpenak eta pantaila-babeslea.
- Ikuskizunaren teklek proiekzioan ere funtzionatzen dute, teklatua han geratzen bada.

Telefono edo tableta batean ez da ezer proiektatzen: bideo batek soinua bakarrik du.
