# Resolució de problemes

Res no sona sol després d'una fallada. Aquesta no és mai la manera de tornar-hi: ho és GO.

| Què veus | Què passa | Què has de fer |
|---|---|---|
| **Un dispositiu no hi és** | L'espectacle continua sense so en aquell dispositiu. GO funciona com sempre | Torna'l a connectar. El so torna on hauria de ser. O prem **Envia a una altra sortida** a l'avís |
| **La finestra es tanca sola** | El so continua. Se n'obre una altra de seguida | Res |
| **La finestra no respon** | El so continua | Torna a obrir Fauste Live: la finestra nova ocupa el seu lloc |
| **El motor de so s'ha tancat** | El que sonava s'atura. Se n'inicia un altre, amb l'espectacle com estava i el mateix cue preparat | Prem GO, o a l'assaig porta el cue al seu lloc |
| **Un cue no pot sonar** | GO no hi fa res | Prepara el següent amb la fletxa avall per saltar-lo, o cerca'n el fitxer des de l'avís |
| **L'espectacle no es desa** | L'espectacle continua, i es guarda una còpia en una altra carpeta | Fes espai o connecta la unitat. Ho torna a provar sol |

## No hi ha so {#no-sound}

1. Hi ha alguna cosa a **SONANT**, i se'n mou el mesurador? Si no, mira el nivell del cue.
2. Es mou el mesurador de la sortida? Si no, el cue no va a aquella sortida.
3. Si es mou, mira el dispositiu i els canals a **Sortides**, i després el volum del
   sistema, el cable i la taula.

## Espetecs o talls {#clicks-or-gaps}

Tanca altres programes, i a **Configuració** apuja la **memòria intermèdia** a 512 o
1024. Té efecte la propera vegada que obres el programa. GO respon una mica més tard.

Si un avís diu que el sistema no dona prioritat al so, a Linux el teu usuari necessita permís
per al temps real: instal·lar `rtkit` és suficient en la majoria d'escriptoris.

## Explicar-ho a l'autor {#telling-the-author}

Obre una [incidència](https://github.com/sanchezfauste/fauste-live/issues) amb el que has
fet, el que ha passat, i els fitxers de la carpeta `logs`
([on és](data-and-backups.md#the-folders-of-the-application)). Tenen els noms dels teus cues
i fitxers: mira'ls abans d'enviar-los. Mai no s'envia res sol.
