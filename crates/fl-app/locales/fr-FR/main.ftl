# Fauste Live, français. Translated from en-US with AI.

show-unnamed = Spectacle sans nom
scene-unnamed = Nouvelle scène

## The bar
menu-show = Spectacle : { $name }
menu-new = Nouveau spectacle
menu-open = Ouvrir…
menu-save-as = Enregistrer sous…
menu-undo = Annuler
menu-redo = Rétablir
menu-renumber = Renuméroter tout le spectacle
menu-find = Rechercher…
find-hint = Numéro, nom, notes ou fichier
find-count = { $n } trouvés
find-next = Résultat suivant
find-previous = Résultat précédent
find-close = Fermer la recherche
menu-fold = Replier toutes les scènes et tous les groupes
menu-unfold = Déplier toutes les scènes et tous les groupes
menu-about = À propos de Fauste Live
menu-close = Fermer
bar-menu = Menu
row-edit = Modifier
row-leave = Quitter la sélection
bar-add = Ajouter
bar-outputs = Sorties
bar-mixer = Mixage
bar-panel = Panneau
bar-settings = Paramètres
saved-at = Enregistré { $time }
saved-failed = Non enregistré
page-back = Retour à la liste
mode-rehearsal = Répétition
mode-show = Spectacle
mode-rehearsal-name = Mode répétition
mode-show-name = Mode spectacle
mode-rehearsal-hint = Tout cue peut être joué depuis sa ligne, et déplacé d'un clic sur sa progression
mode-show-hint = Seuls GO et le panneau lancent un son

## The controls
standby = PRÊT
standby-enters = ENTRE DANS { $time }
standby-broken = PRÊT, NE PEUT PAS SONNER
standby-empty = Ajoutez le premier fichier audio
standby-end = Fin de la liste
go-too-soon = Ignoré : trop tôt
go-loading = Chargement…
go-ends-pass = À la fin de ce passage
go-enters-now = Le lancer maintenant
fade-stop = Fondu et arrêt général
panic = ARRÊT IMMÉDIAT
panic-key = { $key } deux fois
pause-all = Tout mettre en pause
resume-all = Reprendre
key-space = Espace
key-escape = Échap

## The list
column-number = N°
column-cue = CUE
column-kind = TYPE
column-before = AVANT
column-time = DURÉE
column-after = APRÈS
column-target = SORTIE
list-empty-touch = Ajoutez des fichiers audio avec le bouton +
list-empty = Ajoutez des fichiers audio avec le bouton, ou déposez-les ici
kind-audio = audio
kind-fade = fondu
kind-stop = arrêt
kind-leave = sortie de boucle
kind-wait = attente
kind-group = groupe
kind-go-to = aller à
kind-video = vidéo
kind-picture = image
kind-black = noir
kind-text = texte
kind-message = message
kind-scene = scène
time-cut = coupe
target-all = tout
target-missing = cue absent
target-no-output = aucune sortie
row-standby = prêt
row-sounding = en cours
row-shown = à l'écran
row-paused = en pause
row-folded = replié
row-broken = ne peut pas sonner
row-off = désactivé
row-clears = arrête les autres
row-until-left = jusqu’à ce qu’on en sorte
row-loops = { $n ->
    [one] une boucle
   *[other] { $n } boucles
}
row-at-go = se répète jusqu’à GO
row-at = à { $time }
row-waits = attend { $time }
row-play = Jouer { $cue }
row-stop = Arrêter { $cue } depuis ses détails
row-loading = { $cue } se charge, ne pas le jouer
row-in-group = dans le groupe { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Fichiers audio…
add-seen = Images et vidéos…
add-fade = Fondu
add-stop = Arrêt
add-leave = Sortie de boucle
add-wait = Attente
add-fade-below = Ajouter un fondu dessous
add-stop-below = Ajouter un arrêt dessous
add-leave-below = Ajouter la sortie de sa boucle dessous
add-wait-below = Ajouter une attente dessous
add-group = Groupe
add-go-to = Aller à
add-black = Écran noir
add-text = Texte à l'écran
add-message = Message à un autre appareil
wait-named = Attente
group-named = Groupe
go-to-named = Aller à { $cue }
leave-named = { $cue } : quitter la boucle
add-scene = Scène
add-scene-inside = Scène dans celle-ci
fade-named = Fondu de sortie de { $cue }
stop-named = Silence
black-named = Noir
text-named = Texte
message-named = Message

## The details
editor-cue = Cue
editor-scene = Scène
editor-close = Fermer les détails
field-number = Numéro
field-name = Nom
field-notes = Notes
field-colour = Couleur
field-off = Désactivé
field-off-more = Il garde sa place et rien ne le lance. Dans une chaîne, ses temps comptent toujours.
field-file = Fichier
field-picture = Projeter son image
field-fit = À l'écran
fit-whole = En entier, avec du noir autour
fit-fill = Elle couvre l'écran et perd ses bords
field-text = Ce qu'il dit
text-size = Hauteur des lettres, en % de l'écran
text-place = Où à l'écran
place-top = En haut
place-middle = Au milieu
place-bottom = En bas
text-note = Sur du noir, à la place de ce qui était à l'écran. S'il ne tient pas, il est réduit.
field-seen-fade = Fondu de l'image
field-message = Ce qui est envoyé
message-osc = OSC
message-note-on = MIDI : début de note
message-note-off = MIDI : fin de note
message-controller = MIDI : changement de contrôle
message-program = MIDI : changement de programme
message-bytes = MIDI : en hexadécimal
field-address = Adresse OSC
field-arguments = Arguments
field-arguments-more = Séparés par des espaces : 1 est un entier, 0.5 un décimal et "Scène 1" un texte.
field-bytes = Le message entier, par exemple F0 7F 01 02 01 01 31 F7
field-channel = Canal
field-note = Note
field-velocity = Vélocité
field-controller = Contrôleur
field-value = Valeur
field-program = Programme
field-destination = Destination
destination-none = Aucune
destinations-open = Destinations…
message-now = Envoyer maintenant
message-now-more = Pour l'essayer. La liste reste où elle est
fault-malformed = le message n'est pas bien écrit
fault-unknown = cet ordinateur n'a pas de destination de ce nom pour lui
fault-unreachable = sa sortie MIDI n'est pas connectée, ou son adresse n'est pas valide
fault-itself = il va à cette même application, qui se contrôlerait elle-même
field-at-end = À la fin il reste
end-black = Le noir
end-stay = Sa dernière image
field-level = Niveau
field-sends = Sorties
send-level = Niveau vers { $output }
send-balance = Balance vers { $output }
field-channels = Choisir les canaux du fichier
channels-ignored = Certains de ces canaux ne sont pas dans le fichier. S'il n'en reste aucun, il est joué en entier, en stéréo.
field-duck = Baisser les autres pendant qu'il sonne
duck-level = De combien
duck-down = Temps pour baisser
duck-up = Temps pour revenir
field-clears = Arrêter les autres quand il commence
clears-panel = Ceux du panneau aussi
field-target = Agit sur
field-to-level = Baisser ou monter à
fade-level = Changer le niveau du cue
fade-sends = Sorties qui changent
fade-nothing = Rien ne change : choisissez le niveau du cue ou une sortie.
field-duration = Durée
field-curve = Courbe
field-stop-target = L'arrêter à la fin
field-fade = Durée du fondu (0 coupe)
file-change = Changer de fichier…
part-open = Configurer…
leave-note = Le passage en cours se termine, et le cue continue avec ce qui suit la boucle.
leave-no-loop = Ce cue n'a pas de boucle à quitter.
field-go-to = Va à
go-to-note = Le prochain cue devient celui-là, sans GO, et rien ne sonne. Pour aller plus loin, déplacez le prochain cue avec les flèches.
field-chain = Avant et après
field-wait = Attente avant
field-then = Ensuite
field-after = Temps jusqu'au suivant
then-nothing = Rien : il attend GO
then-continue = Continuer : le suivant, compté depuis son début
then-follow = Enchaîner : le suivant, compté depuis sa fin
then-at-go = Au GO : il se répète jusqu’à GO, puis le suivant entre
then-next = Ensuite, il lance { $cue }.
then-none = Il n'y a aucun cue à lancer après lui.
then-in-group = C'est son groupe qui décide de ce qui est lancé après.
at-go-note = Sa dernière boucle se répète, ou tout le cue s'il n'en a pas. GO laisse finir le passage et la suite, avec un seul passage de chaque boucle restante. Un second GO fait entrer le suivant aussitôt.
field-at = Le lancer à une heure donnée
at-hours = Heures
at-minutes = Minutes
at-seconds = Secondes
at-note = Une fois par jour, selon l'horloge de cet ordinateur et seulement en Spectacle. La bande du bas montre le prochain, et on peut l'annuler là.
field-group = Cues du groupe
group-how = Comment GO les lance
group-at-once = Tous à la fois
group-empty = Il est vide. Ajoutez un cue ici, ou faites-le glisser dans la liste entre ceux du groupe.
group-make = Grouper
group-undo = Dégrouper
group-remove-all = Supprimer le groupe avec ses cues
group-out = Sortir du groupe
group-bring = Amener ses cues à l'intérieur
group-fold = Replier le groupe
group-unfold = Déplier le groupe
group-elsewhere = Certains de ses cues sont ailleurs dans la liste : GO les lance avec le groupe, puis encore sur leurs lignes.
group-add = Ajouter un cue au groupe
group-remove = Retirer { $cue } du groupe
group-note = GO les lance tous à la fois, chacun avec sa propre attente. GO ne les relance pas en descendant la liste.
group-in-order = L'un après l'autre
group-crossfade = Fondu enchaîné
group-forever = Répéter jusqu'à l'arrêt
group-times = Nombre de fois
group-earlier = Monter { $cue } dans le groupe
group-note-order = GO lance le premier, et chacun des autres entre quand le précédent se termine. Le fondu enchaîné n'existe qu'entre deux cues audio, le second sans attente.
file-broken = Ne peut pas sonner :
curve-linear = Linéaire
curve-equal-power = Puissance constante
colour-none = Sans couleur
colour-red = Rouge
colour-orange = Orange
colour-yellow = Jaune
colour-green = Vert
colour-teal = Turquoise
colour-blue = Bleu
colour-violet = Violet
colour-pink = Rose
colour-grey = Gris
cue-to-standby = Mettre en attente de GO
cue-remove = Supprimer
cue-duplicate = Dupliquer
cue-turn-off = Désactiver
cue-turn-on = Activer
cue-mark = En sélectionner plusieurs
field-settings = Réglages pour d’autres cues
settings-copy = Copier ses réglages
settings-none = Copiez les réglages d’un cue et vous pourrez les coller ici sur tous ceux-ci.
settings-of = Coller ceux de { $cue } :
move-up = Monter
move-down = Descendre
scene-in = Mettre dans la précédente
scene-out = Sortir
scene-renumber = Renuméroter son contenu
scene-remove = Supprimer seulement le titre
scene-remove-all = Supprimer avec tous ses cues

## The part of a file
part-title = { $cue }
window-close = Fermer la fenêtre
tab-part = Extrait, fondus et boucles
tab-outputs = Niveau et sorties
tab-picture = Image
tab-others = Son effet sur les autres
part-wave = Forme d'onde
part-reading = Lecture de la forme d'onde…
part-start = Début
part-end = Fin
part-fade-in = Fondu d'entrée
part-fade-out = Fondu de sortie
part-to-end = Jusqu'à la fin du fichier
loops-title = Boucles
loops-help = Elles s'entendent dans l'ordre et aucune n'en chevauche une autre. En quittant l'une, on continue jusqu'à la suivante.
loop-add = Ajouter une boucle
loop-remove = Supprimer la boucle { $n }
loop-start = Début de la boucle { $n }
loop-end = Fin de la boucle { $n }
loop-forever = Jusqu'à ce qu'on la quitte
loop-times = Passages de la boucle { $n }
points-title = Niveau sur le son
points-help = Double-cliquez sur la forme d'onde pour ajouter un point, puis faites-le glisser. Le niveau ne fait que baisser par rapport à celui du cue. Vos changements s'entendent au prochain déclenchement.
point-add = Ajouter un point
point-at = Point { $n }
point-level = Niveau du point { $n }
point-remove = Retirer le point { $n }
part-fit = La voir en entier
part-play = Jouer
part-invalid = Certaines de ces valeurs ne peuvent pas être jouées et sont ignorées : vérifiez que le début est avant la fin et que chaque boucle est entre les deux, sans en chevaucher une autre, et ne dure pas moins de 0,05 s.
part-help = Faites glisser les marques, ou saisissez les temps. La molette rapproche. Ce qui sonne déjà ne change pas avant d'être relancé. En répétition, un clic y amène le cue qui sonne.

## The panel
panel-title = Panneau
panel-stop = Arrêter le panneau
panel-toggle = Afficher ou masquer le panneau
panel-close = Fermer le panneau
panel-add = Ajouter au panneau
panel-empty = Des cues lancés à tout moment, avec un bouton ou une touche. GO ne les atteint jamais. Ajoutez le premier avec +.
panel-fire = Lancer { $cue }
panel-edit = Détails de { $cue }
panel-details = Détails…
panel-earlier = Déplacer avant
panel-later = Déplacer après
field-button = Bouton
field-key = Touche
key-none = Aucune
key-remove = Retirer la touche
field-again = Si on appuie pendant qu'il sonne
again-restart = Il recommence
again-stop = Il s'arrête, en fondu
again-over = Un autre sonne par-dessus

## What sounds
sounding-none = RIEN NE SONNE
sounding-unknown = ON NE SAIT PAS CE QUI SONNE LÀ-BAS
sounding = EN COURS : { $n }
voice-stop = Arrêter
screen-black = Noir
screen-black-more = Mettre l'écran au noir
voice-stop-cue = Arrêter { $cue }
voice-cut-cue = Couper { $cue }
group-next = Cue suivant de { $cue }
voice-pause-cue = Mettre { $cue } en pause
voice-resume-cue = Reprendre { $cue }
voice-repeat = Répéter une fois
voice-repeat-off = Ne pas répéter
voice-repeat-cue = Répéter { $cue } une fois à la fin
voice-repeat-off-cue = { $cue } sera répété une fois : ne pas répéter
voice-leave = Quitter la boucle
voice-leave-cue = Quitter la boucle de { $cue }
voice-last = Dernier passage
voice-position = Position de { $cue }
waiting = EN ATTENTE : { $n }
timer-waits = Démarre seul dans
timer-loading = Chargement, démarre dès qu'il est prêt
timer-cancel = Annuler
timer-cancel-cue = Annuler { $cue }
time-cancelled = pas aujourd'hui ({ $time })
time-restore = Rétablir
time-cancel-cue = Annuler pour aujourd'hui l'heure de { $cue }
time-restore-cue = Rétablir l'heure de { $cue }
output-lost = pas de son
output-muted = coupée

## Notices
no-notices = Aucun avis
notices-all = { $n ->
    [one] Le voir
   *[other] En voir { $n }
}
notices-more = { $n ->
    [one] { $n } autre avis
   *[other] { $n } autres avis
}
notice-close = Fermer l'avis
outputs-on = { $outputs } sur « { $device } »
output-unassigned = { $output } (non affectée)
link-starting = Démarrage…
link-lost = Le moteur audio s'est arrêté et un autre démarre
link-lost-more = Ce qui sonnait s'est arrêté. Le spectacle se rouvre là où il était, et rien ne joue tout seul.
link-back = Le moteur audio s'est arrêté et un autre a démarré
link-failed = Le moteur audio ne démarre pas
device-lost = « { $device } » n'est pas là
device-lost-more = Sans son : { $outputs }. Le spectacle continue et le son revient avec le périphérique.
device-back = « { $device } » est de retour
standby-is-broken = Le cue { $cue } ne peut pas sonner
standby-is-broken-more = GO ne fait rien tant qu'il est le prochain.
cues-broken = { $n ->
    [one] { $n } cue de la liste ne peut pas sonner
   *[other] { $n } cues de la liste ne peuvent pas sonner
}
cue-loading = Le cue { $cue } se charge
cue-loading-more = Il sonnera dès qu'il sera prêt.
paused = En pause : { $cues }
paused-more = Rien ne reprend tout seul, et GO ne le relance pas.
pause-key-taken = { $key } est à un bouton du panneau : « Tout mettre en pause » n'a pas de touche
pause-key-taken-more = Choisissez une autre touche dans Paramètres.
save-failed = Le spectacle ne s'enregistre pas dans { $path }
save-failed-copy = Il y a une copie dans { $copy }
end-of-list = La liste est finie : aucun cue n'est prêt
nothing-sounding = Le cue { $cue } n'a rien fait : sa cible ne sonne pas
left-out = Le cue { $cue } ne peut pas être joué et a été laissé de côté
at-its-time = Le cue { $cue } a été lancé à son heure
just-fired = Ce GO a été ignoré : l'horloge venait de lancer le cue { $cue }
time-missed = Le cue { $cue } n'a pas été lancé à son heure
time-missed-more = Il n'était pas prêt, tout était en pause ou l'horloge est passée par-dessus. GO peut toujours le lancer.
times-wait = Les heures de ce spectacle ne sont pas actives
times-wait-more = Il a été ouvert en Spectacle. Tant qu'elles ne sont pas activées, l'horloge ne lance rien.
times-accept = Activer les heures
too-many-voices = Le cue { $cue } n'a pas démarré : trop de sons en cours
cue-sounding = Le cue { $cue } sonne et ne peut pas être modifié ainsi
last-output = Un spectacle a besoin d'au moins une sortie
no-realtime = Le système ne donne pas la priorité au son
no-realtime-more = Il peut être coupé si l'ordinateur est très occupé.
not-opened = { $path } n'a pas été ouvert
not-opened-newer = Il a été fait avec une version plus récente de Fauste Live.
from-backup = Le spectacle était endommagé, une version antérieure a été ouverte
from-backup-more = Vérifiez les dernières modifications.
repaired = Certaines valeurs du spectacle étaient fausses et ont été corrigées
still-sounding = Arrêtez le son pour ouvrir un autre spectacle
action-skip = Passer au suivant  { $key }
action-find-file = Chercher le fichier…
action-retry = Réessayer
action-send-elsewhere = Envoyer vers une autre sortie
devices-none = Il n'y a pas d'autre périphérique

## Outputs
outputs-title = Spectacle et sorties
field-show-name = Nom du spectacle
show-no-place = Conservé dans le dossier de l'application. « Enregistrer sous… » lui donne un emplacement.
outputs-text = Chaque sortie du spectacle part par les canaux que vous choisissez. Ce choix reste sur cet ordinateur : ailleurs, il suffit d'affecter les sorties du spectacle.
output-add = Ajouter une sortie
output-named = Sortie { $n }
output-remove = Supprimer
output-delay = Le périphérique ajoute environ { $ms } ms à chaque GO
output-delay-much = Une carte son avec câble, par son entrée directe ou exclusive si elle existe, répond plus vite.
field-output-name = Nom de la sortie
field-layout = Canaux
layout-mono = Mono
layout-stereo = Stéréo
field-device = Périphérique
device-system = Sortie du système
device-default = Non affectée : périphérique du système
devices-refresh = Rechercher à nouveau les périphériques
devices-drift = Il y a des sorties sur plusieurs périphériques. Chacun a sa propre horloge : deux sons longs peuvent se décaler. Ce qui doit rester ensemble devrait utiliser un seul périphérique.
channel = Canal
channel-left = Gauche
channel-right = Droite

## Settings
settings-title = Paramètres
settings-general = Général
settings-meters = Vumètres et alertes
set-language = Langue
language-system = Celle du système
settings-keys = Touches
settings-keys-more = Appuyez sur une touche de la liste pour la changer.
key-go = GO
key-stop = Fondu et arrêt général (deux fois : arrêt immédiat)
key-next = Cue suivant prêt
key-previous = Cue précédent prêt
key-pause = Tout mettre en pause, ou reprendre
key-press = Appuyez sur une touche…
settings-show = GO et durées
set-go-interval = Ignorer un second GO avant
set-stop-fade = Fondu des arrêts
set-pause-fade = Fondu de la pause
set-early-fade = Fondu de ce qui se répète quand un second GO fait entrer le suivant
set-clock-guard = Durée pendant laquelle GO est ignoré après que l'horloge a lancé le cue suivant
set-clock-late = Retard admis quand l'horloge lance un cue qui n'était pas prêt
set-undo = Étapes que l'on peut annuler
settings-files = Fichiers
set-preload = Cues gardés prêts
set-panel = Cues du panneau gardés prêts
set-memory = Mémoire pour eux
set-backups = Versions antérieures du spectacle à garder
settings-sound = Son
settings-sound-more = Prend effet au prochain démarrage de l'application.
set-rate = Fréquence d'échantillonnage
set-buffer = Tampon, en échantillons

## About
about-version = Version { $version }
about-licence = Logiciel libre sous licence publique générale GNU, version 3 ou ultérieure.
about-warranty = Il est fourni sans aucune garantie, et vous l'utilisez à vos propres risques.
about-ai = Le programme, sa documentation et ses traductions sont faits avec une aide substantielle d'outils d'IA.
about-family = LA FAMILLE FAUSTE
about-notices = MENTIONS LÉGALES
about-libraries = Bibliothèques d'autres auteurs

## Closing
closing-title = Quelque chose sonne
closing-text = Fermer arrête le son.
closing-cancel = Annuler
closing-stop = Arrêter et fermer

## The check
bar-check = Vérifier
check-title = Vérification avant le spectacle
check-good = Tout est prêt
check-look = { $n ->
    [one] Rien n'échouerait, et { $n } point est à regarder
   *[other] Rien n'échouerait, et { $n } points sont à regarder
}
check-fails = { $n ->
    [one] { $n } élément échouerait dans ce spectacle
   *[other] { $n } éléments échoueraient dans ce spectacle
}
check-fails-more = Le spectacle continue sans eux
check-to-look = À REGARDER
check-read = Lire chaque fichier jusqu'à la fin
check-read-help = Trouve les dommages que le début d'un fichier ne montre pas. Cela peut prendre quelques minutes
check-read-done = { $n ->
    [one] { $n } fichier a été lu
   *[other] { $n } fichiers ont été lus
}
check-reading = Lecture : { $done } sur { $total }
check-stop = Arrêter la lecture
check-lost = son périphérique n'est pas là
check-unassigned = non affectée, elle va au périphérique par défaut
check-muted = coupée dans le mixage de cet ordinateur
check-broken = son fichier est absent ou illisible
check-damaged = son fichier est endommagé
check-short = son fichier est tronqué : il finit à { $secs } et devrait atteindre { $says }
check-no-target = il agit sur un cue qui n'est pas là
check-empty-group = le groupe n'a rien à lancer
check-blocked = un cue du groupe ne jouerait jamais : un précédent ne se termine pas, ou c'est un groupe dans l'ordre
check-no-output = il n'a aucune sortie
check-channels = certains de ses canaux ne sont pas dans le fichier et sont ignorés
check-part = certains moments de sa partie ne tiennent pas dans le fichier et sont ignorés
check-outside = son fichier n'est pas dans le dossier du spectacle
check-circle = il revient à lui-même, il est donc ignoré
check-off = il est désactivé
check-idle = rien ne vient après, il ne retarde donc rien
check-no-screen = Il y a des images ou des vidéos, et aucun écran où les projeter
check-no-video = Il y a des vidéos, et FFmpeg, qui les lit, n'est pas sur cet ordinateur
action-check = Les voir
locked = Le spectacle est verrouillé. Passez en Répétition pour le modifier

## The show with its media
menu-save-portable = Enregistrer avec ses médias…
menu-sheet = Enregistrer la liste des cues…
sheet-page = Page à imprimer
sheet-table = Tableau (CSV)
sheet-chain = AVANT ET APRÈS
portable-title = Enregistrer avec ses médias
portable-progress = Copie
portable-going = Le spectacle et ses médias sont copiés dans un nouveau dossier. Le spectacle ouvert ne change pas, et vous pouvez continuer à travailler
portable-stop = Arrêter la copie
portable-done = Le spectacle est dans { $folder }
portable-done-more = Ce dossier fonctionne sur n'importe quel ordinateur. Le spectacle ouvert reste celui d'avant
portable-missing = { $n ->
    [one] { $n } fichier n'a pas pu être copié :
   *[other] { $n } fichiers n'ont pas pu être copiés :
}
portable-stopped = La copie a été arrêtée, et il n'en reste rien
portable-failed = La copie n'a pas pu être faite

## The report of the show
menu-reports = Rapports des spectacles
report-time = Heure
report-what = Quoi
report-number = N°
report-cue = Cue
report-more = Détail
report-show-starts = Début du mode spectacle
report-show-ends = Fin du mode spectacle
report-standby = Cue mis prêt
report-next = Suivant prêt
report-previous = Précédent prêt
report-stop-cue = Arrêt d'un cue
report-press = Bouton du panneau
report-leave = Sortie de la boucle
report-repeat = Répéter une fois
report-repeat-off = Répétition annulée
report-next-in = Au cue suivant du groupe
report-pause-cue = Mis en pause
report-resume-cue = Repris
report-starts = Démarre
report-fades = Fondu
report-stops = S'arrête
report-ends = Se termine
report-shows = À l'écran
report-sends = Message lancé
report-dark = L'écran est noir
report-not-seen = N'apparaît pas à l'écran
report-not-sent = Message non envoyé
report-projection-back = La projection est revenue
report-enters = Entrera à la fin du passage
report-enters-now = Entré avant la fin du passage
report-broken = Ne peut pas sonner
report-loading = Encore en chargement : démarre dès qu'il est prêt
report-at-time = Lancé à son heure
report-missed = Non lancé à son heure
report-just-fired = GO ignoré : l'horloge venait de le lancer
report-cancel-time = Son heure a été annulée pour aujourd'hui
report-restore-time = Son heure a été rétablie
report-no-target = N'a rien fait : sa cible ne sonne pas
report-too-many = N'a pas démarré : trop de sons en cours
report-lost = Périphérique perdu
report-back = Périphérique de retour
report-file = Son fichier a échoué
refused = Ce que vous avez choisi ne peut pas être utilisé
shows-title = Spectacles
shows-bring = Apporter un spectacle…
shows-bring-more = Choisissez le dossier que « Enregistrer avec ses médias » a créé sur un autre ordinateur. Il est copié ici, en entier.
shows-open = Ouvrir
shows-open-show = Ouvrir { $show }
shows-open-now = ouvert
shows-delete = Supprimer
shows-delete-show = Supprimer { $show }
shows-delete-sure = Le spectacle et ses fichiers audio sont supprimés pour toujours.
sound-taken = Une autre application a pris le son du périphérique
sound-taken-more = Le spectacle continue, mais on peut entendre les deux
may-sleep = L'ordinateur peut se mettre en veille tout seul
may-sleep-more = Le système ne permet pas à l'application de l'empêcher. Désactivez la veille dans ses paramètres.

listen-stop = Arrêter
listen-more = Écouter au casque
listen-stop-long = Arrêter l'écoute au casque
listen-on = dans votre casque
listen-title = Votre casque
listen-text = Pour écouter un cue sans que le public l'entende. Choisissez un périphérique, ou des canaux d'un périphérique, qu'aucune sortie du spectacle n'utilise. Ce choix vaut pour tous les spectacles de cet ordinateur.
listen-no-device = Aucun
listen-none = Choisissez le casque dans Sorties pour écouter un cue
listen-shared = Le spectacle utilise les canaux du casque : choisissez-en d'autres dans Sorties
listen-lost = Le casque n'est pas branché

settings-control = Contrôle depuis l'extérieur
control-midi = Écouter les contrôleurs MIDI : pédales, pads, claviers
control-inputs = À l'écoute de { $names }
control-no-input = Aucune entrée MIDI n'est connectée
control-nothing = Rien
control-press = Appuyez dessus sur le contrôleur…
control-move = Déplacez-le de bas en haut…
control-forget = Oublier le contrôle de { $name }
control-panel = Panneau { $place } { $name }
control-level = Niveau de { $place } { $name }
control-mute = Coupure de { $place } { $name }
trigger-note = Note { $number }, canal { $channel }
trigger-controller = Contrôleur { $number }, canal { $channel }
trigger-program = Programme { $number }, canal { $channel }
control-osc = Écouter l'OSC d'autres programmes
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, et /fauste/standby avec le numéro d'un cue.
control-port = Port UDP
control-network = Aussi depuis d'autres appareils du réseau
control-network-more = N'importe qui sur ce réseau peut lancer le spectacle. Utilisez-en un que vous seul contrôlez.
settings-destinations = Messages à d'autres appareils
settings-destinations-more = Où vont les cues de message depuis cet ordinateur : lumières, console, autre programme. Le spectacle ne contient que leurs noms.
destination-add-osc = Ajouter une destination OSC
destination-add-midi = Ajouter une destination MIDI
destination-named = Destination { $n }
destination-name = Nom de la destination
destination-host = Adresse IP
destination-bad-host = Ce n'est pas une adresse IP, comme 192.168.1.20
destination-port = Sortie MIDI
destination-remove = Retirer
destination-remove-named = Retirer la destination { $name }
input-lost = Le contrôleur { $name } est déconnecté
input-lost-more = Ses boutons ne font rien. Les touches et la souris fonctionnent toujours.
input-back = Le contrôleur { $name } est de nouveau connecté
osc-refused = Impossible d'écouter l'OSC :
not-seen = { $cue } n'apparaît pas à l'écran
not-sent = { $cue } n'est pas envoyé à { $to }
not-sent-late = il n'a pas pu partir à temps, et en retard il ferait du tort
destination-lost = La destination { $name } est déconnectée
destination-lost-more = Ses messages ne sont pas envoyés. Le son continue.
destination-back = La destination { $name } est de nouveau connectée
projection-lost = L'écran de la projection n'est pas là
projection-lost-more = Vérifiez son câble. L'image revient d'elle-même avec lui. Le son continue.
projection-fallen = La projection échoue encore et encore
projection-fallen-more = Elle n'est plus relancée. Le son continue. Pour réessayer, changez dans les réglages où l'on projette.

menu-remote = Contrôler un autre ordinateur…
settings-remote = Contrôle depuis un autre appareil
remote-on = Permettre à un téléphone ou à un autre ordinateur de contrôler ce spectacle
remote-on-more = Sur l'autre appareil, dans le menu : « Contrôler un autre ordinateur ». Les deux doivent être sur le même réseau.
remote-address = Adresse
remote-others = Il est aussi à { $addresses }
remote-code = Code
remote-renew = Nouveau code
remote-port = Port TCP
remote-no-network = Cet ordinateur n'est sur aucun réseau
remote-nobody = Aucun appareil n'est connecté
remote-devices = Connectés : { $names }
remote-refused = Les autres appareils ne peuvent pas entrer :
remote-title = Contrôler un autre ordinateur
remote-how = Sur l'autre ordinateur, ouvrez Paramètres et activez « Contrôle depuis un autre appareil ». Saisissez ici ce qu'il affiche.
remote-connect = Connecter
remote-sounds = Quelque chose sonne ici. Arrêtez-le d'abord.
remote-waits = Recherche…
remote-bad-address = Ce n'est pas une adresse.
remote-no-answer = Personne ne répond là-bas. Vérifiez l'adresse, que les deux sont sur le même réseau, et le pare-feu de l'ordinateur.
remote-bad-code = Ce n'est pas le bon code.
remote-full = Il a déjà autant d'appareils qu'il en accepte.
remote-version = Il a la version { $version }. Les deux ont besoin de la même.
remote-controls = Contrôle de { $name }
remote-play-here = Jouer ici
remote-lost = Pas de connexion avec l'autre ordinateur
remote-lost-more = Son spectacle continue. Ce que vous pressez maintenant n'est pas fait, même plus tard.
device-entered = { $name } contrôle ce spectacle
device-left = { $name } ne contrôle plus ce spectacle
too-late = Votre ordre est arrivé trop tard et n'a pas été exécuté
too-late-more = Le réseau est lent. Regardez la liste avant d'appuyer à nouveau.

## Trim silences and match levels
menu-trim = Rogner les silences de tous
menu-match = Égaliser les niveaux de tous
scene-sound = Ses sons
trim-cue = Rogner les silences
trim-cue-more = Le début et la fin vont là où le fichier sonne
trim-done = { $n ->
    [0] Il n'y avait pas de silence à rogner
    [one] Un cue a été rogné. Annuler revient en arrière
   *[other] { $n } cues ont été rognés. Annuler revient en arrière
}
match-cue = Égaliser le niveau
match-cue-more = Le niveau est réglé pour qu'il sonne aussi fort que les autres
match-going = Mesure de leur volume : { $done } sur { $total }
match-stop = Arrêter
match-done = { $n ->
    [0] Les niveaux étaient déjà bons
    [one] Le niveau d'un cue a changé. Annuler revient en arrière
   *[other] Les niveaux de { $n } cues ont changé. Annuler revient en arrière
}
propose-left = { $n ->
    [one] Un n'a pas pu être mesuré
   *[other] { $n } n'ont pas pu être mesurés
}
set-loudness = Niveau égalisé, sous la pleine échelle (LUFS)
set-peak = Distance des crêtes à la pleine échelle
set-match-new = Égaliser le niveau des audios ajoutés
set-silence = Ce qui est à cette distance de la pleine échelle est du silence
set-margin = Silence laissé de chaque côté
settings-analysis = Rognage et égalisation des niveaux

## The end of a cue, the meters and the tone
voice-ending = va finir
meter-highest = Crête la plus haute de { $output } : { $level } dB. Appuyez pour l'effacer
meter-over = { $output } a dépassé la pleine échelle : { $level } dB. Appuyez pour l'effacer
output-level = Niveau sur cet ordinateur
mixer-text = Ces niveaux sont ceux de cet ordinateur, par-dessus ceux de chaque cue. Ils ne sont pas dans le spectacle.
mixer-level = Niveau de { $output }
mixer-mute = Muet
mixer-mute-output = Couper { $output }
tone-try = Essayer
tone-try-output = Essayer { $output } avec une tonalité
tone-stop = Arrêter la tonalité
tone-stop-output = Arrêter la tonalité de { $output }
tone-more = Une tonalité sonne dans cette sortie, à gauche puis à droite. Seulement en répétition
settings-levels = Niveau et sorties
settings-projection = Projection
set-projection = Les images et les vidéos se voient sur
place-none = Aucun écran
place-window = Une fenêtre, pour répéter
place-this = cette fenêtre y est
place-gone = non connecté
set-seen-height = Hauteur maximale d'une vidéo, en lignes
projection-no-video = Pour voir des vidéos, installez FFmpeg sur cet ordinateur. Les images n'en ont pas besoin.
settings-fades = Fondus
settings-times = Attente avant et ce qui vient après
settings-others = Ce qu’il fait aux autres
settings-colour = Couleur
settings-paste = Coller
set-end-warning = Avertir avant la fin d'un cue (0 : jamais)
set-peak-hold = Un vumètre garde sa crête pendant
set-tone-level = Tonalité d'essai d'une sortie, sous la pleine échelle
set-tone-length = Durée de chaque côté

## The pages of the panel
page-named = Page { $n }
page-new = Nouvelle page
page-of = Page du panneau : { $page }
page-sounding = Page du panneau : { $page }, en cours
page-rename = Renommer la page
page-remove = Supprimer la page et ses boutons
key-page-next = Page suivante du panneau
key-page-previous = Page précédente du panneau
page-name = Nom de la page
field-page = Page
panel-border = Largeur du panneau
