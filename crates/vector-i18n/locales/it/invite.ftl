### it: machine-drafted, awaiting review by native speakers.

invite-label-title = Dai un'etichetta a questo link
invite-label-text = Facoltativo. Un'etichetta ti permette di vedere da quale link entrano le persone (es. “Reddit”, “Twitter”). Lascia vuoto per saltare.
invite-label-create = Crea link
invite-label-placeholder = Etichetta (facoltativa)

invite-creating = Creazione del link...
invite-revoking = Revoca in corso…
invite-privatizing = Rendo privata la community
invite-privatized = La community ora è privata
invite-privatize-failed = Impossibile renderla privata

invite-public-title = Rendere pubblica la community?
invite-public-text = Creando un link di invito questa community diventa <b>pubblica</b>: chiunque abbia il link può entrare. Potrai renderla di nuovo privata revocando tutti i link.
invite-public-confirm = Rendi pubblica
invite-private-title = Rendere privata la community?
invite-private-text = Revocando l'ultimo link di invito questa community torna <b>privata</b>. Potrebbe richiedere qualche secondo.
invite-private-confirm = Rendi privata

invite-sending = { $count ->
    [one] Invito di { $count } persona…
    [many] Invito di { $count } di persone…
   *[other] Invito di { $count } persone…
}
invite-sent = { $count ->
    [one] { $count } persona invitata!
    [many] { $count } di persone invitate!
   *[other] { $count } persone invitate!
}
invite-partial = Invitati { $ok }, { $failed } non riusciti.

invite-public = Pubblica
invite-private = Privata

invite-public-tip = Chiunque abbia un link può entrare
invite-private-tip = Solo su invito — nessun link pubblico
invite-view-others = { $count ->
    [one] Vedi { $count } altro invito
    [many] Vedi { $count } di altri inviti
   *[other] Vedi altri { $count } inviti
}
invite-member-links = { $count ->
    [one] { $name } ha { $count } link di invito attivo
    [many] { $name } ha { $count } di link di invito attivi
   *[other] { $name } ha { $count } link di invito attivi
}
invite-none-yet = Nessun link attivo. Creane uno per iniziare a invitare.
invite-none-own = Non hai ancora link tuoi. Creane uno per iniziare a invitare.
invite-links-title = Link di invito
invite-links-text = Chiunque abbia un link può entrare. Revoca tutti i link per tornare privati.
invite-link-unlabelled = Invito · { $tail }
invite-link-joins = { $count ->
    [one] { $count } membro è entrato con questo link
    [many] { $count } di membri sono entrati con questo link
   *[other] { $count } membri sono entrati con questo link
}
invite-copy-link = Copia link
invite-revoke-link = Revoca link
invite-creating-short = Creazione…
invite-create-link = Crea link di invito
invite-title = Invita in { $name }
invite-lead = Porta le persone nella tua community.
invite-direct-title = Inviti diretti
invite-direct-text = Scegli i contatti da invitare o incolla un npub per aggiungere qualcuno di nuovo.
invite-send = Invita { $count }
invite-done = Fatto
