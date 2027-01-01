# La partie d'un son

Dans les détails d'un cue audio, **Configurer…** ouvre sa fenêtre, avec sa forme d'onde. Faites
glisser les marques ou saisissez les temps. La molette, ou deux doigts sur un écran tactile, rapproche la forme d'onde, et **La voir en
entier** la remet comme avant.

![La fenêtre d'un cue audio : une boucle sur la forme d'onde, et la ligne de son niveau](../../images/guide/cue-window.png)

## Début, fin et fondus {#start-end-and-fades}

- **Début** et **Fin** choisissent ce que l'on entend du fichier. Le fichier ne change
  jamais.
- Le **Fondu d'entrée** compte depuis le début, et le **Fondu de sortie** finit à la fin.

Si le cue sonne déjà, les modifications s'entendent la prochaine fois qu'il est lancé.

## Le niveau dans un son {#the-level-inside-a-sound}

Avec des points sur la forme d'onde, le niveau suit la scène sans autres cues : la musique
baisse pendant qu'ils parlent et remonte après.

- **Double-cliquez** sur la forme d'onde, ou appuyez sur **Ajouter un point**, et faites-le
  glisser. En haut, c'est 0 dB, et en bas, le silence.
- En dessous, chaque point a son moment et son niveau en chiffres, et la croix le supprime.
- Entre deux points, le niveau va en ligne droite. Avant le premier et après le dernier, il
  reste comme eux : un seul point baisse tout le son.

Il ne fait que descendre depuis le niveau du cue, donc ce que vous avez
[égalisé](#match-levels) reste sûr. Les points appartiennent au fichier : dans une boucle,
chaque passage les a de nouveau.

## Boucles {#loops}

**Ajouter une boucle** répète ce qui est entre son début et sa fin, sans coupure, un nombre de
passages ou **jusqu'à ce qu'on la quitte**.

Un cue peut avoir plusieurs boucles, l'une après l'autre : le couplet jusqu'à ce que l'acteur
entre, puis le refrain jusqu'à ce qu'il s'assoie. La première boucle occupe toute la partie :
raccourcissez-la avant d'en ajouter une autre. Elles s'entendent dans l'ordre et aucune n'en
chevauche une autre. Un cue en joue jusqu'à 16.

Pour la quitter, appuyez sur **Quitter la boucle** sur le cue, en bas, dans ce qui sonne, ou
préparez un cue de **Sortie de boucle** que GO lancera. Le passage en cours se termine et le
son continue avec ce qui suit la boucle, jusqu'à la suivante s'il y en a une autre. Chaque
ordre quitte une boucle : celle qui sonne, ou la suivante. C'est ainsi que la musique attend un
acteur et finit quand même comme elle a été composée. Pour faire entrer le cue suivant avec le
même GO, utilisez [la répétition jusqu'à GO](cues.md#music-that-waits).

Un cue qui répète toute sa partie n'a pas de fondu à la fin de chaque passage, pour s'enchaîner avec son début.

## Rogner les silences {#trim-silences}

**Rogner les silences** déplace le début et la fin là où le fichier sonne. C'est dans les détails d'un cue audio et
dans sa partie, dans les détails d'une scène pour tous ses cues, et dans le menu du spectacle pour tous.
Cela ne fait que raccourcir une partie et ne coupe jamais une boucle. **Annuler** revient en arrière,
aussi pour tous à la fois.

## Égaliser les niveaux {#match-levels}

**Égaliser le niveau**, aux mêmes endroits, donne à chaque cue le niveau où il sonne aussi fort que les autres,
tel que le volume s'entend et non tel que ses crêtes se mesurent. Ce qui compte est la partie que le cue
joue. Aucune crête ne dépasse la pleine échelle, donc un cue aux crêtes hautes peut rester plus bas. Un son
de moins de 0,4 seconde, ou silencieux, reste tel quel.

Les sons que vous **ajoutez** sont égalisés tout seuls, en Répétition, un instant après leur
arrivée. Un niveau que vous avez déjà choisi n'est pas touché, ni les cues d'un spectacle que vous
ouvrez. Pour les ajouter à 0 dB, désactivez-le dans **Paramètres**.

C'est un point de départ : un tonnerre et un murmure ne devraient pas sonner aussi fort. Égalisez-les, puis
baissez à l'oreille ceux qui vont derrière. Le volume visé, et ce qui compte comme silence, sont dans
**Paramètres**.

![Les paramètres de ce qui est rogné et égalisé](../../images/guide/matching.png)

## Les faders {#the-faders}

Faites glisser le curseur, depuis n'importe où sur le fader : il bouge avec vous depuis l'endroit
où il était, et un simple appui ne change rien. Il s'arrête aux extrémités et à 0 dB. **Ctrl** ou
**Maj** le rendent dix fois plus fin, deux clics sur le curseur le ramènent à 0 dB, et le chiffre
à côté peut être saisi.

## Fichiers de plus de deux canaux {#files-with-more-than-two-channels}

Un enregistrement peut garder chaque instrument dans son propre canal. Dans la fenêtre du cue,
sous **Niveau et sorties**, cochez **Choisir les canaux du fichier** et dites lesquels vont à
**Gauche** et lesquels à **Droite**. Pour en entendre un au milieu, cochez-le des deux côtés.
Plusieurs d'un même côté s'additionnent, donc baissez le niveau du cue si c'est trop.

Sans choix, le fichier est réduit à la stéréo. Pour envoyer chaque canal à sa propre sortie, ajoutez le
fichier une fois pour chacune, choisissez le canal et la sortie de chaque cue, et lancez-les ensemble avec
un groupe.

## Baisser les autres {#lowering-the-others}

Pour une voix sur une musique, ouvrez la fenêtre du cue qui **parle** et cochez **Baisser les
autres pendant qu'il sonne**, sous **Son effet sur les autres**. Dites de combien, en combien de
temps ils baissent et en combien de temps ils reviennent.

Cela touche tout ce qui sonne et tout ce qui démarre pendant ce temps, et se termine quand le cue finit ou
est arrêté. Deux cues qui baissent ne se baissent pas l'un l'autre, et avec plusieurs à la fois c'est le
plus fort qui compte. Les fondus de la musique continuent en dessous.

## Écouter pendant la préparation {#listening-while-you-prepare}

En mode **Répétition**, un clic sur la forme d'onde, ou sur la progression d'un cue qui sonne, l'y
amène.
