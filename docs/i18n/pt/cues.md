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

## Os tipos de cue {#the-kinds-of-cue}

Prima **Adicionar**:

| Cue | O que faz |
|---|---|
| **Ficheiros de áudio…** | Reproduz um ficheiro. Podem soar vários ao mesmo tempo |
| **Fade** | Sobe ou baixa outro cue até um nível, num tempo. Pode pará-lo no fim |
| **Paragem** | Para um cue, ou tudo |
| **Saída do loop** | Deixa um cue sair do seu [loop](sound.md#loops) no fim da passagem |
| **Espera** | Dura um tempo e não faz nada |
| **Grupo** | Dispara vários cues ao mesmo tempo |

Selecione um cue para ver os seus detalhes: número, nome, notas, cor, nível, e quanto dele vai
para cada [saída](outputs.md). As notas do próximo cue veem-se ao lado do GO: escreva lá quando
o premir.

## Cues que disparam cues {#cues-that-fire-cues}

Em **Antes e depois**, cada cue tem:

- **Espera antes:** o tempo desde o GO até começar.
- **Depois:** nada; **Continuar**, que dispara o cue seguinte a contar do início deste; ou
  **Seguir**, a contar do seu fim.

Um sinal une as linhas de uma cadeia. O GO prepara o primeiro cue que ninguém mais vai disparar.
O que está para vir vê-se em baixo, em **À ESPERA**, com o tempo que falta e um botão para o
cancelar. Se parar um cue, o que vinha a seguir não é disparado.

Um cue de uma cadeia que não pode soar fica de fora, com um aviso, e a cadeia continua.

Um **grupo** dispara os seus cues ao mesmo tempo, cada um com a sua espera. O GO não volta a
dispará-los ao descer a lista.

## Cenas {#scenes}

Uma **cena** é um título que contém os cues que estão por baixo, e outras cenas: ato 1, cena
1.2. O triângulo recolhe-a. O GO não vê as cenas: vai de cue em cue.

Um cue novo recebe o número seguinte da sua cena. Os números que já existem nunca mudam
sozinhos, porque podem estar no seu guião. **Renumerar** muda-os quando o pede.

## Anular {#undo}

Ctrl+Z (⌘Z no macOS) anula, e Ctrl+Shift+Z refaz. Só afetam a edição: nunca o GO, uma paragem
ou o que soa. Um cue que está a soar não pode ser eliminado.
