# Bilder und Videos

Mit einem Projektor bringt ein einziges GO Ton und Bild. Bilder, Videos und Schwarz sind Cues derselben Liste, mit demselben Standby, denselben
Wartezeiten, Ketten, Gruppen und demselben [Panel](panel.md).

## Bevor es losgeht {#before-you-start}

1. Den Projektor anschließen. In den Einstellungen des Systems als **weiteren Bildschirm** verwenden, nicht als Kopie des eigenen.
2. In den **Einstellungen** unter **Projektion** diesen Bildschirm wählen. Gibt es nur einen, **Ein Fenster, zum Proben** wählen.
3. Für Videos braucht der Computer [FFmpeg](https://ffmpeg.org/download.html), ein freies Programm, das sie liest. Die Einstellungen sagen, ob es
   fehlt. Bilder brauchen es nicht.

| System | So wird FFmpeg installiert |
|---|---|
| Debian, Ubuntu | Es kommt mit dem `.deb`. Wenn nicht: `sudo apt install ffmpeg` |
| Fedora | `sudo dnf install ffmpeg-free` |
| Windows | `winget install ffmpeg` in einem Terminal |
| macOS | `brew install ffmpeg`, mit [Homebrew](https://brew.sh) |

Der Bildschirm gehört zu jedem Computer und reist nicht mit der Show. Solange keiner gewählt ist, wird nichts projiziert. Die Projektion bedeckt ihn
ganz, ohne Mauszeiger und ohne Hinweise.

![Die Einstellungen der Projektion](../../images/guide/projection.png)

## Hinzufügen {#adding-them}

**Hinzufügen**, **Bilder und Videos…**, oder die Dateien auf der Liste ablegen.

| Cue | Was er tut |
|---|---|
| **Bild** | Bleibt auf der Leinwand, bis etwas anderes seinen Platz einnimmt. PNG, JPEG, WebP, TIFF, BMP oder das erste Bild eines GIF |
| **Video** | Sein Bild auf der Leinwand und sein Ton über die [Ausgänge](outputs.md). MP4, MKV, MOV, WebM und viele andere |
| **Text auf der Leinwand** | Worte auf Schwarz: ein Titel, ein Datum, was ein Lied sagt |
| **Schwarze Leinwand** | Macht die Leinwand schwarz |

Ein Video ist ein Klang mit einem Bild: Sein [Ausschnitt, seine Blenden und Loops](sound.md), sein Pegel, das Anhalten, **Bei GO** und **Die anderen
absenken, solange er erklingt** funktionieren genauso, und das Bild folgt. Ohne **Sein Bild projizieren** bleibt nur sein Ton.

Jeder hat in seinen Details:

- **Auf der Leinwand:** ganz, mit Schwarz darum, oder so, dass es die Leinwand bedeckt und seine Ränder verliert.
- **Blende des Bildes:** wie lange es braucht, um über das zu kommen, was da war. Mit 0 ist es ein Schnitt.
- **Am Ende bleibt**, bei einem Video: Schwarz oder sein letztes Bild.

![Die Details eines Bildes](../../images/guide/picture.png)

### Texte {#texts}

**Hinzufügen**, **Text auf der Leinwand**. **Was dort steht** eingeben, in beliebig vielen
Zeilen, und die Höhe der Buchstaben und den Platz wählen: oben, in der Mitte oder unten.

- Ein Text tritt auf Schwarz an die Stelle dessen, was auf der Leinwand war: Er liegt nicht
  über einem Bild oder Video.
- Passt er nicht, wird er kleiner, nie abgeschnitten.
- Für aufeinanderfolgende Titel je einen Cue und GO verwenden. Mit einer **Blende** gehen sie
  ineinander über.
- Er wird mit den Buchstaben der Anwendung geschrieben: lateinisch, griechisch und kyrillisch.
  Andere vor der Vorstellung ausprobieren.

Zu sehen ist immer nur eines. Das neue kommt erst, wenn es bereit ist, und bis dahin bleibt, was da war.

Ein Beispiel: ein Bild beim Einlass, ein Video für das Gewitter, und Schwarz.

1. Bild `Wald.png`.
2. Video `Gewitter.mp4`, mit einer Blende von 2 Sekunden, das am Ende Schwarz lässt.
3. Audio `Regen.wav`, mit nichts auf der Leinwand.
4. Bild `Wald.png`, mit einer Blende von 4 Sekunden.

## Während der Vorstellung {#during-the-show}

Was projiziert wird, steht immer bei dem, was erklingt, mit der Schaltfläche **Schwarz**. Schwarz
stoppt den Ton nicht.

**Ausblenden und alles stoppen** und **JETZT STOPPEN** machen die Leinwand ebenfalls schwarz. Um
nur die Musik zu beenden, ihren Cue bei dem stoppen, was erklingt.

Versagt etwas, geht der Ton weiter:

| Was Sie sehen | Was geschieht |
|---|---|
| **… ist auf der Leinwand nicht zu sehen** | Was dort war, bleibt. GO geht weiter wie immer |
| **Die Leinwand der Projektion ist nicht da** | Der Bildschirm wurde abgezogen. Das Bild kommt mit ihm von selbst zurück und geht nie auf Ihren Bildschirm |
| Das Bild ist einen Moment weg und kommt zurück | Die Projektion ist ausgefallen und wurde neu gestartet |

Nach einem Ausfall des ganzen Programms kehrt ein Bild auf die Leinwand zurück. Ein Video nicht: GO drücken.

## Damit es gut geht {#so-that-it-goes-well}

- Mit dem echten Projektor und seinem Kabel proben.
- Videos verwenden, die nicht größer sind als der Projektor: 1080 Zeilen reichen für fast alle. **Größte Höhe eines Videos** in den Einstellungen
  verkleinert die größeren, aber gelesen werden müssen sie trotzdem.
- In den Einstellungen des Systems die Benachrichtigungen und den Bildschirmschoner ausschalten.
- Die Tasten der Show wirken auch in der Projektion, falls die Tastatur dort landet.

Auf einem Telefon oder Tablet wird nichts projiziert: Ein Video erklingt nur.
