# Os cues e o GO

## O GO e o próximo cue {#go-and-standby}

O GO dispara o cue que está **em espera de GO** e põe lá o seguinte. As setas para cima e para
baixo escolhem outro, e **Pôr como próximo**, nos seus detalhes, faz o mesmo. Mudar o próximo
cue nunca altera o que soa.

O GO é feito para não dar surpresas:

- Uma segunda pressão sem querer, a menos de 0,3 segundos, é ignorada.
- Se o cue não pode soar, o GO não faz nada e o cue fica lá, por mais vezes que prima. Um aviso
  diz porquê. Para continuar, avance com a seta para baixo.
- Se o cue ainda está a carregar, soa assim que estiver pronto.

## O que diz uma linha {#what-a-row-says}

Ao lado do nome de cada cue estão as suas notas, até onde couberem, ou só o sinal de uma folha
se não houver espaço. Depois vêm os sinais do que faz: a sua espera, os seus
[loops](sound.md#loops) com as suas passagens (∞ até sair dele) e o que vem depois.

## Os tipos de cue {#the-kinds-of-cue}

Prima **Adicionar**:

| Cue | O que faz |
|---|---|
| **Ficheiros de áudio…** | Reproduz um ficheiro. Podem soar vários ao mesmo tempo |
| **Imagens e vídeos…**, **Texto no ecrã**, **Ecrã a preto** | O que o [projetor](projection.md) mostra |
| **Fade** | Leva outro cue até um nível, ou [de uma saída para outra](outputs.md#moving-a-sound), num tempo. Pode pará-lo no fim |
| **Paragem** | Para um cue, ou tudo |
| **Saída do loop** | Deixa um cue sair do seu [loop](sound.md#loops) no fim da passagem |
| **Espera** | Dura um tempo e não faz nada |
| **Grupo** | Dispara vários cues, ao mesmo tempo ou um a seguir ao outro |
| **Mensagem para outro equipamento** | Diz às [luzes ou a outro programa](messages.md) o que fazer |
| **Ir para** | Leva o próximo cue para outro ponto da lista |

Selecione um cue para ver os seus detalhes: número, nome, notas, cor, nível, e quanto dele vai
para cada [saída](outputs.md). As notas do próximo cue veem-se ao lado do GO: escreva lá quando
o premir.

## Cues que disparam cues {#cues-that-fire-cues}

Em **Antes e depois**, cada cue tem:

- **Espera antes:** o tempo desde o GO até começar.
- **Depois:** nada; **Continuar**, que dispara o cue seguinte a contar do início deste;
  **Seguir**, a contar do seu fim; ou, num cue de áudio, **No GO**, que
  [o repete até ao GO](#music-that-waits).

Um sinal une as linhas de uma cadeia. O GO prepara o primeiro cue que ninguém mais vai disparar.
O que está para vir vê-se em baixo, em **À ESPERA**, com o tempo que falta e um botão para o
cancelar. Se parar um cue, o que vinha a seguir não é disparado.

Um cue de uma cadeia que não pode soar fica de fora, com um aviso, e a cadeia continua.

Um **grupo** dispara os seus cues ao mesmo tempo, cada um com a sua espera. O GO não volta a
dispará-los ao descer a lista.

Marque **Um a seguir ao outro** nos detalhes do grupo e cada cue entra quando o anterior acaba: a
música de antes de abrir as portas. Pode ter um **fade cruzado** entre dois sons, e repetir-se um
número de vezes ou até o parar. A seta ao lado de cada cue muda a ordem. No que soa, o grupo tem a
sua própria linha, com um botão para passar ao cue seguinte e outro para o parar.

## Música que espera {#music-that-waits}

Com **No GO** em **Depois**, o cue dá voltas ao seu último [loop](sound.md#loops), ou a toda a
sua parte se não tiver, até premir GO. Então:

1. A passagem em curso acaba, com o que vem depois do loop. Se houver mais loops, cada um
   ouve-se uma vez.
2. O próximo cue entra, na amostra seguinte se for um som sem espera.

Entretanto, o GO diz que fará entrar já o próximo cue, e este mostra quanto falta. Se a cena não puder
esperar, prima GO outra vez: o próximo entra de imediato e a música sai em fade. Em ambos os casos é
disparado uma só vez. Mudar o próximo cue cancela a sua entrada, mas não o fim do loop.

## Uma música em vez de outra {#one-music-in-place-of-another}

**Parar os outros quando começa**, nos detalhes de um cue de áudio, faz sair em fade o resto da lista
quando ele entra. O painel não é afetado, a não ser que o marque.

## Pausar {#pausing}

**Pausar tudo**, ou a tecla P, deixa tudo onde está, também o que espera para começar. O mesmo botão
retoma. Cada cue que soa tem a sua própria pausa na sua linha. Enquanto houver algo em pausa, um aviso
di-lo, e o GO continua a disparar o próximo cue. Nada é retomado sozinho.

## Hoje não {#not-tonight}

Prima **Desativar** nos detalhes de um cue e ele fica no seu lugar, esbatido, mas o GO passa por cima.
Se estava numa cadeia, os tempos dos outros não mudam. **Verificar** indica os cues desativados, para
que nenhum fique esquecido.

## Saltos {#jumps}

Quando o próximo cue ia ser um de **Ir para**, passa a ser o seu destino. Não precisa de GO. É assim que
uma parte da lista recomeça. A seta para baixo passa por cima dele sem o seguir, para continuar o
espetáculo.

## A uma hora do dia {#at-a-time-of-the-day}

O relógio do computador pode disparar um cue: marque **Lançá-lo a uma hora do dia** nos seus detalhes.
Acontece uma vez por dia e só em **Espetáculo**.

- O que vem a seguir vê-se sempre em baixo, com o tempo que falta e um botão para o cancelar nesse dia.
- Se for o próximo cue, avança-se para o seguinte. Um GO nos dois segundos depois é ignorado, porque
  estava prestes a premi-lo.
- Um que o GO já disparou nesse dia não volta a ser disparado.
- **Nunca é disparado tarde.** Se o seu ficheiro não estava pronto, tudo estava em pausa ou o computador
  dormia, um aviso di-lo, e a decisão é sua.
- Se abrir um espetáculo que já está em Espetáculo, um aviso pergunta antes de ativar as horas.

## Cenas {#scenes}

Uma **cena** é um título que contém os cues que estão por baixo, e outras cenas: ato 1, cena
1.2. O triângulo recolhe-a. O GO não vê as cenas: vai de cue em cue.

Um cue novo recebe o número seguinte da sua cena. Os números que já existem nunca mudam
sozinhos, porque podem estar no seu guião. **Renumerar** muda-os quando o pede.

## Menos passos {#fewer-steps}

- **Vários cues ao mesmo tempo:** Ctrl+clique (⌘ no macOS) junta um cue à seleção, Shift+clique
  junta todos os que há até ele e Ctrl+A seleciona todos os que se veem. Depois pode movê-los,
  duplicá-los, desativá-los, dar-lhes cor ou eliminá-los juntos, aparar e igualar os seus sons
  ou colar definições em todos. Cada ação anula-se num só passo. Se um deles estiver a tocar,
  nenhum é eliminado. Ao copiar um som com o seu fade, o novo fade atua sobre o novo som.
  **Selecionar vários**, no menu de uma linha, faz o mesmo sem o teclado.
- **Duplicar**, ou Ctrl+D, põe uma cópia depois do cue selecionado. A cópia não tem hora do dia.
- **Copiar as suas definições** guarda as de um cue. Nos detalhes de outro cue, ou de uma cena para todos
  os seus, escolha quais colar, como o nível ou os fades.
- **Procurar**, ou Ctrl+F, procura nos números, nomes, notas e ficheiros, da lista e do painel. Nunca muda
  o próximo cue.

## Anular {#undo}

Ctrl+Z (⌘Z no macOS) anula, e Ctrl+Shift+Z refaz. Só afetam a edição: nunca o GO, uma paragem
ou o que soa. Um cue que está a soar não pode ser eliminado.
