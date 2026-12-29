# Pédales, pads et autres programmes

Le spectacle peut être lancé d'ailleurs que du clavier de l'ordinateur. C'est désactivé tant que vous ne
l'activez pas dans **Paramètres**, sous **Contrôle depuis l'extérieur**, et cela marche aussi avec la fenêtre
fermée.

## MIDI {#midi}

1. Cochez **Écouter les contrôleurs MIDI**. Ceux qui sont connectés sont nommés en dessous.
2. Appuyez sur le bouton à côté de ce que vous voulez faire, puis sur la pédale, le pad ou la touche de votre
   contrôleur. Pendant l'attente, cet appui ne fait rien au spectacle.

Chaque bouton du [panneau](panel.md) peut avoir le sien. Un message fait une seule chose : si vous l'apprenez à
nouveau ailleurs, il quitte le premier endroit.

Si un contrôleur est débranché, un avis le dit. Rebranchez-le et il marche aussitôt.

## OSC {#osc}

Cochez **Écouter l'OSC d'autres programmes** et envoyez vers le port UDP affiché :

| Adresse | Ce qu'elle fait |
|---|---|
| `/fauste/go` | GO |
| `/fauste/stop` | Fondu et arrêt général |
| `/fauste/panic` | ARRÊT IMMÉDIAT |
| `/fauste/black` | Laisse l'[écran](projection.md) noir. Le son continue |
| `/fauste/pause`, `/fauste/resume` | Tout mettre en pause, et reprendre |
| `/fauste/next`, `/fauste/previous` | Passent au cue suivant ou précédent |
| `/fauste/standby` avec un numéro, comme `2.1` | Prépare ce cue |
| `/fauste/panel/1` | Le premier bouton du panneau, et ainsi de suite |

Un premier argument de 0 est un bouton qu'on relâche, et ne fait rien.

Seuls les programmes de cet ordinateur sont écoutés. **Aussi depuis d'autres appareils du réseau** l'ouvre à tous, sans mot de passe :
utilisez un réseau que vous seul contrôlez.

Dans l'autre sens, un cue peut [envoyer des messages](messages.md) à d'autres appareils.

## Ce qu'ils ne peuvent pas faire {#what-they-cannot-do}

Ce qui vient de l'extérieur suit les mêmes règles que vous : deux GO trop proches n'en font qu'un, et un cue
qui n'est pas prêt ne fait pas lancer le suivant. Il ne peut pas modifier le spectacle. Un ordre qui arrive avec
plus d'une seconde de retard est écarté, sauf s'il s'agit d'un arrêt.
