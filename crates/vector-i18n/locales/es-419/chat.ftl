### es-419: machine-drafted, awaiting review by native speakers.

day-today = Hoy
day-yesterday = Ayer

typing-dm = Escribiendo...

typing-group = { $count ->
    [1] { $first } está escribiendo...
    [2] { $first } y { $second } están escribiendo...
    [3] { $first }, { $second } y { $third } están escribiendo...
   *[other] Varias personas están escribiendo...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> está escribiendo
    [2] <b>{ $first }</b> y <b>{ $second }</b> están escribiendo
    [3] <b>{ $first }</b>, <b>{ $second }</b> y <b>{ $third }</b> están escribiendo
   *[other] { $count } personas están escribiendo
}
doing-recording = <b>{ $name }</b> está grabando un mensaje de voz
doing-recording-short = <b>{ $name }</b> está grabando
doing-sending-file = <b>{ $name }</b> está enviando un archivo
doing-sending-image = <b>{ $name }</b> está enviando una imagen
doing-sending-video = <b>{ $name }</b> está enviando un video
doing-sending-audio = <b>{ $name }</b> está enviando un archivo de audio
doing-sending-voice = <b>{ $name }</b> está enviando un mensaje de voz
doing-and-others = { $said }; { $count ->
    [one] { $count } persona más está escribiendo
   *[other] { $count } personas más están escribiendo
}
doing-as-yapping = <b>{ $name }</b> está cotorreando
doing-as-scribing = <b>{ $name }</b> está garabateando
doing-as-pondering = <b>{ $name }</b> está cavilando
doing-as-waffling = <b>{ $name }</b> está divagando
doing-as-spilling-tea = <b>{ $name }</b> trae chisme
doing-as-ranting = <b>{ $name }</b> está echando pestes
doing-as-cooking = <b>{ $name }</b> está cocinando
doing-as-scheming = <b>{ $name }</b> está tracontrol algo
doing-as-strongly-debating = <b>{ $name }</b> discute a muerte
doing-as-daydreaming = <b>{ $name }</b> está en las nubes
doing-as-overthinking = <b>{ $name }</b> le da mil vueltas
doing-as-typing-with-paws = <b>{ $name }</b> teclea con patitas
doing-words-typing = escribiendo
doing-words-yapping = cotorreando
doing-words-scribing = garabateando
doing-words-pondering = cavilando
doing-words-waffling = divagando
doing-words-spilling-tea = con chisme
doing-words-ranting = echando pestes
doing-words-cooking = cocinando
doing-words-scheming = tracontrol algo
doing-words-strongly-debating = discutiendo a muerte
doing-words-daydreaming = en las nubes
doing-words-overthinking = dándole mil vueltas
doing-words-typing-with-paws = tecleando con patitas
doing-own-hint = planeando venganza
doing-preview-recording = Grabando un mensaje de voz...
doing-preview-file = Enviando un archivo...
doing-preview-image = Enviando una imagen...
doing-preview-video = Enviando un video...
doing-preview-audio = Enviando un archivo de audio...
doing-preview-voice = Enviando un mensaje de voz...

hidden-blocked = Mensaje bloqueado
hidden-unauthorized = Autor no autorizado
hidden-no-send = Publicado donde no tiene permiso para escribir
hidden-timed-out = Enviado durante un aislamiento temporal
hidden-blocked-run = { $count ->
    [one] { $count } mensaje bloqueado
    [many] { $count } de mensajes bloqueados
   *[other] { $count } mensajes bloqueados
}
hidden-hide = { $what } · Ocultar

system-left = <b>{ $name }</b> salió
system-joined = <b>{ $name }</b> se unió
system-joined-via = <b>{ $name }</b> se unió mediante { $link }
system-removed = Se expulsó a <b>{ $name }</b>
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> cambió el fondo de pantalla
    [many] <b>{ $name }</b> cambió el fondo de pantalla { $count } de veces
   *[other] <b>{ $name }</b> cambió el fondo de pantalla { $count } veces
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> quitó el fondo de pantalla
    [many] <b>{ $name }</b> quitó el fondo de pantalla { $count } de veces
   *[other] <b>{ $name }</b> quitó el fondo de pantalla { $count } veces
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> modificó los mensajes fijados
    [many] <b>{ $name }</b> modificó los mensajes fijados { $count } de veces
   *[other] <b>{ $name }</b> modificó los mensajes fijados { $count } veces
}
system-hide-title = { $count ->
    [one] ¿Ocultar este mensaje del sistema?
   *[other] ¿Ocultar estos { $count } mensajes del sistema?
}
system-hide-text = { $count ->
    [one] Este mensaje del sistema se ocultará para siempre a toda la comunidad. No se puede deshacer.
   *[other] Estos mensajes del sistema se ocultarán para siempre a toda la comunidad. No se puede deshacer.
}
system-timer-set = <b>{ $name }</b> estableció el temporizador de autodestrucción en { $duration }
system-timer-off = <b>{ $name }</b> desactivó el temporizador de autodestrucción
system-via-tip = Enlace de invitación de { $name }

compose-lock-blocked = Desbloquea para enviar mensajes
compose-lock-dissolved = Esta comunidad se disolvió.
compose-lock-no-permission = No puedes enviar mensajes en este canal
compose-lock-key-pending = Tu clave para publicar aquí está en camino
compose-lock-timed-out = Tienes un aislamiento temporal hasta { $until }

chat-end-blocked = Bloqueado: no recibirás mensajes nuevos de esta persona
chat-end-dissolved = El propietario disolvió esta comunidad.
chat-end-dissolved-named = El propietario disolvió { $name }.

wallpaper-remove-title = ¿Quitar el fondo de pantalla?
wallpaper-remove-text = Se quitará el fondo de pantalla y se volverá al tema predeterminado. Este cambio se sincroniza con tu contacto y tus otros dispositivos.
wallpaper-uploading = Subiendo…
wallpaper-uploading-percent = Subiendo… { $percent }%

block-user-title = Bloquear usuario
block-user-text = ¿Seguro que quieres bloquear a este usuario? Dejarás de recibir mensajes directos suyos.

chat-notify-failed = Configuración de notificaciones
chat-mute-failed = Silenciar

unread-jump-syncing = Sincronizando…
unread-jump-syncing-percent = Sincronizando… { $percent }%
unread-jump-unreachable = No se pudo llegar al primer mensaje no leído.

emoji-unavailable-title = Emoji no disponible
emoji-unavailable-text = No se pudo cargar este emoji (puede que el servidor esté sin conexión o que se haya eliminado el archivo).
emoji-unavailable-why = No se pudo cargar este emoji ({ $why }).

block-user-done = Usuario bloqueado
unblock-user-done = Usuario desbloqueado
unblock-user-title = Desbloquear usuario
unblock-user-text = ¿Seguro que quieres desbloquear a { $name }?
request-accept-failed = No se pudo aceptar
wallpaper-remove-failed = No se quitó el fondo de pantalla
self-destruct-share-failed = No se cambió el temporizador de autodestrucción
self-destruct-unshared = El último mensaje de { $name } no está configurado para desaparecer. Puede que su app todavía no comparta el temporizador.
wallpaper-processing = Procesando imagen...
wallpaper-bad-image = No se pudo usar esa imagen
wallpaper-edit-mode = Modo de edición activado
wallpaper-static-title = Solo fondos estáticos
wallpaper-static-text = Los fondos de pantalla de Vector no se animan. Usamos el primer fotograma de tu imagen en su lugar.
wallpaper-hidden-title = Fondo de pantalla
wallpaper-hidden-text = Tu fondo de pantalla está configurado. Si quieres verlo, activa <b>Configuración → Apariencia → Fondo de pantalla</b>.
wallpaper-not-sent = No se envió el fondo de pantalla

chat-notes = Notas
chat-notes-subtitle = Notas cifradas para ti
chat-call = Llamar
chat-options = Opciones del chat
chat-menu-self-destruct = Temporizador de autodestrucción
chat-menu-auto-translate = Traducción automática
chat-menu-edit-channel = Editar canal
chat-menu-wallpaper-change = Cambiar fondo de pantalla
chat-menu-wallpaper-remove = Quitar fondo de pantalla

self-destruct-permanent = Permanente
self-destruct-channel = Temporizador del canal ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } año
    [many] { $count } de años
   *[other] { $count } años
}
self-destruct-weeks = { $count ->
    [one] { $count } semana
    [many] { $count } de semanas
   *[other] { $count } semanas
}
self-destruct-days = { $count ->
    [one] { $count } día
    [many] { $count } de días
   *[other] { $count } días
}
self-destruct-hours = { $count ->
    [one] { $count } hora
    [many] { $count } de horas
   *[other] { $count } horas
}
self-destruct-minutes = { $count ->
    [one] { $count } minuto
    [many] { $count } de minutos
   *[other] { $count } minutos
}
self-destruct-seconds = { $count ->
    [one] { $count } segundo
    [many] { $count } de segundos
   *[other] { $count } segundos
}

chat-timeline = Mensajes
day-divider = <b>{ $day }</b>, { $time }
history-loading = Cargando mensajes anteriores…
history-failed = No se pudieron cargar los mensajes anteriores
history-retry = Reintentar
chat-unread-divider = Nuevos
chat-start-channel-title = Te damos la bienvenida a #{ $name }
chat-start-channel = Este es el comienzo del canal.
chat-start-channel-alone = Este es el comienzo del canal, ¡saluda! 👋
chat-start-limited = Este es el comienzo de tu historial.
chat-start-notes = Este es el comienzo de tus notas.
chat-start-dm = Este es el comienzo de tu conversación.
unread-jump-lots = Hay mucho historial sin leer: ¿seguir cargando?
unread-jump-count = { NUMBER($count) }+ mensajes nuevos

request-title = Solicitud de mensaje
request-load-pictures = Acepta para cargar multimedia y perfil
request-load = Acepta para cargar multimedia
request-block = Bloquear
request-accept = Aceptar
emoji-why-cancelled = Cancelado
emoji-why-not-found = No encontrado
emoji-why-invalid = Imagen no válida
emoji-why-too-large = Imagen demasiado grande
emoji-why-no-cache = No hay directorio de caché
emoji-why-bad-url = URL de emoji no válida
emoji-why-integrity = La imagen no superó la verificación de integridad
wallpaper-blur = Desenfoque
wallpaper-brightness = Brillo

react-by-1 = reacción de { $a }
react-by-2 = reacción de { $a } y { $b }
react-by-3 = reacción de { $a }, { $b } y { $c }
react-by-more = { $count ->
    [one] reacción de { $a }, { $b }, { $c } y { $count } más
    [many] reacción de { $a }, { $b }, { $c } y { $count } de personas más
   *[other] reacción de { $a }, { $b }, { $c } y { $count } personas más
}
react-details = Clic derecho para ver detalles

jump-present = Ir al último mensaje
jump-new = { $count ->
    [one] { $count } mensaje nuevo
    [many] { $count } de mensajes nuevos
   *[other] { $count } mensajes nuevos
}
jump-new-many = 99+ mensajes nuevos
share-choose-chat = Elige un chat al que reenviar
