# Pedalak, padak eta beste programak

Ikuskizuna ordenagailuaren teklatutik kanpo ere jaurti daiteke. Itzalita dago **Ezarpenak** atalean, **Kanpotik kontrolatzea** azpian, gaitu arte, eta leihoa itxita dagoela ere funtzionatzen du.

## MIDI {#midi}

1. Markatu **Entzun MIDI kontrolagailuak**. Konektatuta daudenak azpian agertzen dira.
2. Sakatu egin nahi duzunaren ondoko botoia, eta gero kontrolagailuaren pedala, pada edo tekla. Zain dagoen bitartean, sakatze horrek ez dio ezer egiten ikuskizunari.

[Panelaren](panel.md) botoi bakoitzak berea izan dezake. Mezu batek gauza bakarra egiten du: beste leku batean berriro irakasten badiozu, lehenengoa uzten du.

Kontrolagailu bat deskonektatzen bada, abisu batek esaten du. Konektatu berriro eta berehala funtzionatzen du.

## OSC {#osc}

Markatu **Entzun beste programen OSC** eta bidali erakusten duen UDP atakara:

| Helbidea | Zer egiten duen |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Itzali eta gelditu dena |
| `/fauste/panic` | GELDITU ORAIN |
| `/fauste/black` | [Pantaila](projection.md) beltzean uzten du. Soinuak aurrera jarraitzen du |
| `/fauste/pause`, `/fauste/resume` | Pausatu dena, eta jarraitu |
| `/fauste/next`, `/fauste/previous` | Hurrengo edo aurreko cuea jartzen dute prest |
| `/fauste/standby` zenbaki batekin, `2.1` adibidez | Cue hori jartzen du prest |
| `/fauste/panel/1` | Panelaren lehen botoia, eta horrela hurrenez hurren |
| `/fauste/output/1/level` zenbaki batekin, adibidez `-6.0` | Lehen irteeraren maila, dezibeletan. -60 edo gutxiago isiltasuna da |
| `/fauste/output/1/fader` 0tik 1erako zenbaki batekin | Gauza bera, faderraren posizio gisa |
| `/fauste/output/1/mute` 1 edo 0rekin | Lehen irteera isilarazten du, edo isilarazteari uzten dio. Zenbakirik gabe, aldatu egiten da |

Lehen argumentua 0 bada, askatzen den botoi bat da, eta ez du ezer egiten. Irteeretan balio bat
da.

Ordenagailu honetako programak soilik entzuten dira. **Sareko beste gailu batzuetatik ere bai** aukerak guztiei irekitzen die, pasahitzik gabe: erabili zuk bakarrik kontrolatzen duzun sare bat.

## Nahasgailua {#the-mixer}

Irteera bakoitzak bi lerro ditu **Kanpotik kontrolatzea** atalean: bere **maila**, fader edo
potentziometro baterako, eta bere **isilaraztea**, botoi baterako. Fader bat irakasteko, sakatu
haren lerroko botoia eta mugitu behetik gora.

Baliteke kontroladorearen faderra maila dagoen lekuan ez egotea, pantailan mugitu duzulako edo
beste ikuskizun bat ireki duzulako. Soinuak jauzirik egin ez dezan, ez du ezer egiten dagoen
mailatik pasatu arte. Hortik aurrera elkarrekin doaz.

## Beste gailuetara {#to-other-devices}

Alderantziz, cue batek [mezuak bidal ditzake](messages.md) beste gailu batzuetara.

## Zer ezin duten egin {#what-they-cannot-do}

Kanpotik datorrenak zuk dituzun arau berak ditu: elkarrengandik hurbilegi dauden bi GO bat dira, eta prest ez dagoen cue batek ez du hurrengoa jaurtitzen. Ezin du ikuskizuna aldatu. Segundo bat baino gehiagoko atzerapenarekin iristen den agindu bat baztertu egiten da, gelditzen
duen bat ez bada.
