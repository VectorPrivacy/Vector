### es: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderación
moderation-unnamed = Comunidad
moderation-epoch = Época { $epoch }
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
moderation-raid-cohort = { $count } publicaron “{ $sample }”.
moderation-raid-burst = { $count } se unieron con menos de { $span } entre sí.
moderation-raid-unticked = Empiezan sin marcar, así que son los que se van a eliminar.
moderation-publishing = Publicando. Deja esto abierto hasta que termine.

## Counts across the top

moderation-stat-members = Miembros
moderation-stat-trusted = De confianza
moderation-stat-staff = Equipo
moderation-stat-flagged = Marcados

## The member list

moderation-filter-all = Todos
moderation-filter-removing = Eliminando
moderation-filter-staying = Se quedan
moderation-kept-note = Todos se conservan por defecto. Desmarca a alguien para apartarlo en la próxima rotación.
moderation-no-match = Ningún miembro coincide.
moderation-protected = Protegido
moderation-badge-owner = Propietario
moderation-badge-you = Tú
moderation-badge-staff = Equipo
moderation-badge-regular = Habitual
moderation-badge-check = Revisar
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
moderation-removing = <b>{ $count }</b> se eliminan
moderation-banlist = lista de baneos { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revocar { $count } invitación
    [many] Revocar { $count } de invitaciones
   *[other] Revocar { $count } invitaciones
}
moderation-no-invites = Sin enlaces de invitación
moderation-remove-rotate = Eliminar { $count } y rotar
moderation-rotate = Rotar claves
moderation-ban-rotate-count = Banear { $count } y rotar
moderation-ban-rotate = Banear y rotar
moderation-banlist-full = { $room ->
    [one] La lista de baneos admite { $max }; solo queda { $room } hueco. Mejor rota: no tiene límite.
    [many] La lista de baneos admite { $max }; solo quedan { $room } de huecos. Mejor rota: no tiene límite.
   *[other] La lista de baneos admite { $max }; solo quedan { $room } huecos. Mejor rota: no tiene límite.
}

## Confirming an action

moderation-revoke-title = Revocar todos los enlaces de invitación
moderation-revoke-text = { $count ->
    [one] ¿Retirar el enlace de invitación público? Quien lo tenga ya no podrá unirse. Los miembros actuales no se ven afectados.
    [many] ¿Retirar los { $count } de enlaces de invitación públicos? Quien tenga uno ya no podrá unirse. Los miembros actuales no se ven afectados.
   *[other] ¿Retirar los { $count } enlaces de invitación públicos? Quien tenga uno ya no podrá unirse. Los miembros actuales no se ven afectados.
}
moderation-remove-title = Eliminar miembros y rotar
moderation-remove-text = { $count ->
    [one] Eliminar a { $count } miembro de la comunidad y luego crear una época nueva que solo puedan seguir los { $kept } restantes. Se quita de la lista de miembros de todos y pierde el acceso, sin ser baneado.
    [many] Eliminar a { $count } de miembros de la comunidad y luego crear una época nueva que solo puedan seguir los { $kept } restantes. Se quitan de la lista de miembros de todos y pierden el acceso, sin ser baneados.
   *[other] Eliminar a { $count } miembros de la comunidad y luego crear una época nueva que solo puedan seguir los { $kept } restantes. Se quitan de la lista de miembros de todos y pierden el acceso, sin ser baneados.
}
moderation-remove-slow = Esto publica una eliminación por miembro, así que { $count } tardarán un rato.
moderation-rotate-title = Rotar claves
moderation-rotate-text = Crea una época nueva para todos los que están ahora en la comunidad. Úsalo cuando un enlace de invitación se filtró pero los miembros son todos auténticos.
moderation-links-live = { $count ->
    [one] 1 enlace de invitación sigue activo. Quien lo tenga puede volver a unirse justo después. Revócalo primero.
    [many] { $count } de enlaces de invitación siguen activos. Quien tenga uno puede volver a unirse justo después. Revócalos primero.
   *[other] { $count } enlaces de invitación siguen activos. Quien tenga uno puede volver a unirse justo después. Revócalos primero.
}
moderation-ban-title = Banear y rotar
moderation-ban-text = { $count ->
    [one] Banear a { $count } miembro y rotar las claves a su alrededor. Se añade a la lista de baneos, pierde cualquier rol y no puede volver a unirse hasta que se le quite el baneo.
    [many] Banear a { $count } de miembros y rotar las claves a su alrededor. Se añaden a la lista de baneos, pierden cualquier rol y no pueden volver a unirse hasta que se les quite el baneo.
   *[other] Banear a { $count } miembros y rotar las claves a su alrededor. Se añaden a la lista de baneos, pierden cualquier rol y no pueden volver a unirse hasta que se les quite el baneo.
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
moderation-rotating = Rotando claves…
moderation-banned = { $count } baneados y claves rotadas.
moderation-removed = { $count } eliminados y claves rotadas.
moderation-removed-refused = { $count } eliminados y claves rotadas. { $refused } lo rechazaron.
moderation-rotated = Claves rotadas.
moderation-ban-failed = No se pudo banear
moderation-ban-unrotated = Baneado, pero las claves NO se rotaron
moderation-ban-unrotated-text = { $count ->
    [one] La cuenta ({ $count }) está baneada y no puede publicar. Aún tiene la clave actual y puede LEER hasta que se haga una rotación. Usa Rotar claves para terminar.
    [many] Las { $count } de cuentas están baneadas y no pueden publicar. Aún tienen la clave actual y pueden LEER hasta que se haga una rotación. Usa Rotar claves para terminar.
   *[other] Las { $count } cuentas están baneadas y no pueden publicar. Aún tienen la clave actual y pueden LEER hasta que se haga una rotación. Usa Rotar claves para terminar.
}
moderation-remove-failed = No se pudo completar la eliminación
moderation-no-data = Sin datos de moderación.
