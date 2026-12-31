# Datuak eta babeskopiak

## Ikuskizuna {#the-show}

Ikuskizuna `.fshow` fitxategi bakar bat da (`.fauste-live` 0.2.0 bertsiora arte: horiek oraindik
irekitzen dira eta dauden lekuan gordetzen dira). Windowsen, eta Linuxen `.deb` edo `.rpm`
paketearekin, haren gainean klik bikoitza eginez aplikazioa ikuskizun horrekin irekitzen da.
Entseguan irekitzen da eta ezer jotzen ari ez denean; beraz, ez du inoiz emanaldi bat gelditzen.
Ez du audioa barruan: badaki fitxategi bakoitza non dagoen. Ikuskizunaren karpetan, edo haren
barruan, dauden fitxategiak berriro aurkitzen dira karpeta osoa mugitzean. [Gorde bere
fitxategiekin…](show.md#to-another-computer) aukerak guztiak biltzen ditu.

Bere kabuz gordetzen da aldaketa bakoitzetik segundo batera. Aurreko hamar bertsioak ondoan daude, `.bak1` (berriena) fitxategitik `.bak10` fitxategira. Fitxategia hondatuta badago, ongi dagoen berriena irekitzen da eta abisu batek esaten du.

Ikuskizun berri bat aplikazioaren karpetan gordetzen da **Gorde honela…** aukerak leku bat eman arte.

## Aplikazioaren karpetak {#the-folders-of-the-application}

| Sistema | Datuak, txostenak eta erregistroak | Ezarpenak |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | bera |

`FAUSTE_LIVE_HOME` ingurune-aldagaiarekin, dena hark izendatzen duen karpetan dago.

`analysis` karpeta, uhin-formak dituena, edozein unetan ezaba daiteke: berriro egiten dira. Aplikazioa abiaraztean ez du inoiz 512 MB baino gehiago hartzen.

## Irudiak eta bideoak {#pictures-and-videos}

Ikus [zer proiekta daitekeen](projection.md#adding-them). **Gorde bere fitxategiekin…** aukerak haiek ere kopiatzen ditu.

## Audio-fitxategiak {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD eta beste batzuk. Bi kanal baino gehiago dituen fitxategi bat estereora murrizten da, edo
[haren kanalak aukeratzen dituzu](sound.md#files-with-more-than-two-channels).

Emanaldi baterako, zure soinu-txartelaren maiztasuneko (normalean 48 000 Hz) WAV edo FLAC da ordenagailuari lan gutxien ematen diona.

Fitxategi bat beste programa batekin aldatzen baduzu, aplikazioak berria hartzen du aldatzeari utzi eta segundo batzuetara. Emanaldi moduan, prest dauden cueek zutenari eusten diote Entsegura itzuli arte, ezerk GO bat atzera ez dezan.
