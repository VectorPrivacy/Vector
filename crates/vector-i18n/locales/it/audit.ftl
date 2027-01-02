### it: machine-drafted, awaiting review by native speakers.
### Il Registro attività di una community: ogni voce come frase, i dettagli e il filtro.

## Il filtro

audit-family-all = Tutte le azioni
audit-family-community = Community
audit-family-roles = Ruoli
audit-family-members = Membri
audit-family-channels = Canali
audit-family-messages = Messaggi
audit-family-voice = Vocale

## Nomi al posto di ciò che non si può nominare

audit-someone = Qualcuno
audit-deleted-role = un ruolo eliminato
audit-private-channel = un canale privato
audit-unknown-category = una categoria
audit-permission-unknown = Permesso { $bit }

## Frasi

audit-community-create = { $actor } ha creato la community
audit-community-update = { $actor } ha aggiornato la community
audit-roles-activate = { $actor } ha portato la community ai nuovi ruoli
audit-everyone-update = { $actor } ha cambiato cosa può fare { $role }
audit-role-create = { $actor } ha creato il ruolo { $role }
audit-role-update = { $actor } ha aggiornato il ruolo { $role }
audit-role-delete = { $actor } ha eliminato il ruolo { $role }
audit-member-role-give = { $actor } ha assegnato a { $member } il ruolo { $role }
audit-member-role-take = { $actor } ha tolto il ruolo { $role } a { $member }
audit-member-roles-update = { $actor } ha cambiato i ruoli di { $member }
audit-member-ban = { $actor } ha bannato { $member }
audit-member-unban = { $actor } ha revocato il ban a { $member }
audit-banlist-update = { $actor } ha aggiornato la lista dei ban
audit-member-kick = { $actor } ha espulso { $member }
audit-member-timeout = { $actor } ha messo { $member } in timeout
audit-member-timeout-until = { $actor } ha messo { $member } in timeout fino a { $until }
audit-member-timeout-remove = { $actor } ha revocato il timeout a { $member }
audit-nick-set-own = { $actor } ha impostato il proprio soprannome su { $nick }
audit-nick-set = { $actor } ha impostato il soprannome di { $member } su { $nick }
audit-nick-remove-own = { $actor } ha rimosso il proprio soprannome
audit-nick-remove = { $actor } ha rimosso il soprannome di { $member }
audit-channel-create = { $actor } ha creato il canale { $channel }
audit-channel-create-private = { $actor } ha creato il canale privato { $channel }
audit-channel-create-voice = { $actor } ha creato il canale vocale { $channel }
audit-channel-create-private-voice = { $actor } ha creato il canale vocale privato { $channel }
audit-channel-update = { $actor } ha aggiornato { $channel }
audit-channel-delete = { $actor } ha eliminato il canale { $channel }
audit-category-create = { $actor } ha creato la categoria { $category }
audit-category-update = { $actor } ha aggiornato la categoria { $category }
audit-category-delete = { $actor } ha eliminato la categoria { $category }
audit-overwrite-create = { $actor } ha impostato i permessi di { $target } in { $channel }
audit-overwrite-update = { $actor } ha cambiato i permessi di { $target } in { $channel }
audit-overwrite-delete = { $actor } ha azzerato i permessi di { $target } in { $channel }
audit-channel-sync = { $actor } ha sincronizzato { $channel } con { $category }
audit-channel-unsync = { $actor } ha scollegato { $channel } dalla sua categoria
audit-message-pin = { $actor } ha fissato un messaggio di { $author } in { $channel }
audit-message-unpin = { $actor } ha rimosso dai fissati un messaggio di { $author } in { $channel }
audit-pins-update = { $actor } ha modificato i messaggi fissati in { $channel }
audit-message-delete = { $actor } ha eliminato un messaggio di { $author } in { $channel }
audit-invite-create = { $count ->
    [one] { $actor } ha creato un link di invito
    [many] { $actor } ha creato { $count } di link di invito
   *[other] { $actor } ha creato { $count } link di invito
}
audit-invite-delete = { $count ->
    [one] { $actor } ha revocato un link di invito
    [many] { $actor } ha revocato { $count } di link di invito
   *[other] { $actor } ha revocato { $count } link di invito
}
audit-keys-lockdown = { $actor } ha bloccato la community e ne ha rinnovato le chiavi
audit-keys-rotate = { $actor } ha rinnovato le chiavi della community
audit-voice-mute = { $actor } ha silenziato { $member } in { $channel }
audit-voice-unmute = { $actor } ha riattivato { $member } in { $channel }
audit-voice-deafen = { $actor } ha disattivato l'audio in ingresso di { $member } in { $channel }
audit-voice-undeafen = { $actor } ha riattivato l'audio in ingresso di { $member } in { $channel }
audit-voice-move = { $actor } ha spostato { $member } in { $channel }
audit-voice-disconnect = { $actor } ha disconnesso { $member } da { $channel }
audit-unknown = { $actor } ha fatto una modifica

## Dettagli, una riga ciascuno

audit-view-chat = Testo
audit-view-voice = Vocale
audit-view-forum = Forum
audit-colour-none = nessuno
audit-detail-rename = Nome: { $old } → { $new }
audit-detail-name = Nome: { $new }
audit-detail-description = Ha cambiato la descrizione
audit-detail-description-removed = Ha rimosso la descrizione
audit-detail-topic = Argomento: { $topic }
audit-detail-topic-removed = Ha rimosso l'argomento
audit-detail-icon-added = Ha aggiunto l'icona
audit-detail-icon-removed = Ha rimosso l'icona
audit-detail-icon-changed = Ha cambiato l'icona
audit-detail-banner-added = Ha aggiunto il banner
audit-detail-banner-removed = Ha rimosso il banner
audit-detail-banner-changed = Ha cambiato il banner
audit-detail-landing = I nuovi membri iniziano in { $channel }
audit-detail-landing-default = I nuovi membri iniziano nel canale predefinito
audit-detail-system-off = Ha disattivato i messaggi di ingresso e uscita
audit-detail-system = I messaggi di ingresso e uscita vanno in { $channel }
audit-detail-system-default = I messaggi di ingresso e uscita vanno nel canale predefinito
audit-detail-relay-added = Ha aggiunto il relay { $relay }
audit-detail-relay-removed = Ha rimosso il relay { $relay }
audit-detail-voice-relay-added = Ha aggiunto il relay vocale { $relay }
audit-detail-voice-relay-removed = Ha rimosso il relay vocale { $relay }
audit-detail-recolour = Colore: { $old } → { $new }
audit-detail-colour = Colore: { $new }
audit-detail-permissions = Permessi: { $list }
audit-detail-granted = Concessi: { $list }
audit-detail-revoked = Revocati: { $list }
audit-detail-allowed = Consentiti: { $list }
audit-detail-unallowed = Non più consentiti: { $list }
audit-detail-denied = Negati: { $list }
audit-detail-undenied = Non più negati: { $list }
audit-detail-position = L'ha spostato nell'elenco
audit-detail-display = Mostrato separatamente nell'elenco dei membri
audit-detail-display-off = Non più mostrato separatamente nell'elenco dei membri
audit-detail-mentionable = Chiunque può menzionarlo
audit-detail-mentionable-off = Non più menzionabile da tutti
audit-detail-view = Tipo: { $old } → { $new }
audit-detail-private = L'ha reso privato
audit-detail-moved = Spostato in { $category }
audit-detail-uncategorised = Tolto dalla sua categoria
audit-detail-role-added = Ha aggiunto { $role }
audit-detail-role-removed = Ha rimosso { $role }
audit-detail-no-roles = Nessun ruolo
audit-detail-roles = Ha { $roles }
audit-detail-renick = Soprannome: { $old } → { $new }
audit-detail-nick-removed = Prima: { $old }
audit-detail-no-bans = Nessuno è bannato
audit-detail-bans = Bannati: { $members }
audit-detail-partial = Quello che c'era prima è stato compattato quando sono state rinnovate le chiavi della community, quindi non si sa cosa sia cambiato.

## Quando è avvenuta una voce

audit-just-now = Adesso
audit-minutes-ago = { $count ->
    [one] Un minuto fa
    [many] { $count } di minuti fa
   *[other] { $count } minuti fa
}
audit-today-at = Oggi alle { $time }
audit-yesterday-at = Ieri alle { $time }
