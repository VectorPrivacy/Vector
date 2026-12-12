### es: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Lista de roles
    .keys = roles lista orden rango jerarquía crear permisos
roles-section-everyone-permissions = Permisos
    .keys = todos everyone rol permisos banear expulsar gestionar administrar
roles-section-role-display = Apariencia
    .keys = rol nombre color colores acceso canal alcance
roles-section-role-permissions = Permisos
    .keys = rol permisos banear expulsar gestionar administrar
roles-section-role-members = Miembros
    .keys = rol miembros titulares asignar dar

## Permissions

roles-perm-manage-community = Gestionar comunidad
    .desc = Cambiar el nombre, el icono y la descripción de la comunidad.
roles-perm-manage-channels = Gestionar canales
    .desc = Crear, renombrar y eliminar canales.
roles-perm-manage-roles = Gestionar roles
    .desc = Crear y editar roles por debajo del suyo, y dárselos a los miembros.
roles-perm-create-invites = Crear invitaciones
    .desc = Hacer enlaces de invitación e invitar directamente a personas.
roles-perm-view-audit-log = Ver registro de auditoría
    .desc = Ver el historial de acciones de moderación y gestión.
roles-perm-kick = Expulsar miembros
    .desc = Echar a miembros por debajo de ellos. Un miembro expulsado puede volver a unirse.
roles-perm-ban = Banear miembros
    .desc = Banear a miembros por debajo de ellos, silenciándolos y apartándolos para siempre.
roles-perm-manage-messages = Gestionar mensajes
    .desc = Ocultar mensajes de miembros por debajo de ellos.
roles-perm-pin = Fijar mensajes
    .desc = Fijar mensajes en un canal para que todos los vean.
roles-perm-timeout = Aislar temporalmente a miembros
    .desc = Silenciar durante un tiempo a miembros por debajo de ellos.
roles-perm-manage-nicknames = Gestionar apodos
    .desc = Cambiar los apodos de miembros por debajo de ellos.
roles-perm-view-channels = Ver canales
    .desc = Ver los canales y leer lo que se publica en ellos.
roles-perm-send = Enviar mensajes
    .desc = Publicar en los canales.
roles-perm-threads = Enviar en hilos
    .desc = Responder en hilos.
roles-perm-attach = Adjuntar archivos
    .desc = Compartir imágenes, vídeos y archivos.
roles-perm-react = Añadir reacciones
    .desc = Reaccionar a los mensajes.
roles-perm-history = Leer el historial de mensajes
    .desc = Leer lo publicado antes de que pudieran ver un canal.
roles-perm-connect = Conectar
    .desc = Unirse a llamadas.
roles-perm-speak = Hablar
    .desc = Hablar en las llamadas.
roles-perm-video = Vídeo
    .desc = Compartir su cámara o pantalla en las llamadas.
roles-perm-priority = Prioridad de palabra
    .desc = Ser escuchados por encima de los demás mientras hablan.
roles-perm-mute = Silenciar miembros
    .desc = Silenciar en las llamadas a miembros por debajo de ellos.
roles-perm-deafen = Ensordecer miembros
    .desc = Ensordecer en las llamadas a miembros por debajo de ellos.
roles-perm-move = Mover miembros
    .desc = Mover entre llamadas a miembros por debajo de ellos.
roles-perm-mention-everyone = Mencionar a @everyone
    .desc = Avisar a todos a la vez y mencionar cualquier rol.
roles-perm-change-nickname = Cambiar apodo
    .desc = Elegir cómo los llaman en esta comunidad.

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
roles-lede = Los miembros obtienen los permisos de cada rol que tienen. Un rol solo puede gestionar los roles por debajo del suyo, así que el orden importa: arrastra para ordenar.
roles-count = { $max ->
    [one] { $count } de { $max } rol
    [many] { $count } de { $max } de roles
   *[other] { $count } de { $max } roles
}

## One role's pages

roles-back = Todos los roles
roles-everyone-lede = Lo que todo miembro tiene antes de cualquier rol. Un rol puede añadirle, nunca quitarle.
roles-custom-colour = Color personalizado
roles-preview-unnamed = rol nuevo
roles-new = Rol nuevo
roles-read-only = Este rol está al mismo nivel o por encima del tuyo, así que puedes verlo pero no cambiarlo.
roles-name = Nombre del rol
roles-colour = Color del rol
roles-display-separately = Mostrar miembros por separado
    .desc = Lista a sus miembros bajo el nombre del rol en la lista de miembros.
roles-mentionable = Permitir que cualquiera mencione este rol
    .desc = Si no, solo los miembros que pueden mencionar a @everyone le avisan.
roles-access = Acceso
roles-access-every-channel = Todos los canales
roles-access-only = Solo #{ $channel }
roles-access-hint = Un rol limitado a un canal privado es la lista de acceso de ese canal: tenerlo es lo que permite leer ahí. No se puede cambiar una vez creado el rol.
roles-access-scoped = Solo #{ $channel }. Tener este rol es lo que permite leer ese canal.
roles-access-everywhere = Todos los canales.
roles-permissions-lede = Solo puedes activar permisos que tú mismo tengas.
roles-all-hold = Todos ya tienen este rol.
roles-no-matches = Sin coincidencias.
roles-cancel = Cancelar
roles-adding = Añadiendo...
roles-add = Añadir
roles-add-count = Añadir { $count }
roles-nobody = Nadie tiene este rol todavía.
roles-remove = Quitar del rol
roles-members = Miembros
roles-add-members = Añadir miembros
roles-delete = Eliminar rol

## Deleting a role, and switching to the new roles

roles-new-name = rol nuevo
roles-this-role = este rol
roles-delete-title = Eliminar rol
roles-delete-text = { $holders ->
    [0] ¿Eliminar { $name }? No se puede deshacer.
    [one] ¿Eliminar { $name }? El miembro que lo tiene pierde sus permisos. No se puede deshacer.
    [many] ¿Eliminar { $name }? Los { $holders } de miembros que lo tienen pierden sus permisos. No se puede deshacer.
   *[other] ¿Eliminar { $name }? Los { $holders } miembros que lo tienen pierden sus permisos. No se puede deshacer.
}
roles-switch-title = Cambiar a los roles nuevos
roles-switch-text = Añade @everyone, permisos de canal y eliminación de roles. Todos los roles se conservan. Los miembros con una versión anterior de Vector conservan los roles previos al cambio y no verán los cambios posteriores hasta que actualicen.
roles-switch = Cambiar
roles-name-required = Un rol necesita un nombre
roles-change-failed = No se pudieron cambiar los roles
roles-holders-failed = No se pudo cambiar quién tiene este rol
