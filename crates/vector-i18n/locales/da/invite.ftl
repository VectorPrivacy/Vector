### da: machine-drafted, awaiting review by native speakers.
invite-label-title = Giv linket et navn
invite-label-text = Valgfrit. Med et navn kan du se, hvilket link folk kommer ind via (fx ”Reddit”, ”Twitter”). Lad feltet stå tomt for at springe over.
invite-label-create = Opret link
invite-label-placeholder = Navn (valgfrit)

invite-creating = Opretter link...
invite-revoking = Tilbagekalder…
invite-privatizing = Gør fællesskabet privat
invite-privatized = Fællesskabet er nu privat
invite-privatize-failed = Kunne ikke gøre fællesskabet privat

invite-public-title = Vil du gøre fællesskabet offentligt?
invite-public-text = Når du opretter et invitationslink, bliver fællesskabet <b>offentligt</b>: Alle med linket kan deltage. Du kan gøre det privat igen senere ved at tilbagekalde alle links.
invite-public-confirm = Gør offentligt
invite-private-title = Vil du gøre fællesskabet privat?
invite-private-text = Når du tilbagekalder det sidste invitationslink, bliver fællesskabet <b>privat</b> igen. Det kan tage et par sekunder.
invite-private-confirm = Gør privat

invite-sending = { $count ->
    [one] Inviterer { $count } person…
   *[other] Inviterer { $count } personer…
}
invite-sent = { $count ->
    [one] { $count } person inviteret!
   *[other] { $count } personer inviteret!
}
invite-partial = { $ok } inviteret, { $failed } kunne ikke inviteres.

invite-public = Offentlig
invite-private = Privat

invite-public-tip = Alle med et link kan deltage
invite-private-tip = Kun med invitation – ingen offentlige links
invite-view-others = { $count ->
    [one] Se { $count } anden invitation
   *[other] Se { $count } andre invitationer
}
invite-member-links = { $count ->
    [one] { $name } har { $count } aktivt invitationslink
   *[other] { $name } har { $count } aktive invitationslinks
}
invite-none-yet = Ingen aktive links endnu. Opret et for at begynde at invitere.
invite-none-own = Du har ingen egne links endnu. Opret et for at begynde at invitere.
invite-links-title = Invitationslinks
invite-links-text = Alle med et link kan deltage. Tilbagekald alle links for at gøre det privat igen.
invite-link-unlabelled = Invitation · { $tail }
invite-link-joins = { $count ->
    [one] { $count } medlem kom med via dette link
   *[other] { $count } medlemmer kom med via dette link
}
invite-copy-link = Kopiér link
invite-revoke-link = Tilbagekald link
invite-creating-short = Opretter…
invite-create-link = Opret invitationslink
invite-title = Invitér til { $name }
invite-lead = Få folk med i dit fællesskab.
invite-direct-title = Direkte invitationer
invite-direct-text = Vælg kontakter, du vil invitere, eller indsæt en npub for at tilføje en ny.
invite-send = Invitér { $count }
invite-done = Færdig
