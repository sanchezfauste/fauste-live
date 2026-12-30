# Les cues et GO

## GO et le cue prêt {#go-and-standby}

GO lance le cue **prêt** et prépare le suivant. Les flèches haut et bas en choisissent un autre, et
**Mettre en attente de GO**, dans ses détails, fait de même. Changer le cue prêt ne change jamais ce qui
sonne.

GO est fait pour ne pas surprendre :

- Un second appui par accident, à moins de 0,3 seconde, est ignoré.
- Si le cue ne peut pas sonner, GO ne fait rien et le cue reste là, quel que soit le nombre d'appuis.
  Un avis dit pourquoi. Pour continuer, passez au suivant avec la flèche bas.
- Si le cue se charge encore, il sonne dès qu'il est prêt.

## Ce que dit une ligne {#what-a-row-says}

À côté du nom de chaque cue se trouvent ses notes, dans la limite de la place, ou seulement le
signe d'une feuille s'il n'y en a pas. Viennent ensuite les signes de ce qu'il fait : son
attente, ses [boucles](sound.md#loops) avec leurs passages (∞ jusqu'à ce que vous en sortiez)
et ce qui vient après.

## Les types de cue {#the-kinds-of-cue}

Appuyez sur **Ajouter** :

| Cue | Ce qu'il fait |
|---|---|
| **Fichiers audio…** | Joue un fichier. Plusieurs peuvent sonner à la fois |
| **Images et vidéos…**, **Texte à l'écran**, **Écran noir** | Ce que montre le [projecteur](projection.md) |
| **Fondu** | Monte ou baisse un autre cue jusqu'à un niveau, ou [d'une sortie à une autre](outputs.md#moving-a-sound), en un temps. Il peut l'arrêter à la fin |
| **Arrêt** | Arrête un cue, ou tout |
| **Sortie de boucle** | Laisse un cue quitter sa [boucle](sound.md#loops) à la fin du passage |
| **Attente** | Dure un temps et ne fait rien |
| **Groupe** | Lance plusieurs cues, à la fois ou l'un après l'autre |
| **Message à un autre appareil** | Dit aux [lumières ou à un autre programme](messages.md) quoi faire |
| **Aller à** | Déplace le cue prêt vers un autre endroit de la liste |

Sélectionnez un cue pour voir ses détails : numéro, nom, notes, couleur, niveau, et combien il en va à
chaque [sortie](outputs.md). Les notes du cue prêt se voient à côté de GO : écrivez-y quand appuyer.

## Des cues qui lancent des cues {#cues-that-fire-cues}

Dans **Avant et après**, chaque cue a :

- **Attente avant :** le temps entre GO et son début.
- **Ensuite :** rien ; **Continuer**, qui lance le cue suivant en comptant depuis le début de
  celui-ci ; **Enchaîner**, en comptant depuis sa fin ; ou, dans un cue audio, **Au GO**, qui
  [le répète jusqu'à GO](#music-that-waits).

Un signe relie les lignes d'une chaîne. GO prépare le premier cue que personne d'autre ne lancera. Ce
qui est à venir se voit en bas, dans **EN ATTENTE**, avec le temps restant et un bouton pour l'annuler.
Si vous arrêtez un cue, ce qui le suivait n'est pas lancé.

Un cue d'une chaîne qui ne peut pas sonner est laissé de côté, avec un avis, et la chaîne continue.

Un **groupe** lance ses cues à la fois, chacun avec sa propre attente. GO ne les relance pas en
descendant la liste.

Cochez **L'un après l'autre** dans les détails du groupe et chaque cue entre quand le précédent se termine :
la musique d'avant l'ouverture des portes. Il peut avoir un **fondu enchaîné** entre deux sons, et se répéter
un nombre de fois ou jusqu'à ce que vous l'arrêtiez. La flèche à côté de chaque cue change l'ordre. Dans ce qui
sonne, le groupe a sa propre ligne, avec un bouton pour passer à son cue suivant et un autre pour l'arrêter.

## Une musique qui attend {#music-that-waits}

Avec **Au GO** dans **Ensuite**, le cue tourne dans sa dernière [boucle](sound.md#loops), ou
dans toute sa partie s'il n'en a pas, jusqu'à ce que vous appuyiez sur GO. Alors :

1. Le passage en cours se termine, avec ce qui suit la boucle. S'il reste d'autres boucles,
   chacune s'entend une fois.
2. Le cue prêt entre, dès l'échantillon suivant si c'est un son sans attente.

Pendant ce temps, GO dit qu'il fera entrer le cue suivant tout de suite, et le cue prêt montre le temps restant. Si
la scène ne peut pas attendre, appuyez encore sur GO : le suivant entre aussitôt et la musique disparaît en fondu.
Dans les deux cas, il n'est lancé qu'une fois. Changer le cue prêt annule son entrée, mais pas la fin de la boucle.

## Une musique à la place d'une autre {#one-music-in-place-of-another}

**Arrêter les autres quand il commence**, dans les détails d'un cue audio, fait disparaître en fondu le reste de la
liste quand il entre. Le panneau n'est pas touché, sauf si vous le cochez.

## Mettre en pause {#pausing}

**Tout mettre en pause**, ou la touche P, laisse tout où il en est, y compris ce qui attend de commencer. Le même
bouton fait reprendre. Chaque cue qui sonne a sa propre pause sur sa ligne. Tant que quelque chose est en pause, un
avis le dit, et GO lance toujours le cue suivant. Rien ne reprend tout seul.

## Pas ce soir {#not-tonight}

Appuyez sur **Désactiver** dans les détails d'un cue : il reste à sa place, estompé, mais GO passe par-dessus. S'il
était dans une chaîne, les temps des autres ne changent pas. **Vérifier** nomme les cues désactivés, pour qu'aucun ne
soit oublié.

## Sauts {#jumps}

Quand le cue prêt allait être un cue **Aller à**, c'est sa cible qui le devient. Il n'a pas besoin de GO. C'est ainsi
qu'une partie de la liste recommence. La flèche bas passe par-dessus sans le suivre, pour continuer le spectacle.

## À une heure donnée {#at-a-time-of-the-day}

L'horloge de l'ordinateur peut lancer un cue : cochez **Le lancer à une heure donnée** dans ses détails. Cela arrive
une fois par jour et seulement en **Spectacle**.

- Le prochain est toujours visible en bas, avec le temps restant et un bouton pour l'annuler ce jour-là.
- Si c'est le cue prêt, le suivant devient prêt. Un GO dans les deux secondes qui suivent est ignoré, car vous étiez
  sur le point d'appuyer.
- Un cue que GO a déjà lancé ce jour-là n'est pas relancé.
- **Il n'est jamais lancé en retard.** Si son fichier n'était pas prêt, si tout était en pause ou si l'ordinateur était
  en veille, un avis le dit, et c'est vous qui décidez.
- Si vous ouvrez un spectacle qui est déjà en Spectacle, un avis demande avant d'activer les heures.

## Scènes {#scenes}

Une **scène** est un titre qui contient les cues placés dessous, et d'autres scènes : acte 1, scène 1.2.
Le triangle la replie. GO ne voit pas les scènes : il va de cue en cue.

Un nouveau cue prend le numéro suivant de sa scène. Les numéros existants ne changent jamais tout seuls,
car ils peuvent être dans votre conduite. **Renuméroter** les change quand vous le demandez.

## Moins d'étapes {#fewer-steps}

- **Plusieurs cues à la fois :** Ctrl+clic (⌘ sur macOS) ajoute un cue à la sélection, Maj+clic
  ajoute tous ceux qui vont jusqu'à lui et Ctrl+A sélectionne tous ceux que l'on voit. Vous
  pouvez ensuite les déplacer, les dupliquer, les désactiver, les colorer ou les supprimer
  ensemble, rogner et égaliser leurs sons ou coller des réglages sur tous. Chaque action
  s'annule en une seule étape. Si l'un d'eux joue, aucun n'est supprimé. Dans la copie d'un son
  et de son fondu, le nouveau fondu agit sur le nouveau son. **En sélectionner plusieurs**,
  dans le menu d'une ligne, le fait sans le clavier.
- **Dupliquer**, ou Ctrl+D, place une copie après le cue sélectionné. La copie n'a pas d'heure.
- **Copier ses réglages** garde ceux d'un cue. Dans les détails d'un autre cue, ou d'une scène pour tous les siens,
  choisissez lesquels coller, comme le niveau ou les fondus.
- **Rechercher**, ou Ctrl+F, cherche dans les numéros, noms, notes et fichiers, de la liste et du panneau. Cela ne change
  jamais le cue prêt.

## Annuler {#undo}

Ctrl+Z (⌘Z sous macOS) annule, et Ctrl+Maj+Z rétablit. Ils ne touchent que l'édition : jamais GO, un arrêt
ou ce qui sonne. Un cue qui sonne ne peut pas être supprimé.
