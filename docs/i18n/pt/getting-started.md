# Primeiros passos

## Instalação {#installing}

Os ficheiros estão na
[página de versões](https://github.com/sanchezfauste/fauste-live/releases).

| Sistema | Ficheiro | Como |
|---|---|---|
| Debian, Ubuntu | `.deb` | `sudo apt install ./fauste-live_<version>_amd64.deb` |
| Fedora, openSUSE | `.rpm` | `sudo dnf install ./fauste-live-<version>.x86_64.rpm` |
| Outros Linux | AppImage | Permita que seja executado como programa e abra-o. Precisa de FUSE |
| Windows 10 e 11 | `.msi` | Abra-o |
| macOS 11 ou posterior | `.dmg` | Arraste a aplicação para *Aplicações* |
| Android 10 ou posterior | `.apk`, quando a versão o tem | Abra-o no telemóvel e permita a instalação. Veja [Num telemóvel ou tablet](phone.md) |

Para um espetáculo, no Linux prefira o `.deb` ou o `.rpm` ao AppImage: há menos peças que
podem falhar.

Os instaladores ainda não estão assinados, por isso o sistema avisa da primeira vez:

- **Windows:** escolha *Mais informações* e depois *Executar mesmo assim*.
- **macOS:** abra *Definições do Sistema*, *Privacidade e segurança*, e escolha *Abrir mesmo
  assim*.

O programa nunca se atualiza sozinho. Não instale uma versão nova no dia de um espetáculo.

## Um primeiro espetáculo {#a-first-show}

1. Abra o Fauste Live. Há um espetáculo vazio, em modo **Ensaio**.
2. Prima **Adicionar**, **Ficheiros de áudio…** e escolha alguns. Também os pode largar sobre a lista.
   Cada um é um cue.
3. O primeiro cue está **em espera de GO**, a verde. Prima **GO**, ou a barra de espaço: soa, e
   o seguinte fica em espera.
4. **Fade e parar tudo**, ou Escape, faz um fade de tudo e para. Escape duas vezes para de imediato.
   Cada cue que soa tem a sua própria paragem, com o símbolo do que fará: primeiro faz um fade
   e, durante o fade, um quadrado que o corta. Uma banda sobre o botão mostra quanto falta do
   fade.
5. No menu com o nome do espetáculo, **Guardar como…** dá-lhe um lugar. A partir daí é
   guardado sozinho depois de cada alteração.

A seguir: [Os cues e o GO](cues.md).
