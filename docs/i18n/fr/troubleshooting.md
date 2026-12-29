# Dépannage

Rien ne joue tout seul après une panne. Ce n'est jamais ainsi que l'on reprend : c'est avec GO.

| Ce que vous voyez | Ce qui se passe | Que faire |
|---|---|---|
| **Un périphérique n'est pas là** | Le spectacle continue sans son dessus. GO marche comme toujours | Reconnectez-le. Le son revient où il doit être. Ou appuyez sur **Envoyer vers une autre sortie** dans l'avis |
| **La fenêtre se ferme toute seule** | Le son continue. Une autre s'ouvre dans un instant | Rien |
| **La fenêtre ne répond pas** | Le son continue | Ouvrez à nouveau Fauste Live : la nouvelle fenêtre prend sa place |
| **Le moteur audio s'est arrêté** | Ce qui sonnait s'arrête. Un autre démarre, avec le spectacle tel quel et le même cue prêt | Appuyez sur GO, ou en répétition amenez le cue à sa place |
| **Un cue ne peut pas sonner** | GO ne fait rien dessus | Passez au suivant avec la flèche bas pour le sauter, ou cherchez son fichier depuis l'avis |
| **Le spectacle ne s'enregistre pas** | Le spectacle continue, et une copie est gardée dans un autre dossier | Faites de la place ou branchez le disque. Il réessaie tout seul |

## Pas de son {#no-sound}

1. Y a-t-il quelque chose dans **EN COURS**, et son vumètre bouge-t-il ? Sinon, regardez le niveau du cue.
2. Le vumètre de la sortie bouge-t-il ? Sinon, le cue ne va pas à cette sortie.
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
