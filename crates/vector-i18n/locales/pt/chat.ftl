### pt: machine-drafted, awaiting review by native speakers.

## Date dividers in the message timeline

day-today = Hoje
day-yesterday = Ontem

## Typing

typing-dm = A escrever...

typing-group = { $count ->
    [1] { $first } está a escrever...
    [2] { $first } e { $second } estão a escrever...
    [3] { $first }, { $second } e { $third } estão a escrever...
   *[other] Várias pessoas estão a escrever...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> está a escrever
    [2] <b>{ $first }</b> e <b>{ $second }</b> estão a escrever
    [3] <b>{ $first }</b>, <b>{ $second }</b> e <b>{ $third }</b> estão a escrever
   *[other] { $count } pessoas estão a escrever
}
doing-recording = <b>{ $name }</b> está a gravar uma mensagem de voz
doing-recording-short = <b>{ $name }</b> está a gravar
doing-sending-file = <b>{ $name }</b> está a enviar um ficheiro
doing-sending-image = <b>{ $name }</b> está a enviar uma imagem
doing-sending-video = <b>{ $name }</b> está a enviar um vídeo
doing-sending-audio = <b>{ $name }</b> está a enviar um ficheiro de áudio
doing-sending-voice = <b>{ $name }</b> está a enviar uma mensagem de voz
doing-and-others = { $said }; { $count ->
    [one] mais { $count } pessoa a escrever
   *[other] mais { $count } pessoas a escrever
}
doing-as-yapping = <b>{ $name }</b> está a dar à língua
doing-as-scribing = <b>{ $name }</b> está a rabiscar
doing-as-pondering = <b>{ $name }</b> está a matutar
doing-as-waffling = <b>{ $name }</b> enche chouriços
doing-as-spilling-tea = <b>{ $name }</b> está na cusquice
doing-as-ranting = <b>{ $name }</b> está a resmungar
doing-as-cooking = <b>{ $name }</b> está a cozinhar
doing-as-scheming = <b>{ $name }</b> está a tramar algo
doing-as-strongly-debating = <b>{ $name }</b> debate a fundo
doing-as-daydreaming = <b>{ $name }</b> está nas nuvens
doing-as-overthinking = <b>{ $name }</b> dá mil voltas
doing-as-typing-with-paws = <b>{ $name }</b> tecla com patas
doing-words-typing = a escrever
doing-words-yapping = a dar à língua
doing-words-scribing = a rabiscar
doing-words-pondering = a matutar
doing-words-waffling = a encher chouriços
doing-words-spilling-tea = na cusquice
doing-words-ranting = a resmungar
doing-words-cooking = a cozinhar
doing-words-scheming = a tramar algo
doing-words-strongly-debating = a debater a fundo
doing-words-daydreaming = nas nuvens
doing-words-overthinking = a dar mil voltas
doing-words-typing-with-paws = a teclar com patas
doing-own-hint = a planear vingança
doing-preview-recording = A gravar uma mensagem de voz...
doing-preview-file = A enviar um ficheiro...
doing-preview-image = A enviar uma imagem...
doing-preview-video = A enviar um vídeo...
doing-preview-audio = A enviar um ficheiro de áudio...
doing-preview-voice = A enviar uma mensagem de voz...

## Messages shown collapsed, on the button that reveals them

hidden-blocked = Mensagem bloqueada
hidden-unauthorized = Autor não autorizado
hidden-no-send = Publicada onde não tem permissão para escrever
hidden-timed-out = Enviada durante uma suspensão
hidden-blocked-run = { $count ->
    [0] { $count } mensagens bloqueadas
    [one] { $count } mensagem bloqueada
    [many] { $count } de mensagens bloqueadas
   *[other] { $count } mensagens bloqueadas
}
hidden-hide = { $what } · Ocultar

## Membership and chat events, as lines in the timeline

system-left = <b>{ $name }</b> saiu
system-joined = <b>{ $name }</b> entrou
system-joined-via = <b>{ $name }</b> entrou através de { $link }
system-removed = <b>{ $name }</b> foi removido
system-wallpaper-changed = { $count ->
    [0] <b>{ $name }</b> alterou o papel de parede { $count } vezes
    [one] <b>{ $name }</b> alterou o papel de parede
    [many] <b>{ $name }</b> alterou o papel de parede { $count } de vezes
   *[other] <b>{ $name }</b> alterou o papel de parede { $count } vezes
}
system-wallpaper-removed = { $count ->
    [0] <b>{ $name }</b> removeu o papel de parede { $count } vezes
    [one] <b>{ $name }</b> removeu o papel de parede
    [many] <b>{ $name }</b> removeu o papel de parede { $count } de vezes
   *[other] <b>{ $name }</b> removeu o papel de parede { $count } vezes
}
system-pins-modified = { $count ->
    [0] <b>{ $name }</b> modificou as mensagens fixadas { $count } vezes
    [one] <b>{ $name }</b> modificou as mensagens fixadas
    [many] <b>{ $name }</b> modificou as mensagens fixadas { $count } de vezes
   *[other] <b>{ $name }</b> modificou as mensagens fixadas { $count } vezes
}
system-hide-title = { $count ->
    [one] Ocultar esta mensagem do sistema?
   *[other] Ocultar estas { $count } mensagens do sistema?
}
system-hide-text = { $count ->
    [one] Oculta para sempre esta mensagem do sistema a toda a comunidade. Não é possível anular.
   *[other] Oculta para sempre estas mensagens do sistema a toda a comunidade. Não é possível anular.
}
system-timer-set = <b>{ $name }</b> definiu o Temporizador de autodestruição para { $duration }
system-timer-off = <b>{ $name }</b> desativou o Temporizador de autodestruição
system-via-tip = Ligação de convite de { $name }

## Why the composer can't send, shown as its placeholder

compose-lock-blocked = Desbloqueie para enviar mensagens
compose-lock-dissolved = Esta comunidade foi dissolvida.
compose-lock-no-permission = Não pode enviar mensagens neste canal
compose-lock-key-pending = A sua chave para publicar aqui está a caminho
compose-lock-timed-out = Está em suspensão até { $until }

## What closes the timeline

chat-end-blocked = Bloqueado: não vai receber novas mensagens desta pessoa
chat-end-dissolved = Esta comunidade foi dissolvida pelo proprietário.
chat-end-dissolved-named = { $name } foi dissolvida pelo proprietário.

## A chat's wallpaper

wallpaper-remove-title = Remover papel de parede?
wallpaper-remove-text = Isto remove o papel de parede e repõe o tema predefinido. A alteração é sincronizada com o seu contacto e com os seus outros dispositivos.
wallpaper-uploading = A enviar…
wallpaper-uploading-percent = A enviar… { $percent }%

## Blocking someone from a chat

block-user-title = Bloquear utilizador
block-user-text = Tem a certeza de que quer bloquear este utilizador? Deixará de receber mensagens diretas desta pessoa.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Definições de notificações
chat-mute-failed = Silenciar

## Jumping to the first unread message

unread-jump-syncing = A sincronizar…
unread-jump-syncing-percent = A sincronizar… { $percent }%
unread-jump-unreachable = Não foi possível chegar à primeira mensagem não lida.

## A custom emoji that didn't load, on clicking it

emoji-unavailable-title = Emoji indisponível
emoji-unavailable-text = Não foi possível carregar este emoji (o servidor pode estar offline ou o ficheiro foi removido).
emoji-unavailable-why = Não foi possível carregar este emoji ({ $why }).

## Blocking and unblocking: the toast once it's done

block-user-done = Utilizador bloqueado
unblock-user-done = Utilizador desbloqueado
unblock-user-title = Desbloquear utilizador
unblock-user-text = Tem a certeza de que quer desbloquear { $name }?
request-accept-failed = Falha ao aceitar
wallpaper-remove-failed = Papel de parede não removido
self-destruct-share-failed = O Temporizador de autodestruição não mudou
self-destruct-unshared = A mensagem mais recente de { $name } não está definida para desaparecer. A aplicação dessa pessoa pode ainda não partilhar o temporizador.
wallpaper-processing = A processar imagem...
wallpaper-bad-image = Não foi possível usar essa imagem
wallpaper-edit-mode = O modo de edição está ativado.
wallpaper-static-title = Apenas papéis de parede estáticos
wallpaper-static-text = Os papéis de parede do Vector não têm animação. Usámos o primeiro fotograma da sua imagem.
wallpaper-hidden-title = Papel de parede
wallpaper-hidden-text = O seu papel de parede está definido. Para o poder ver, ative <b>Definições → Ecrã → Papel de parede de fundo</b>.
wallpaper-not-sent = Papel de parede não enviado

## A chat's header

chat-notes = Notas
chat-notes-subtitle = Notas pessoais encriptadas
chat-call = Ligar
chat-options = Opções da conversa
chat-menu-self-destruct = Temporizador de autodestruição
chat-menu-auto-translate = Tradução automática
chat-menu-edit-channel = Editar canal
chat-menu-wallpaper-change = Alterar papel de parede
chat-menu-wallpaper-remove = Remover papel de parede

## How long new messages last, in the Self-Destruct Timer menu

self-destruct-permanent = Permanente
self-destruct-channel = Temporizador do canal ({ $duration })
self-destruct-years = { $count ->
    [0] { $count } anos
    [one] { $count } ano
    [many] { $count } de anos
   *[other] { $count } anos
}
self-destruct-weeks = { $count ->
    [0] { $count } semanas
    [one] { $count } semana
    [many] { $count } de semanas
   *[other] { $count } semanas
}
self-destruct-days = { $count ->
    [0] { $count } dias
    [one] { $count } dia
    [many] { $count } de dias
   *[other] { $count } dias
}
self-destruct-hours = { $count ->
    [0] { $count } horas
    [one] { $count } hora
    [many] { $count } de horas
   *[other] { $count } horas
}
self-destruct-minutes = { $count ->
    [0] { $count } minutos
    [one] { $count } minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
self-destruct-seconds = { $count ->
    [0] { $count } segundos
    [one] { $count } segundo
    [many] { $count } de segundos
   *[other] { $count } segundos
}

## The timeline

chat-timeline = Mensagens
day-divider = <b>{ $day }</b>, { $time }
history-loading = A carregar mensagens mais antigas…
history-failed = Não foi possível carregar mensagens mais antigas
history-retry = Tentar novamente
chat-unread-divider = Nova
chat-start-channel-title = Boas-vindas a #{ $name }
chat-start-channel = Este é o início do canal.
chat-start-channel-alone = Este é mesmo o início do canal, diga olá! 👋
chat-start-limited = Este é o início do seu histórico.
chat-start-notes = Este é o início das suas notas.
chat-start-dm = Este é o início da sua conversa.
unread-jump-lots = Muito histórico por ler: continuar a carregar?
unread-jump-count = { NUMBER($count) }+ novas mensagens

## A message request, above the composer

request-title = Pedido de mensagem
request-load-pictures = Aceite para carregar multimédia e perfil
request-load = Aceite para carregar multimédia
request-block = Bloquear
request-accept = Aceitar
emoji-why-cancelled = Cancelado
emoji-why-not-found = Não encontrado
emoji-why-invalid = Imagem inválida
emoji-why-too-large = Imagem demasiado grande
emoji-why-no-cache = Sem pasta de cache
emoji-why-bad-url = URL do emoji inválido
emoji-why-integrity = A imagem falhou a verificação de integridade
wallpaper-blur = Desfocar
wallpaper-brightness = Brilho

## Who reacted, on hovering a reaction

react-by-1 = reação de { $a }
react-by-2 = reação de { $a } e { $b }
react-by-3 = reação de { $a }, { $b } e { $c }
react-by-more = { $count ->
    [0] reação de { $a }, { $b }, { $c } e { $count } outras pessoas
    [one] reação de { $a }, { $b }, { $c } e { $count } outra pessoa
    [many] reação de { $a }, { $b }, { $c } e { $count } de outras pessoas
   *[other] reação de { $a }, { $b }, { $c } e { $count } outras pessoas
}
react-details = Clique com o botão direito para ver detalhes

## The button back to the newest message

jump-present = Ir para a última mensagem
jump-new = { $count ->
    [0] { $count } novas mensagens
    [one] { $count } nova mensagem
    [many] { $count } de novas mensagens
   *[other] { $count } novas mensagens
}
jump-new-many = 99+ novas mensagens
share-choose-chat = Escolha uma conversa para encaminhar
