# Os cues e GO

## GO e o cue preparado {#go-and-standby}

GO dispara o cue **preparado** e prepara o seguinte. As frechas arriba e abaixo escollen
outro, e **Preparar**, nos seus detalles, fai o mesmo. Cambiar o cue preparado nunca
cambia o que soa.
A lista ségueo, así que sempre ves o que vén despois.

GO está feito para non dar sorpresas:

- Unha segunda pulsación sen querer, a menos de 0,3 segundos, ignórase.
- Se o cue non pode soar, GO non fai nada e o cue queda aí, premas as veces que premas. Un
  aviso di por que. Para seguir, prepara o seguinte coa frecha abaixo.
- Se o cue aínda está cargando, soa en canto está listo.

## O que di unha fila {#what-a-row-says}

A carón do nome de cada cue están as súas notas, ata onde caben, ou só o signo dunha folla se
non hai sitio. Despois van os signos do que fai: a súa espera, os seus [bucles](sound.md#loops)
coas súas pasadas (∞ ata que saias del) e o que vén despois.

![A lista: o cue vermello soa, e o verde está preparado](../../images/guide/list.png)

## Os tipos de cue {#the-kinds-of-cue}

Preme **Engadir**:

| Cue | Que fai |
|---|---|
| **Ficheiros de audio…** | Reproduce un ficheiro. Poden soar varios á vez |
| **Imaxes e vídeos…**, **Texto na pantalla**, **Pantalla en negro** | O que mostra o [proxector](projection.md) |
| **Fundido** | Leva outro cue ata un nivel, ou [dunha saída a outra](outputs.md#moving-a-sound), nun tempo. Pode paralo ao final |
| **Parada** | Para un cue, ou todo |
| **Saída do bucle** | Deixa que un cue saia do seu [bucle](sound.md#loops) ao final da pasada |
| **Espera** | Dura un tempo e non fai nada |
| **Grupo** | Dispara varios cues, á vez ou un detrás doutro |
| **Mensaxe a outro equipo** | Dilles ás [luces ou a outro programa](messages.md) que facer |
| **Ir a** | Leva o cue preparado a outro punto da lista |

Un fundido, unha parada ou unha saída de bucle novos actúan sobre o cue que tes seleccionado, e
van xusto detrás del, ou do seu grupo. **Actúa sobre**, nos seus detalles, cámbiao; tamén se pode
escoller un grupo, e entón chega a todos os seus cues. Sen ningún cue seleccionado, unha parada
cala todo. Na fila, se premes o nome da dereita vas a ese cue.

O menú dun cue, co botón dereito, engade estes cues xusto debaixo del.

![O menú dun cue](../../images/guide/cue-menu.png)

Unha **espera** atrasa o cue que ten detrás: GO, cinco segundos, e entra o seguinte. Para atrasar
un só cue é máis sinxela a súa propia **Espera antes**.

Selecciona un cue para ver os seus detalles: número, nome, notas, cor, nivel, e canto del vai
a cada [saída](outputs.md). As notas do cue preparado vense ao lado de GO: escribe aí cando
premelo.

![Os detalles dun cue](../../images/guide/details.png)

**Configurar…** abre a xanela dun cue de audio: a súa [forma de onda](sound.md), o seu nivel e as
súas saídas, a súa imaxe se é un vídeo, e que fai cos demais. Móvea ou faina máis grande: nunca
tapa GO nin o que soa, e as teclas seguen funcionando. Selecciona outro cue e a xanela mostra ese.

## Cues que disparan cues {#cues-that-fire-cues}

En **Antes e despois**, cada cue ten:

- **Espera antes:** o tempo desde GO ata que empeza.
- **Despois:** nada; **Continuar**, que dispara o cue seguinte contando desde o inicio
  deste; **Seguir**, contando desde o seu final; ou, nun cue de audio, **Co GO**, que
  [o repite ata o GO](#music-that-waits).

A lista ten unha columna para cada tempo: **Antes**, **Duración** e **Despois**. O que está
correndo vaise enchendo, co tempo que pasou dentro. A frecha de **Despois** di se o cue seguinte
entra contando desde o inicio deste (↓) ou desde o seu final (⤓).

GO prepara o primeiro cue que ninguén máis vai disparar. O que está por vir vese co que soa, co
tempo que falta e un botón para cancelalo. Se paras un cue, o que o seguía non se dispara.

![O que soa: unha imaxe na pantalla, a música e o cue que empezará só](../../images/guide/sounding.png)

Un cue dunha cadea que non pode soar queda fóra, cun aviso, e a cadea segue.

## Grupos {#groups}

Un **grupo** dispara varios cues cun só GO. Os seus cues son as filas que ten debaixo, unidas por
unha liña á esquerda, e GO non os volve disparar ao baixar pola lista.

Para facer un, [selecciona varios cues](#scenes) e preme **Agrupar**. Despois:

- Arrastra un cue entre os do grupo e está dentro; arrástrao fóra e xa non o está. **Sacar do
  grupo** fai o mesmo.
- Co grupo seleccionado, o que engades vai dentro.
- A frecha da súa fila prégao, para ver unha lista longa dunha ollada. Pregado, di cantos cues
  contén e se algún soa.
- **Desagrupar** deixa os cues na lista. **Eliminar o grupo cos seus cues** non.

Nos seus detalles, escolle como os dispara GO. A fila do grupo leva o signo de cada maneira:

- **Todos á vez:** cada un coa súa espera. Para un trono coa súa chuvia.
- **Un detrás doutro:** cada cue entra cando remata o anterior. Para a música de antes de abrir as
  portas. Pode ter un **fundido encadeado** entre dous sons, e repetirse un número de veces ou ata
  que o pares. No que soa, o grupo ten a súa propia fila, cun botón para pasar ao seu cue seguinte
  e outro para paralo.

![Os detalles dun grupo](../../images/guide/group.png)

Nun espectáculo feito coa versión 0.2.0 ou anterior, os cues dun grupo poden estar noutra parte da
lista. Os detalles do grupo dino, e **Traer os seus cues dentro** ponos debaixo del.

**Engadir un cue ao grupo**, nos seus detalles, tamén admite os botóns do panel, que quedan alí.

## Música que agarda {#music-that-waits}

Con **Co GO** en **Despois**, o cue dá voltas ao seu último [bucle](sound.md#loops), ou a toda
a súa parte se non ten, ata que premes GO. Entón:

1. Remata a pasada en curso, co que vai despois do bucle. Se quedan máis bucles, cada un óese
   unha vez.
2. Entra o cue preparado, na mostra seguinte se é un son sen espera.

Mentres, GO di que fará entrar xa o cue seguinte, e o cue preparado mostra canto falta. Se a escena
non pode agardar, preme GO outra vez: o seguinte entra no instante e a música fúndese. Nos dous
casos dispárase unha soa vez. Cambiar o cue preparado cancela a súa entrada, pero non o final do
bucle.

## Unha música en lugar doutra {#one-music-in-place-of-another}

**Parar os demais cando empeza**, na xanela dun cue de audio, funde o resto da lista cando entra.
O panel non se toca, salvo que o marques.

## Pausar {#pausing}

**Pausar todo**, ou a tecla P, deixa todo onde está, tamén o que agarda para empezar. O mesmo botón
retómao. Cada cue que soa ten a súa pausa na fila. Mentres haxa algo en pausa, un aviso dio, e GO
segue disparando o cue seguinte. Nada se retoma só.

Se a escena dura máis que a música, preme **unha vez máis** (as frechas cun 1) no que soa: ao
chegar ao final volve empezar, sen oco, e o botón desmárcase só. Prémeo outra vez antes do final
se xa non fai falta.

## Hoxe non {#not-tonight}

Preme **Desactivar** nos detalles dun cue e queda no seu sitio, atenuado, pero GO pasa de largo. Se
estaba nunha cadea, os tempos dos outros non cambian. **Comprobar** nomea os cues desactivados, para
que non se esqueza ningún.

## Saltos {#jumps}

Cando o cue preparado ía ser un de **Ir a**, pasa a selo o seu destino. Non precisa GO. Así volve
empezar unha parte da lista. A frecha abaixo pasa por riba sen seguilo, para continuar co
espectáculo.

## A unha hora do día {#at-a-time-of-the-day}

O reloxo do ordenador pode disparar un cue: marca **Disparalo a unha hora do día** nos seus detalles.
Ocorre unha vez ao día e só en **Función**.

- O próximo vese sempre co que soa, co tempo que falta e un botón para cancelalo ese día.
- Se é o cue preparado, prepárase o seguinte. Un GO nos dous segundos posteriores ignórase, porque
  estabas a piques de premelo.
- Un que GO xa disparou ese día non se volve disparar.
- **Nunca se dispara tarde.** Se o seu ficheiro non estaba listo, todo estaba en pausa ou o ordenador
  durmía, un aviso dio e decides ti.
- Se abres un espectáculo que xa está en Función, un aviso pregunta antes de activar as horas.

## Escenas {#scenes}

Unha **escena** é un título que contén os cues que ten debaixo, e outras escenas: acto 1,
escena 1.2. O triángulo prégaa. GO non ve as escenas: vai de cue en cue.

Un cue novo colle o número seguinte da súa escena. Os números que xa existen nunca cambian
sós, porque poden estar no teu guión. **Renumerar** cámbiaos cando o pides.

## Menos pasos {#fewer-steps}

- **Varios cues á vez:** Ctrl+clic (⌘ en macOS) engade un cue á selección, Maiús+clic engade
  todos os que hai ata el e Ctrl+A selecciona todos os que se ven. Despois podes movelos,
  duplicalos, desactivalos, darlles cor ou eliminalos xuntos, recortar e igualar os seus sons
  ou pegar axustes en todos. Cada acción desfaise nun só paso. Se un deles soa, non se elimina
  ningún. Ao copiar un son co seu fundido, o fundido novo actúa sobre o son novo. **Seleccionar
  varios**, no menú dunha fila, faino sen o teclado.
- **Duplicar**, ou Ctrl+D, pon unha copia despois do cue seleccionado. A copia non ten hora do día.
- **Copiar os seus axustes** garda os dun cue. Nos detalles doutro cue, ou dunha escena para todos os
  seus, escolle cales pegar, como o nivel ou os fundidos.
- **Buscar**, ou Ctrl+F, mira nos números, nomes, notas e ficheiros, da lista e do panel. Nunca move o
  cue preparado.

## Desfacer {#undo}

Ctrl+Z (⌘Z en macOS) desfai, e Ctrl+Maiús+Z vólveo facer. Só afectan á edición: nunca a GO, a
unha parada ou ao que soa. Un cue que soa non se pode eliminar.
