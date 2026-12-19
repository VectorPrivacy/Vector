moderation-title = Moderering
moderation-unnamed = Fellesskap
moderation-epoch = Epoke { $epoch }
moderation-close = Lukk
moderation-tab-members = Medlemmer
moderation-tab-policies = Retningslinjer
moderation-search = Søk etter medlemmer …

moderation-ago-unknown = ukjent
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } t
moderation-ago-days = { $count } d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto markert.
   *[other] Raid: { $count } kontoer markert.
}
moderation-raid-cohort = { $count } postet «{ $sample }».
moderation-raid-burst = { $count } ble med innen { $span } av hverandre.
moderation-raid-unticked = De er ikke avkrysset fra start, så det er dem som fjernes.
moderation-publishing = Publiserer. La dette stå åpent til det er ferdig.

moderation-stat-members = Medlemmer
moderation-stat-trusted = Pålitelige
moderation-stat-staff = Stab
moderation-stat-flagged = Markert

moderation-filter-all = Alle
moderation-filter-removing = Fjernes
moderation-filter-staying = Blir
moderation-kept-note = Alle beholdes som standard. Fjern avkrysningen for noen for å kutte dem av ved neste rotasjon.
moderation-no-match = Ingen medlemmer samsvarer.
moderation-protected = Beskyttet
moderation-badge-owner = Eier
moderation-badge-you = Deg
moderation-badge-staff = Stab
moderation-badge-regular = Fast
moderation-badge-check = Sjekk
moderation-meta-here = her <b>{ $age }</b>
moderation-meta-age-unknown = ukjent alder
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> melding
   *[other] <b>{ $count }</b> meldinger
}
moderation-meta-distinct = <b>{ $count }</b> ulike
moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> blir
moderation-removing = <b>{ $count }</b> fjernes
moderation-banlist = utestengelsesliste { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Trekk tilbake { $count } invitasjon
   *[other] Trekk tilbake { $count } invitasjoner
}
moderation-no-invites = Ingen invitasjonslenker
moderation-remove-rotate = Fjern { $count } og roter
moderation-rotate = Roter nøkler
moderation-ban-rotate-count = Utesteng { $count } og roter
moderation-ban-rotate = Utesteng og roter
moderation-banlist-full = { $room ->
    [one] Utestengelseslisten rommer { $max }; bare { $room } plass er ledig. Roter heller: det har ingen grense.
   *[other] Utestengelseslisten rommer { $max }; bare { $room } plasser er ledige. Roter heller: det har ingen grense.
}

moderation-revoke-title = Trekk tilbake alle invitasjonslenker
moderation-revoke-text = { $count ->
    [one] Trekke tilbake den offentlige invitasjonslenken? Alle som har den kan ikke lenger bli med. Eksisterende medlemmer påvirkes ikke.
   *[other] Trekke tilbake alle { $count } offentlige invitasjonslenker? Alle som har en av dem kan ikke lenger bli med. Eksisterende medlemmer påvirkes ikke.
}
moderation-remove-title = Fjern medlemmer og roter
moderation-remove-text = { $count ->
    [one] Fjern { $count } medlem fra fellesskapet, og lag deretter en ny epoke som bare de { $kept } gjenværende kan følge. Vedkommende fjernes fra alles medlemsliste og mister tilgangen, uten å bli utestengt.
   *[other] Fjern { $count } medlemmer fra fellesskapet, og lag deretter en ny epoke som bare de { $kept } gjenværende kan følge. De fjernes fra alles medlemsliste og mister tilgangen, uten å bli utestengt.
}
moderation-remove-slow = Dette publiserer én fjerning per medlem, så { $count } kommer til å ta en stund.
moderation-rotate-title = Roter nøkler
moderation-rotate-text = Lag en ny epoke for alle som er i fellesskapet nå. Bruk dette når en invitasjonslenke har lekket, men alle medlemmene er ekte.
moderation-links-live = { $count ->
    [one] 1 invitasjonslenke er fortsatt aktiv. Alle som har den kan bli med igjen rett etter dette. Trekk den tilbake først.
   *[other] { $count } invitasjonslenker er fortsatt aktive. Alle som har en av dem kan bli med igjen rett etter dette. Trekk dem tilbake først.
}
moderation-ban-title = Utesteng og roter
moderation-ban-text = { $count ->
    [one] Utesteng { $count } medlem og roter nøklene rundt vedkommende. Vedkommende legges i utestengelseslisten, mister alle roller og kan ikke bli med igjen før utestengelsen er opphevet.
   *[other] Utesteng { $count } medlemmer og roter nøklene rundt dem. De legges i utestengelseslisten, mister alle roller og kan ikke bli med igjen før utestengelsen er opphevet.
}

moderation-revoking = Trekker tilbake invitasjonslenker …
moderation-revoked = { $count ->
    [one] { $count } invitasjonslenke trukket tilbake
   *[other] { $count } invitasjonslenker trukket tilbake
}
moderation-revoked-some = { $count } trukket tilbake, { $failed } mislyktes
moderation-revoke-failed = Kunne ikke trekke tilbake
moderation-banning = Utestenger { $count } …
moderation-removing-progress = Fjerner { $done }/{ $total }
moderation-removing-percent = { $percent } % – la dette stå åpent til det er ferdig.
moderation-rotating = Roterer nøkler …
moderation-banned = { $count } utestengt og rotert.
moderation-removed = { $count } fjernet og rotert.
moderation-removed-refused = { $count } fjernet og rotert. { $refused } avslo.
moderation-rotated = Nøklene er rotert.
moderation-ban-failed = Kunne ikke utestenge
moderation-ban-unrotated = Utestengt, men nøklene ble IKKE rotert
moderation-ban-unrotated-text = { $count ->
    [one] { $count } konto er utestengt og kan ikke poste. Den har fortsatt den gjeldende nøkkelen og kan LESE til en rotasjon er gjennomført. Bruk Roter nøkler for å fullføre.
   *[other] { $count } kontoer er utestengt og kan ikke poste. De har fortsatt den gjeldende nøkkelen og kan LESE til en rotasjon er gjennomført. Bruk Roter nøkler for å fullføre.
}
moderation-remove-failed = Kunne ikke fullføre fjerningen
moderation-no-data = Ingen modereringsdata.
