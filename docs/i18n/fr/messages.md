# Lumières et autres appareils

Un cue peut envoyer un message à un autre appareil : une console lumière, une console de mixage
ou un autre programme. Un seul GO apporte alors le son, l'image et la lumière.

Fauste Live ne contrôle pas les lumières. Il dit à votre console quoi faire, comme passer à son
cue suivant, et votre console doit être prête à l'entendre par **MIDI** ou **OSC**. Son manuel
dit quels messages elle accepte.

## Dire où ils vont {#say-where-they-go}

Dans **Paramètres**, sous **Messages à d'autres appareils** :

- **Ajouter une destination OSC**, pour un appareil du réseau : écrivez son adresse IP, comme
  `192.168.1.20`, et le port où il écoute.
- **Ajouter une destination MIDI**, pour un appareil connecté à cet ordinateur, et choisissez
  sa sortie.

Donnez un nom à chacune, comme *Lumières*. Le spectacle ne garde que le nom : sur un autre
ordinateur, vous dites une fois où est *Lumières* et tous les cues sont bons.

![Une destination dans les paramètres](../../images/guide/destinations.png)

## Ajouter un message {#add-a-message}

Appuyez sur **Ajouter**, **Message à un autre appareil**. Dans ses détails, choisissez :

- **Ce qui est envoyé.** Par OSC, une adresse comme `/cue/1/start` et, s'il en faut, ses
  arguments. Par MIDI, une note, un changement de contrôle, un changement de programme, ou un
  message entier en hexadécimal, qui est la façon d'écrire le contrôle de spectacle.
- **Destination :** une des vôtres.

![Les détails d'un cue de message](../../images/guide/message.png)

**Envoyer maintenant** l'essaie sans toucher à la liste. Il n'existe qu'en Répétition.

C'est un cue comme les autres : il peut attendre, être dans un
[groupe](cues.md#cues-that-fire-cues) avec un son, suivre un autre cue, être dans le
[panneau](panel.md) ou avoir une heure donnée. Pour lancer la lumière avec la musique, mettez
**Continuer** dans le premier des deux.

## Quand il n'est pas envoyé {#when-it-is-not-sent}

Le son n'attend jamais un message, et GO continue toujours. Si l'un d'eux ne peut pas être
envoyé, un avis dit lequel et pourquoi, et le [rapport](show.md#the-report) aussi. Celui qui
n'a pas pu partir en une seconde n'est pas envoyé en retard.

**Vérifier** dit quels messages sont mal écrits, n'ont pas de destination sur cet ordinateur,
ou vont à une sortie MIDI qui n'est pas connectée.

Ce qu'il ne peut pas savoir, c'est si l'autre appareil l'a entendu. OSC voyage sans réponse :
essayez donc tous les messages en répétition, avec la vraie console.

## Ce qui n'envoie rien {#what-does-not-send}

**ARRÊT IMMÉDIAT** et **Fondu et arrêt général** n'envoient rien : la lumière reste comme elle
est. S'il vous faut autre chose, préparez un cue pour cela dans le panneau.

Sur [Android](phone.md), les messages ne sont pas envoyés. **Vérifier** le dit.
