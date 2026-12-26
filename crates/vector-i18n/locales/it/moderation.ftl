### it: machine-drafted, awaiting review by native speakers.

moderation-title = Moderazione
moderation-unnamed = Community
moderation-epoch = Versione delle chiavi { $epoch }
moderation-close = Chiudi
moderation-tab-members = Membri
moderation-tab-policies = Regole
moderation-search = Cerca membri...

moderation-ago-unknown = sconosciuto
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }min
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }g
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }a

moderation-raid = { $count ->
    [one] Raid: { $count } account segnalato.
    [many] Raid: { $count } di account segnalati.
   *[other] Raid: { $count } account segnalati.
}
moderation-raid-cohort = { $count } hanno scritto “{ $sample }”.
moderation-raid-burst = { $count } sono entrati nell'arco di { $span }.
moderation-raid-unticked = Appaiono senza spunta: sono gli account che verranno rimossi.
moderation-publishing = Pubblicazione in corso. Tieni aperto finché non finisce.

moderation-stat-members = Membri
moderation-stat-trusted = Fidati
moderation-stat-staff = Staff
moderation-stat-flagged = Segnalati

moderation-filter-all = Tutti
moderation-filter-removing = Escono
moderation-filter-staying = Restano
moderation-kept-note = Per impostazione predefinita restano tutti. Togli la spunta a qualcuno per fargli perdere l'accesso al prossimo rinnovo delle chiavi.
moderation-no-match = Nessun membro corrisponde.
moderation-protected = Protetto
moderation-badge-owner = Proprietario
moderation-badge-you = Tu
moderation-badge-staff = Staff
moderation-badge-regular = Abituale
moderation-badge-check = Da controllare
moderation-meta-here = qui da <b>{ $age }</b>
moderation-meta-age-unknown = anzianità sconosciuta
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msg
    [many] <b>{ $count }</b> di msg
   *[other] <b>{ $count }</b> msg
}
moderation-meta-distinct = <b>{ $count }</b> distinti
moderation-meta-via = tramite { $label }

moderation-staying = <b>{ $count }</b> restano
moderation-removing = <b>{ $count }</b> escono
moderation-banlist = lista dei ban { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revoca { $count } invito
    [many] Revoca { $count } di inviti
   *[other] Revoca { $count } inviti
}
moderation-no-invites = Nessun link di invito
moderation-remove-rotate = Rimuovi { $count } e rinnova le chiavi
moderation-rotate = Rinnova le chiavi
moderation-ban-rotate-count = Banna { $count } e rinnova le chiavi
moderation-ban-rotate = Banna e rinnova le chiavi
moderation-banlist-full = { $room ->
    [one] La lista dei ban arriva a { $max } e resta solo { $room } posto. Meglio rinnovare le chiavi: lì non c'è limite.
   *[other] La lista dei ban arriva a { $max } e restano solo { $room } posti. Meglio rinnovare le chiavi: lì non c'è limite.
}

moderation-revoke-title = Revoca tutti i link di invito
moderation-revoke-text = { $count ->
    [one] Revocare il link di invito pubblico? Chi ce l'ha non potrà più entrare. Per i membri attuali non cambia nulla.
   *[other] Revocare tutti i { $count } link di invito pubblici? Chi ne ha uno non potrà più entrare. Per i membri attuali non cambia nulla.
}
moderation-remove-title = Rimuovi membri e rinnova le chiavi
moderation-remove-text = { $count ->
    [one] { $count } membro esce dalla community e le chiavi vengono rinnovate, così solo le { $kept } persone rimaste possono continuare a leggere. Sparisce dalla lista dei membri e perde l'accesso, ma senza ban.
   *[other] { $count } membri escono dalla community e le chiavi vengono rinnovate, così solo le { $kept } persone rimaste possono continuare a leggere. Spariscono dalla lista dei membri e perdono l'accesso, ma senza ban.
}
moderation-remove-slow = Va pubblicata una rimozione per ogni membro, quindi con { $count } ci vorrà un po'.
moderation-rotate-title = Rinnova le chiavi
moderation-rotate-text = Rinnova le chiavi per tutti i membri attuali. Usalo se un link di invito è finito in giro ma i membri sono tutti affidabili.
moderation-links-live = { $count ->
    [one] C'è ancora 1 link di invito attivo. Chi ce l'ha può rientrare subito dopo. Revocalo prima.
   *[other] Ci sono ancora { $count } link di invito attivi. Chi ne ha uno può rientrare subito dopo. Revocali prima.
}
moderation-ban-title = Banna e rinnova le chiavi
moderation-ban-text = { $count ->
    [one] { $count } membro viene bannato e le chiavi vengono rinnovate senza includerlo. Finisce nella lista dei ban, perde tutti i ruoli e non può rientrare finché il ban non viene revocato.
   *[other] { $count } membri vengono bannati e le chiavi vengono rinnovate senza includerli. Finiscono nella lista dei ban, perdono tutti i ruoli e non possono rientrare finché il ban non viene revocato.
}

moderation-revoking = Revoca dei link di invito…
moderation-revoked = { $count ->
    [one] Revocato { $count } link di invito
    [many] Revocati { $count } di link di invito
   *[other] Revocati { $count } link di invito
}
moderation-revoked-some = Revocati { $count }, { $failed } non riusciti
moderation-revoke-failed = Impossibile revocare
moderation-banning = Ban di { $count } in corso…
moderation-removing-progress = Rimozione { $done }/{ $total }
moderation-removing-percent = { $percent }% — tieni aperto finché non finisce.
moderation-rotating = Rinnovo delle chiavi…
moderation-banned = { $count } bannati, chiavi rinnovate.
moderation-removed = { $count } rimossi, chiavi rinnovate.
moderation-removed-refused = { $count } rimossi, chiavi rinnovate. { $refused } non rimossi.
moderation-rotated = Chiavi rinnovate.
moderation-ban-failed = Impossibile bannare
moderation-ban-unrotated = Ban applicato, ma le chiavi NON sono state rinnovate
moderation-ban-unrotated-text = { $count ->
    [one] L'account ({ $count }) è bannato e non può scrivere, ma ha ancora la chiave attuale e può LEGGERE finché le chiavi non vengono rinnovate. Usa “Rinnova le chiavi” per finire.
   *[other] I { $count } account sono bannati e non possono scrivere, ma hanno ancora la chiave attuale e possono LEGGERE finché le chiavi non vengono rinnovate. Usa “Rinnova le chiavi” per finire.
}
moderation-remove-failed = Impossibile completare la rimozione
moderation-no-data = Nessun dato di moderazione.
