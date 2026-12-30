# Fauste Live, português (Portugal). Translated from en-US with AI.

show-unnamed = Espetáculo sem nome
scene-unnamed = Nova cena

## The bar
menu-show = Espetáculo: { $name }
menu-new = Novo espetáculo
menu-open = Abrir…
menu-save-as = Guardar como…
menu-undo = Anular
menu-redo = Refazer
menu-renumber = Renumerar todo o espetáculo
menu-find = Procurar…
find-hint = Número, nome, notas ou ficheiro
find-count = { $n } encontrados
find-next = Resultado seguinte
find-previous = Resultado anterior
find-close = Fechar a procura
menu-fold = Recolher todas as cenas e grupos
menu-unfold = Expandir todas as cenas e grupos
menu-about = Acerca do Fauste Live
menu-close = Fechar
bar-menu = Menu
row-edit = Editar
row-leave = Sair da seleção
bar-add = Adicionar
bar-outputs = Saídas
bar-mixer = Misturador
bar-panel = Painel
bar-settings = Definições
saved-at = Guardado { $time }
saved-failed = Não guardado
page-back = Voltar à lista
mode-rehearsal = Ensaio
mode-show = Espetáculo
mode-rehearsal-name = Modo ensaio
mode-show-name = Modo espetáculo
mode-rehearsal-hint = Qualquer cue pode ser reproduzido a partir da sua linha, e movido com um clique no seu progresso
mode-show-hint = Só o GO e o painel iniciam um som

## The controls
standby = EM ESPERA DE GO
standby-enters = ENTRA EM { $time }
standby-broken = EM ESPERA DE GO, NÃO PODE SOAR
standby-empty = Adicione o primeiro ficheiro de áudio
standby-end = Fim da lista
go-too-soon = Ignorado: cedo demais
go-loading = A carregar…
go-ends-pass = No fim desta volta
go-enters-now = Entrar já
fade-stop = Fade e parar tudo
panic = PARAR JÁ
panic-key = { $key } duas vezes
pause-all = Pausar tudo
resume-all = Retomar
key-space = Espaço
key-escape = Escape

## The list
column-number = N.º
column-cue = CUE
column-kind = TIPO
column-before = ANTES
column-time = DURAÇÃO
column-after = DEPOIS
column-target = SAÍDA
list-empty-touch = Adicione ficheiros de áudio com o botão +
list-empty = Adicione ficheiros de áudio com o botão, ou largue-os aqui
kind-audio = áudio
kind-fade = fade
kind-stop = paragem
kind-leave = saída do loop
kind-wait = espera
kind-group = grupo
kind-go-to = ir para
kind-video = vídeo
kind-picture = imagem
kind-black = preto
kind-text = texto
kind-message = mensagem
kind-scene = cena
time-cut = corte
target-all = tudo
target-missing = cue em falta
target-no-output = sem saída
row-standby = o próximo
row-sounding = a soar
row-shown = no ecrã
row-paused = em pausa
row-folded = recolhido
row-broken = não pode soar
row-off = desativado
row-clears = para os outros
row-until-left = até se sair dele
row-loops = { $n ->
    [one] um loop
   *[other] { $n } loops
}
row-at-go = repete-se até GO
row-at = às { $time }
row-waits = espera { $time }
row-play = Reproduzir { $cue }
row-stop = Parar { $cue } a partir dos detalhes
row-loading = A carregar { $cue }, não o reproduza
row-in-group = no grupo { $group }
scene-cues = { $n ->
    [one] { $n } cue
   *[other] { $n } cues
}

## Adding
add-audio = Ficheiros de áudio…
add-seen = Imagens e vídeos…
add-fade = Fade
add-stop = Paragem
add-leave = Saída do loop
add-wait = Espera
add-fade-below = Adicionar abaixo um fade dele
add-stop-below = Adicionar abaixo uma paragem dele
add-leave-below = Adicionar abaixo a saída do seu loop
add-wait-below = Adicionar abaixo uma espera
add-group = Grupo
add-go-to = Ir para
add-black = Ecrã a preto
add-text = Texto no ecrã
add-message = Mensagem para outro equipamento
wait-named = Espera
group-named = Grupo
go-to-named = Ir para { $cue }
leave-named = { $cue }: sair do loop
add-scene = Cena
add-scene-inside = Cena dentro desta
fade-named = Fade de saída de { $cue }
stop-named = Silêncio
black-named = Preto
text-named = Texto
message-named = Mensagem

## The details
editor-cue = Cue
editor-scene = Cena
editor-close = Fechar os detalhes
field-number = Número
field-name = Nome
field-notes = Notas
field-colour = Cor
field-off = Desativado
field-off-more = Mantém o seu lugar e nada o dispara. Numa cadeia, os seus tempos continuam a contar.
field-file = Ficheiro
field-picture = Projetar a sua imagem
field-fit = No ecrã
fit-whole = Inteira, com preto à volta
fit-fill = Cobre o ecrã e perde as margens
field-text = O que diz
text-size = Altura das letras, em % do ecrã
text-place = Em que parte do ecrã
place-top = Em cima
place-middle = No centro
place-bottom = Em baixo
text-note = Sobre preto, em vez do que estava no ecrã. Se não couber, fica mais pequeno.
field-seen-fade = Fade da imagem
field-message = O que é enviado
message-osc = OSC
message-note-on = MIDI: início de nota
message-note-off = MIDI: fim de nota
message-controller = MIDI: mudança de controlo
message-program = MIDI: mudança de programa
message-bytes = MIDI: em hexadecimal
field-address = Endereço OSC
field-arguments = Argumentos
field-arguments-more = Separados por espaços: 1 é um inteiro, 0.5 um decimal e "Cena 1" um texto.
field-bytes = A mensagem inteira, como F0 7F 01 02 01 01 31 F7
field-channel = Canal
field-note = Nota
field-velocity = Velocidade
field-controller = Controlador
field-value = Valor
field-program = Programa
field-destination = Destino
destination-none = Nenhum
destinations-open = Destinos…
message-now = Enviar agora
message-now-more = Para experimentar. A lista fica onde está
fault-malformed = a mensagem não está bem escrita
fault-unknown = este computador não tem nenhum destino com esse nome para ela
fault-unreachable = a sua saída MIDI não está ligada, ou o seu endereço não é válido
fault-itself = vai para esta mesma aplicação, que se controlaria a si própria
field-at-end = No fim fica
end-black = Preto
end-stay = A sua última imagem
field-level = Nível
field-sends = Saídas
send-level = Nível para { $output }
send-balance = Balanço para { $output }
field-channels = Escolher os canais do ficheiro
channels-ignored = Alguns destes canais não estão no ficheiro. Se não restar nenhum, é reproduzido inteiro, em estéreo.
field-duck = Baixar os outros enquanto soa
duck-level = Quanto
duck-down = Tempo para baixar
duck-up = Tempo para voltar
field-clears = Parar os outros quando começa
clears-panel = Também os do painel
field-target = Atua sobre
field-to-level = Baixar ou subir até
fade-level = Alterar o nível do cue
fade-sends = Saídas que mudam
fade-nothing = Não muda nada: escolha o nível do cue ou uma saída.
field-duration = Duração
field-curve = Curva
field-stop-target = Pará-lo no fim
field-fade = Tempo do fade (0 corta)
file-change = Mudar o ficheiro…
part-open = Configurar…
leave-note = A passagem que está a soar termina, e o cue continua com o que vem depois do loop.
leave-no-loop = Esse cue não tem nenhum loop de onde sair.
field-go-to = Vai para
go-to-note = O próximo cue passa a ser esse, sem gastar um GO, e nada soa. Para ir mais além, mova o próximo com as setas.
field-chain = Antes e depois
field-wait = Espera antes
field-then = Depois
field-after = Tempo até ao seguinte
then-nothing = Nada: espera pelo GO
then-continue = Continuar: o seguinte, a contar do seu início
then-follow = Seguir: o seguinte, a contar do seu fim
then-at-go = No GO: repete-se até GO, e então entra o seguinte
then-next = Depois lança { $cue }.
then-none = Não há nenhum cue depois para lançar.
then-in-group = O que é lançado depois é decidido pelo seu grupo.
at-go-note = Repete-se o seu último loop, ou todo ele se não tiver. O GO deixa acabar a volta e o que soar depois, com uma volta de cada loop que falte. Um segundo GO faz entrar o seguinte de imediato.
field-at = Lançá-lo a uma hora do dia
at-hours = Horas
at-minutes = Minutos
at-seconds = Segundos
at-note = Uma vez por dia, pelo relógio deste computador e só em Espetáculo. A faixa de baixo mostra o próximo, e aí pode ser cancelado.
field-group = Cues do grupo
group-how = Como o GO os dispara
group-at-once = Todos ao mesmo tempo
group-empty = Está vazio. Adicione aqui um cue, ou arraste-o na lista para entre os do grupo.
group-make = Agrupar
group-undo = Desagrupar
group-remove-all = Eliminar o grupo com os seus cues
group-out = Retirar do grupo
group-bring = Trazer os seus cues para dentro
group-fold = Recolher o grupo
group-unfold = Expandir o grupo
group-elsewhere = Alguns dos seus cues estão noutra parte da lista: GO lança-os com o grupo, e outra vez nas suas linhas.
group-add = Adicionar um cue ao grupo
group-remove = Retirar { $cue } do grupo
group-note = O GO dispara todos ao mesmo tempo, cada um com a sua espera. O GO não volta a dispará-los ao descer a lista.
group-in-order = Um a seguir ao outro
group-crossfade = Fade cruzado
group-forever = Repetir até ser parado
group-times = Vezes
group-earlier = Subir { $cue } no grupo
group-note-order = O GO lança o primeiro, e cada um dos outros entra quando o anterior acaba. O fade cruzado é só entre dois cues de áudio, o segundo sem espera.
file-broken = Não pode soar:
curve-linear = Linear
curve-equal-power = Potência constante
colour-none = Sem cor
colour-red = Vermelho
colour-orange = Laranja
colour-yellow = Amarelo
colour-green = Verde
colour-teal = Turquesa
colour-blue = Azul
colour-violet = Violeta
colour-pink = Rosa
colour-grey = Cinzento
cue-to-standby = Pôr como próximo
cue-remove = Eliminar
cue-duplicate = Duplicar
cue-turn-off = Desativar
cue-turn-on = Ativar
cue-mark = Selecionar vários
field-settings = Definições para outros cues
settings-copy = Copiar as suas definições
settings-none = Copie as definições de um cue e aqui poderá colá-las em todos estes.
settings-of = Colar as de { $cue }:
move-up = Mover para cima
move-down = Mover para baixo
scene-in = Pôr dentro da anterior
scene-out = Tirar para fora
scene-renumber = Renumerar o que contém
scene-remove = Eliminar só o título
scene-remove-all = Eliminar com todos os seus cues

## The part of a file
part-title = { $cue }
window-close = Fechar a janela
tab-part = Excerto, fades e ciclos
tab-outputs = Nível e saídas
tab-picture = Imagem
tab-others = O que faz aos outros
part-wave = Forma de onda
part-reading = A ler a forma de onda…
part-start = Início
part-end = Fim
part-fade-in = Fade de entrada
part-fade-out = Fade de saída
part-to-end = Até ao fim do ficheiro
loops-title = Loops
loops-help = Ouvem-se por ordem e nenhum se sobrepõe a outro. Ao sair de um segue-se até ao seguinte.
loop-add = Adicionar um loop
loop-remove = Remover o loop { $n }
loop-start = Início do loop { $n }
loop-end = Fim do loop { $n }
loop-forever = Até se sair dele
loop-times = Passagens do loop { $n }
points-title = Nível sobre o som
points-help = Faça duplo clique na forma de onda para adicionar um ponto, e arraste-o. O nível só desce a partir do nível do cue. O que mudar ouve-se da próxima vez que for disparado.
point-add = Adicionar um ponto
point-at = Ponto { $n }
point-level = Nível do ponto { $n }
point-remove = Remover o ponto { $n }
part-fit = Ver inteira
part-play = Reproduzir
part-invalid = Alguns destes valores não podem ser reproduzidos e são ignorados: verifique que o início é antes do fim e que cada loop está entre os dois, sem se sobrepor a outro, e não dura menos de 0,05 s.
part-help = Arraste as marcas, ou escreva os tempos. A roda aproxima. O que já soa não muda até ser disparado de novo. No ensaio, um clique leva até lá o cue que soa.

## The panel
panel-title = Painel
panel-stop = Parar o painel
panel-toggle = Mostrar ou ocultar o painel
panel-close = Fechar o painel
panel-add = Adicionar ao painel
panel-empty = Cues que se disparam a qualquer momento, com um botão ou uma tecla. O GO nunca chega a eles. Adicione o primeiro com +.
panel-fire = Disparar { $cue }
panel-edit = Detalhes de { $cue }
panel-details = Detalhes…
panel-earlier = Mover para antes
panel-later = Mover para depois
field-button = Botão
field-key = Tecla
key-none = Nenhuma
key-remove = Retirar a tecla
field-again = Se for premido enquanto soa
again-restart = Recomeça
again-stop = Para, com um fade
again-over = Soa outro por cima

## What sounds
sounding-none = NÃO SOA NADA
sounding-unknown = NÃO SE SABE O QUE SOA LÁ
sounding = A SOAR: { $n }
voice-stop = Parar
screen-black = Preto
screen-black-more = Deixar o ecrã a preto
voice-stop-cue = Parar { $cue }
voice-cut-cue = Cortar { $cue }
group-next = Cue seguinte de { $cue }
voice-pause-cue = Pausar { $cue }
voice-resume-cue = Retomar { $cue }
voice-repeat = Repetir uma vez
voice-repeat-off = Não repetir
voice-repeat-cue = Repetir { $cue } uma vez quando terminar
voice-repeat-off-cue = { $cue } será repetido uma vez: não repetir
voice-leave = Sair do loop
voice-leave-cue = Sair do loop de { $cue }
voice-last = Última passagem
voice-position = Posição de { $cue }
waiting = À ESPERA: { $n }
timer-waits = Começa sozinho em
timer-loading = A carregar, começa quando estiver pronto
timer-cancel = Cancelar
timer-cancel-cue = Cancelar { $cue }
time-cancelled = hoje não ({ $time })
time-restore = Repor
time-cancel-cue = Cancelar por hoje a hora de { $cue }
time-restore-cue = Repor a hora de { $cue }
output-lost = sem som
output-muted = silenciada

## Notices
no-notices = Sem avisos
notices-all = { $n ->
    [one] Ver
   *[other] Ver { $n }
}
notices-more = { $n ->
    [one] mais { $n } aviso
   *[other] mais { $n } avisos
}
notice-close = Fechar o aviso
outputs-on = { $outputs } em «{ $device }»
output-unassigned = { $output } (não atribuída)
link-starting = A iniciar…
link-lost = O motor de som terminou e outro está a iniciar
link-lost-more = O que soava parou. O espetáculo volta a abrir onde estava, e nada soa sozinho.
link-back = O motor de som terminou e outro iniciou
link-failed = O motor de som não inicia
device-lost = «{ $device }» não está presente
device-lost-more = Sem som: { $outputs }. O espetáculo continua e o som volta com o dispositivo.
device-back = «{ $device }» voltou
standby-is-broken = O cue { $cue } não pode soar
standby-is-broken-more = O GO não faz nada enquanto ele for o próximo.
cues-broken = { $n ->
    [one] { $n } cue da lista não pode soar
   *[other] { $n } cues da lista não podem soar
}
cue-loading = O cue { $cue } está a carregar
cue-loading-more = Soa assim que estiver pronto.
paused = Em pausa: { $cues }
paused-more = Nada continua sozinho, e o GO não o retoma.
pause-key-taken = { $key } é de um botão do painel: Pausar tudo não tem tecla
pause-key-taken-more = Escolha outra tecla em Definições.
save-failed = O espetáculo não está a ser guardado em { $path }
save-failed-copy = Há uma cópia em { $copy }
end-of-list = A lista acabou: não há nenhum próximo cue
nothing-sounding = O cue { $cue } não fez nada: o seu alvo não está a soar
left-out = O cue { $cue } não pode ser reproduzido e ficou de fora
at-its-time = O cue { $cue } foi lançado à sua hora
just-fired = Esse GO foi ignorado: o relógio tinha acabado de lançar o cue { $cue }
time-missed = O cue { $cue } não foi lançado à sua hora
time-missed-more = Não estava pronto, tudo estava em pausa ou o relógio passou por cima. O GO ainda o pode lançar.
times-wait = As horas do dia deste espetáculo não estão ativas
times-wait-more = Foi aberto em Espetáculo. Até as ativar, o relógio não lança nada.
times-accept = Ativar as horas
too-many-voices = O cue { $cue } não começou: há demasiados a soar
cue-sounding = O cue { $cue } está a soar e não pode ser alterado assim
last-output = Um espetáculo precisa de pelo menos uma saída
no-realtime = O sistema não dá prioridade ao som
no-realtime-more = Pode ser cortado se o computador estiver muito ocupado.
not-opened = { $path } não foi aberto
not-opened-newer = Foi feito com uma versão mais recente do Fauste Live.
from-backup = O espetáculo estava danificado e foi aberta uma versão anterior
from-backup-more = Verifique as últimas alterações.
repaired = Alguns valores do espetáculo estavam errados e foram corrigidos
still-sounding = Pare o som para abrir outro espetáculo
action-skip = Ir para o seguinte  { $key }
action-find-file = Procurar o ficheiro…
action-retry = Tentar de novo
action-send-elsewhere = Enviar para outra saída
devices-none = Não há outro dispositivo

## Outputs
outputs-title = Espetáculo e saídas
field-show-name = Nome do espetáculo
show-no-place = Guardado na pasta da aplicação. «Guardar como…» dá-lhe um lugar.
outputs-text = Cada saída do espetáculo sai pelos canais que escolher. A escolha fica neste computador: noutro local basta atribuir as saídas do espetáculo.
output-add = Adicionar uma saída
output-named = Saída { $n }
output-remove = Eliminar
output-delay = O dispositivo acrescenta cerca de { $ms } ms a cada GO
output-delay-much = Uma placa de som com cabo, pela sua entrada direta ou exclusiva se existir, responde mais depressa.
field-output-name = Nome da saída
field-layout = Canais
layout-mono = Mono
layout-stereo = Estéreo
field-device = Dispositivo
device-system = Saída do sistema
device-default = Não atribuída: dispositivo do sistema
devices-refresh = Procurar dispositivos de novo
devices-drift = Há saídas em vários dispositivos. Cada um tem o seu relógio: dois sons longos podem afastar-se. O que tem de ficar junto deve usar um só dispositivo.
channel = Canal
channel-left = Esquerdo
channel-right = Direito

## Settings
settings-title = Definições
settings-general = Geral
settings-meters = Medidores e avisos
set-language = Idioma
language-system = O do sistema
settings-keys = Teclas
settings-keys-more = Prima uma tecla da lista para a mudar.
key-go = GO
key-stop = Fade e parar tudo (duas vezes: parar já)
key-next = Avançar o próximo cue
key-previous = Recuar o próximo cue
key-pause = Pausar tudo, ou retomar
key-press = Prima uma tecla…
settings-show = GO e tempos
set-go-interval = Ignorar um segundo GO dentro de
set-stop-fade = Fade das paragens
set-pause-fade = Fade da pausa
set-early-fade = Fade do que se repete quando um segundo GO faz entrar o seguinte
set-clock-guard = Quanto tempo o GO é ignorado depois de o relógio lançar o próximo cue
set-clock-late = Com quanto atraso o relógio pode lançar um cue que não estava pronto
set-undo = Passos que se podem anular
settings-files = Ficheiros
set-preload = Cues mantidos prontos
set-panel = Cues do painel mantidos prontos
set-memory = Memória para eles
set-backups = Versões anteriores do espetáculo a guardar
settings-sound = Som
settings-sound-more = Tem efeito da próxima vez que a aplicação iniciar.
set-rate = Frequência de amostragem
set-buffer = Buffer, em amostras

## About
about-version = Versão { $version }
about-licence = Software livre sob a Licença Pública Geral GNU, versão 3 ou posterior.
about-warranty = É fornecido sem qualquer garantia, e a sua utilização é por sua conta e risco.
about-ai = O programa, a sua documentação e as suas traduções são feitos com ajuda substancial de ferramentas de IA.
about-family = A FAMÍLIA FAUSTE
about-notices = AVISOS LEGAIS
about-libraries = Bibliotecas de outros autores

## Closing
closing-title = Há algo a soar
closing-text = Ao fechar, o som para.
closing-cancel = Cancelar
closing-stop = Parar e fechar

## The check
bar-check = Verificar
check-title = Verificação antes do espetáculo
check-good = Está tudo pronto
check-look = { $n ->
    [one] Nada falharia, e há { $n } coisa para ver
   *[other] Nada falharia, e há { $n } coisas para ver
}
check-fails = { $n ->
    [one] { $n } coisa falharia neste espetáculo
   *[other] { $n } coisas falhariam neste espetáculo
}
check-fails-more = O espetáculo continua sem elas
check-to-look = PARA VER
check-read = Ler todos os ficheiros até ao fim
check-read-help = Encontra danos que o início de um ficheiro não mostra. Pode demorar alguns minutos
check-read-done = { $n ->
    [one] { $n } ficheiro foi lido
   *[other] { $n } ficheiros foram lidos
}
check-reading = A ler: { $done } de { $total }
check-stop = Parar de ler
check-lost = o seu dispositivo não está presente
check-unassigned = não atribuída, vai para o dispositivo predefinido
check-muted = silenciada no misturador deste computador
check-broken = o seu ficheiro falta ou não se pode ler
check-damaged = o seu ficheiro está danificado
check-short = o seu ficheiro está cortado: acaba em { $secs } e devia chegar a { $says }
check-no-target = atua sobre um cue que não existe
check-empty-group = o grupo não tem nada para disparar
check-blocked = algum cue do grupo nunca soaria: um anterior não acaba, ou é um grupo em ordem
check-no-output = não tem nenhuma saída
check-channels = alguns dos seus canais não estão no ficheiro e são ignorados
check-part = alguns momentos da sua parte não cabem no ficheiro e são ignorados
check-outside = o seu ficheiro não está na pasta do espetáculo
check-circle = volta a si mesmo, por isso é ignorado
check-off = está desativado
check-idle = não há nada depois, por isso não atrasa nada
check-no-screen = Há imagens ou vídeos, e nenhum ecrã onde projetá-los
check-no-video = Há vídeos, e o FFmpeg, que os lê, não está neste computador
action-check = Vê-las
locked = O espetáculo está bloqueado. Mude para Ensaio para o editar

## The show with its media
menu-save-portable = Guardar com os seus ficheiros…
menu-sheet = Guardar a lista de cues…
sheet-page = Página para imprimir
sheet-table = Tabela (CSV)
sheet-chain = ANTES E DEPOIS
portable-title = Guardar com os seus ficheiros
portable-progress = Cópia
portable-going = O espetáculo e os seus ficheiros são copiados para uma pasta nova. O espetáculo aberto não muda, e pode continuar a trabalhar
portable-stop = Parar a cópia
portable-done = O espetáculo está em { $folder }
portable-done-more = Essa pasta funciona em qualquer computador. O espetáculo aberto continua a ser o de antes
portable-missing = { $n ->
    [one] { $n } ficheiro não pôde ser copiado:
   *[other] { $n } ficheiros não puderam ser copiados:
}
portable-stopped = A cópia foi parada, e não ficou nada dela
portable-failed = Não foi possível fazer a cópia

## The report of the show
menu-reports = Relatórios dos espetáculos
report-time = Hora
report-what = O quê
report-number = N.º
report-cue = Cue
report-more = Detalhe
report-show-starts = Começa o modo espetáculo
report-show-ends = Termina o modo espetáculo
report-standby = Escolhido o próximo cue
report-next = Avança o próximo cue
report-previous = Recua o próximo cue
report-stop-cue = Paragem de um cue
report-press = Botão do painel
report-leave = Saída do loop
report-repeat = Repetir uma vez
report-repeat-off = Repetição anulada
report-next-in = Para o cue seguinte do grupo
report-pause-cue = Em pausa
report-resume-cue = Retomado
report-starts = Começa
report-fades = Faz fade
report-stops = Para
report-ends = Termina
report-shows = No ecrã
report-sends = Mensagem lançada
report-dark = O ecrã fica a preto
report-not-seen = Não se vê no ecrã
report-not-sent = Mensagem não enviada
report-projection-back = A projeção voltou
report-enters = Entrará no fim da volta
report-enters-now = Entrou antes do fim da volta
report-broken = Não pode soar
report-loading = Ainda a carregar: começa quando estiver pronto
report-at-time = Lançado à sua hora
report-missed = Não lançado à sua hora
report-just-fired = GO ignorado: o relógio tinha acabado de o lançar
report-cancel-time = A sua hora foi cancelada por hoje
report-restore-time = A sua hora foi reposta
report-no-target = Não fez nada: o seu alvo não está a soar
report-too-many = Não começou: há demasiados a soar
report-lost = Dispositivo perdido
report-back = O dispositivo voltou
report-file = O seu ficheiro falhou
refused = O que escolheu não pode ser usado
shows-title = Espetáculos
shows-bring = Trazer um espetáculo…
shows-bring-more = Escolha a pasta que «Guardar com os seus ficheiros» criou noutro computador. É copiada para aqui, inteira.
shows-open = Abrir
shows-open-show = Abrir { $show }
shows-open-now = aberto agora
shows-delete = Eliminar
shows-delete-show = Eliminar { $show }
shows-delete-sure = O espetáculo e os seus ficheiros de áudio são eliminados para sempre.
sound-taken = Outra aplicação ficou com o som do dispositivo
sound-taken-more = O espetáculo continua, mas podem ouvir-se as duas
may-sleep = O computador pode suspender-se sozinho
may-sleep-more = O sistema não deixa a aplicação impedi-lo. Desative a suspensão nas definições do sistema.

listen-stop = Parar
listen-more = Ouvir nos auscultadores
listen-stop-long = Deixar de ouvir nos auscultadores
listen-on = nos seus auscultadores
listen-title = Os seus auscultadores
listen-text = Para ouvir um cue sem que o público o ouça. Escolha um dispositivo, ou canais de um, que nenhuma saída do espetáculo use. Servem para todos os espetáculos deste computador.
listen-no-device = Nenhum
listen-none = Escolha os auscultadores em Saídas para ouvir um cue
listen-shared = O espetáculo usa os canais dos auscultadores: escolha outros em Saídas
listen-lost = Os auscultadores não estão ligados

settings-control = Controlo a partir de fora
control-midi = Ouvir controladores MIDI: pedais, pads, teclados
control-inputs = A ouvir { $names }
control-no-input = Nenhuma entrada MIDI está ligada
control-nothing = Nada
control-press = Prima-o no controlador…
control-move = Mova-o de baixo para cima…
control-forget = Esquecer o controlo de { $name }
control-panel = Painel { $place } { $name }
control-level = Nível de { $place } { $name }
control-mute = Silêncio de { $place } { $name }
trigger-note = Nota { $number }, canal { $channel }
trigger-controller = Controlador { $number }, canal { $channel }
trigger-program = Programa { $number }, canal { $channel }
control-osc = Ouvir OSC de outros programas
control-osc-more = /fauste/go, /fauste/stop, /fauste/panic, /fauste/black, /fauste/next, /fauste/previous, /fauste/panel/1, e /fauste/standby com o número de um cue.
control-port = Porta UDP
control-network = Também de outros dispositivos da rede
control-network-more = Qualquer pessoa nesta rede pode disparar o espetáculo. Use uma que só você controle.
settings-destinations = Mensagens para outros equipamentos
settings-destinations-more = Para onde vão os cues de mensagem deste computador: luzes, uma mesa, outro programa. O espetáculo só guarda os seus nomes.
destination-add-osc = Adicionar um destino OSC
destination-add-midi = Adicionar um destino MIDI
destination-named = Destino { $n }
destination-name = Nome do destino
destination-host = Endereço IP
destination-bad-host = Não é um endereço IP, como 192.168.1.20
destination-port = Saída MIDI
destination-remove = Retirar
destination-remove-named = Retirar o destino { $name }
input-lost = O controlador { $name } está desligado
input-lost-more = Os seus botões não fazem nada. As teclas e o rato continuam a funcionar.
input-back = O controlador { $name } está ligado de novo
osc-refused = Não é possível ouvir OSC:
not-seen = { $cue } não se vê no ecrã
not-sent = { $cue } não é enviado para { $to }
not-sent-late = não pôde sair a tempo, e tarde faria estragos
destination-lost = O destino { $name } está desligado
destination-lost-more = As suas mensagens não são enviadas. O som continua.
destination-back = O destino { $name } está ligado de novo
projection-lost = O ecrã da projeção não está ligado
projection-lost-more = Verifica o cabo. A imagem volta sozinha com ele. O som continua.
projection-fallen = A projeção falha repetidamente
projection-fallen-more = Não volta a ser iniciada. O som continua. Para tentar de novo, muda nas definições onde se projeta.

menu-remote = Controlar outro computador…
settings-remote = Controlo a partir de outro dispositivo
remote-on = Permitir que um telefone ou outro computador controle este espetáculo
remote-on-more = No outro dispositivo, no menu: «Controlar outro computador». Os dois têm de estar na mesma rede.
remote-address = Endereço
remote-others = Também está em { $addresses }
remote-code = Código
remote-renew = Novo código
remote-port = Porta TCP
remote-no-network = Este computador não está em nenhuma rede
remote-nobody = Nenhum dispositivo está ligado
remote-devices = Ligados: { $names }
remote-refused = Outros dispositivos não podem entrar:
remote-title = Controlar outro computador
remote-how = No outro computador, abra Definições e ative «Controlo a partir de outro dispositivo». Escreva aqui o que ele mostra.
remote-connect = Ligar
remote-sounds = Há algo a soar aqui. Pare-o primeiro.
remote-waits = À procura…
remote-bad-address = Isso não é um endereço.
remote-no-answer = Ninguém responde lá. Verifique o endereço, que os dois estão na mesma rede, e a firewall do computador.
remote-bad-code = O código não é esse.
remote-full = Já tem todos os dispositivos que aceita.
remote-version = Tem a versão { $version }. Os dois precisam da mesma.
remote-controls = A controlar { $name }
remote-play-here = Reproduzir aqui
remote-lost = Sem ligação com o outro computador
remote-lost-more = O espetáculo dele continua. O que premir agora não é feito, nem sequer mais tarde.
device-entered = { $name } controla este espetáculo
device-left = { $name } já não controla este espetáculo
too-late = A sua ordem chegou tarde demais e não foi cumprida
too-late-more = A rede está lenta. Olhe para a lista antes de premir de novo.

## Trim silences and match levels
menu-trim = Aparar os silêncios de todos
menu-match = Igualar os níveis de todos
scene-sound = Os seus sons
trim-cue = Aparar silêncios
trim-cue-more = O início e o fim vão para onde o ficheiro soa
trim-done = { $n ->
    [0] Não havia silêncios para aparar
    [one] Um cue foi aparado. Anular repõe-no
   *[other] { $n } cues foram aparados. Anular repõe-nos
}
match-cue = Igualar o nível
match-cue-more = O nível vai para onde soa tão alto como os outros
match-going = A medir o volume: { $done } de { $total }
match-stop = Parar
match-done = { $n ->
    [0] Os níveis já estavam certos
    [one] O nível de um cue mudou. Anular repõe-no
   *[other] Os níveis de { $n } cues mudaram. Anular repõe-nos
}
propose-left = { $n ->
    [one] Um não pôde ser medido
   *[other] { $n } não puderam ser medidos
}
set-loudness = Nível igualado, abaixo do máximo digital (LUFS)
set-peak = Distância dos seus picos ao máximo digital
set-match-new = Igualar o nível dos áudios que são adicionados
set-silence = O que está a esta distância do máximo digital é silêncio
set-margin = Silêncio que se deixa de cada lado
settings-analysis = Aparar e igualar

## The end of a cue, the meters and the tone
voice-ending = prestes a acabar
meter-highest = Pico mais alto de { $output }: { $level } dB. Prima para o limpar
meter-over = { $output } passou do máximo digital: { $level } dB. Prima para o limpar
output-level = Nível neste computador
mixer-text = Estes níveis são deste computador, acima dos de cada cue. Não estão no espetáculo.
mixer-level = Nível de { $output }
mixer-mute = Silenciar
mixer-mute-output = Silenciar { $output }
tone-try = Testar
tone-try-output = Testar { $output } com um tom
tone-stop = Parar o tom
tone-stop-output = Parar o tom de { $output }
tone-more = Soa um tom nesta saída, à esquerda e depois à direita. Só no ensaio
settings-levels = Nível e saídas
settings-projection = Projeção
set-projection = As imagens e os vídeos veem-se em
place-none = Nenhum ecrã
place-window = Uma janela, para ensaiar
place-this = esta janela está aqui
place-gone = não ligado
set-seen-height = Altura máxima de um vídeo, em linhas
projection-no-video = Para ver vídeos, instala o FFmpeg neste computador. As imagens não precisam dele.
settings-fades = Fades
settings-times = Espera antes e o que vem depois
settings-others = O que faz aos outros
settings-colour = Cor
settings-paste = Colar
set-end-warning = Avisar antes de um cue acabar (0: nunca)
set-peak-hold = Um medidor mantém o pico durante
set-tone-level = Tom que testa uma saída, abaixo do máximo digital
set-tone-length = Quanto tempo soa de cada lado

## The pages of the panel
page-named = Página { $n }
page-new = Nova página
page-of = Página do painel: { $page }
page-sounding = Página do painel: { $page }, a soar
page-rename = Mudar o nome da página
page-remove = Eliminar a página e os seus botões
key-page-next = Página seguinte do painel
key-page-previous = Página anterior do painel
page-name = Nome da página
field-page = Página
panel-border = Largura do painel
