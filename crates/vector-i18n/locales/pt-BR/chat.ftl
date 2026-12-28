### pt-BR: machine-drafted, awaiting review by native speakers.
### Vector chat strings.

## Date dividers in the message timeline

day-today = Hoje
day-yesterday = Ontem

## Typing

# The chat list's preview line while the other person in a DM is typing.
typing-dm = Digitando...

# The chat list's preview line while people in a group are typing.
typing-group = { $count ->
    [1] { $first } está digitando...
    [2] { $first } e { $second } estão digitando...
    [3] { $first }, { $second } e { $third } estão digitando...
   *[other] Várias pessoas estão digitando...
}

# The strip above the composer naming who is typing in the open chat. <b> marks a name.
typing-strip = { $count ->
    [1] <b>{ $first }</b> está digitando
    [2] <b>{ $first }</b> e <b>{ $second }</b> estão digitando
    [3] <b>{ $first }</b>, <b>{ $second }</b> e <b>{ $third }</b> estão digitando
   *[other] { $count } pessoas estão digitando
}
doing-recording = <b>{ $name }</b> está gravando uma mensagem de voz
doing-recording-short = <b>{ $name }</b> está gravando
doing-sending-file = <b>{ $name }</b> está enviando um arquivo
doing-sending-image = <b>{ $name }</b> está enviando uma imagem
doing-sending-video = <b>{ $name }</b> está enviando um vídeo
doing-sending-audio = <b>{ $name }</b> está enviando um arquivo de áudio
doing-sending-voice = <b>{ $name }</b> está enviando uma mensagem de voz
doing-and-others = { $said }; { $count ->
    [one] mais { $count } pessoa digitando
   *[other] mais { $count } pessoas digitando
}
doing-as-yapping = <b>{ $name }</b> está tagarelando
doing-as-scribing = <b>{ $name }</b> está rabiscando
doing-as-pondering = <b>{ $name }</b> está matutando
doing-as-waffling = <b>{ $name }</b> está enrolando
doing-as-spilling-tea = <b>{ $name }</b> solta fofoca
doing-as-ranting = <b>{ $name }</b> está reclamando
doing-as-cooking = <b>{ $name }</b> está cozinhando
doing-as-scheming = <b>{ $name }</b> está tramando algo
doing-as-strongly-debating = <b>{ $name }</b> debate pra valer
doing-as-daydreaming = <b>{ $name }</b> viaja na lua
doing-as-overthinking = <b>{ $name }</b> pensa demais
doing-as-typing-with-paws = <b>{ $name }</b> digita de patinhas
doing-words-typing = digitando
doing-words-yapping = tagarelando
doing-words-scribing = rabiscando
doing-words-pondering = matutando
doing-words-waffling = enrolando
doing-words-spilling-tea = soltando fofoca
doing-words-ranting = reclamando
doing-words-cooking = cozinhando
doing-words-scheming = tramando algo
doing-words-strongly-debating = debatendo pra valer
doing-words-daydreaming = no mundo da lua
doing-words-overthinking = pensando demais
doing-words-typing-with-paws = digitando de patinhas
doing-own-hint = planejando vingança
doing-preview-recording = Gravando uma mensagem de voz...
doing-preview-file = Enviando um arquivo...
doing-preview-image = Enviando uma imagem...
doing-preview-video = Enviando um vídeo...
doing-preview-audio = Enviando um arquivo de áudio...
doing-preview-voice = Enviando uma mensagem de voz...

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Mensagem bloqueada
hidden-unauthorized = Autor não autorizado
hidden-no-send = Publicada onde a pessoa não tem permissão
hidden-timed-out = Enviada durante um castigo
# A run of collapsed messages in a row from one blocked person.
hidden-blocked-run = { $count ->
    [one] { $count } mensagem bloqueada
   *[other] { $count } mensagens bloqueadas
}
# On a revealed message, collapsing it again. $what is one of the labels above.
hidden-hide = { $what } · Ocultar

## Membership and chat events, as lines in the timeline

# <b> marks who did it; the line opens their profile.
system-left = <b>{ $name }</b> saiu
# <b> marks who joined.
system-joined = <b>{ $name }</b> entrou
# $link is the label of the invite link they joined through.
system-joined-via = <b>{ $name }</b> entrou por { $link }
# <b> marks who was removed.
system-removed = <b>{ $name }</b> foi removido
# The same event several times in a row shows as one line; $count is how many.
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> mudou o papel de parede
   *[other] <b>{ $name }</b> mudou o papel de parede { $count } vezes
}
# $count is how many times in a row.
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> removeu o papel de parede
   *[other] <b>{ $name }</b> removeu o papel de parede { $count } vezes
}
# $count is how many times in a row.
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> modificou as mensagens fixadas
   *[other] <b>{ $name }</b> modificou as mensagens fixadas { $count } vezes
}
system-hide-title = { $count ->
    [one] Ocultar esta mensagem do sistema?
   *[other] Ocultar estas { $count } mensagens do sistema?
}
system-hide-text = { $count ->
    [one] Oculta esta mensagem do sistema para todo mundo na comunidade, para sempre. Não dá para desfazer.
   *[other] Oculta estas mensagens do sistema para todo mundo na comunidade, para sempre. Não dá para desfazer.
}
# <b> marks who changed a channel's Self-Destruct Timer.
system-timer-set = <b>{ $name }</b> definiu o temporizador de autodestruição para { $duration }
# <b> marks who turned a channel's Self-Destruct Timer off.
system-timer-off = <b>{ $name }</b> desativou o temporizador de autodestruição
# Tooltip on the invite link's label in a join line. $name made the link.
system-via-tip = Link de convite de { $name }

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Desbloqueie para enviar mensagens
compose-lock-dissolved = Esta comunidade foi dissolvida.
compose-lock-no-permission = Você não pode enviar mensagens neste canal
compose-lock-key-pending = Sua chave para publicar aqui está a caminho
# $until is a weekday and time, like "Tue 03:15 PM".
compose-lock-timed-out = Você está de castigo até { $until }

## What closes the timeline

chat-end-blocked = Bloqueado: você não receberá novas mensagens desta pessoa
chat-end-dissolved = Esta comunidade foi dissolvida pelo dono.
# $name is the community's name.
chat-end-dissolved-named = { $name } foi dissolvida pelo dono.

## A chat's wallpaper

wallpaper-remove-title = Remover papel de parede?
wallpaper-remove-text = Isso removerá o papel de parede e voltará ao tema padrão. Essa mudança é sincronizada com seu contato e seus outros dispositivos.
wallpaper-uploading = Enviando…
# $percent is how much has gone up, from 1 to 100.
wallpaper-uploading-percent = Enviando… { $percent }%

## Blocking someone from a chat

block-user-title = Bloquear usuário
block-user-text = Tem certeza de que quer bloquear este usuário? Você não receberá mais mensagens diretas desta pessoa.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Configurações de notificação
chat-mute-failed = Silenciar

## Jumping to the first unread message

unread-jump-syncing = Sincronizando…
# $percent is how much history has arrived, from 0 to 100.
unread-jump-syncing-percent = Sincronizando… { $percent }%
unread-jump-unreachable = Não foi possível chegar à primeira mensagem não lida.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji indisponível
emoji-unavailable-text = Não foi possível carregar este emoji (o servidor pode estar offline ou o arquivo foi removido).
# $why is the reason, as the loader gave it.
emoji-unavailable-why = Não foi possível carregar este emoji ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = Usuário bloqueado
unblock-user-done = Usuário desbloqueado
unblock-user-title = Desbloquear usuário
# $name is who would be unblocked.
unblock-user-text = Tem certeza de que quer desbloquear { $name }?
request-accept-failed = Falha ao aceitar
wallpaper-remove-failed = Papel de parede não removido
self-destruct-share-failed = O temporizador de autodestruição não mudou
self-destruct-unshared = A mensagem mais recente de { $name } não está marcada para desaparecer. O app dessa pessoa talvez ainda não envie o temporizador.
wallpaper-processing = Processando imagem...
wallpaper-bad-image = Não foi possível usar essa imagem
wallpaper-edit-mode = O modo de edição está ativado.
wallpaper-static-title = Apenas papéis de parede estáticos
wallpaper-static-text = Os papéis de parede do Vector não têm animação. Usamos o primeiro quadro da sua imagem no lugar.
wallpaper-hidden-title = Papel de parede
# <b> is bold. The path names the switch in Settings.
wallpaper-hidden-text = Seu papel de parede está definido. Para vê-lo, ative <b>Configurações → Exibição → Papel de parede</b>.
wallpaper-not-sent = Papel de parede não enviado

## A chat's header

chat-notes = Notas
chat-notes-subtitle = Notas criptografadas para você
chat-call = Ligar
chat-options = Opções da conversa
chat-menu-self-destruct = Temporizador de autodestruição
chat-menu-auto-translate = Tradução automática
chat-menu-edit-channel = Editar canal
chat-menu-wallpaper-change = Mudar papel de parede
chat-menu-wallpaper-remove = Remover papel de parede

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanente
# In a Community channel with its own timer: send with the channel's.
self-destruct-channel = Temporizador do canal ({ $duration })
# $count is how many years.
self-destruct-years = { $count ->
    [one] { $count } ano
   *[other] { $count } anos
}
# $count is how many weeks.
self-destruct-weeks = { $count ->
    [one] { $count } semana
   *[other] { $count } semanas
}
# $count is how many days.
self-destruct-days = { $count ->
    [one] { $count } dia
   *[other] { $count } dias
}
# $count is how many hours.
self-destruct-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
# $count is how many minutes.
self-destruct-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
# $count is how many seconds.
self-destruct-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

## The timeline

# Screen readers name the list of messages by this.
chat-timeline = Mensagens
# A date divider. <b> marks the day; $time is a time of day.
day-divider = <b>{ $day }</b>, { $time }
history-loading = Carregando mensagens antigas…
history-failed = Não foi possível carregar mensagens antigas
history-retry = Tentar de novo
# The divider above the first unread message. Shown in capitals.
chat-unread-divider = Nova
# The top of a channel's history. $name is the channel's name.
chat-start-channel-title = Boas-vindas ao #{ $name }
chat-start-channel = Este é o início do canal.
chat-start-channel-alone = Este é o início do canal, diga olá! 👋
chat-start-limited = Este é o início do seu histórico.
chat-start-notes = Este é o início das suas notas.
chat-start-dm = Este é o início da sua conversa.
unread-jump-lots = Muito histórico não lido: continuar carregando?
# $count is how many new messages, at most 99.
unread-jump-count = { NUMBER($count) }+ novas mensagens

## A message request, above the composer

request-title = Solicitação de mensagem
request-load-pictures = Aceite para carregar mídia e perfil
request-load = Aceite para carregar mídia
request-block = Bloquear
request-accept = Aceitar
# Reasons a custom emoji didn't load, shown as $why above.
emoji-why-cancelled = Cancelado
emoji-why-not-found = Não encontrado
emoji-why-invalid = Imagem inválida
emoji-why-too-large = Imagem grande demais
emoji-why-no-cache = Sem diretório de cache
emoji-why-bad-url = URL do emoji inválida
emoji-why-integrity = A imagem falhou na verificação de integridade
wallpaper-blur = Desfoque
wallpaper-brightness = Brilho

## Who reacted, on hovering a reaction

# $a is who reacted.
react-by-1 = reação de { $a }
# $a and $b are who reacted.
react-by-2 = reação de { $a } e { $b }
# $a, $b and $c are who reacted.
react-by-3 = reação de { $a }, { $b } e { $c }
# $a, $b and $c are the first three who reacted; $count is how many more did.
react-by-more = { $count ->
    [one] reação de { $a }, { $b }, { $c } e mais { $count } pessoa
   *[other] reação de { $a }, { $b }, { $c } e mais { $count } pessoas
}
react-details = Clique com o botão direito para ver detalhes

## The button back to the newest message

jump-present = Ir para a última mensagem
# $count is how many new messages wait below, at most 99.
jump-new = { $count ->
    [one] { $count } nova mensagem
   *[other] { $count } novas mensagens
}
jump-new-many = 99+ novas mensagens
# A file or text shared from another app waits for the chat it goes to.
share-choose-chat = Escolha uma conversa para encaminhar
