### es-419: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Lista de roles
    .keys = roles lista orden rango jerarquía crear permisos
roles-section-everyone-permissions = Permisos
    .keys = todos everyone rol permisos banear expulsar administrar gestionar
roles-section-role-display = Apariencia
    .keys = rol nombre color colores acceso canal alcance
roles-section-role-permissions = Permisos
    .keys = rol permisos banear expulsar administrar gestionar
roles-section-role-members = Miembros
    .keys = rol miembros titulares asignar dar

## Permissions

roles-perm-manage-community = Administrar comunidad
    .desc = Cambiar el nombre, el ícono y la descripción de la comunidad.
roles-perm-manage-channels = Administrar canales
    .desc = Crear, renombrar y eliminar canales.
roles-perm-manage-roles = Administrar roles
    .desc = Crear y editar roles por debajo del suyo, y dárselos a los miembros.
roles-perm-create-invites = Crear invitaciones
    .desc = Hacer enlaces de invitación e invitar directamente a personas.
roles-perm-view-audit-log = Ver registro de auditoría
    .desc = Ver el historial de acciones de moderación y administración.
roles-perm-kick = Expulsar miembros
    .desc = Expulsar a miembros de rango inferior. Pueden volver a unirse.
roles-perm-ban = Banear miembros
    .desc = Banear a miembros de rango inferior: ya no podrán escribir ni volver.
roles-perm-manage-messages = Administrar mensajes
    .desc = Ocultar mensajes de miembros de rango inferior.
roles-perm-pin = Fijar mensajes
    .desc = Fijar mensajes en un canal para que todos los vean.
roles-perm-manage-threads = Administrar hilos
    .desc = Bloquear publicaciones y editar el título y las etiquetas de cualquiera.
roles-perm-timeout = Aislar temporalmente a miembros
    .desc = Impedir que miembros de rango inferior escriban durante un tiempo.
roles-perm-manage-nicknames = Administrar apodos
    .desc = Cambiar los apodos de miembros de rango inferior.
roles-perm-view-channels = Ver canales
    .desc = Ver los canales y leer lo que se publica en ellos.
roles-perm-view-channels-locks = Mientras esté desactivado, los canales pasan a ser privados: solo pueden leerlos los roles y miembros que cada canal autorice.
roles-perm-send = Enviar mensajes
    .desc = Publicar en los canales.
roles-perm-threads = Enviar en hilos
    .desc = Responder en hilos.
roles-perm-attach = Adjuntar archivos
    .desc = Compartir imágenes, videos y archivos.
roles-perm-react = Agregar reacciones
    .desc = Reaccionar a los mensajes.
roles-perm-history = Leer el historial de mensajes
    .desc = Leer lo publicado antes de que pudieran ver un canal.
roles-perm-connect = Conectar
    .desc = Unirse a las llamadas.
roles-perm-speak = Hablar
    .desc = Hablar en las llamadas.
roles-perm-video = Video
    .desc = Compartir su cámara o pantalla en las llamadas.
roles-perm-priority = Prioridad de palabra
    .desc = Que se les oiga por encima de los demás al hablar.
roles-perm-mute = Silenciar miembros
    .desc = Silenciar en las llamadas a miembros de rango inferior.
roles-perm-deafen = Ensordecer miembros
    .desc = Ensordecer en las llamadas a miembros de rango inferior.
roles-perm-move = Mover miembros
    .desc = Mover entre llamadas a miembros de rango inferior.
roles-perm-mention-everyone = Mencionar a @everyone
    .desc = Avisar a todos a la vez y mencionar cualquier rol.
roles-perm-change-nickname = Cambiar apodo
    .desc = Elegir su propio apodo en esta comunidad.

## Groups

roles-group-community = Comunidad
roles-group-moderation = Moderación
roles-group-channels = Canales
roles-group-voice = Voz
roles-group-chat = Chat

## The role list

roles-title = Roles
roles-loading = Cargando...
roles-private-channel = un canal privado
roles-owner = Propietario
roles-none = Aún no hay roles. Crea uno para empezar a dar permisos a los miembros.
roles-unnamed = Rol sin nombre
roles-held = { $count ->
    [one] { $count } miembro
    [many] { $count } de miembros
   *[other] { $count } miembros
}
roles-held-everyone = todos los miembros
roles-upgrade-title = Hay roles nuevos disponibles
roles-upgrade-text = @everyone, permisos de canal y de voz, y roles que puedes eliminar. Todos los roles se conservan y los canales privados mantienen quién puede leerlos.
roles-upgrade = Cambiar
roles-create = Crear rol
roles-lede = Los miembros tienen los permisos de todos sus roles. Un rol solo puede administrar los que están por debajo, así que el orden importa: arrastra para ordenarlos.
roles-count = { $max ->
    [one] { $count } de { $max } rol
    [many] { $count } de { $max } de roles
   *[other] { $count } de { $max } roles
}

## One role's pages

roles-back = Todos los roles
roles-everyone-lede = Los permisos básicos de todos los miembros. Un rol puede sumar permisos, nunca quitarlos.
roles-custom-colour = Color personalizado
roles-preview-unnamed = rol nuevo
roles-new = Rol nuevo
roles-read-only = Este rol está al mismo nivel o por encima del tuyo, así que puedes verlo pero no cambiarlo.
roles-name = Nombre del rol
roles-colour = Color del rol
roles-display-separately = Mostrar miembros por separado
    .desc = Muestra a sus miembros bajo el nombre del rol en la lista de miembros.
roles-mentionable = Permitir que cualquiera mencione este rol
    .desc = Si no, solo avisa cuando lo menciona alguien que puede usar @everyone.
roles-access = Acceso
roles-access-every-channel = Todos los canales
roles-access-only = Solo #{ $channel }
roles-access-hint = Un rol limitado a un canal privado funciona como su lista de acceso: quien lo tiene puede leer el canal. No se podrá cambiar una vez creado el rol.
roles-access-scoped = Solo #{ $channel }. Quien tenga este rol puede leer ese canal.
roles-access-everywhere = Todos los canales.
roles-permissions-lede = Solo puedes activar permisos que tú también tengas.
roles-all-hold = Todos ya tienen este rol.
roles-no-matches = Sin coincidencias.
roles-cancel = Cancelar
roles-adding = Agregando...
roles-add = Agregar
roles-add-count = Agregar { $count }
roles-nobody = Nadie tiene este rol todavía.
roles-remove = Quitar del rol
roles-members = Miembros
roles-add-members = Agregar miembros
roles-delete = Eliminar rol

## Deleting a role, and switching to the new roles

roles-new-name = rol nuevo
roles-this-role = este rol
roles-delete-title = Eliminar rol
roles-delete-text = { $holders ->
    [0] ¿Eliminar { $name }? No se puede deshacer.
    [one] ¿Eliminar { $name }? El miembro que lo tiene perderá sus permisos. No se puede deshacer.
   *[other] ¿Eliminar { $name }? Los { $holders } miembros que lo tienen perderán sus permisos. No se puede deshacer.
}
roles-switch-title = Cambiar a los roles nuevos
roles-switch-text = Agrega @everyone, permisos de canal y eliminación de roles. Todos los roles se conservan. Los miembros con una versión anterior de Vector conservan los roles previos al cambio y no verán los cambios posteriores hasta que actualicen.
roles-switch = Cambiar
roles-name-required = Un rol necesita un nombre
roles-change-failed = No se pudieron cambiar los roles
roles-holders-failed = No se pudo cambiar quién tiene este rol
