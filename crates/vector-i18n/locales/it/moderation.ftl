### it: machine-drafted, awaiting review by native speakers.

moderation-title = Moderazione
moderation-unnamed = Community
moderation-epoch = Epoca { $epoch }
moderation-close = Chiudi
moderation-tab-members = Membri
moderation-tab-policies = Policy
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
moderation-raid-burst = { $count } sono entrati a distanza di { $span } l'uno dall'altro.
moderation-raid-unticked = Partono senza spunta, quindi sono quelli che verranno rimossi.
moderation-publishing = Pubblicazione in corso. Tieni aperto finché non finisce.

moderation-stat-members = Membri
moderation-stat-trusted = Fidati
moderation-stat-staff = Staff
moderation-stat-flagged = Segnalati

moderation-filter-all = Tutti
moderation-filter-removing = Da rimuovere
moderation-filter-staying = Che restano
moderation-kept-note = Tutti restano per impostazione predefinita. Togli la spunta a qualcuno per escluderlo alla prossima rotazione.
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
moderation-removing = <b>{ $count }</b> da rimuovere
moderation-banlist = lista dei ban { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Revoca { $count } invito
    [many] Revoca { $count } di inviti
   *[other] Revoca { $count } inviti
}
moderation-no-invites = Nessun link di invito
moderation-remove-rotate = Rimuovi { $count } e ruota
moderation-rotate = Ruota le chiavi
moderation-ban-rotate-count = Banna { $count } e ruota
moderation-ban-rotate = Banna e ruota
moderation-banlist-full = { $room ->
    [one] La lista dei ban contiene { $max } voci; resta libero solo { $room } posto. Ruota le chiavi: non ha limiti.
   *[other] La lista dei ban contiene { $max } voci; restano liberi solo { $room } posti. Ruota le chiavi: non ha limiti.
}

moderation-revoke-title = Revoca tutti i link di invito
moderation-revoke-text = { $count ->
    [one] Ritirare il link di invito pubblico? Chi lo possiede non potrà più entrare. I membri esistenti non sono interessati.
    [many] Ritirare tutti i { $count } di link di invito pubblici? Chi ne possiede uno non potrà più entrare. I membri esistenti non sono interessati.
   *[other] Ritirare tutti i { $count } link di invito pubblici? Chi ne possiede uno non potrà più entrare. I membri esistenti non sono interessati.
}
moderation-remove-title = Rimuovi membri e ruota
moderation-remove-text = { $count ->
    [one] Rimuovere { $count } membro dalla community, poi creare una nuova epoca che possono seguire solo i { $kept } rimasti. Viene tolto dalla lista dei membri di tutti e perde l'accesso, senza essere bannato.
    [many] Rimuovere { $count } di membri dalla community, poi creare una nuova epoca che possono seguire solo i { $kept } rimasti. Vengono tolti dalla lista dei membri di tutti e perdono l'accesso, senza essere bannati.
   *[other] Rimuovere { $count } membri dalla community, poi creare una nuova epoca che possono seguire solo i { $kept } rimasti. Vengono tolti dalla lista dei membri di tutti e perdono l'accesso, senza essere bannati.
}
moderation-remove-slow = Viene pubblicata una rimozione per ogni membro, quindi { $count } richiederanno un po' di tempo.
moderation-rotate-title = Ruota le chiavi
moderation-rotate-text = Crea una nuova epoca per tutti i membri attuali della community. Usalo quando un link di invito è trapelato ma i membri sono tutti reali.
moderation-links-live = { $count ->
    [one] 1 link di invito è ancora attivo. Chi lo possiede può rientrare subito dopo. Revocalo prima.
   *[other] { $count } link di invito sono ancora attivi. Chi ne possiede uno può rientrare subito dopo. Revocali prima.
}
moderation-ban-title = Banna e ruota
moderation-ban-text = { $count ->
    [one] Bannare { $count } membro e ruotare le chiavi escludendolo. Viene aggiunto alla lista dei ban, privato di ogni ruolo e non può rientrare finché non viene sbannato.
    [many] Bannare { $count } di membri e ruotare le chiavi escludendoli. Vengono aggiunti alla lista dei ban, privati di ogni ruolo e non possono rientrare finché non vengono sbannati.
   *[other] Bannare { $count } membri e ruotare le chiavi escludendoli. Vengono aggiunti alla lista dei ban, privati di ogni ruolo e non possono rientrare finché non vengono sbannati.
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
moderation-rotating = Rotazione delle chiavi…
moderation-banned = Bannati { $count } e ruotate le chiavi.
moderation-removed = Rimossi { $count } e ruotate le chiavi.
moderation-removed-refused = Rimossi { $count } e ruotate le chiavi. { $refused } rifiutati.
moderation-rotated = Chiavi ruotate.
moderation-ban-failed = Impossibile bannare
moderation-ban-unrotated = Bannato, ma le chiavi NON sono state ruotate
moderation-ban-unrotated-text = { $count ->
    [one] { $count } account è bannato e non può scrivere. Ha ancora la chiave attuale e può LEGGERE finché non avviene una rotazione. Usa Ruota le chiavi per finire.
    [many] I { $count } di account sono bannati e non possono scrivere. Hanno ancora la chiave attuale e possono LEGGERE finché non avviene una rotazione. Usa Ruota le chiavi per finire.
   *[other] I { $count } account sono bannati e non possono scrivere. Hanno ancora la chiave attuale e possono LEGGERE finché non avviene una rotazione. Usa Ruota le chiavi per finire.
}
moderation-remove-failed = Impossibile completare la rimozione
moderation-no-data = Nessun dato di moderazione.
