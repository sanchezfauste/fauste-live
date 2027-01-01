# Primeiros pasos

## Instalación {#installing}

Os ficheiros están na
[páxina de versións](https://github.com/sanchezfauste/fauste-live/releases).

| Sistema | Ficheiro | Como |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Outros Linux | AppImage | Permite que se execute como programa e ábreo. Necesita FUSE |
| Windows 10 e 11 | `.msi` | Ábreo |
| macOS 11 ou posterior | `.dmg` | Arrastra a aplicación a *Aplicacións* |
| Android 10 ou posterior | `.apk`, cando a versión o ten | Ábreo no móbil e permite a instalación. Mira [Nun móbil ou nunha tableta](phone.md) |

Para unha función, en Linux é mellor o `.deb` ou o `.rpm` que o AppImage: hai menos pezas que
poidan fallar.

Os instaladores aínda non están asinados, así que o sistema avisa a primeira vez:

- **Windows:** escolle *Máis información* e despois *Executar de todas formas*.
- **macOS:** abre *Configuración do Sistema*, *Privacidade e seguridade*, e escolle *Abrir
  igualmente*.

O programa nunca se actualiza só. Non instales unha versión nova o día dunha función.

## Un primeiro espectáculo {#a-first-show}

1. Abre Fauste Live. Hai un espectáculo baleiro, en modo **Ensaio**.
2. Preme **Engadir**, **Ficheiros de audio…** e escolle algúns. Tamén os podes soltar sobre a
   lista. Cada un é un cue.
3. O primeiro cue está **preparado**, en verde. Preme **GO**, ou a barra de espazo: soa, e
   prepárase o seguinte.
4. **Fundido e parar todo**, ou Escape, funde todo e párao. Escape dúas veces para no instante.
   Cada cue que soa ten a súa propia parada, co símbolo do que fará: primeiro funde e, mentres
   funde, un cadrado que o corta. Unha banda sobre o botón mostra canto queda do fundido.
5. No menú co nome do espectáculo, **Gardar como…** dálle un lugar. Desde ese momento
   gárdase só despois de cada cambio.

A continuación: [Os cues e GO](cues.md).
