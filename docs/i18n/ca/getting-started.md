# Primers passos

## Instal·lació {#installing}

Els fitxers són a la
[pàgina de versions](https://github.com/sanchezfauste/fauste-live/releases).

| Sistema | Fitxer | Com |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Altres Linux | AppImage | Permet que s'executi com a programa i obre'l. Necessita FUSE |
| Windows 10 i 11 | `.msi` | Obre'l |
| macOS 11 o posterior | `.dmg` | Arrossega l'aplicació a *Aplicacions* |
| Android 10 o posterior | `.apk`, quan la versió el té | Obre'l al mòbil i permet la instal·lació. Mira [En un mòbil o una tauleta](phone.md) |

Per a una funció, a Linux és millor el `.deb` o el `.rpm` que l'AppImage: hi ha menys
peces que puguin fallar.

Els instal·ladors encara no estan signats, així que el sistema avisa la primera vegada:

- **Windows:** tria *Més informació* i després *Executa igualment*.
- **macOS:** obre *Configuració del Sistema*, *Privacitat i seguretat*, i tria *Obre
  igualment*.

El programa no s'actualitza mai sol. No instal·lis una versió nova el dia d'una funció.

## Un primer espectacle {#a-first-show}

1. Obre Fauste Live. Hi ha un espectacle buit, en mode **Assaig**.
2. Prem **Afegeix**, **Fitxers d'àudio…** i tria'n uns quants. També els pots deixar anar
   sobre la llista. Cadascun és un cue.
3. El primer cue està **preparat**, en verd. Prem **GO**, o la barra d'espai: sona, i es
   prepara el següent.
4. **Fos i atura-ho tot**, o Escape, fa un fos de tot i ho atura. Escape dos cops ho atura a
   l'instant.
   Cada cue que sona té la seva pròpia aturada, amb el signe del que farà: primer fa un fos i,
   mentre el fa, un quadrat que el talla. Una banda sobre el botó mostra quant queda del fos.
5. Al menú amb el nom de l'espectacle, **Desa com a…** li dona un lloc. A partir
   d'aleshores es desa sol després de cada canvi.

A continuació: [Els cues i GO](cues.md).
