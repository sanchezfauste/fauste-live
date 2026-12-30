# Dépannage

Rien ne joue tout seul après une panne. Ce n'est jamais ainsi que l'on reprend : c'est avec GO.
La seule exception est un cue avec une [heure donnée](cues.md#at-a-time-of-the-day), si vous étiez passé en Spectacle
auparavant.

| Ce que vous voyez | Ce qui se passe | Que faire |
|---|---|---|
| **Un périphérique n'est pas là** | Le spectacle continue sans son dessus. GO marche comme toujours | Reconnectez-le. Le son revient où il doit être. Ou appuyez sur **Envoyer vers une autre sortie** dans l'avis |
| **La fenêtre se ferme toute seule** | Le son continue. Une autre s'ouvre dans un instant | Rien |
| **La fenêtre ne répond pas** | Le son continue | Ouvrez à nouveau Fauste Live : la nouvelle fenêtre prend sa place |
| **Le moteur audio s'est arrêté** | Ce qui sonnait s'arrête. Un autre démarre, avec le spectacle tel quel et le même cue prêt | Appuyez sur GO, ou en répétition amenez le cue à sa place |
| **Un cue ne peut pas sonner** | GO ne fait rien dessus | Passez au suivant avec la flèche bas pour le sauter, ou cherchez son fichier depuis l'avis |
| **GO ne fait rien, et ce qui sonne est en pause** | GO lance le cue prêt. Il ne fait pas reprendre ce qui est en pause | Appuyez sur **Reprendre** |
| **Un cue n'a pas été lancé à son heure** | Il n'était pas prêt à sonner, tout était en pause, ou l'horloge a sauté par-dessus | Appuyez sur GO dessus s'il est encore utile |
| **L'écran de la projection n'est pas là** | Le son continue. L'image ne va jamais sur un autre écran | Regardez le câble. L'image revient toute seule |
| **La projection échoue encore et encore** | Elle n'est plus relancée. Le son continue | Choisissez à nouveau son écran dans **Paramètres**, et vérifiez le pilote de la carte graphique |
| **… n'apparaît pas à l'écran** | Ce qui y était reste | Voyez si le fichier s'ouvre dans un autre programme. Pour les vidéos, cherchez [FFmpeg](projection.md#before-you-start) dans **Paramètres** |
| **Un message n'est pas envoyé** à sa destination | Le son et la liste continuent. L'autre appareil n'a pas entendu ce message | Faites-le à la main sur cet appareil. Regardez son câble, et sa destination dans **Paramètres** |
| **Le spectacle ne s'enregistre pas** | Le spectacle continue, et une copie est gardée dans un autre dossier | Faites de la place ou branchez le disque. Il réessaie tout seul |

## Pas de son {#no-sound}

1. Y a-t-il quelque chose dans **EN COURS**, et son vumètre bouge-t-il ? Sinon, regardez le niveau du cue.
2. Le vumètre de la sortie bouge-t-il ? S'il dit **coupée**, ouvrez le **Mixage** et appuyez sur
   **Muet**. Sinon, le cue ne va pas à cette sortie, ou son fader est baissé.
3. S'il bouge, regardez le périphérique et les canaux dans **Sorties**, puis le volume du système, le câble et la
   console.

## Clics ou coupures {#clicks-or-gaps}

Fermez les autres programmes, et dans **Paramètres** montez le **tampon** à 512 ou 1024. Cela prend effet la prochaine
fois que vous ouvrez le programme. GO répond un peu plus tard.

Si un avis dit que le système ne donne pas la priorité au son, sous Linux votre utilisateur a besoin de l'autorisation du
temps réel : installer `rtkit` suffit sur la plupart des bureaux.

## Le dire à l'auteur {#telling-the-author}

Ouvrez un [ticket](https://github.com/sanchezfauste/fauste-live/issues) avec ce que vous avez fait, ce qui s'est passé, et
les fichiers du dossier `logs` ([où](data-and-backups.md#the-folders-of-the-application)). Ils contiennent les noms de vos
cues et fichiers : regardez-les avant de les envoyer. Rien n'est jamais envoyé tout seul.
