### nb: machine-drafted, awaiting review by native speakers.
moderation-title = Moderering
moderation-unnamed = Fellesskap
moderation-epoch = Epoke { $epoch }
moderation-close = Lukk
moderation-tab-members = Medlemmer
moderation-tab-policies = Regelsett
moderation-search = Søk etter medlemmer …

moderation-ago-unknown = ukjent
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } t
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto er flagget.
   *[other] Raid: { $count } kontoer er flagget.
}
moderation-raid-cohort = { $count } skrev «{ $sample }».
moderation-raid-burst = { $count } ble med i løpet av { $span }.
moderation-raid-unticked = De er ikke avkrysset, så det er de som blir fjernet.
moderation-publishing = Lagrer. La vinduet stå åpent til det er ferdig.

moderation-stat-members = Medlemmer
moderation-stat-trusted = Pålitelige
moderation-stat-staff = Stab
moderation-stat-flagged = Flagget

moderation-filter-all = Alle
moderation-filter-removing = Fjernes
moderation-filter-staying = Beholdes
moderation-kept-note = I utgangspunktet beholdes alle. Fjern krysset ved dem som skal miste tilgangen når nøklene byttes.
moderation-no-match = Ingen treff.
moderation-protected = Beskyttet
moderation-badge-owner = Eier
moderation-badge-you = Deg
moderation-badge-staff = Stab
moderation-badge-regular = Vanlig
moderation-badge-check = Sjekk
moderation-meta-here = her i <b>{ $age }</b>
moderation-meta-age-unknown = ukjent hvor lenge
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> melding
   *[other] <b>{ $count }</b> meldinger
}
moderation-meta-distinct = <b>{ $count }</b> forskjellige
moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> beholdes
moderation-removing = <b>{ $count }</b> fjernes
moderation-banlist = utestengte { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Trekk tilbake { $count } invitasjon
   *[other] Trekk tilbake { $count } invitasjoner
}
moderation-no-invites = Ingen invitasjonslenker
moderation-remove-rotate = Fjern { $count } og bytt nøkler
moderation-rotate = Bytt nøkler
moderation-ban-rotate-count = Utesteng { $count } og bytt nøkler
moderation-ban-rotate = Utesteng og bytt nøkler
moderation-banlist-full = { $room ->
    [one] Listen over utestengte har plass til { $max }, og bare { $room } plass er ledig. Bytt nøkler i stedet, for det har ingen grense.
   *[other] Listen over utestengte har plass til { $max }, og bare { $room } plasser er ledige. Bytt nøkler i stedet, for det har ingen grense.
}

moderation-revoke-title = Trekk tilbake alle invitasjonslenker
moderation-revoke-text = { $count ->
    [one] Trekke tilbake den offentlige invitasjonslenken? Den kan ikke lenger brukes til å bli med. De som allerede er medlemmer, påvirkes ikke.
   *[other] Trekke tilbake alle de { $count } offentlige invitasjonslenkene? De kan ikke lenger brukes til å bli med. De som allerede er medlemmer, påvirkes ikke.
}
moderation-remove-title = Fjern medlemmer og bytt nøkler
moderation-remove-text = { $count ->
    [one] Fjerner { $count } medlem fra fellesskapet og lager nye nøkler som bare de { $kept } som er igjen, får. Medlemmet forsvinner fra medlemslisten og mister tilgangen, men blir ikke utestengt.
   *[other] Fjerner { $count } medlemmer fra fellesskapet og lager nye nøkler som bare de { $kept } som er igjen, får. De forsvinner fra medlemslisten og mister tilgangen, men blir ikke utestengt.
}
moderation-remove-slow = Medlemmene fjernes ett om gangen, så { $count } vil ta litt tid.
moderation-rotate-title = Bytt nøkler
moderation-rotate-text = Lager nye nøkler for alle som er i fellesskapet nå. Bruk dette når en invitasjonslenke har lekket, men alle medlemmene er ekte.
moderation-links-live = { $count ->
    [one] { $count } invitasjonslenke er fortsatt aktiv. Alle som har den, kan bli med igjen rett etterpå. Trekk den tilbake først.
   *[other] { $count } invitasjonslenker er fortsatt aktive. Alle som har en av dem, kan bli med igjen rett etterpå. Trekk dem tilbake først.
}
moderation-ban-title = Utesteng og bytt nøkler
moderation-ban-text = { $count ->
    [one] Utestenger { $count } medlem og bytter nøklene for alle andre. Medlemmet settes på listen over utestengte, mister alle roller og kan ikke bli med igjen før utestengelsen er opphevet.
   *[other] Utestenger { $count } medlemmer og bytter nøklene for alle andre. De settes på listen over utestengte, mister alle roller og kan ikke bli med igjen før utestengelsen er opphevet.
}

moderation-revoking = Trekker tilbake invitasjonslenker …
moderation-revoked = { $count ->
    [one] { $count } invitasjonslenke trukket tilbake
   *[other] { $count } invitasjonslenker trukket tilbake
}
moderation-revoked-some = { $count } trukket tilbake, { $failed } gikk ikke
moderation-revoke-failed = Kunne ikke trekke tilbake
moderation-banning = Utestenger { $count } …
moderation-removing-progress = Fjerner { $done }/{ $total }
moderation-removing-percent = { $percent } % – la vinduet stå åpent til det er ferdig.
moderation-rotating = Bytter nøkler …
moderation-banned = { $count } utestengt, og nøklene er byttet.
moderation-removed = { $count } fjernet, og nøklene er byttet.
moderation-removed-refused = { $count } fjernet, og nøklene er byttet. { $refused } kunne ikke fjernes.
moderation-rotated = Nøklene er byttet.
moderation-ban-failed = Kunne ikke utestenge
moderation-ban-unrotated = Utestengt, men nøklene ble IKKE byttet
moderation-ban-unrotated-text = { $count ->
    [one] { $count } konto er utestengt og kan ikke skrive, men har fortsatt nøkkelen og kan LESE til nøklene er byttet. Bruk «Bytt nøkler» for å fullføre.
   *[other] { $count } kontoer er utestengt og kan ikke skrive, men har fortsatt nøkkelen og kan LESE til nøklene er byttet. Bruk «Bytt nøkler» for å fullføre.
}
moderation-remove-failed = Kunne ikke fullføre fjerningen
moderation-no-data = Ingen modereringsdata.
