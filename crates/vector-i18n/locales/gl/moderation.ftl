### gl: machine-drafted, awaiting review by native speakers.

moderation-title = Moderación

moderation-unnamed = Comunidade

moderation-epoch = Época { $epoch }

moderation-close = Pechar

moderation-tab-members = Membros

moderation-tab-policies = Políticas

moderation-search = Buscar membros…

moderation-ago-unknown = descoñecido

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } anos

moderation-raid = { $count ->
    [one] Asalto: { $count } conta sospeitosa.
   *[other] Asalto: { $count } contas sospeitosas.
}

moderation-raid-cohort = { $count } contas publicaron «{ $sample }».

moderation-raid-burst = { $count } contas entraron en menos de { $span }.

moderation-raid-unticked = Aparecen desmarcadas, así que son as que se van expulsar.

moderation-publishing = Publicando. Non peches isto ata que remate.

moderation-stat-members = Membros

moderation-stat-trusted = De confianza

moderation-stat-staff = Equipo

moderation-stat-flagged = Sospeitosas

moderation-filter-all = Todo o mundo

moderation-filter-removing = Para expulsar

moderation-filter-staying = Quedan

moderation-kept-note = De entrada queda todo o mundo. Desmarca a quen queiras deixar fóra na próxima renovación de chaves.

moderation-no-match = Non coincide ningún membro.

moderation-protected = Con protección

moderation-badge-owner = Propiedade

moderation-badge-you = Ti

moderation-badge-staff = Equipo

moderation-badge-regular = Habitual

moderation-badge-check = Revisar

moderation-meta-here = leva aquí <b>{ $age }</b>

moderation-meta-age-unknown = antigüidade descoñecida

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mensaxe
   *[other] <b>{ $count }</b> mensaxes
}

moderation-meta-distinct = <b>{ $count }</b> diferentes

moderation-meta-via = entrou por { $label }

moderation-staying = Quedan: <b>{ $count }</b>

moderation-removing = Para expulsar: <b>{ $count }</b>

moderation-banlist = vetos: { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Revogar { $count } convite
   *[other] Revogar { $count } convites
}

moderation-no-invites = Non hai ligazóns de convite

moderation-remove-rotate = Expulsar { $count } e renovar chaves

moderation-rotate = Renovar chaves

moderation-ban-rotate-count = Vetar { $count } e renovar chaves

moderation-ban-rotate = Vetar e renovar chaves

moderation-banlist-full = { $room ->
    [one] Na lista de vetos caben { $max } e só queda { $room } oco. Mellor renova as chaves: así non hai límite.
   *[other] Na lista de vetos caben { $max } e só quedan { $room } ocos. Mellor renova as chaves: así non hai límite.
}

moderation-revoke-title = Revogar todas as ligazóns de convite

moderation-revoke-text = { $count ->
    [one] Queres revogar a ligazón de convite pública? Quen a teña xa non poderá unirse. Os membros actuais seguen igual.
   *[other] Queres revogar as { $count } ligazóns de convite públicas? Quen teña algunha xa non poderá unirse. Os membros actuais seguen igual.
}

moderation-remove-title = Expulsar membros e renovar chaves

moderation-remove-text = { $count ->
    [one] Queres expulsar { $count } membro da comunidade e crear unhas chaves novas só para os { $kept } que quedan? Desaparecerá da lista de membros e perderá o acceso, pero sen veto.
   *[other] Queres expulsar { $count } membros da comunidade e crear unhas chaves novas só para os { $kept } que quedan? Desaparecerán da lista de membros e perderán o acceso, pero sen veto.
}

moderation-remove-slow = As expulsións publícanse unha a unha, así que { $count } levarán un bo anaco.

moderation-rotate-title = Renovar chaves

moderation-rotate-text = Crea chaves novas para todos os membros actuais da comunidade. Vén ben cando se filtra unha ligazón de convite pero todos os membros son de verdade.

moderation-links-live = { $count ->
    [one] Aínda hai 1 ligazón de convite activa. Quen a teña poderá volver entrar xusto despois. Revógaa antes.
   *[other] Aínda hai { $count } ligazóns de convite activas. Quen teña algunha poderá volver entrar xusto despois. Revógaas antes.
}

moderation-ban-title = Vetar e renovar chaves

moderation-ban-text = { $count ->
    [one] Queres vetar { $count } membro e renovar as chaves para deixalo fóra? Pasa á lista de vetos, perde todos os seus roles e non poderá volver ata que se lle retire o veto.
   *[other] Queres vetar { $count } membros e renovar as chaves para deixalos fóra? Pasan á lista de vetos, perden todos os seus roles e non poderán volver ata que se lles retire o veto.
}

moderation-revoking = Revogando ligazóns de convite…

moderation-revoked = { $count ->
    [one] Revogouse { $count } ligazón de convite
   *[other] Revogáronse { $count } ligazóns de convite
}

moderation-revoked-some = Revogadas: { $count }, fallidas: { $failed }

moderation-revoke-failed = Non se puido revogar

moderation-banning = Vetando { $count }…

moderation-removing-progress = Expulsando { $done }/{ $total }

moderation-removing-percent = { $percent } %. Non peches isto ata que remate.

moderation-rotating = Renovando chaves…

moderation-banned = Vetos: { $count }. Chaves renovadas.

moderation-removed = Expulsións: { $count }. Chaves renovadas.

moderation-removed-refused = Expulsións: { $count } (rexeitadas: { $refused }). Chaves renovadas.

moderation-rotated = Chaves renovadas.

moderation-ban-failed = Non se puido vetar

moderation-ban-unrotated = Veto aplicado, pero as chaves non se renovaron

moderation-ban-unrotated-text = { $count ->
    [one] { $count } conta quedou vetada e non pode publicar, pero conserva a chave actual e poderá ler as mensaxes ata que se renoven as chaves. Usa «Renovar chaves» para rematar.
   *[other] { $count } contas quedaron vetadas e non poden publicar, pero conservan a chave actual e poderán ler as mensaxes ata que se renoven as chaves. Usa «Renovar chaves» para rematar.
}

moderation-remove-failed = Non se puido completar a expulsión

moderation-no-data = Non hai datos de moderación.
