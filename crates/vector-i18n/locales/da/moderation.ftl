### da: machine-drafted, awaiting review by native speakers.
moderation-title = Moderation
moderation-unnamed = Fællesskab
moderation-epoch = Nøgleperiode { $epoch }
moderation-close = Luk
moderation-tab-members = Medlemmer
moderation-tab-policies = Regelsæt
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
moderation-raid-cohort = { $count } skrev ”{ $sample }”.
moderation-raid-burst = { $count } kom med inden for { $span } af hinanden.
moderation-raid-unticked = De er fravalgt fra start, så det er dem, der bliver fjernet.
moderation-publishing = Udgiver. Lad vinduet være åbent, til det er færdigt.

moderation-stat-members = Medlemmer
moderation-stat-trusted = Betroede
moderation-stat-staff = Staff
moderation-stat-flagged = Markeret

moderation-filter-all = Alle
moderation-filter-removing = Fjernes
moderation-filter-staying = Bliver
moderation-kept-note = Alle beholdes som standard. Fjern markeringen ved en person for at lukke vedkommende ude ved næste nøglefornyelse.
moderation-no-match = Ingen medlemmer fundet.
moderation-protected = Beskyttet
moderation-badge-owner = Ejer
moderation-badge-you = Dig
moderation-badge-staff = Staff
moderation-badge-regular = Fast medlem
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
moderation-banlist = bandlyste { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Tilbagekald { $count } invitation
   *[other] Tilbagekald { $count } invitationer
}
moderation-no-invites = Ingen invitationslinks
moderation-remove-rotate = Fjern { $count }, og forny nøgler
moderation-rotate = Forny nøgler
moderation-ban-rotate-count = Bandlys { $count }, og forny nøgler
moderation-ban-rotate = Bandlys, og forny nøgler
moderation-banlist-full = { $room ->
    [one] Listen over bandlyste kan rumme { $max }, og der er kun { $room } plads ledig. Forny nøglerne i stedet: Det har ingen grænse.
   *[other] Listen over bandlyste kan rumme { $max }, og der er kun { $room } pladser ledige. Forny nøglerne i stedet: Det har ingen grænse.
}

moderation-revoke-title = Tilbagekald alle invitationslinks
moderation-revoke-text = { $count ->
    [one] Vil du tilbagekalde det offentlige invitationslink? Dem, der har det, kan ikke længere deltage. Nuværende medlemmer påvirkes ikke.
   *[other] Vil du tilbagekalde alle { $count } offentlige invitationslinks? Dem, der har et af dem, kan ikke længere deltage. Nuværende medlemmer påvirkes ikke.
}
moderation-remove-title = Fjern medlemmer, og forny nøgler
moderation-remove-text = { $count ->
    [one] { $count } medlem fjernes fra fællesskabet, og derefter får kun de { $kept } tilbageværende de nye nøgler. Personen forsvinder fra alles medlemsliste og mister adgangen, men bliver ikke bandlyst.
   *[other] { $count } medlemmer fjernes fra fællesskabet, og derefter får kun de { $kept } tilbageværende de nye nøgler. De forsvinder fra alles medlemsliste og mister adgangen, men bliver ikke bandlyst.
}
moderation-remove-slow = Der udgives én fjernelse pr. medlem, så { $count } tager et stykke tid.
moderation-rotate-title = Forny nøgler
moderation-rotate-text = Giver alle, der er i fællesskabet lige nu, nye nøgler. Brug det, når et invitationslink er lækket, men alle medlemmerne er ægte.
moderation-links-live = { $count ->
    [one] 1 invitationslink er stadig aktivt. Alle, der har det, kan komme med igen lige bagefter. Tilbagekald det først.
   *[other] { $count } invitationslinks er stadig aktive. Alle, der har et af dem, kan komme med igen lige bagefter. Tilbagekald dem først.
}
moderation-ban-title = Bandlys, og forny nøgler
moderation-ban-text = { $count ->
    [one] { $count } medlem bandlyses, og nøglerne fornyes for alle andre. Medlemmet kommer på listen over bandlyste, mister alle roller og kan ikke komme med igen, før bandlysningen er ophævet.
   *[other] { $count } medlemmer bandlyses, og nøglerne fornyes for alle andre. De kommer på listen over bandlyste, mister alle roller og kan ikke komme med igen, før bandlysningen er ophævet.
}

moderation-revoking = Tilbagekalder invitationslinks…
moderation-revoked = { $count ->
    [one] { $count } invitationslink tilbagekaldt
   *[other] { $count } invitationslinks tilbagekaldt
}
moderation-revoked-some = { $count } tilbagekaldt, { $failed } kunne ikke tilbagekaldes
moderation-revoke-failed = Kunne ikke tilbagekalde
moderation-banning = Bandlyser { $count }…
moderation-removing-progress = Fjerner { $done }/{ $total }
moderation-removing-percent = { $percent } % – lad vinduet være åbent, til det er færdigt.
moderation-rotating = Fornyer nøgler…
moderation-banned = { $count } bandlyst, og nøglerne er fornyet.
moderation-removed = { $count } fjernet, og nøglerne er fornyet.
moderation-removed-refused = { $count } fjernet, og nøglerne er fornyet. { $refused } blev afvist.
moderation-rotated = Nøglerne er fornyet.
moderation-ban-failed = Kunne ikke bandlyse
moderation-ban-unrotated = Bandlyst, men nøglerne blev IKKE fornyet
moderation-ban-unrotated-text = { $count ->
    [one] Kontoen er bandlyst og kan ikke skrive. Den har stadig den nuværende nøgle og kan LÆSE med, indtil nøglerne er fornyet. Brug Forny nøgler for at gøre det færdigt.
   *[other] De { $count } konti er bandlyst og kan ikke skrive. De har stadig den nuværende nøgle og kan LÆSE med, indtil nøglerne er fornyet. Brug Forny nøgler for at gøre det færdigt.
}
moderation-remove-failed = Kunne ikke gennemføre fjernelsen
moderation-no-data = Ingen moderationsdata.
