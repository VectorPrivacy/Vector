### es-419: machine-drafted, awaiting review by native speakers.

audit-family-all = Todas las acciones
audit-family-community = Comunidad
audit-family-roles = Roles
audit-family-members = Miembros
audit-family-channels = Canales
audit-family-messages = Mensajes
audit-family-voice = Voz

audit-someone = Alguien
audit-deleted-role = un rol eliminado
audit-private-channel = un canal privado
audit-unknown-category = una categoría
audit-permission-unknown = Permiso { $bit }

audit-community-create = { $actor } creó la comunidad
audit-community-update = { $actor } actualizó la comunidad
audit-roles-activate = { $actor } cambió la comunidad a sus nuevos roles
audit-everyone-update = { $actor } cambió lo que puede hacer { $role }
audit-role-create = { $actor } creó el rol { $role }
audit-role-update = { $actor } actualizó el rol { $role }
audit-role-delete = { $actor } eliminó el rol { $role }
audit-member-role-give = { $actor } le dio el rol { $role } a { $member }
audit-member-role-take = { $actor } le quitó { $role } a { $member }
audit-member-roles-update = { $actor } cambió los roles de { $member }
audit-member-ban = { $actor } baneó a { $member }
audit-member-unban = { $actor } desbaneó a { $member }
audit-banlist-update = { $actor } actualizó la lista de baneos
audit-member-kick = { $actor } expulsó a { $member }
audit-member-timeout = { $actor } aisló temporalmente a { $member }
audit-member-timeout-until = { $actor } aisló temporalmente a { $member } hasta { $until }
audit-member-timeout-remove = { $actor } quitó el aislamiento temporal de { $member }
audit-nick-set-own = { $actor } cambió su apodo a { $nick }
audit-nick-set = { $actor } cambió el apodo de { $member } a { $nick }
audit-nick-remove-own = { $actor } quitó su apodo
audit-nick-remove = { $actor } quitó el apodo de { $member }
audit-channel-create = { $actor } creó el canal { $channel }
audit-channel-create-private = { $actor } creó el canal privado { $channel }
audit-channel-create-voice = { $actor } creó el canal de voz { $channel }
audit-channel-create-private-voice = { $actor } creó el canal de voz privado { $channel }
audit-channel-update = { $actor } actualizó { $channel }
audit-channel-delete = { $actor } eliminó el canal { $channel }
audit-category-create = { $actor } creó la categoría { $category }
audit-category-update = { $actor } actualizó la categoría { $category }
audit-category-delete = { $actor } eliminó la categoría { $category }
audit-overwrite-create = { $actor } estableció permisos para { $target } en { $channel }
audit-overwrite-update = { $actor } cambió los permisos de { $target } en { $channel }
audit-overwrite-delete = { $actor } borró los permisos de { $target } en { $channel }
audit-channel-sync = { $actor } sincronizó { $channel } con { $category }
audit-channel-unsync = { $actor } desincronizó { $channel } de su categoría
audit-message-pin = { $actor } fijó un mensaje de { $author } en { $channel }
audit-message-unpin = { $actor } desfijó un mensaje de { $author } en { $channel }
audit-pins-update = { $actor } cambió los mensajes fijados en { $channel }
audit-message-delete = { $actor } eliminó un mensaje de { $author } en { $channel }
audit-invite-create = { $count ->
    [one] { $actor } creó un enlace de invitación
    [many] { $actor } creó { $count } de enlaces de invitación
   *[other] { $actor } creó { $count } enlaces de invitación
}
audit-invite-delete = { $count ->
    [one] { $actor } revocó un enlace de invitación
    [many] { $actor } revocó { $count } de enlaces de invitación
   *[other] { $actor } revocó { $count } enlaces de invitación
}
audit-keys-lockdown = { $actor } bloqueó la comunidad y renovó sus claves
audit-keys-rotate = { $actor } renovó las claves de la comunidad
audit-voice-mute = { $actor } silenció a { $member } en { $channel }
audit-voice-unmute = { $actor } quitó el silencio a { $member } en { $channel }
audit-voice-deafen = { $actor } ensordeció a { $member } en { $channel }
audit-voice-undeafen = { $actor } volvió a activar el audio de { $member } en { $channel }
audit-voice-move = { $actor } movió a { $member } a { $channel }
audit-voice-disconnect = { $actor } desconectó a { $member } de { $channel }
audit-unknown = { $actor } hizo un cambio

audit-view-chat = Texto
audit-view-voice = Voz
audit-view-forum = Foro
audit-colour-none = ninguno
audit-detail-rename = Nombre: { $old } → { $new }
audit-detail-name = Nombre: { $new }
audit-detail-description = Cambió la descripción
audit-detail-description-removed = Quitó la descripción
audit-detail-topic = Tema: { $topic }
audit-detail-topic-removed = Quitó el tema
audit-detail-icon-added = Agregó el ícono
audit-detail-icon-removed = Quitó el ícono
audit-detail-icon-changed = Cambió el ícono
audit-detail-banner-added = Agregó el banner
audit-detail-banner-removed = Quitó el banner
audit-detail-banner-changed = Cambió el banner
audit-detail-landing = Los miembros nuevos empiezan en { $channel }
audit-detail-landing-default = Los miembros nuevos empiezan en el canal predeterminado
audit-detail-system-off = Desactivó los mensajes de entrada y salida
audit-detail-system = Los mensajes de entrada y salida van a { $channel }
audit-detail-system-default = Los mensajes de entrada y salida van al canal predeterminado
audit-detail-relay-added = Agregó el relé { $relay }
audit-detail-relay-removed = Quitó el relé { $relay }
audit-detail-voice-relay-added = Agregó el relé de voz { $relay }
audit-detail-voice-relay-removed = Quitó el relé de voz { $relay }
audit-detail-recolour = Color: { $old } → { $new }
audit-detail-colour = Color: { $new }
audit-detail-permissions = Permisos: { $list }
audit-detail-granted = Concedidos: { $list }
audit-detail-revoked = Revocados: { $list }
audit-detail-allowed = Permitidos: { $list }
audit-detail-unallowed = Ya no permitidos: { $list }
audit-detail-denied = Denegados: { $list }
audit-detail-undenied = Ya no denegados: { $list }
audit-detail-position = Lo movió en la lista
audit-detail-display = Se muestra por separado en la lista de miembros
audit-detail-display-off = Ya no se muestra por separado en la lista de miembros
audit-detail-mentionable = Cualquiera puede mencionarlo
audit-detail-mentionable-off = Ya no lo puede mencionar cualquiera
audit-detail-view = Tipo: { $old } → { $new }
audit-detail-private = Lo hizo privado
audit-detail-moved = Movido a { $category }
audit-detail-uncategorised = Sacado de su categoría
audit-detail-role-added = Agregó { $role }
audit-detail-role-removed = Quitó { $role }
audit-detail-no-roles = No tiene roles
audit-detail-roles = Tiene { $roles }
audit-detail-renick = Apodo: { $old } → { $new }
audit-detail-nick-removed = Antes: { $old }
audit-detail-no-bans = Nadie está baneado
audit-detail-bans = Baneados: { $members }
audit-detail-partial = Lo anterior se compactó al renovar las claves de la comunidad, así que no se sabe qué cambió.

audit-just-now = Justo ahora
audit-minutes-ago = { $count ->
    [one] Hace un minuto
    [many] Hace { $count } de minutos
   *[other] Hace { $count } minutos
}
audit-today-at = Hoy a las { $time }
audit-yesterday-at = Ayer a las { $time }
