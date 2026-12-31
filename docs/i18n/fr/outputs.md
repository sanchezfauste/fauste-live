# Les sorties

Un spectacle a une ou plusieurs **sorties** qui ont un nom : *Principale*, *Effets*, *Scène*. Un nouveau
spectacle en a une, en stéréo. **Sorties**, dans la barre, les ajoute et les affecte.

- Dans les détails de chaque cue vous choisissez combien il en va à chaque sortie.
- Dans **Sorties** vous choisissez par quel périphérique et quels canaux part chaque sortie **sur cet
  ordinateur**.

Ainsi le spectacle ne dépend pas de la carte son. Dans un autre théâtre vous n'avez qu'à affecter à nouveau
les sorties, et les cues restent tels quels. Pour utiliser une console avec la musique et les effets sur des
canaux différents, faites deux sorties et affectez-les aux canaux 1–2 et 3–4 de la carte.

Une sortie non affectée sonne sur le périphérique du système : un spectacle s'ouvre donc partout et rien ne se
perd.

![Les sorties d'un spectacle](../../images/guide/outputs.png)

## Un cue dans plusieurs sorties {#a-cue-in-several-outputs}

Dans les détails d'un cue audio, choisissez ses sorties. Chacune a :

- son **niveau**, quand le spectacle en a plus d'une ;
- sa **balance**, si elle a deux côtés : vers un côté, l'autre baisse. Deux clics la ramènent
  au centre.

![Le niveau et les sorties d'un cue](../../images/guide/cue-outputs.png)

## Déplacer un son {#moving-a-sound}

Un cue de **Fondu** peut aussi changer les **sorties** d'un cue qui sonne, chacune avec son
niveau et sa balance : une voiture qui traverse la scène, ou une musique qui passe de la salle
à une radio du décor.

1. Ajoutez un **Fondu** pour le son et choisissez sa durée.
2. Dans **Sorties qui changent**, choisissez celles qui bougent. Pour amener le son d'un
   endroit à un autre, mettez la première à -∞ et la seconde à 0 dB.
3. Décochez **Changer le niveau du cue** si seules les sorties changent, et **L'arrêter à la
   fin** s'il continue.

![Les détails d'un fondu](../../images/guide/fade.png)

Ce que vous ne choisissez pas reste comme il est. Avec **Puissance constante**, le son est
aussi fort en chemin qu'aux deux extrémités.

## Le niveau d'une sortie, et l'essayer {#the-level-of-an-output-and-trying-it}

Chaque sortie a un **niveau sur cet ordinateur**, au-dessus de celui de chaque cue. Baissez tout le spectacle,
ou seulement les effets, sans toucher à un cue : il n'est pas dans le spectacle, donc un autre théâtre a le
sien. On peut aussi le changer pendant le spectacle, pendant que ça sonne.

C'est le même niveau que celui du mixage.

**Essayer** joue une tonalité dans cette sortie, à gauche puis à droite : vous savez ainsi que chaque
haut-parleur est où il doit être. Cela marche en répétition, et n'importe quel arrêt y met fin. Son niveau et
sa durée sont dans **Paramètres**.

## Le mixage {#the-mixer}

**Mixage**, dans la barre, ouvre une tranche pour chaque sortie, côte à côte comme sur une console
de mixage :

- son **fader**, avec l'échelle en décibels. Faites-le glisser, appuyez deux fois dessus pour
  revenir à 0 dB ou saisissez le chiffre au-dessous ;
- son **vumètre**, et au-dessus la crête la plus haute jusqu'ici. Appuyez sur ce chiffre pour
  recommencer ;
- **Muet**, qui fait taire la sortie et garde son niveau. Tant qu'elle est coupée, le bas de la
  fenêtre le dit, et **Vérifier** aussi.

![Le mixage, avec deux sorties](../../images/guide/mixer.png)

C'est une fenêtre que vous pouvez déplacer, et GO et les touches continuent de fonctionner. Elle
peut servir en Spectacle. Les niveaux et les coupures sont ceux de cet ordinateur, restent quand
vous fermez et ne sont pas dans le spectacle.

Les faders et les coupures peuvent aussi être [commandés depuis un contrôleur MIDI ou par
OSC](control.md#the-mixer).

## Les vumètres {#the-meters}

En bas de la fenêtre, chaque sortie a son niveau, en décibels sous la pleine échelle, au-dessus
d'une règle qui a d'autant plus de chiffres qu'il y a de place. La marque blanche garde la
dernière crête, et le chiffre est la plus haute jusqu'ici. S'il devient rouge, la somme des cues a
dépassé la pleine échelle et le son a été écrêté : baissez cette sortie, ou les cues qui sonnent
ensemble, et appuyez sur le chiffre pour recommencer.

## Écouter au casque {#listening-in-your-headphones}

Pour entendre un cue avant le public, choisissez **Votre casque** à la fin de **Sorties** : un autre
périphérique, ou des canaux de la carte qu'aucune sortie n'utilise, comme 3–4. Appuyez ensuite sur le casque
dans les détails d'un cue, ou sous sa forme d'onde, où un clic amène le casque à un autre moment. Cela marche
dans les deux modes, et ne déplace rien du spectacle.

L'application ne l'envoie jamais là où sonne une sortie, ni vers un autre périphérique si le casque est
débranché. **ARRÊT IMMÉDIAT** le coupe aussi ; **Fondu et arrêt général** non.

La même carte peut apparaître deux fois dans la liste, une fois par le système et une fois directement, et
l'application ne peut pas savoir que c'est la même. Essayez avant l'entrée du public.

## Plusieurs périphériques {#several-devices}

Les sorties peuvent être sur des périphériques différents en même temps. Chacun a sa propre horloge, donc deux
sons longs peuvent se décaler. Ce qui doit rester ensemble devrait utiliser un seul périphérique.

## Quel périphérique choisir {#which-device-to-choose}

Le système audio de l'ordinateur ajoute un retard à ses périphériques partagés, et le Bluetooth en ajoute bien
plus. **Sorties** dit combien chacun en ajoute à GO, en ambre si c'est beaucoup. Pour que GO réponde
aussitôt, utilisez une carte son avec câble et, si la liste la propose, son entrée directe ou exclusive.
