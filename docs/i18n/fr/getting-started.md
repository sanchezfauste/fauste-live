# Premiers pas

## Installation {#installing}

Les fichiers sont sur la
[page des versions](https://github.com/sanchezfauste/fauste-live/releases).

| Système | Fichier | Comment |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Autres Linux | AppImage | Autorisez son exécution comme programme et ouvrez-la. Elle a besoin de FUSE |
| Windows 10 et 11 | `.msi` | Ouvrez-le |
| macOS 11 ou ultérieur | `.dmg` | Faites glisser l'application vers *Applications* |
| Android 10 ou ultérieur | `.apk`, quand la version l'a | Ouvrez-le sur le téléphone et autorisez l'installation. Voir [Sur un téléphone ou une tablette](phone.md) |

Pour un spectacle, sous Linux préférez le `.deb` ou le `.rpm` à l'AppImage : il y a moins d'éléments
qui peuvent échouer.

Les installateurs ne sont pas encore signés, donc le système avertit la première fois :

- **Windows :** choisissez *Informations complémentaires* puis *Exécuter quand même*.
- **macOS :** ouvrez *Réglages Système*, *Confidentialité et sécurité*, et choisissez *Ouvrir quand
  même*.

Le programme ne se met jamais à jour tout seul. N'installez pas une nouvelle version le jour d'un
spectacle.

## Un premier spectacle {#a-first-show}

1. Ouvrez Fauste Live. Il y a un spectacle vide, en mode **Répétition**.
2. Appuyez sur **Ajouter**, **Fichiers audio…** et choisissez-en quelques-uns. Vous pouvez aussi les
   déposer sur la liste. Chacun est un cue.
3. Le premier cue est **prêt**, en vert. Appuyez sur **GO**, ou sur la barre d'espace : il sonne, et
   le suivant devient prêt.
4. **Fondu et arrêt général**, ou Échap, fait un fondu de tout et l'arrête. Échap deux fois arrête immédiatement.
   Chaque cue qui sonne a son propre arrêt, avec le signe de ce qu'il fera : d'abord un fondu
   et, pendant le fondu, un carré qui le coupe. Une bande sur le bouton montre ce qu'il reste du
   fondu.
5. Dans le menu qui porte le nom du spectacle, **Enregistrer sous…** lui donne un emplacement. Dès lors il
   s'enregistre tout seul après chaque modification.

Ensuite : [Les cues et GO](cues.md).
