### es-419: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = Resumen
community-settings-page-relays = Relés
community-settings-page-roles = Roles
community-settings-page-bans = Baneos
community-settings-page-audit = Registro de auditoría

## Sections

community-settings-section-identity = Ícono y nombre
    .keys = icono ícono avatar logo foto imagen nombre título renombrar cambiar
community-settings-section-banner = Banner
    .keys = banner portada cabecera encabezado arte fondo foto imagen
community-settings-section-description = Descripción
    .keys = descripción acerca de sobre biografía resumen
community-settings-section-system-messages = Mensajes del sistema
    .keys = mensajes sistema unirse salir entrar salida bienvenida canal
community-settings-section-landing-channel = Canal de bienvenida
    .keys = canal inicio primero comenzar nuevos miembros reglas bienvenida verificar captcha incorporación
community-settings-section-relay-list = Relés de alojamiento
    .keys = relés servidores alojamiento hosting red nostr
community-settings-section-voice-relays = Relés de voz
    .keys = relés voz iroh llamadas audio
community-settings-section-ban-list = Miembros baneados
    .keys = baneos baneados desbanear bloqueados expulsados eliminados
community-settings-section-audit-list = Registro de auditoría
    .keys = auditoría registro historial cambios acciones quién cuándo

## Checking a relay address as it's added

community-settings-relay-invalid = Esa no es una dirección de relé.
community-settings-relay-scheme = Usa wss://, o ws:// para una dirección .onion o .i2p.
community-settings-relay-listed = Ese relé ya está en la lista.
community-settings-voice-relay-scheme = Un relé de voz es una dirección https://.
community-settings-voice-relays-max = { $count ->
    [one] Máximo { $count } relé de voz.
    [many] Máximo { $count } de relés de voz.
   *[other] Máximo { $count } relés de voz.
}

## Overview

community-settings-new = Nuevo
community-settings-add-banner = Agregar un banner
community-settings-no-banner = Sin banner
community-settings-change-icon = Cambiar ícono
community-settings-change-banner = Cambiar banner
community-settings-remove = Quitar
community-settings-remove-banner = Quitar banner
community-settings-name = Nombre de la comunidad
community-settings-icon-hint = El ícono se muestra en la barra lateral y junto a cada invitación. Las imágenes cuadradas se recortan mejor.
community-settings-description-hint = De qué trata esta comunidad
community-settings-system-messages = Mensajes de entrada y salida
community-settings-system-messages-hint = En un canal privado, solo los miembros que pueden leerlo los ven.
community-settings-landing = Dónde empiezan los nuevos miembros
community-settings-landing-hint = Se abre primero al unirse, hasta que elijan otro canal.
community-settings-landing-first = Primer canal que puedan leer
community-settings-system-messages-off = Desactivados

## Relays

community-settings-auth-tip = Qué significa AUTH
community-settings-add = Agregar
community-settings-no-relays = No hay relés registrados para esta comunidad.
community-settings-iroh-relays = Usando los relés públicos de iroh, administrados por n0.
community-settings-learn-more = Más información
community-settings-relays-lede = Cada mensaje, canal y lista de miembros de esta comunidad vive en estos relés, cifrado de extremo a extremo.
community-settings-relays-hint = Un relé nuevo se verifica y recibe todo el historial de esta comunidad antes de que nadie se mude a él, y los relés antiguos les avisan a los miembros a dónde se fueron todos.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Los canales de voz se conectan a través de estos relés, con cifrado de extremo a extremo. Cada relé ve desde dónde se conectan quienes llaman.

## Bans

community-settings-no-matches = Sin coincidencias.
community-settings-no-bans = Nadie está baneado de esta comunidad.
community-settings-select-all = Seleccionar todo ({ $count })
community-settings-deselect-all = Deseleccionar todo ({ $count })
community-settings-select-matches = Seleccionar coincidencias ({ $count })
community-settings-deselect-matches = Deseleccionar coincidencias ({ $count })
community-settings-bans-lede = Un miembro baneado queda silenciado en toda esta comunidad y no puede volver a unirse hasta que se le quite el baneo.
community-settings-bans-count = { $count } de { $max }
community-settings-unban-all = Quitar todos los baneos
community-settings-unban = Desbanear { $count }
community-settings-unbanning = Desbaneando { $count }...
community-settings-selected = { $count ->
    [one] { $count } miembro seleccionado
    [many] { $count } de miembros seleccionados
   *[other] { $count } miembros seleccionados
}
community-settings-clear = Limpiar

## Audit Log

community-settings-audit-reading = Leyendo el historial de esta comunidad…
community-settings-audit-empty = Aún no ha pasado nada aquí.
community-settings-show-more = Mostrar más
community-settings-audit-compacted = Parte del historial anterior a una renovación de claves no se puede leer, porque este dispositivo aún no estaba en la comunidad.
community-settings-sync-report = Informe de sincronización
community-settings-refresh = Actualizar
community-settings-audit-lede = Cada cambio en esta comunidad, firmado por quien lo hizo.

## The save bar

community-settings-saving-progress = Guardando { $percent }%
community-settings-saving = Guardando...
community-settings-save-before-closing = Guarda o restablece tus cambios antes de cerrar
community-settings-unsaved = Tienes cambios sin guardar
community-settings-reset = Restablecer
community-settings-save = Guardar cambios

community-settings-unnamed = Comunidad

## Sync Report

community-settings-report-reading = Leyendo el plano de control…
community-settings-report-flagged = Conviene revisarlo
community-settings-report-full = Informe completo
community-settings-report-lede = Cómo lee este dispositivo la comunidad. Solo versiones e ID cortos, seguro para compartir.
community-settings-report-close = Cerrar
community-settings-report-copy = Copiar informe

## Leaving or deleting a community

community-settings-not-deleted = No eliminada
community-settings-not-deleted-text = El nombre no coincidía, así que no se cambió nada.
community-settings-delete-failed = No se pudo eliminar
community-settings-leave-failed = No se pudo salir

## Relays

community-settings-auth-title = Este relé usa AUTH
community-settings-auth-text = Los relés AUTH piden a cada app que inicie sesión con su clave de Nostr. Vector inicia sesión como tú, así que el relé puede vincular tu npub con esta comunidad cada vez que te conectas. Sin AUTH, el relé solo ve esta comunidad a través de las claves anónimas de Concord.

    Para conexiones más rápidas y más privacidad, usa relés sin AUTH.
community-settings-relays-max = Máximo { $max } relés.
community-settings-relays-checking = Verificando los relés nuevos
community-settings-relay-refused = Este relé no puede alojar la comunidad
community-settings-relay-cant-hold = { $relay } no puede alojar esta comunidad.
community-settings-move-title = Antes de mudar esta comunidad
community-settings-move-text = { $cautions }<br><br>¿Mudarla de todos modos?
community-settings-move-anyway = Mudar de todos modos
community-settings-moving = Mudando a relés nuevos
community-settings-moved = Todos seguirán a la comunidad a sus nuevos relés
community-settings-moved-gaps = Mudada, con algunas lagunas
community-settings-unban-failed = No se pudo quitar el baneo
community-settings-report-copied = Informe de sincronización copiado
community-settings-report-unread = No se pudo leer el informe.
community-settings-audit-unread = No se pudo leer el registro de auditoría.

## Cautions

community-settings-caution-throttled = { $relays } ralentizó una breve ráfaga de eventos de prueba. Una comunidad en un relé con límite de solicitudes puede perder publicaciones y desincronizarse cuando hay mucha actividad.
community-settings-caution-tor = { $count ->
    [one] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a él.
    [many] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a ellos.
   *[other] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a ellos.
}
community-settings-caution-tor-last = { $count ->
    [one] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a él, y sin otro relé restante perderían esta comunidad.
    [many] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a ellos, y sin otro relé restante perderían esta comunidad.
   *[other] A { $relays } solo se puede llegar por Tor. Los miembros que usen Vector por Estándar o I2P no llegarán a ellos, y sin otro relé restante perderían esta comunidad.
}
community-settings-caution-i2p = { $count ->
    [one] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a él.
    [many] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a ellos.
   *[other] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a ellos.
}
community-settings-caution-i2p-last = { $count ->
    [one] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a él, y sin otro relé restante perderían esta comunidad.
    [many] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a ellos, y sin otro relé restante perderían esta comunidad.
   *[other] A { $relays } solo se puede llegar por I2P. Los miembros que usen Vector por Estándar o Tor no llegarán a ellos, y sin otro relé restante perderían esta comunidad.
}

## Changing a community's icon or banner

community-art-upload-stopped = La carga se detuvo
community-art-icon-failed = No se pudo actualizar el ícono
community-art-pick-icon = Elegir ícono de la comunidad
community-art-pick-image = Elegir imagen
community-art-unreadable = No se pudo leer esa imagen
