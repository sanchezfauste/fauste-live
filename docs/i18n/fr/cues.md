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

## Les types de cue {#the-kinds-of-cue}

Appuyez sur **Ajouter** :

| Cue | Ce qu'il fait |
|---|---|
| **Fichiers audio…** | Joue un fichier. Plusieurs peuvent sonner à la fois |
| **Fondu** | Monte ou baisse un autre cue jusqu'à un niveau, en un temps. Il peut l'arrêter à la fin |
| **Arrêt** | Arrête un cue, ou tout |
| **Sortie de boucle** | Laisse un cue quitter sa [boucle](sound.md#loops) à la fin du passage |
| **Attente** | Dure un temps et ne fait rien |
| **Groupe** | Lance plusieurs cues à la fois |

Sélectionnez un cue pour voir ses détails : numéro, nom, notes, couleur, niveau, et combien il en va à
chaque [sortie](outputs.md). Les notes du cue prêt se voient à côté de GO : écrivez-y quand appuyer.

## Des cues qui lancent des cues {#cues-that-fire-cues}

Dans **Avant et après**, chaque cue a :

- **Attente avant :** le temps entre GO et son début.
- **Ensuite :** rien ; **Continuer**, qui lance le cue suivant en comptant depuis le début de
  celui-ci ; ou **Enchaîner**, en comptant depuis sa fin.

Un signe relie les lignes d'une chaîne. GO prépare le premier cue que personne d'autre ne lancera. Ce
qui est à venir se voit en bas, dans **EN ATTENTE**, avec le temps restant et un bouton pour l'annuler.
Si vous arrêtez un cue, ce qui le suivait n'est pas lancé.

Un cue d'une chaîne qui ne peut pas sonner est laissé de côté, avec un avis, et la chaîne continue.

Un **groupe** lance ses cues à la fois, chacun avec sa propre attente. GO ne les relance pas en
descendant la liste.

## Scènes {#scenes}

Une **scène** est un titre qui contient les cues placés dessous, et d'autres scènes : acte 1, scène 1.2.
Le triangle la replie. GO ne voit pas les scènes : il va de cue en cue.

Un nouveau cue prend le numéro suivant de sa scène. Les numéros existants ne changent jamais tout seuls,
car ils peuvent être dans votre conduite. **Renuméroter** les change quand vous le demandez.

## Annuler {#undo}

Ctrl+Z (⌘Z sous macOS) annule, et Ctrl+Maj+Z rétablit. Ils ne touchent que l'édition : jamais GO, un arrêt
ou ce qui sonne. Un cue qui sonne ne peut pas être supprimé.
