### es-419: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Etiqueta este enlace
invite-label-text = Opcional. Una etiqueta te permite ver por qué enlace se une la gente (p. ej., “Reddit”, “Twitter”). Déjala en blanco para omitirla.
invite-label-create = Crear enlace
invite-label-placeholder = Etiqueta (opcional)

## Progress

invite-creating = Creando enlace...
invite-revoking = Revocando…
invite-privatizing = Haciendo privada la comunidad
invite-privatized = La comunidad ahora es privada
invite-privatize-failed = No se pudo hacer privada

## Making a community public or private through its links

invite-public-title = ¿Hacer pública la comunidad?
invite-public-text = Crear un enlace de invitación hace <b>pública</b> esta comunidad: cualquiera con el enlace puede unirse. Puedes volver a hacerla privada más tarde revocando todos los enlaces.
invite-public-confirm = Hacer pública
invite-private-title = ¿Hacer privada la comunidad?
invite-private-text = Revocar el último enlace de invitación vuelve a hacer <b>privada</b> esta comunidad. Puede tardar unos segundos.
invite-private-confirm = Hacer privada

## Inviting people directly

invite-sending = { $count ->
    [one] Invitando a { $count } persona…
    [many] Invitando a { $count } de personas…
   *[other] Invitando a { $count } personas…
}
invite-sent = { $count ->
    [one] ¡{ $count } persona invitada!
    [many] ¡{ $count } de personas invitadas!
   *[other] ¡{ $count } personas invitadas!
}
invite-partial = { $ok } invitadas, { $failed } fallaron.

## A community link's visibility tag

invite-public = Pública
invite-private = Privada

## The invite screen

invite-public-tip = Cualquiera con un enlace puede unirse
invite-private-tip = Solo por invitación — sin enlaces públicos
invite-view-others = { $count ->
    [one] Ver { $count } invitación más
    [many] Ver { $count } de invitaciones más
   *[other] Ver { $count } invitaciones más
}
invite-member-links = { $count ->
    [one] { $name } tiene { $count } enlace de invitación activo
    [many] { $name } tiene { $count } de enlaces de invitación activos
   *[other] { $name } tiene { $count } enlaces de invitación activos
}
invite-none-yet = Aún no hay enlaces activos. Crea uno para empezar a invitar.
invite-none-own = Aún no tienes enlaces propios. Crea uno para empezar a invitar.
invite-links-title = Enlaces de invitación
invite-links-text = Cualquiera con un enlace puede unirse. Revoca todos los enlaces para volver a ser privada.
invite-link-unlabelled = Invitación · { $tail }
invite-link-joins = { $count ->
    [one] { $count } miembro se unió con este enlace
    [many] { $count } de miembros se unieron con este enlace
   *[other] { $count } miembros se unieron con este enlace
}
invite-copy-link = Copiar enlace
invite-revoke-link = Revocar enlace
invite-creating-short = Creando…
invite-create-link = Crear enlace de invitación
invite-title = Invitar a { $name }
invite-lead = Trae gente a tu comunidad.
invite-direct-title = Invitaciones directas
invite-direct-text = Elige contactos a quienes invitar, o pega una npub para agregar a alguien nuevo.
invite-send = Invitar { $count }
invite-done = Listo
