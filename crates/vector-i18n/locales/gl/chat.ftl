### gl: machine-drafted, awaiting review by native speakers.

day-today = Hoxe

day-yesterday = Onte

typing-dm = Está a escribir…

typing-group = { $count ->
    [1] { $first } está a escribir…
    [2] { $first } e { $second } están a escribir…
    [3] { $first }, { $second } e { $third } están a escribir…
   *[other] Varias persoas están a escribir…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> está a escribir
    [2] <b>{ $first }</b> e <b>{ $second }</b> están a escribir
    [3] <b>{ $first }</b>, <b>{ $second }</b> e <b>{ $third }</b> están a escribir
   *[other] { $count } persoas están a escribir
}
doing-recording = <b>{ $name }</b> está a gravar unha mensaxe de voz
doing-recording-short = <b>{ $name }</b> está a gravar
doing-sending-file = <b>{ $name }</b> está a enviar un ficheiro
doing-sending-image = <b>{ $name }</b> está a enviar unha imaxe
doing-sending-video = <b>{ $name }</b> está a enviar un vídeo
doing-sending-audio = <b>{ $name }</b> está a enviar un ficheiro de audio
doing-sending-voice = <b>{ $name }</b> está a enviar unha mensaxe de voz
doing-and-others = { $said }; { $count ->
    [one] { $count } persoa máis a escribir
   *[other] { $count } persoas máis a escribir
}
doing-as-yapping = <b>{ $name }</b> está a parolar
doing-as-scribing = <b>{ $name }</b> está a garabatear
doing-as-pondering = <b>{ $name }</b> está a cavilar
doing-as-waffling = <b>{ $name }</b> está a divagar
doing-as-spilling-tea = <b>{ $name }</b> trae lerias
doing-as-ranting = <b>{ $name }</b> está a botar pestes
doing-as-cooking = <b>{ $name }</b> está a cociñar
doing-as-scheming = <b>{ $name }</b> está a argallar algo
doing-as-strongly-debating = <b>{ $name }</b> discute a morte
doing-as-daydreaming = <b>{ $name }</b> está nas nubes
doing-as-overthinking = <b>{ $name }</b> dálle mil voltas
doing-as-typing-with-paws = <b>{ $name }</b> teclea coas patas
doing-words-typing = a escribir
doing-words-yapping = a parolar
doing-words-scribing = a garabatear
doing-words-pondering = a cavilar
doing-words-waffling = a divagar
doing-words-spilling-tea = con lerias
doing-words-ranting = a botar pestes
doing-words-cooking = a cociñar
doing-words-scheming = a argallar algo
doing-words-strongly-debating = a discutir a morte
doing-words-daydreaming = nas nubes
doing-words-overthinking = a darlle mil voltas
doing-words-typing-with-paws = a teclear coas patas
doing-own-hint = a tramar vinganza
doing-preview-recording = A gravar unha mensaxe de voz...
doing-preview-file = A enviar un ficheiro...
doing-preview-image = A enviar unha imaxe...
doing-preview-video = A enviar un vídeo...
doing-preview-audio = A enviar un ficheiro de audio...
doing-preview-voice = A enviar unha mensaxe de voz...

hidden-blocked = Mensaxe bloqueada

hidden-unauthorized = De alguén sen permiso para publicar

hidden-no-send = Publicada onde non podía escribir

hidden-timed-out = Enviada durante un silencio temporal

hidden-blocked-run = { $count ->
    [one] { $count } mensaxe bloqueada
   *[other] { $count } mensaxes bloqueadas
}

hidden-hide = { $what } · Ocultar

system-left = <b>{ $name }</b> marchou

system-joined = <b>{ $name }</b> uniuse

system-joined-via = <b>{ $name }</b> uniuse mediante { $link }

system-removed = Expulsouse a <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> cambiou o fondo
   *[other] <b>{ $name }</b> cambiou o fondo { $count } veces
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> quitou o fondo
   *[other] <b>{ $name }</b> quitou o fondo { $count } veces
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> cambiou as mensaxes fixadas
   *[other] <b>{ $name }</b> cambiou as mensaxes fixadas { $count } veces
}

system-hide-title = { $count ->
    [one] Ocultar esta mensaxe do sistema?
   *[other] Ocultar estas { $count } mensaxes do sistema?
}

system-hide-text = { $count ->
    [one] Esta mensaxe do sistema quedará oculta para sempre para toda a comunidade. Non se pode desfacer.
   *[other] Estas mensaxes do sistema quedarán ocultas para sempre para toda a comunidade. Non se pode desfacer.
}

system-timer-set = <b>{ $name }</b> puxo o temporizador de autodestrución en { $duration }

system-timer-off = <b>{ $name }</b> desactivou o temporizador de autodestrución

system-via-tip = Ligazón de convite de { $name }

compose-lock-blocked = Desbloquea para enviar mensaxes

compose-lock-dissolved = Esta comunidade foi disolta.

compose-lock-no-permission = Non podes enviar mensaxes nesta canle

compose-lock-key-pending = A túa chave para escribir aquí está en camiño

compose-lock-timed-out = Non podes escribir ata: { $until }

chat-end-blocked = Conversa bloqueada: non recibirás máis mensaxes desta persoa

chat-end-dissolved = A persoa propietaria disolveu esta comunidade.

chat-end-dissolved-named = A persoa propietaria disolveu { $name }.

wallpaper-remove-title = Quitar o fondo?

wallpaper-remove-text = Quitarase o fondo e volverá o tema predeterminado. O cambio sincronizarase co teu contacto e cos teus outros dispositivos.

wallpaper-uploading = Subindo…

wallpaper-uploading-percent = Subindo… { $percent } %

block-user-title = Bloquear esta persoa

block-user-text = Seguro que queres bloquear esta persoa? Deixarás de recibir as súas mensaxes directas.

chat-notify-failed = Axustes de notificacións

chat-mute-failed = Silenciar

unread-jump-syncing = Sincronizando…

unread-jump-syncing-percent = Sincronizando… { $percent } %

unread-jump-unreachable = Non se puido chegar á primeira mensaxe sen ler.

emoji-unavailable-title = Emoji non dispoñible

emoji-unavailable-text = Non se puido cargar este emoji (pode que o servidor non teña conexión ou que se borrase o ficheiro).

emoji-unavailable-why = Non se puido cargar este emoji ({ $why }).

block-user-done = Persoa bloqueada

unblock-user-done = Persoa desbloqueada

unblock-user-title = Desbloquear esta persoa

unblock-user-text = Seguro que queres desbloquear a { $name }?

request-accept-failed = Non se puido aceptar

wallpaper-remove-failed = Non se quitou o fondo

wallpaper-processing = Procesando a imaxe…

wallpaper-bad-image = Non se puido usar esa imaxe

wallpaper-edit-mode = Estás no modo de edición.

wallpaper-static-title = Só fondos estáticos

wallpaper-static-text = Os fondos de Vector non teñen animación. Collemos o primeiro fotograma da túa imaxe.

wallpaper-hidden-title = Fondo das conversas

wallpaper-hidden-text = O fondo xa está posto. Se queres velo, activa <b>Axustes → Pantalla → Fondo das conversas</b>.

wallpaper-not-sent = Non se enviou o fondo

chat-notes = Notas

chat-notes-subtitle = Notas cifradas só para ti

chat-call = Chamar

chat-options = Opcións da conversa

chat-menu-self-destruct = Temporizador de autodestrución

chat-menu-auto-translate = Tradución automática

chat-menu-edit-channel = Editar canle

chat-menu-wallpaper-change = Cambiar fondo

chat-menu-wallpaper-remove = Quitar fondo

self-destruct-permanent = Permanente

self-destruct-channel = Temporizador da canle ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } ano
   *[other] { $count } anos
}

self-destruct-weeks = { $count ->
    [one] { $count } semana
   *[other] { $count } semanas
}

self-destruct-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}

self-destruct-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}

self-destruct-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}

self-destruct-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}

chat-timeline = Mensaxes

day-divider = <b>{ $day }</b>, { $time }

history-loading = Cargando mensaxes anteriores…

history-failed = Non se puideron cargar as mensaxes anteriores

history-retry = Tentar de novo

chat-unread-divider = Novas

chat-start-channel-title = Esta é a canle #{ $name }

chat-start-channel = Aquí comeza a canle.

chat-start-channel-alone = A canle acaba de nacer. Saúda! 👋

chat-start-limited = Aquí comeza o teu historial.

chat-start-notes = Aquí comezan as túas notas.

chat-start-dm = Aquí comeza a vosa conversa.

unread-jump-lots = Hai moitas mensaxes sen ler. Seguir cargando?

unread-jump-count = Máis de { NUMBER($count) } mensaxes novas

request-title = Solicitude de mensaxe

request-load-pictures = Acepta para cargar os ficheiros e o perfil

request-load = Acepta para cargar os ficheiros

request-block = Bloquear

request-accept = Aceptar

emoji-why-cancelled = Cancelouse

emoji-why-not-found = Non se atopou

emoji-why-invalid = A imaxe non é válida

emoji-why-too-large = A imaxe é demasiado grande

emoji-why-no-cache = Non hai cartafol de caché

emoji-why-bad-url = O URL do emoji non é válido

emoji-why-integrity = A imaxe está danada ou alterada

wallpaper-blur = Desenfoque

wallpaper-brightness = Brillo

react-by-1 = reacción de { $a }

react-by-2 = reacción de { $a } e { $b }

react-by-3 = reacción de { $a }, { $b } e { $c }

react-by-more = { $count ->
    [one] reacción de { $a }, { $b }, { $c } e { $count } persoa máis
   *[other] reacción de { $a }, { $b }, { $c } e { $count } persoas máis
}

react-details = Clic dereito para ver os detalles

jump-present = Ir ao máis recente

jump-new = { $count ->
    [one] { $count } mensaxe nova
   *[other] { $count } mensaxes novas
}

jump-new-many = Máis de 99 mensaxes novas

share-choose-chat = Escolle a que conversa queres reenviar isto

self-destruct-share-failed = Non se cambiou o temporizador de autodestrución

self-destruct-unshared = A última mensaxe de { $name } non está configurada para desaparecer. Pode que a súa aplicación aínda non comparta o temporizador.
