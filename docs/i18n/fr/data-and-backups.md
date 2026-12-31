# Données et sauvegardes

## Le spectacle {#the-show}

Le spectacle est un seul fichier `.fshow` (`.fauste-live` jusqu'à la version 0.2.0 : ceux-là
s'ouvrent toujours et sont enregistrés là où ils sont). Sous Windows, et sous Linux avec le paquet
`.deb` ou `.rpm`, un double clic dessus ouvre l'application avec ce spectacle. Il s'ouvre en
Répétition et quand rien ne sonne, donc il n'arrête jamais une représentation. Il ne contient pas
les sons : il sait où est chaque fichier. Les fichiers du dossier du spectacle, ou de ce qu'il
contient, sont retrouvés quand tout le dossier est déplacé. [Enregistrer avec ses
médias…](show.md#to-another-computer) les rassemble tous.

Il s'enregistre tout seul une seconde après chaque modification. Les dix versions précédentes sont à côté, de `.bak1` (la
plus récente) à `.bak10`. Si le fichier est endommagé, la plus récente qui soit bonne s'ouvre et un avis le dit.

Un nouveau spectacle est conservé dans le dossier de l'application jusqu'à ce que **Enregistrer sous…** lui donne un
emplacement.

## Les dossiers de l'application {#the-folders-of-the-application}

| Système | Données, rapports et journaux | Paramètres |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | le même |

Avec la variable d'environnement `FAUSTE_LIVE_HOME`, tout est dans le dossier qu'elle nomme.

Le dossier `analysis`, avec les formes d'onde, peut être supprimé à tout moment : elles sont refaites. Il ne prend jamais
plus de 512 Mo au démarrage de l'application.

## Images et vidéos {#pictures-and-videos}

Voir [ce qui peut être projeté](projection.md#adding-them). **Enregistrer avec ses médias…** les copie aussi.

## Fichiers audio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD et d'autres. Un fichier de plus de deux canaux
est réduit à la stéréo, ou bien vous
[choisissez ses canaux](sound.md#files-with-more-than-two-channels).

Pour un spectacle, WAV ou FLAC à la fréquence de votre carte son (en général 48 000 Hz) est ce qui donne le moins de
travail à l'ordinateur.

Si vous modifiez un fichier avec un autre programme, l'application prend le nouveau quelques secondes après qu'il a cessé de
changer. En mode Spectacle, les cues prêts gardent ce qu'ils avaient jusqu'à votre retour en Répétition, afin que rien ne
retienne un GO.
