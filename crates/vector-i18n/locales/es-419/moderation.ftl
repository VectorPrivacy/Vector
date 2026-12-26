### es-419: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderación
moderation-unnamed = Comunidad
moderation-epoch = Versión de claves { $epoch }
moderation-close = Cerrar
moderation-tab-members = Miembros
moderation-tab-policies = Políticas
moderation-search = Buscar miembros...

## Lengths of time

moderation-ago-unknown = desconocido
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } h
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } a

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } cuenta marcada.
    [many] Raid: { $count } de cuentas marcadas.
   *[other] Raid: { $count } cuentas marcadas.
}
moderation-raid-cohort = { $count } escribieron “{ $sample }”.
moderation-raid-burst = { $count } se unieron con menos de { $span } de diferencia.
moderation-raid-unticked = Aparecen sin marcar: son las cuentas que se van a eliminar.
moderation-publishing = Publicando. Deja esto abierto hasta que termine.

## Counts across the top

moderation-stat-members = Miembros
moderation-stat-trusted = De confianza
moderation-stat-staff = Equipo
moderation-stat-flagged = Marcados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = Salen
moderation-filter-staying = Se quedan
moderation-kept-note = Todos se quedan, salvo que indiques lo contrario. Desmarca a alguien para que pierda el acceso la próxima vez que se renueven las claves.
moderation-no-match = Ningún miembro coincide.
moderation-protected = Protegido
moderation-badge-owner = Propietario
moderation-badge-you = Tú
moderation-badge-staff = Equipo
moderation-badge-regular = Habitual
moderation-badge-check = Por revisar
moderation-meta-here = aquí desde hace <b>{ $age }</b>
moderation-meta-age-unknown = antigüedad desconocida
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msj
    [many] <b>{ $count }</b> de msj
   *[other] <b>{ $count }</b> msj
}
moderation-meta-distinct = <b>{ $count }</b> distintos
moderation-meta-via = vía { $label }

## The footer

moderation-staying = <b>{ $count }</b> se quedan
moderation-removing = <b>{ $count }</b> salen
moderation-banlist = lista de baneos { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revocar { $count } invitación
    [many] Revocar { $count } de invitaciones
   *[other] Revocar { $count } invitaciones
}
moderation-no-invites = Sin enlaces de invitación
moderation-remove-rotate = Eliminar { $count } y renovar claves
moderation-rotate = Renovar claves
moderation-ban-rotate-count = Banear { $count } y renovar claves
moderation-ban-rotate = Banear y renovar claves
moderation-banlist-full = { $room ->
    [one] En la lista de baneos caben { $max } y solo queda { $room } lugar. Mejor renueva las claves: ahí no hay límite.
   *[other] En la lista de baneos caben { $max } y solo quedan { $room } lugares. Mejor renueva las claves: ahí no hay límite.
}

## Confirming an action

moderation-revoke-title = Revocar todos los enlaces de invitación
moderation-revoke-text = { $count ->
    [one] ¿Revocar el enlace público de invitación? Quien lo tenga ya no podrá unirse. A los miembros actuales no les afecta.
   *[other] ¿Revocar los { $count } enlaces públicos de invitación? Quien tenga uno ya no podrá unirse. A los miembros actuales no les afecta.
}
moderation-remove-title = Eliminar miembros y renovar claves
moderation-remove-text = { $count ->
    [one] Se elimina a { $count } miembro de la comunidad y se renuevan las claves, de modo que solo las { $kept } personas restantes pueden seguir leyendo. Desaparece de la lista de miembros y pierde el acceso, pero no queda baneado.
   *[other] Se elimina a { $count } miembros de la comunidad y se renuevan las claves, de modo que solo las { $kept } personas restantes pueden seguir leyendo. Desaparecen de la lista de miembros y pierden el acceso, pero no quedan baneados.
}
moderation-remove-slow = Hay que publicar una eliminación por miembro, así que con { $count } tardará un rato.
moderation-rotate-title = Renovar claves
moderation-rotate-text = Renueva las claves para todos los miembros actuales. Úsalo si se filtró un enlace de invitación, pero todos los miembros son de confianza.
moderation-links-live = { $count ->
    [one] Queda 1 enlace de invitación activo. Quien lo tenga puede volver a entrar justo después de esto. Revócalo antes.
   *[other] Quedan { $count } enlaces de invitación activos. Quien tenga uno puede volver a entrar justo después de esto. Revócalos antes.
}
moderation-ban-title = Banear y renovar claves
moderation-ban-text = { $count ->
    [one] Se banea a { $count } miembro y se renuevan las claves sin incluirlo. Pasa a la lista de baneos, pierde todos sus roles y no puede volver a entrar hasta que se le quite el baneo.
   *[other] Se banea a { $count } miembros y se renuevan las claves sin incluirlos. Pasan a la lista de baneos, pierden todos sus roles y no pueden volver a entrar hasta que se les quite el baneo.
}

## Progress and results

moderation-revoking = Revocando enlaces de invitación…
moderation-revoked = { $count ->
    [one] { $count } enlace de invitación revocado
    [many] { $count } de enlaces de invitación revocados
   *[other] { $count } enlaces de invitación revocados
}
moderation-revoked-some = { $count } revocados, { $failed } fallaron
moderation-revoke-failed = No se pudo revocar
moderation-banning = Baneando { $count }…
moderation-removing-progress = Eliminando { $done }/{ $total }
moderation-removing-percent = { $percent }% — deja esto abierto hasta que termine.
moderation-rotating = Renovando claves…
moderation-banned = { $count } baneados y claves renovadas.
moderation-removed = { $count } eliminados y claves renovadas.
moderation-removed-refused = { $count } eliminados y claves renovadas. { $refused } no se pudieron eliminar.
moderation-rotated = Claves renovadas.
moderation-ban-failed = No se pudo banear
moderation-ban-unrotated = Baneo aplicado, pero las claves NO se renovaron
moderation-ban-unrotated-text = { $count ->
    [one] La cuenta ({ $count }) está baneada y no puede escribir, pero aún tiene la clave actual y puede LEER hasta que se renueven las claves. Usa “Renovar claves” para terminar.
   *[other] Las { $count } cuentas están baneadas y no pueden escribir, pero aún tienen la clave actual y pueden LEER hasta que se renueven las claves. Usa “Renovar claves” para terminar.
}
moderation-remove-failed = No se pudo completar la eliminación
moderation-no-data = Sin datos de moderación.
