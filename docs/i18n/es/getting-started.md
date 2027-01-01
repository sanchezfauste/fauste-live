# Primeros pasos

## Instalarlo {#installing}

Los archivos están en la
[página de versiones](https://github.com/sanchezfauste/fauste-live/releases).

| Sistema | Archivo | Cómo |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<versión>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<versión>.x86_64.rpm` |
| Otros Linux | AppImage | Permite que se ejecute como programa y ábrelo. Necesita FUSE |
| Windows 10 y 11 | `.msi` | Ábrelo |
| macOS 11 o posterior | `.dmg` | Arrastra la aplicación a *Aplicaciones* |
| Android 10 o posterior | `.apk`, si la versión lo tiene | Ábrelo en el móvil y permite la instalación. Lee [En un móvil o una tableta](phone.md) |

Para una función, en Linux es mejor el `.deb` o el `.rpm` que el AppImage: hay menos
piezas que puedan fallar.

Los instaladores aún no están firmados, y el sistema avisa la primera vez:

- **Windows:** elige *Más información* y después *Ejecutar de todas formas*.
- **macOS:** abre *Ajustes del Sistema*, *Privacidad y seguridad*, y elige *Abrir
  igualmente*.

El programa nunca se actualiza solo. No instales una versión nueva el día de una
función.

## Un primer espectáculo {#a-first-show}

1. Abre Fauste Live. Hay un espectáculo vacío, en modo **Ensayo**.
2. Pulsa **Añadir**, **Audios…** y elige algunos. También puedes soltarlos en la
   lista. Cada uno es un cue.
3. El primer cue está **preparado**, en verde. Pulsa **GO**, o la barra espaciadora:
   suena, y se prepara el siguiente.
4. **Fundir y parar todo**, o Escape, baja todo con un fundido y lo para. Escape dos
   veces para al momento.
   Cada cue que suena tiene su propio botón de parar, con el símbolo de lo que hará: primero
   funde y, mientras funde, un cuadrado que lo corta. Una banda sobre el botón muestra cuánto
   queda del fundido.
5. En el menú con el nombre del espectáculo, **Guardar como…** le da un sitio. Desde
   entonces se guarda solo después de cada cambio.

Sigue con [Los cues y GO](cues.md).
