### es: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Subida detenida: { $server } no aceptó nada durante { $seconds } s ({ $sent } de { $total } bytes enviados)
core-upload-stalled-received-all-bytes = Subida detenida: { $server } recibió los { $total } bytes pero no respondió en { $seconds } s
core-upload-request-failed = Falló la solicitud de subida: { $error }
core-upload-no-upload-attempts-were = No se hizo ningún intento de subida
core-upload-accepted-upload-but-blob = { $server } aceptó la subida, pero luego el archivo no se puede descargar
core-upload-no-media-server-configured = No hay ningún servidor multimedia configurado.
core-upload-accept-files = { $host } no acepta archivos { $kind }.
core-upload-refused-files-before = { $host } ya ha rechazado antes archivos de { $size }.
core-upload-today-upload-allowance-used = Ya has gastado el límite de subida de hoy en { $host } ({ $used } de { $limit }). Se renueva a medianoche (UTC).
core-upload-today-s-upload-allowance-on-is = Ya has gastado el límite de subida de hoy en { $host }. Se renueva a medianoche (UTC).
core-upload-storage-full-delete-some = Tu almacenamiento en { $host } está lleno ({ $used } de { $limit }). Elimina algunos archivos allí o usa otro servidor.
core-upload-storage-full = Tu almacenamiento en { $host } está lleno.
core-upload-allows-files-up-account = { $host } permite archivos de hasta { $limit } para tu cuenta.
core-upload-accept-file-large = { $host } no aceptará un archivo tan grande.
core-upload-accept-kind-file = { $host } no acepta este tipo de archivo.
core-upload-only-takes-uploads-from = { $host } solo admite subidas de cuentas de Vector que ya conoce. { $detail }
core-upload-rate-limiting-try-again = Demasiadas peticiones a { $host }; inténtalo de nuevo en { $seconds } s.
core-upload-is-rate-limiting-you-try-again = Demasiadas peticiones a { $host }; inténtalo de nuevo en un rato.
core-upload-out-space = { $host } se ha quedado sin espacio.
core-upload-blocked-file = { $host } ha bloqueado este archivo.
core-upload-vector-checking-time-relays = Vector está comprobando la hora con tus relés; inténtalo de nuevo en un momento.
core-upload-turn-decentralised-clock-settings = Activa el Reloj descentralizado en Ajustes, o configura el reloj de este dispositivo para que se actualice automáticamente.
core-upload-rejected-upload-signature-timestamp = { $host } rechazó la subida por la hora: puede que el reloj de este dispositivo esté mal.
core-upload-rejected-upload-authorization = { $host } no autorizó la subida ({ $detail }).
core-upload-hit-internal-error = { $host } tuvo un error interno.
core-upload-refused-vector-upload-signature = { $host } rechazó la firma de subida de Vector ({ $detail }).
core-upload-having-trouble-http = { $host } tiene problemas (HTTP { $status }).
core-upload-request-failed-short = Falló la solicitud de subida
core-upload-cancelled = Subida cancelada
core-upload-stalled = Subida detenida
core-upload-stopped-accepting-file-mid = { $host } dejó de aceptar el archivo a mitad de la subida.
core-upload-could-not-reached = No se pudo conectar con { $host }.
core-upload-altered-file-instead-storing = { $host } modificó el archivo en lugar de guardarlo.
core-upload-no-media-server-is-configured-add = No hay ningún servidor multimedia configurado. Añade uno en Ajustes → Red.
core-upload-no-media-server-accepted = Ningún servidor multimedia aceptó el archivo:
core-upload-i2p-only-media-servers = Solo I2P está activado, así que tus servidores multimedia están desactivados.
core-upload-take-uploads-from-account = { $host } no admitirá subidas de esta cuenta.
core-upload-allows-files-up = { $host } permite archivos de hasta { $bytes }.
core-upload-invalid-server-url = URL de servidor no válida: { $error }
core-upload-clock-slow = Según { $host }, el reloj de este dispositivo va atrasado { $span } aproximadamente. { $hint }
core-upload-clock-fast = Según { $host }, el reloj de este dispositivo va adelantado { $span } aproximadamente. { $hint }
core-span-seconds = { $count ->
    [one] { $count } segundo
   *[other] { $count } segundos
}
core-span-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutos
}
core-span-hours = { $count ->
    [one] { $count } hora
   *[other] { $count } horas
}
core-span-days = { $count ->
    [one] { $count } día
   *[other] { $count } días
}

core-media-server-url-cannot-empty = La URL no puede estar vacía
core-media-server-url-must-use-https = La URL debe usar https:// o http://
core-media-server-url-must-include-host = Falta el nombre del servidor en la URL
core-media-server-invalid-url = URL no válida: { $error }

core-reaction-message-reached-reaction-limit = Este mensaje ha alcanzado su límite de reacciones
core-reaction-used-all-new-reactions = Has usado todas tus reacciones nuevas en este mensaje

core-call-calls-not-available = Las llamadas no están disponibles
core-call-voice-available-platform-yet = La voz todavía no está disponible en esta plataforma
core-call-not-available-platform = No disponible en esta plataforma
core-call-not-valid-npub = Esa npub no es válida
core-call-leave-voice-channel-first = Sal primero del canal de voz
core-call-already-call = Ya estás en una llamada
core-call-no-incoming-call-accept = No hay ninguna llamada entrante
core-call-no-call = Sin llamada
core-call-they-cannot-receive-video = No puede recibir vídeo
core-call-their-vector-cannot-play = Su versión de Vector no puede reproducir tu vídeo. Una más nueva sí.
core-call-screen-recording-off-vector = La grabación de pantalla está desactivada para Vector en los Ajustes del sistema

core-voice-not-call = No estás en esta llamada
core-voice-unavailable = Voz no disponible: { $error }
core-voice-end-call-first = Termina primero tu llamada
core-voice-channel = Ese no es un canal de voz
core-voice-channel-key-hasn-arrived = La clave de este canal aún no ha llegado
core-voice-connect-channel = No puedes conectarte a este canal
core-voice-share-video-channel = No puedes compartir vídeo en este canal
core-voice-not-in-that-call = No estás en esa llamada
core-voice-moderator-muted-call = Un moderador te ha silenciado en esta llamada
core-voice-moderator-deafened-call = Un moderador te ha ensordecido en esta llamada
core-voice-video-ready-call-yet = El vídeo aún no está listo en esta llamada
core-voice-they-share-video-here = No puede compartir vídeo aquí
core-voice-no-such-channel = No existe ese canal

core-preset-one-message = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
} en un mensaje
core-preset-window = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
} en el intervalo
core-preset-trips = Se activa con { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } palabra en la lista. Se detecta
   *[other] { $count } palabras en la lista. Se detectan
} solo como palabra completa, salvo que la pongas entre *.
core-preset-link-domains = Dominios de enlaces
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } dominio bloqueado
   *[other] { $count } dominios bloqueados
}, subdominios incluidos.
core-preset-same-message-repeated = Mismo mensaje repetido
core-preset-one-account-posting-same = Una cuenta publica lo mismo una y otra vez en { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}. Se ignoran mayúsculas, puntuación y números, así que cambiarlos no sirve de nada.
core-preset-one-account-posting-the-same-thing = Una cuenta publica lo mismo una y otra vez. Se ignoran mayúsculas, puntuación y números, así que cambiarlos no sirve de nada.
core-preset-posting-too-fast = Publica demasiado rápido
core-preset-one-account-messages-counted = Mensajes de una misma cuenta en cualquier intervalo de { $seconds ->
    [one] { $seconds } segundo
   *[other] { $seconds } segundos
}, digan lo que digan.
core-preset-mass-tagging = Menciones masivas
core-preset-how-many-distinct-people = A cuántas personas DISTINTAS menciona un mensaje. Mencionar varias veces a la misma cuenta como una.
core-preset-many-accounts-one-line = Muchas cuentas, un mismo mensaje
core-preset-more-separate-accounts-posting = { $count } o más cuentas distintas publican el mismo mensaje a la vez. Así es un raid.
core-preset-join-flood = Avalancha de entradas
core-preset-more-joins-within-minutes = { $count } o más entradas en { $minutes ->
    [one] { $minutes } minuto
   *[other] { $minutes } minutos
}.
core-preset-new-account = Cuenta nueva
core-preset-joined-less-than-hours = Se unió hace menos de { $hours ->
    [one] { $hours } hora
   *[other] { $hours } horas
}.
core-preset-barely-posted = Apenas ha publicado
core-preset-posted-most = Ha publicado como máximo { $count ->
    [one] { $count } mensaje
   *[other] { $count } mensajes
}.
core-preset-someone-posts-word-from = Alguien publica una palabra de tu lista.
core-preset-words-catch = Palabras que detectar
core-preset-one-per-line-use = Una por línea. Usa *palabra* para detectarla dentro de palabras más largas.
core-preset-someone-posts-link-domain = Alguien publica un enlace a un dominio de tu lista.
core-preset-domains-block = Dominios que bloquear
core-preset-one-per-line-matches = Uno por línea. Incluye también sus subdominios.
core-preset-one-account-posting-same-thing-over-over = Una cuenta publica lo mismo una y otra vez en media hora. Se ignoran mayúsculas, puntuación y números, así que cambiarlos no sirve de nada.
core-preset-one-message-naming-crowd = Un mensaje que menciona a un montón de gente. Cuenta personas distintas, así que veinte menciones a una sola siguen siendo una persona: molesto, pero no es un raid.
core-preset-one-account-posting-faster = Una cuenta publica más rápido de lo que nadie escribe, diga lo que diga. Detecta a quien hace spam cambiando el texto lo justo para que parezca distinto cada vez.
core-preset-over-how-many-seconds = En cuántos segundos
core-preset-span-counts-within-10 = El tiempo que se tiene en cuenta. Con 10 se detecta una ráfaga; con 60, una avalancha continua.
core-preset-separate-accounts-posting-same = Cuentas distintas publican el mismo mensaje a la vez. Así es un raid.
core-preset-vector-defaults = Reglas de Vector
core-preset-raid-detection-running-here = Detección de raids, ya activa aquí. Ábrela para ver todas las reglas o guarda tu propia versión.
core-preset-swarm-fresh-accounts-posting = Un montón de cuentas nuevas publicando el mismo mensaje
core-preset-built-anti-raid-policy = Una política antiraid integrada: detecta los raids en cuanto empiezan y te avisa con una lista de sospechosos para que actúes rápido.
core-preset-what-these-rules-do = Qué hacen estas reglas
core-preset-every-rule-runs-here = Todas las reglas que se aplican aquí, en orden.
core-preset-how-much-takes-trip = Cuánto hace falta para que salte una regla y qué fiable es el resultado.
core-preset-scam-links = Enlaces fraudulentos
core-preset-blocks-link-shorteners-redirectors = Bloquea los acortadores y redirecciones que usan las estafas para esconderse.
core-preset-claim-airdrop-bit-ly = Consigue tu airdrop en bit.ly/…
core-preset-only-catches-shorteners-bundled = Solo detecta los acortadores de la lista incluida, más cualquier dominio que añadas.
core-preset-also-block-these-domains = Bloquear también estos dominios
core-preset-one-per-line-bundled = Uno por línea. La lista de acortadores incluida siempre se aplica.
core-preset-never-flag-these-domains = No marcar nunca estos dominios
core-preset-own-links-docs-anything = Tus propios enlaces, documentación, cualquier sitio de confianza.
core-preset-no-spam = Sin spam
core-preset-same-message-over-over = El mismo mensaje una y otra vez, de una cuenta o de muchas.
core-preset-same-pitch-twelve-times = El mismo anuncio, doce veces
core-preset-counts-shapes-not-words = Se fija en la forma, no en las palabras: cambiar mayúsculas, puntuación o números no ayuda a quien hace spam.
core-preset-word-filter = Filtro de palabras
core-preset-any-list-words-choose = Cualquier lista de palabras que elijas, con excepciones por canal.
core-preset-spoilers-slurs-scam-phrase = Spoilers, insultos o la típica frase de estafa
core-preset-whole-words-default-filtering = Solo palabras completas por defecto: filtrar «arte» no afecta a «parte».
core-preset-allowed-these-channels = Permitidas en estos canales
core-preset-filter-ignores-these-channels = El filtro ignora estos canales por completo.
core-preset-mass-tagging-name = Menciones masivas
core-preset-one-message-names-crowd = Un mensaje que menciona a mucha gente, no a una persona.
core-preset-post-tagging-twelve-people = Un mensaje que menciona a doce personas a la vez
core-preset-counts-distinct-people-per = Cuenta personas distintas por mensaje: mencionar veinte veces a la misma persona cuenta como una.
core-preset-announcement-channels-where-tagging = Canales de anuncios, donde lo normal es mencionar a todo el mundo.
core-preset-rate-limit = Límite de frecuencia
core-preset-too-many-messages-too = Demasiados mensajes demasiado rápido de una misma cuenta, digan lo que digan.
core-preset-twelve-messages-ten-seconds = Doce mensajes en diez segundos
core-preset-counts-messages-not-content = Cuenta mensajes, no contenido: quien escribe rápido en un canal animado puede hacerla saltar, así que mira la vista previa antes de activarla.
core-preset-start-from-scratch = Empezar desde cero
core-preset-empty-policy-name-add = Una política vacía. Ponle nombre, añade las reglas que quieras y mira la vista previa antes de ponerla en marcha.
core-preset-whatever-community-actually-needs = Lo que esta comunidad necesite de verdad
core-preset-policy-no-rules-catches = Una política sin reglas no detecta nada, y la vista previa te lo dirá.
core-preset-policy-name = Nombre de la política
core-preset-what-will-see-list = El nombre que verás en la lista.
core-preset-add-many-like-any = Añade todas las que quieras. Basta con que salte una.
core-preset-these-channels-ignored-entirely = Estos canales se ignoran por completo.
core-preset-new-policy = Política nueva
core-preset-words = Palabras
core-preset-patterns = Patrones
core-preset-rules = Reglas
core-preset-expressions = { $count ->
    [one] { $count } expresión que se compara
   *[other] { $count } expresiones que se comparan
} con cada mensaje.
core-preset-hits = { $count ->
    [one] { $count } coincidencia
   *[other] { $count } coincidencias
}
core-preset-then = { $first } y luego { $next }

core-policy-posted-same-message-other = Publicó el mismo mensaje que { $count ->
    [one] otro miembro
   *[other] { $count } miembros más
} : «{ $quoted }»
core-policy-joined-burst = Entró en una oleada de { $count }
core-policy-barely-posted = Apenas ha publicado
core-policy-repeated-one-message-times = Repitió un mensaje { $count ->
    [one] una vez
   *[other] { $count } veces
}
core-policy-posted-flagged-link = Publicó { $count ->
    [one] { $count } enlace marcado
   *[other] { $count } enlaces marcados
}
core-policy-posted-flagged-link-s = Publicó { $count ->
    [one] { $count } enlace marcado
   *[other] { $count } enlaces marcados
}: { $domains }
core-policy-used-time = Usó { $name } { $count ->
    [one] (una vez)
   *[other] ({ $count } veces)
}
core-policy-matched-rule = Coincide con la regla { $rule }
core-policy-long-standing-member = Miembro veterano
core-policy-sent-messages = Envió { $count ->
    [one] { $count } mensaje
   *[other] { $count } mensajes
} en { $seconds } s

core-raid-community-owner = Propietario de la comunidad
core-raid-holds-role = Tiene un rol
core-raid-posted-same-message-other = Publicó el mismo mensaje que { $count ->
    [one] otro miembro
   *[other] { $count } miembros más
}
core-raid-joined-last-24h = Se unió en las últimas 24 h
core-raid-never-posted = Nunca ha publicado
core-raid-only-message = Solo { $count ->
    [one] { $count } mensaje
   *[other] { $count } mensajes
}
core-raid-repeats-one-message = Repite un mismo mensaje
core-raid-long-standing-active-member = Miembro veterano y activo
core-raid-varied-conversation-history = Historial de conversación variado

core-community-svg-supported-community-icons = No se admite SVG para los iconos ni los banners de las comunidades
core-community-relay-stopped-answering = El relé dejó de responder
core-community-still-connecting-wait-moment = { $network } sigue conectándose. Espera un momento e inténtalo de nuevo.
core-community-none-community-relays-reachable = No se puede llegar a ningún relé de esta comunidad por { $network }.
core-community-no-relay-accepted-event = Ningún relé aceptó el evento
core-community-no-relay-accepted-the-event-within = Ningún relé aceptó el evento en { $seconds } s
core-community-only-community-staff-hold = Solo el equipo tiene la clave de escritura de esta comunidad; pide a un administrador que vuelva a darte el rol
core-community-already-invite-link-labeled = Ya tienes un enlace de invitación con la etiqueta «{ $label }». Elige otra etiqueta.
core-community-needs-permission = { $action } necesita el permiso { $permission }
core-community-category-needs-name = La categoría necesita un nombre
core-community-holds-most-categories = Una comunidad admite como máximo { $max } categorías
core-community-no-room-another-category = No caben más categorías
core-community-no-room-between-those = No hay sitio entre esas categorías
core-community-no-room-between-those-channels = No hay sitio entre esos canales
core-community-category-sets-own-permissions = Esta categoría tiene sus propios permisos, así que para meter un canal en ella hace falta Gestionar roles
core-community-duplicate-private-channel-read = No puedes duplicar un canal privado que no puedes leer
core-community-channel-permissions-set-above = Este canal tiene permisos definidos por encima de tus roles, así que solo alguien por encima de ti puede duplicarlo
core-community-channel-made-but-not = El canal se creó, pero no todo se copió en él: { $error }
core-community-no-room-order-these = No hay sitio para ordenarlos así
core-community-making-channel-private-needs = Para hacer privado un canal, la comunidad tiene que usar los roles nuevos
core-community-only-edit-private-channel = Solo puedes editar un canal privado que puedas leer
core-community-turn-view-channel-back = Vuelve a activar «Ver canal» para todos antes de hacer público este canal
core-community-channel-public-every-member = El canal es público: todos los miembros ya lo leen
core-community-channel-is-public-every-member-already = El canal es público: todos los miembros ya lo leen
core-community-not-authorized-manage-channel = No tienes permiso para gestionar el acceso a este canal
core-community-channel-no-permission-less = Este canal no tiene ningún rol que solo dé acceso
core-community-channel-public-there-no = El canal es público: no hay acceso que quitar
core-community-owner-supreme-cannot-removed = No se puede expulsar al propietario
core-community-channel-access-role-not = El rol de acceso de este canal aún no ha llegado; inténtalo de nuevo cuando los relés lo envíen
core-community-we-hold-no-key = No tenemos la clave de este canal, así que no podemos renovarla
core-community-roster-read-whole-no = No se pudo leer la lista completa de miembros, así que aún no se ha renovado la clave de ningún canal
core-community-the-roster-couldn-t-be-read = No se pudo leer la lista completa de miembros, así que aún no se ha renovado la clave de ningún canal; se volverá a intentar en la próxima sincronización
core-community-too-many-invite-links = Hay demasiados enlaces de invitación para sincronizar: revoca algunos o espera a que caduquen
core-community-private-channel-key-not = La clave de este canal privado aún no ha llegado
core-community-copy-invite-list-read = No se pudo leer una copia de tu lista de invitaciones, así que no se sobrescribirá: { $error }
core-community-channel-pins-sealed-under = Los mensajes fijados de este canal están cifrados con una clave que no tienes; si fijas uno, se borrarán
core-community-channel-already-holds-pins = Este canal ya tiene { $max } mensajes fijados; desfija uno primero
core-dm-already-holds-pins = Este chat ya tiene { $max } mensajes fijados. Desfija uno primero.
core-community-message-not-found-device = El mensaje no está en el historial de este dispositivo
core-community-message-wrap-no-longer = Los relés de esta comunidad ya no conservan el original de este mensaje
core-community-message-from-key-epoch = Ese mensaje usa una clave antigua que este dispositivo ya no tiene
core-community-message-seal-form-cannot = Los mensajes de este tipo no se pueden fijar
core-community-message-proof-did-not = No se pudo verificar la autenticidad de este mensaje
core-community-message-from-root-epoch = Ese mensaje usa una clave antigua de la comunidad que este dispositivo ya no tiene
core-community-no-invite-list-found = No se encontró ninguna invitación que revocar
core-community-control-plane-read-whole = No se pudo leer por completo la configuración de la comunidad
core-community-invite-expired = Esta invitación ha caducado
core-community-invite-link-been-revoked = Este enlace de invitación se ha revocado
core-community-invite-bundle-not-found = No se encontró la invitación en los relés
core-community-timed-out-here-until = Estás en aislamiento temporal aquí hasta: { $time }
core-community-not-authorized-kick-member = No tienes permiso para expulsar a este miembro
core-community-only-time-out-members = Solo puedes aislar temporalmente a miembros por debajo de ti, con el permiso Aislar temporalmente a miembros
core-community-nickname-hold-line-breaks = Un apodo no puede contener saltos de línea ni caracteres de control
core-community-nickname-most-characters = Un apodo puede tener como máximo { $max } caracteres
core-community-change-nickname-here = No puedes cambiar tu apodo aquí
core-community-only-change-nicknames-members = Solo puedes cambiar los apodos de miembros por debajo de ti, con el permiso Gestionar apodos
core-community-do-not-outrank-member = No estás por encima de este miembro
core-community-rescuing-stranded-members-requires = Para recuperar a miembros que se quedaron atrás hay que poder renovar claves (propietario o permiso Banear miembros)
core-community-rescue-requires-split-community = Esta comunidad no necesita recuperación (falta la clave de control)
core-community-dissolved-accepts-no-new = Esta comunidad está disuelta y ya no admite acciones de moderación
core-community-hide-message-channel = No puedes ocultar ese mensaje en este canal
core-community-hide-system-channel = No puedes ocultar mensajes del sistema en este canal
core-community-only-owner-dissolve-community = Solo el propietario puede disolver una comunidad
core-community-been-dissolved-cannot-founded = Esta comunidad está disuelta; no se pueden renovar sus claves
core-community-founding-requires-ban-permission = Para renovar las claves de la comunidad necesitas el permiso Banear miembros y estar por encima de todos los miembros expulsados
core-community-control-plane-too-deep = Ahora mismo no se puede leer toda la configuración de la comunidad; se ha parado la renovación de claves para no dejar a nadie fuera.
core-community-do-member = No puedes hacer eso con este miembro
core-community-move-them-voice-channel = Mover a un canal de voz
core-community-banned-from-community = Estás baneado de esta comunidad
core-community-fragment-would-not-open = No se pudo abrir un fragmento, y podría ser la copia más reciente: no se escribirá nada
core-community-no-relay-we-write = No respondió ninguno de los relés en los que escribimos
core-community-hold-fragments-refusing-rewrite = Solo tenemos { $count } de { $total } fragmentos; no se reescribirá nada hasta tenerlos todos
core-community-tombstone-published-but-relays = Se publicó el aviso de disolución, pero no aparece en los relés
core-community-admin-rights-synced-device = Tus permisos de administrador aún no están sincronizados en este dispositivo: vuelve a abrir la comunidad e inténtalo de nuevo
core-community-founded-mid-action-epoch = Las claves de la comunidad se renovaron a mitad de la acción (época { $old } -> { $new }); inténtalo de nuevo
core-community-hold-community-staff-write = No tienes la clave de escritura del equipo de esta comunidad, así que aún no puedes nombrar a nadie del equipo
core-community-held-staff-write-key = La clave de escritura del equipo guardada aquí está dañada; vuelve a sincronizar antes de nombrar a alguien
core-community-only-community-owner-grant = Solo el propietario de la comunidad puede dar @admin
core-community-only-community-owner-revoke = Solo el propietario de la comunidad puede quitar @admin
core-community-managing-roles-needs-manage = Para gestionar roles hace falta el permiso Gestionar roles
core-community-role-current-state-could = No se pudo obtener el estado actual de este rol; inténtalo de nuevo cuando respondan los relés
core-community-holds-most-roles = Una comunidad admite como máximo { $max } roles
core-community-there-no-room-beneath = No hay sitio debajo de tu rol para otro más; reordena primero los roles
core-community-give-role-permissions-hold = No puedes dar a un rol permisos que no tienes
core-community-only-edit-roles-beneath = Solo puedes editar roles por debajo del tuyo
core-community-role-channel-changed-once = El canal de un rol no se puede cambiar después de crearlo
core-community-move-permissions-hold = No puedes mover «{ $role }»: tiene permisos que no tienes
core-community-still-uses-legacy-roster = Esta comunidad aún usa el sistema de roles antiguo
core-community-roles-read-try-again = No se pudieron leer los roles de la comunidad; inténtalo de nuevo
core-community-no-room-left-bottom = No queda sitio al final; reordena primero los roles
core-community-only-move-roles-beneath = Solo puedes mover roles por debajo del tuyo, y siempre a una posición por debajo del tuyo
core-community-no-room-between-those-roles-move = No hay sitio entre esos roles; mueve primero uno de los de al lado
core-community-moving-there-would-take = Si mueves «{ $role }» ahí, lo perderían miembros a los que no se lo puedes dar
core-community-only-delete-roles-beneath = Solo puedes eliminar roles por debajo del tuyo
core-community-give-everyone-permissions-hold = No puedes dar a todos permisos que tú no tienes
core-community-only-channel-permissions-set = Solo se pueden definir por canal los permisos de canal
core-community-no-such-channel-category = No existe ese canal o categoría
core-community-owner-holds-every-permission = El propietario tiene todos los permisos en todas partes
core-community-only-set-permissions-hold = Solo puedes definir permisos que tengas, y solo para roles y miembros por debajo de ti
core-community-syncing-swaps-permissions-set = Al sincronizar cambiarían permisos que no puedes definir; pídeselo a alguien que pueda
core-community-change-who-see-private = No puedes cambiar quién ve este canal privado porque tú tampoco tienes acceso.
core-community-device-hold-channel-key = Este dispositivo no tiene la clave de ese canal
core-community-active-signer-account = El firmante activo es de otra cuenta
core-community-roster-read-whole-no-key-delivered = No se pudo leer la lista completa de miembros; no se entregó ninguna clave
core-community-only-owner-moves-community = Solo el propietario puede pasar la comunidad a los roles nuevos
core-community-already-uses-new-roles = Esta comunidad ya usa los roles nuevos
core-community-moves-new-roles-most = Para pasar a los roles nuevos, la comunidad puede tener como máximo { $max } canales
core-community-too-many-roles-carry = Hay demasiados roles para trasladarlos
core-community-the-control-plane-couldn-t-be = No se pudo leer toda la configuración de la comunidad; no se ha cambiado nada
core-community-member-holds-permissions-their = Este miembro tiene permisos que tú no tienes, así que sus decisiones no se pueden conservar; pídeselo a alguien que los tenga

core-community-member-decided-more-than = Este miembro tomó más decisiones de las que caben en un registro; no se ha cambiado nada
core-community-member-earlier-record-being = Los relés no devuelven el registro anterior de este miembro; no se ha cambiado nada, inténtalo de nuevo en un rato
core-community-only-owner-sets-owner = Solo el propietario define los roles del propietario
core-community-owner-holds-roles-only = El propietario solo puede tener roles si la comunidad usa los roles nuevos
core-community-only-change-roles-members = Solo puedes cambiar los roles de miembros por debajo de ti
core-community-grant-beneath-own-role = No puedes dar «{ $role }»: no está por debajo de tu rol
core-community-remove-beneath-own-role = No puedes quitar «{ $role }»: no está por debajo de tu rol
core-community-member-holds-most-roles = Un miembro puede tener como máximo { $max } roles
core-community-give-opens-access-someone = No puedes dar { $what }: abriría { $channels }, y tú no tienes acceso. Que lo haga alguien con acceso o consíguelo tú primero.
core-community-member-current-grant-could = No se pudieron obtener los roles actuales de este miembro; inténtalo de nuevo cuando respondan los relés
core-community-editing-banlist-needs-ban = Para editar la lista de baneos hace falta el permiso Banear miembros
core-community-you-do-not-outrank-a-member = No estás por encima de uno de los miembros que quieres banear
core-community-private-channel-details-sealed = Los datos de este canal privado están cifrados con una clave que este dispositivo no tiene
core-community-history-read-full-try = No se pudo leer el historial de esta comunidad por completo; inténtalo de nuevo en un momento

core-move-relay-address = { $address } no es una dirección de relé
core-move-community-needs-least-one = Una comunidad necesita al menos un relé
core-move-community-lists-most-relays = Una comunidad puede tener como máximo { $max } relés
core-move-answer = { $relay } no respondió
core-move-account-changed-during-move = Se cambió de cuenta durante el traslado
core-move-accept-which-concord-community = { $relay } no acepta { $what }, algo imprescindible en una comunidad de Concord, así que no se ha cambiado nada. Respuesta: { $error }
core-move-rate-limiting-check-relay = Estaba limitando las peticiones de la comprobación, y un relé que pierde lo que acepta cuando va cargado perdería mensajes de esta comunidad en los momentos de más actividad.
core-move-said-saved-test-but = { $relay } dijo que había guardado una prueba ({ $what }), pero no la devuelve, así que no se ha cambiado nada.{ $load }
core-move-only-reached-over-device = Solo se puede llegar a { $relay } por { $kind }, y este dispositivo no está usando { $kind } ahora mismo, así que no se pudo comprobar y no se ha cambiado nada.
core-move-checking = Comprobando { $relay }
core-move-checking-relays = Comprobando { $count ->
    [one] { $count } relé
   *[other] { $count } relés
}
core-move-copying-message-history-far = Copiando el historial de mensajes ({ $count } hasta ahora)
core-move-refused-some-message-history = { $relay } rechazó parte del historial de mensajes ({ $error })
core-move-catching-up-anything-posted = Poniéndose al día con lo publicado mientras tanto
core-move-channel-histories-read-whole = No se pudo leer completo { $count ->
    [one] { $count } historial de canal
   *[other] { $count } historiales de canales
} en los relés antiguos, así que en los nuevos puede faltar algún mensaje antiguo
core-move-reading-community-from-relays = Leyendo la comunidad desde sus relés
core-move-none-relays-could-read = No se pudo leer ninguno de sus relés
core-move-read-end = No se pudo leer { $relay } hasta el final
core-move-read-whole = No se pudo leer completo
core-move-community-rules-read-full = Las reglas de esta comunidad no se pudieron leer por completo ({ $error }), así que no se cambió nada.
core-move-parts-community-history-read = No se pudo leer por completo { $count ->
    [one] { $count } parte
   *[other] { $count } partes
} del historial de la comunidad en los relés antiguos
core-move-copying-community-structure = Copiando la estructura de la comunidad
core-move-accept-all-community-events = { $relay } no aceptó todos los eventos de la comunidad, así que no se cambió nada. Respuesta: { $error }
core-move-confirming-holds = Confirmando que { $relay } lo tiene todo
core-move-accepted-community-events-but = { $relay } aceptó los eventos de la comunidad, pero no los devuelve todos, así que no se ha cambiado nada.
core-move-announcing-move = Anunciando el traslado
core-move-community-no-longer-held = Ya no tienes esta comunidad en este dispositivo
core-move-community-relays-changed-while = Los relés de la comunidad cambiaron mientras se hacía este traslado, así que no se anunció nada; inténtalo de nuevo
core-move-none-current-relays-took = Ninguno de los relés actuales aceptó el anuncio, así que los miembros no se enterarían del traslado; no se ha cambiado nada ({ $error })
core-move-take-announcement = { $relay } no aceptó el anuncio ({ $error })
core-move-updating-community-list = Actualizando tu lista de comunidades

core-channel-join-calls-channel = No puedes unirte a llamadas en este canal
core-channel-only-channel-writers-post = Solo pueden publicar aquí quienes tienen permiso para escribir en este canal

core-crypto-account-changed-before-write = Se cambió de cuenta antes de guardar esto; su clave ya no está desbloqueada
core-crypto-decryption-failed-wrong-key = Falló el descifrado (clave incorrecta o datos dañados)
core-crypto-account-key-derivation-from = La clave de esta cuenta la creó una versión más nueva de Vector; actualiza para desbloquearla
core-crypto-account-key-derivation-record = Los datos de desbloqueo de esta cuenta están dañados
core-crypto-account-encryption-changed-while = El cifrado de esta cuenta cambió durante el desbloqueo; vuelve a introducir tu PIN
core-crypto-incorrect-password = Contraseña incorrecta
core-crypto-encryption-failed = Falló el cifrado: { $error }
core-crypto-file-too-large-encrypt = Archivo demasiado grande para cifrarlo como un solo adjunto (más de 64 GiB)
core-crypto-refusing-download-name-outside = Se rechazó un nombre de archivo que apuntaba fuera de la carpeta de descargas
core-crypto-file-changed-while-being = El archivo cambió mientras se enviaba. Vuelve a adjuntarlo para enviarlo.

core-delete-account-changed-before-deletion = La cuenta cambió antes de firmar la eliminación

core-emoji-pack-not-found-any = Paquete no encontrado en ningún relé
core-emoji-equip-most-packs-remove = Puedes tener activos como máximo { $max } paquetes. Quita uno para añadir otro.
core-emoji-pack-hold-most-emojis = Un paquete puede contener como máximo { $max } emojis.
core-emoji-cannot-delete-pack-own = No puedes eliminar un paquete que no es tuyo
core-emoji-account-swapped-during-reorder = La cuenta cambió durante la reordenación: se canceló

core-send-too-large-send-once = Demasiado grande para enviar: { $size } una vez cifrado, los relés aceptan como máximo 64 KB
core-send-read-file = No se pudo leer el archivo: { $error }
core-send-upload-failed = No se pudo subir
core-send-upload-failed-error = Falló la subida: { $error }
core-send-no-relay-accepted-message = Ningún relé aceptó el mensaje.
core-send-failed-send-dm-after = No se pudo enviar el mensaje directo tras { $max } intentos (ningún relé lo aceptó)
core-send-invalid-npub = npub no válida: { $error }

core-i2p-service-port-i2p-sam = El servicio del puerto { $port } no es un puente SAM de I2P.
core-i2p-sam-port = SAM { $version } en el puerto { $port }
core-i2p-not-answering = No responde
core-i2p-building = Construyendo… { $seconds } s
core-i2p-off-i2p-only = Desactivado (Solo I2P)
core-i2p-no-outproxy-answering = Ningún outproxy responde
core-i2p-through = A través de { $name }
core-i2p-not-used-yet = Aún sin usar
core-i2p-reach-i2p-router-127 = No se encuentra tu router I2P en 127.0.0.1:{ $port }.
core-i2p-router-open-session = Tu router no pudo abrir una sesión: { $error }
core-i2p-lost-i2p-session-reconnecting = Se perdió la sesión de I2P. Volviendo a conectar.
core-i2p-refused-port = Puerto { $port } rechazado ({ $code })
core-i2p-busy = Ocupado ({ $code })
core-i2p-router-closed-session = El router cerró la sesión
core-i2p-router-closed-connection = El router cerró la conexión
core-i2p-no-router-answered-port = Ningún router respondió en el puerto { $port }
core-i2p-found-router-sam = Se encontró un router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Ningún router respondió en este puerto.
core-i2p-port-sam-bridge = Este puerto no es un puente SAM.
core-i2p-router-asks-sam-username = Tu router pide un usuario y una contraseña de SAM.
core-i2p-router-turned-down-sam = Tu router rechazó el usuario o la contraseña de SAM.
core-i2p-router-sam-too-old = El SAM de tu router es demasiado antiguo. Vector necesita la versión 3.2 o posterior.
core-i2p-router-speaks-sam-vector = Tu router usa SAM { $version }. Vector necesita la versión 3.2 o posterior.
core-i2p-looking = Buscando…
core-i2p-tunnels = Túneles
core-i2p-ready = Listo
core-i2p-waiting = Esperando…

core-image-svg-images-supported-use = No se admiten imágenes SVG; usa PNG, JPEG, GIF o WebP
core-image-not-image-vector-read = No es una imagen que Vector pueda leer (PNG, JPEG, GIF o WebP)
core-image-read-strip-metadata = No se pudo leer este { $format } para quitarle los metadatos
core-image-x-too-many-pixels = Esta imagen es de { $width }x{ $height }: demasiados píxeles para recodificarla
core-image-brought-under-kb = Esta imagen no se puede reducir a menos de { $size } KB
core-image-gif-declares-x-canvas = Este GIF mide { $width }x{ $height }; el máximo es 4096x4096

core-inbox-i2p-only-their-inbox = Solo I2P está activado, así que sus relés de bandeja de entrada están desactivados.
core-inbox-their-inbox-relays-only = Sus relés de bandeja de entrada solo son accesibles mediante { $network }.
core-inbox-none-their-inbox-relays = Ninguno de sus relés de bandeja de entrada es accesible en esta red.
core-inbox-i2p-only-vector-find = Solo I2P está activado, así que Vector no puede encontrar sus relés de bandeja de entrada.
core-inbox-vector-find-their-inbox = Vector no puede encontrar sus relés de bandeja de entrada en esta red.

core-app-dms-no-per-message = Los mensajes directos no pueden caducar por separado
core-app-only-own-author-withdraw = Una reacción solo la puede quitar quien la puso
core-app-empty-image-file = Archivo de imagen vacío
core-app-no-blossom-servers-configured = No hay servidores Blossom configurados
core-app-not-vector-invite-link = No es un enlace de invitación de Vector
core-app-community-been-dissolved-invite = Esta comunidad se ha disuelto y se ha eliminado la invitación
core-app-npub-hex-pubkey = { $bot } no es una npub ni una clave pública hexadecimal
core-app-empty-file = Archivo vacío
core-app-community-been-dissolved = Esta comunidad se ha disuelto
core-app-reacted-message-not-found = No se encontró el mensaje al que reaccionaste
core-app-message-not-found-already = Mensaje no encontrado (¿ya eliminado?)
core-app-no-such-channel-community = No existe ese canal en esta comunidad
core-app-private-channel-no-key = Este canal privado aún no tiene clave (esperando a recibir la nueva)
core-app-moderation-tools-require-concord = Las herramientas de moderación requieren una comunidad Concord v2
core-app-policies-require-concord-v2 = Las políticas requieren una comunidad Concord v2
core-app-policy-exceeds-maximum-document = La política es demasiado grande
core-app-none-relays-answered = Ninguno de tus relés respondió
core-app-founding-requires-concord-v2 = Para renovar las claves hace falta una comunidad Concord v2
core-app-kicking-requires-concord-v2 = Para expulsar hace falta una comunidad Concord v2
core-app-pins-only-available-concord = Los mensajes fijados solo están disponibles en comunidades Concord v2
core-app-message-not-pinned = Ese mensaje no está fijado
core-app-pin-carries-no-attachment = Este mensaje fijado no tiene adjunto
core-app-roles-need-concord-v2 = Los roles requieren una comunidad Concord v2
core-app-new-roles-channel-access = Con los roles nuevos, el acceso se configura en el propio canal
core-app-needs-concord-v2-community = Esto requiere una comunidad Concord v2
core-app-rescuing-requires-concord-v2 = Para recuperar miembros hace falta una comunidad Concord v2
core-app-community-image-url-refused = URL de imagen de la comunidad rechazada: { $error }
core-app-community-image-too-large = Imagen de la comunidad demasiado grande
core-app-community-image-failed-integrity = La imagen de la comunidad está dañada o ha sido modificada
core-app-relay-address = { $relay } no es una dirección de relé
core-app-voice-relay-https-address = { $relay }: un relé de voz es una dirección https://
core-app-most-voice-relays = Como máximo { $max } relés de voz
core-app-join-leave-messages-go = Los mensajes de entrada y salida van a un canal de chat
core-app-new-members-start-public = Los miembros nuevos empiezan en un canal público de texto o de foro
core-app-send-uncompressed-share = { $error }; envíalo sin comprimir para compartirlo tal cual
core-app-invalid-nsec = nsec no válida: { $error }

core-media-file-changed-while-being = El archivo cambió mientras se movía
core-media-keep-file = No se pudo conservar el archivo: { $error }

core-net-only-http-urls-allowed = Solo se permiten URL HTTP(S)
core-net-private-internal-ip-addresses = No se permiten direcciones IP privadas o internas
core-net-local-hostnames-not-allowed = No se permiten nombres de host locales
core-net-vector-open-local-proxy = Vector no pudo abrir su proxy local.
core-net-network-changed = La red cambió.

core-embed-not-post-article-video = No es una referencia a una publicación, artículo o vídeo
core-embed-not-found-any-relay = No encontrado en ningún relé
core-embed-repost-say-what-reposted = Esta republicación no indica qué republicó
core-embed-reposted-post-wasn-found = No se encontró la publicación republicada
core-embed-unsupported-nostr-event-kind = Evento de Nostr no compatible (tipo { $kind })

core-notify-sent-message = Envió un mensaje
core-notify-sent-you-a-message = Te envió un mensaje
core-notify-new-message = Nuevo mensaje
core-notify-received-message = Has recibido un mensaje

core-pins-pin-up-chats-unpin = Puedes fijar hasta { $max } chats; desfija uno primero
core-pins-chat-not-pinned = Ese chat no está fijado

core-profile-relays-one-vector-read = Vector no puede leer el perfil que tienes en los relés, así que se dejó como estaba
core-profile-find-profile-relays = No se encontró tu perfil en tus relés
core-profile-read-profile-from-relays = No se pudo leer tu perfil en tus relés

core-rail-arranged-newer-version-vector = Esta barra la organizó una versión más nueva de Vector
core-rail-holds-most-folders = Una barra admite como máximo { $max } carpetas
core-rail-no-such-folder = No existe esa carpeta
core-rail-no-such-row = No existe esa fila
core-rail-no-such-community = No existe esa comunidad

core-download-file-exceeds-maximum-download = El archivo supera el tamaño máximo de descarga
core-download-cancelled = Descarga cancelada
core-download-failed-prepare-download = No se pudo preparar la descarga
core-download-failed-save-download = No se pudo guardar la descarga

core-expiry-message-already-expired = Ese mensaje ya ha caducado

core-signer-network-changed-try-again = La red cambió. Inténtalo de nuevo.
core-signer-connected-yet = Tu firmante aún no está conectado.
core-signer-invalid-bunker-url = URL de bunker no válida: { $error }

core-start-pinned = Eso no se puede anclar
core-start-pins-were-arranged-newer = Tus elementos anclados los organizó una versión más nueva de Vector; actualiza para cambiarlos
core-start-holds-up-pins = Inicio admite hasta { $max } elementos anclados

core-sync-archive-full-chats = El archivo está lleno ({ $max } chats)
core-sync-still-syncing-settings-try = Aún se están sincronizando tus ajustes; inténtalo de nuevo en un momento
core-sync-list-full-would-no = Esta lista está llena

core-tor-exit-timed-out-reaching = El nodo de salida de Tor tardó demasiado en llegar a este servidor.
core-tor-timed-out-building-path = Tor tardó demasiado en crear un circuito. Inténtalo de nuevo.
core-tor-server-refused-connection-from = Este servidor rechazó la conexión desde Tor.
core-tor-no-tor-exit-allows = Ningún nodo de salida de Tor permite este puerto.
core-tor-exit-find-server = El nodo de salida de Tor no pudo encontrar este servidor.
core-tor-exit-reach-server = El nodo de salida de Tor no pudo conectar con este servidor.
core-tor-server-closed-connection = Este servidor cerró la conexión.
core-tor-relays-busy-try-again = Los relés de Tor están ocupados. Inténtalo de nuevo.
core-tor-onion-service-found = No se encuentra este servicio onion.
core-tor-onion-service-online-right = Este servicio onion no está en línea ahora mismo.
core-tor-reach-onion-service = No se pudo conectar con este servicio onion.
core-tor-onion-service-answered-incorrectly = Este servicio onion respondió de forma incorrecta.
core-tor-onion-service-needs-key = Este servicio onion necesita una clave que Vector no tiene.
core-tor-onion-address-valid = Esa dirección onion no es válida.
core-tor-reach-server = Tor no pudo conectar con este servidor.
core-tor-needs-data-directories = Tor necesita sus directorios de datos.
core-tor-timed-out-after = Tor no respondió en { $seconds } s.
core-tor-closed-connection = Tor cerró la conexión.
core-tor-program-port-tor = El programa de este puerto no es Tor.
core-tor-refused-vector-connection = Tor rechazó la conexión de Vector.
core-tor-answered-incorrectly = Tor respondió de forma incorrecta.
core-tor-exit-policy-refused-connection = La política de salida de Tor rechazó esta conexión.
core-tor-exit-reach-server-network = El nodo de salida de Tor no pudo llegar a la red de este servidor.
core-tor-onion-service-descriptor-invalid = El descriptor de este servicio onion no es válido.
core-tor-waiting-tor-port-open = Esperando a Tor en el puerto { $port }. Abre Tor Browser o inicia tor.
core-tor-waiting-tor-open-tor = Esperando a Tor. Abre Tor Browser o inicia tor.
core-tor-vector-built-without-tor = Vector se compiló sin la función `tor`.
core-tor-install-via-brew-install = Instálalo con `brew install obfs4proxy`.
core-tor-install-via-apt-install = Instálalo con `apt install obfs4proxy` (o el gestor de paquetes de tu distribución).
core-tor-download-obfs4proxy-exe-from = Descarga `obfs4proxy.exe` de torproject.org y añádelo al PATH.
core-tor-obfs4-supported-android-yet = Obfs4 aún no es compatible con Android.
core-tor-install-obfs4proxy-platform-add = Instala `obfs4proxy` para tu plataforma y añádelo al PATH.
core-tor-obfs4-bridges-configured-but = Hay puentes obfs4 configurados, pero no se encontró `obfs4proxy` (ni `lyrebird`). { $hint }
core-tor-not-running = Tor no está en ejecución

core-transfer-code-look-right-number = Ese código no parece correcto. Es un número y tres palabras, como 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» no es una de las palabras del código. Revisa la ortografía.
core-transfer-account-no-key-device = Esta cuenta no tiene en este dispositivo ninguna clave que transferir
core-transfer-newer-transfer-replaced-one = Una transferencia más reciente reemplazó a esta
core-transfer-no-transfer-running = No hay ninguna transferencia en curso
core-transfer-codes-match-check-code = Los códigos no coincidían. Revisa el código e inténtalo de nuevo.
core-transfer-another-device-tried-use = Otro dispositivo intentó usar este código, así que la transferencia se detuvo. Empieza de nuevo con un código nuevo.
core-transfer-both-devices-signed-new = Los dos dispositivos ya tienen la sesión iniciada. En el dispositivo nuevo, elige Iniciar sesión con otro dispositivo en la pantalla de inicio.
core-transfer-neither-device-signed-signed = Ninguno de los dos dispositivos tiene la sesión iniciada. En el que ya usas con tu cuenta, abre Ajustes y elige Iniciar sesión en otro dispositivo.
core-transfer-other-device-running-different = El otro dispositivo usa una versión distinta de Vector. Actualiza ambos e inténtalo de nuevo.
core-transfer-declined-other-device = Rechazaste la transferencia en tu otro dispositivo.
core-transfer-account-arrive-intact-nothing = La cuenta no llegó completa, así que no se guardó nada. Inténtalo de nuevo.
core-transfer-number-entered-wrong-too = Se introdujo mal el número demasiadas veces. Empieza de nuevo.
core-transfer-something-went-wrong-between = Algo salió mal entre los dispositivos. Inténtalo de nuevo.
core-transfer-both-devices-same-side = Los dos dispositivos hacen lo mismo. Uno debe tener la sesión iniciada y el otro ser el nuevo.
core-transfer-the-number-was-entered-wrong-too = En tu otro dispositivo se introdujo mal el número demasiadas veces. Empieza de nuevo.
core-transfer-other-device-stopped-waiting = Tu otro dispositivo dejó de esperar. Empieza de nuevo.
core-transfer-cancelled-other-device = Se canceló la transferencia en tu otro dispositivo.
core-transfer-lost-connection-relays-check = Se perdió la conexión con los relés. Revisa tu conexión y que el reloj del dispositivo sea correcto.
core-transfer-nothing-happened-while-transfer = No pasó nada durante un rato, así que la transferencia se detuvo. Empieza de nuevo cuando quieras.
core-transfer-code-expired-start-again = El código caducó. Empieza de nuevo para obtener otro.
core-transfer-reach-relays-check-connection = No se pudo conectar con los relés. Revisa tu conexión e inténtalo de nuevo.

core-network-valid-server-address = Esa no es una dirección de servidor válida.
core-network-enter-b32-i2p-address = Introduce una dirección .b32.i2p.
core-network-enter-onion-address = Introduce una dirección .onion.
core-network-addresses-supported-yet = Las direcciones { $kind } aún no son compatibles.
core-network-already-running = Ya hay una red en marcha.
core-network-add-up-8-outproxies = Puedes añadir hasta 8 outproxies.
core-network-enter-name-up-32 = Introduce un nombre de hasta 32 caracteres.
core-network-enter-b32-i2p-i2p = Introduce una dirección .b32.i2p o .i2p.
core-network-outproxy-already-list = Este outproxy ya está en la lista.
core-network-keep-one-outproxy-turn = Deja un outproxy activado o activa Solo I2P.
core-network-save-applies-until-vector = No se pudo guardar. Se aplica hasta que Vector se reinicie.
core-network-vector-still-connecting = Vector sigue conectándose.
core-network-still-connecting = { $network } sigue conectándose.
core-network-cant-reach-tor = No se puede conectar con Tor en 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Este nombre I2P no está en la libreta de direcciones de tu router. Usa su dirección .b32.i2p.
core-network-i2p-address-online-right = Esta dirección I2P no está en línea ahora mismo.
core-network-outproxy-reach-server = El outproxy { $name } no pudo conectar con este servidor.
core-network-no-outproxy-here-allows = Ningún outproxy de aquí permite el puerto { $port }.
core-network-timed-out = Tiempo de espera agotado.
core-network-use-wss-ws-i2p = Usa wss://, o ws:// para una dirección .i2p o .onion.
core-network-relay-url-must-include = Falta el nombre del servidor en la URL del relé
core-network-server-only-reachable-over = Este servidor solo es accesible mediante { $network }.
core-network-vector-reach-addresses-yet = Vector aún no puede conectar con direcciones de { $network }.
core-network-i2p-only-server-off = Solo I2P está activado, así que este servidor está desactivado.
core-network-i2p-reach-bare-ip = I2P no puede conectar con una dirección IP.
core-network-local-addresses-reachable-over = Las direcciones locales no son accesibles mediante I2P.
core-network-blocked = Bloqueado: { $detail }
core-network-inside = Dentro de { $network }
core-network-through-onion-address = A través de su dirección onion
core-network-through-i2p-address = A través de su dirección I2P
core-network-through-tor = A través de Tor
core-network-through-outproxy = A través del outproxy { $name }
core-network-through-an-outproxy = A través de un outproxy
core-network-build-include = Esta versión no incluye { $network }.
core-network-look-up-i2p-only = No se puede consultar en modo Solo I2P.
core-network-relay-no-onion-address = Este relé no indica ninguna dirección onion.
core-network-relay-no-i2p-address = Este relé no indica ninguna dirección I2P.
core-network-relay-onion-address = Este relé indica una dirección onion.
core-network-relay-i2p-address = Este relé indica una dirección I2P.
core-network-checked-serves = Comprobado. Lleva a { $host }.
core-network-address-serve-vector-use = Esta dirección no lleva a { $host }. Vector no la usará.
core-network-connect-check-address = Conéctate a { $network } para comprobar esta dirección.
core-network-server-no-onion-address = Este servidor aún no tiene dirección onion.
core-network-server-no-i2p-address = Este servidor aún no tiene dirección I2P.
core-network-cancelled = Cancelado.

core-wallpaper-image-too-large-mb = La imagen es demasiado grande ({ $size } MB). Los fondos de pantalla admiten un máximo de { $max } MB.
core-wallpaper-wallpapers-must-image-files = Los fondos de pantalla deben ser archivos de imagen.
core-wallpaper-svg-too-complex-use = Ese SVG es demasiado complejo para usarlo como fondo de pantalla.
core-wallpaper-no-wallpaper-preview-publish = No hay vista previa de fondo que publicar. Elige primero una imagen.
core-wallpaper-upload-failed = No se pudo subir el fondo de pantalla: { $error }
core-wallpaper-send-wallpaper-check-relays = No se pudo enviar el fondo de pantalla. Comprueba que los relés que compartes con tu contacto sean accesibles e inténtalo de nuevo. ({ $error })
core-wallpaper-download-failed = Falló la descarga del fondo de pantalla: { $error }
core-wallpaper-remove-wallpaper-check-relays = No se pudo quitar el fondo de pantalla. Comprueba que los relés que compartes con tu contacto sean accesibles e inténtalo de nuevo. ({ $error })

core-permission-read-clipboard = Leer el portapapeles
core-permission-write-clipboard = Escribir en el portapapeles
core-permission-autoplay-media = Reproducción automática
core-permission-screen-capture = Captura de pantalla
core-permission-midi-devices = Dispositivos MIDI
core-permission-keep-screen = Mantener pantalla encendida
core-permission-speaker-selection = Selección de altavoz
core-permission-light-sensor = Sensor de luz
core-permission-access-microphone-voice-chat = Acceder a tu micrófono para chat de voz o grabación
core-permission-access-camera-video-calls = Acceder a tu cámara para videollamadas o fotos
core-permission-access-device-location = Acceder a la ubicación de tu dispositivo
core-permission-read-text-from-clipboard = Leer texto de tu portapapeles
core-permission-copy-text-clipboard = Copiar texto a tu portapapeles
core-permission-enter-fullscreen-mode = Entrar en modo de pantalla completa
core-permission-automatically-play-audio-video = Reproducir audio y vídeo automáticamente
core-permission-capture-screen-window = Capturar tu pantalla o ventana
core-permission-connect-midi-instruments-controllers = Conectarse a instrumentos y controladores MIDI
core-permission-play-video-floating-window = Reproducir vídeo en una ventana flotante
core-permission-prevent-screen-from-sleeping = Evitar que tu pantalla se apague
core-permission-choose-which-speaker-use = Elegir qué altavoz usar para el audio
core-permission-detect-device-acceleration-movement = Detectar la aceleración y el movimiento del dispositivo
core-permission-detect-device-rotation-orientation = Detectar la rotación y la orientación del dispositivo
core-permission-access-compass-magnetic-field = Acceder a los datos de la brújula y del campo magnético
core-permission-detect-ambient-light-levels = Detectar los niveles de luz ambiental
core-permission-connect-bluetooth-devices = Conectarse a dispositivos Bluetooth
core-permission-camera = Cámara
core-permission-location = Ubicación
core-permission-fullscreen = Pantalla completa
core-permission-accelerometer = Acelerómetro
core-permission-gyroscope = Giroscopio
core-permission-magnetometer = Magnetómetro
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Una ficha conserva su ID de app
core-miniapp-only-publisher-edit-listing = Solo su editor puede modificar esta ficha
core-miniapp-realtime-unavailable = Tiempo real no disponible: { $error }
core-miniapp-not-community-channel = No es un canal de comunidad
core-miniapp-invalid-mini-app = Mini App no válida: { $error }
core-miniapp-invalid-manifest-too-large = Manifiesto no válido: demasiado grande
core-miniapp-invalid-manifest = Manifiesto no válido: { $error }
core-search-prepare-failed = No se pudo preparar la consulta de búsqueda: { $error }
core-search-query-failed = No se pudo ejecutar la consulta de búsqueda: { $error }
core-signer-not-answering = Tu firmante no responde. Comprueba que esté abierto y conectado.
core-signer-undecided = Tu firmante no recibió respuesta a tiempo. Aprueba allí la solicitud y vuelve a intentarlo.
core-signer-relays-unreachable = No se pudo conectar con ninguno de los relés de tu firmante. Comprueba tu conexión.
core-signer-declined = Tu firmante ha rechazado la solicitud.
core-signer-dismissed = Tu firmante se cerró antes de dar una respuesta.
core-signer-needs-foreground = Tu firmante necesita tu aprobación. Abre Vector y vuelve a intentarlo.
core-signer-missing = Tu app de firma ya no está instalada. Vuelve a instalarla e inténtalo de nuevo.
