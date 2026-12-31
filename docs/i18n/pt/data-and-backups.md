# Dados e cópias de segurança

## O espetáculo {#the-show}

O espetáculo é um só ficheiro `.fshow` (`.fauste-live` até à versão 0.2.0: esses continuam a abrir
e são guardados onde estão). No Windows, e no Linux com o pacote `.deb` ou `.rpm`, um duplo clique
nele abre a aplicação com esse espetáculo. Abre em Ensaio e enquanto nada soa, por isso nunca para
um espetáculo. Não contém o áudio: sabe onde está cada ficheiro. Os ficheiros da pasta do
espetáculo, ou de dentro dela, voltam a ser encontrados quando se move toda a pasta. [Guardar com
os seus ficheiros…](show.md#to-another-computer) reúne-os todos.

É guardado sozinho um segundo depois de cada alteração. As dez versões anteriores estão ao seu
lado, de `.bak1` (a mais recente) a `.bak10`. Se o ficheiro estiver danificado, abre-se a mais
recente que esteja boa e um aviso di-lo.

Um espetáculo novo fica na pasta da aplicação até **Guardar como…** lhe dar um lugar.

## As pastas da aplicação {#the-folders-of-the-application}

| Sistema | Dados, relatórios e registos | Definições |
|---|---|---|
| Linux | `~/.local/share/faustelive` | `~/.config/faustelive` |
| Windows | `%LOCALAPPDATA%\Fauste\Fauste Live` | `%APPDATA%\Fauste\Fauste Live` |
| macOS | `~/Library/Application Support/org.Fauste.Fauste-Live` | a mesma |

Com a variável de ambiente `FAUSTE_LIVE_HOME`, está tudo na pasta que ela indica.

A pasta `analysis`, com as formas de onda, pode ser eliminada a qualquer momento: são feitas de
novo. Nunca ocupa mais de 512 MB quando a aplicação inicia.

## Imagens e vídeos {#pictures-and-videos}

Veja [o que se pode projetar](projection.md#adding-them). **Guardar com os seus ficheiros…** também os
copia.

## Ficheiros de áudio {#audio-files}

WAV, AIFF, FLAC, MP3, AAC, Ogg Vorbis, Opus, WavPack, Monkey's Audio, DSD e outros. Um ficheiro
com mais de dois canais é reduzido a estéreo, ou
[escolhe os seus canais](sound.md#files-with-more-than-two-channels).

Para um espetáculo, WAV ou FLAC à frequência da sua placa de som (normalmente 48 000 Hz) é o que
dá menos trabalho ao computador.

Se alterar um ficheiro com outro programa, a aplicação usa o novo alguns segundos depois de ele
deixar de mudar. Em modo Espetáculo, os cues que estão prontos mantêm o que tinham até voltar a
Ensaio, para que nada retenha um GO.
