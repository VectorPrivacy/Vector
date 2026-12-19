moderation-title = Moderation
moderation-unnamed = Fællesskab
moderation-epoch = Epoke { $epoch }
moderation-close = Luk
moderation-tab-members = Medlemmer
moderation-tab-policies = Politikker
moderation-search = Søg efter medlemmer...

moderation-ago-unknown = ukendt
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } t
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto markeret.
   *[other] Raid: { $count } konti markeret.
}
moderation-raid-cohort = { $count } skrev “{ $sample }”.
moderation-raid-burst = { $count } kom med inden for { $span } af hinanden.
moderation-raid-unticked = De er fravalgt fra start, så de er dem, der fjernes.
moderation-publishing = Udgiver. Lad dette stå åbent, til det er færdigt.

moderation-stat-members = Medlemmer
moderation-stat-trusted = Betroede
moderation-stat-staff = Stab
moderation-stat-flagged = Markeret

moderation-filter-all = Alle
moderation-filter-removing = Fjernes
moderation-filter-staying = Bliver
moderation-kept-note = Alle beholdes som standard. Fjern markeringen ved en person for at lukke vedkommende ude ved næste rotation.
moderation-no-match = Ingen medlemmer matcher.
moderation-protected = Beskyttet
moderation-badge-owner = Ejer
moderation-badge-you = Dig
moderation-badge-staff = Stab
moderation-badge-regular = Fast
moderation-badge-check = Tjek
moderation-meta-here = her i <b>{ $age }</b>
moderation-meta-age-unknown = alder ukendt
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> besked
   *[other] <b>{ $count }</b> beskeder
}
moderation-meta-distinct = <b>{ $count }</b> forskellige
moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> bliver
moderation-removing = <b>{ $count }</b> fjernes
moderation-banlist = bandlysningsliste { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Tilbagekald { $count } invitation
   *[other] Tilbagekald { $count } invitationer
}
moderation-no-invites = Ingen invitationslinks
moderation-remove-rotate = Fjern { $count } og roter
moderation-rotate = Roter nøgler
moderation-ban-rotate-count = Bandlys { $count } og roter
moderation-ban-rotate = Bandlys og roter
moderation-banlist-full = { $room ->
    [one] Bandlysningslisten rummer { $max }; kun { $room } plads er ledig. Roter i stedet: der er ingen grænse.
   *[other] Bandlysningslisten rummer { $max }; kun { $room } pladser er ledige. Roter i stedet: der er ingen grænse.
}

moderation-revoke-title = Tilbagekald alle invitationslinks
moderation-revoke-text = { $count ->
    [one] Afvikle det offentlige invitationslink? Ingen, der har det, kan længere deltage. Eksisterende medlemmer påvirkes ikke.
   *[other] Afvikle alle { $count } offentlige invitationslinks? Ingen, der har et af dem, kan længere deltage. Eksisterende medlemmer påvirkes ikke.
}
moderation-remove-title = Fjern medlemmer og roter
moderation-remove-text = { $count ->
    [one] Fjern { $count } medlem fra fællesskabet, og opret derefter en ny epoke, som kun de { $kept } tilbageværende kan følge. Vedkommende fjernes fra alles medlemsliste og mister adgang, uden at blive bandlyst.
   *[other] Fjern { $count } medlemmer fra fællesskabet, og opret derefter en ny epoke, som kun de { $kept } tilbageværende kan følge. De fjernes fra alles medlemsliste og mister adgang, uden at blive bandlyst.
}
moderation-remove-slow = Dette udgiver én fjernelse pr. medlem, så { $count } tager et stykke tid.
moderation-rotate-title = Roter nøgler
moderation-rotate-text = Opret en ny epoke for alle, der i øjeblikket er i fællesskabet. Brug det, når et invitationslink er lækket, men medlemmerne alle er ægte.
moderation-links-live = { $count ->
    [one] 1 invitationslink er stadig aktivt. Alle, der har det, kan komme med igen lige efter. Tilbagekald det først.
   *[other] { $count } invitationslinks er stadig aktive. Alle, der har et af dem, kan komme med igen lige efter. Tilbagekald dem først.
}
moderation-ban-title = Bandlys og roter
moderation-ban-text = { $count ->
    [one] Bandlys { $count } medlem, og roter nøglerne uden om vedkommende. Medlemmet sættes på bandlysningslisten, fratages alle roller og kan ikke komme med igen, før bandlysningen er ophævet.
   *[other] Bandlys { $count } medlemmer, og roter nøglerne uden om dem. De sættes på bandlysningslisten, fratages alle roller og kan ikke komme med igen, før bandlysningen er ophævet.
}

moderation-revoking = Tilbagekalder invitationslinks…
moderation-revoked = { $count ->
    [one] { $count } invitationslink tilbagekaldt
   *[other] { $count } invitationslinks tilbagekaldt
}
moderation-revoked-some = { $count } tilbagekaldt, { $failed } mislykkedes
moderation-revoke-failed = Kunne ikke tilbagekalde
moderation-banning = Bandlyser { $count }…
moderation-removing-progress = Fjerner { $done }/{ $total }
moderation-removing-percent = { $percent } % — lad dette stå åbent, til det er færdigt.
moderation-rotating = Roterer nøgler…
moderation-banned = { $count } bandlyst og roteret.
moderation-removed = { $count } fjernet og roteret.
moderation-removed-refused = { $count } fjernet og roteret. { $refused } afviste.
moderation-rotated = Nøgler roteret.
moderation-ban-failed = Kunne ikke bandlyse
moderation-ban-unrotated = Bandlyst, men nøglerne blev IKKE roteret
moderation-ban-unrotated-text = { $count ->
    [one] Kontoen er bandlyst og kan ikke skrive. Den har stadig den nuværende nøgle og kan LÆSE, indtil en rotation er gennemført. Brug Roter nøgler for at gøre det færdigt.
   *[other] De { $count } konti er bandlyst og kan ikke skrive. De har stadig den nuværende nøgle og kan LÆSE, indtil en rotation er gennemført. Brug Roter nøgler for at gøre det færdigt.
}
moderation-remove-failed = Kunne ikke gennemføre fjernelsen
moderation-no-data = Ingen moderationsdata.
