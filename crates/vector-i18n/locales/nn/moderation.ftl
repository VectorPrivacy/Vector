### nn: machine-drafted, awaiting review by native speakers.

moderation-title = Moderering

moderation-unnamed = Fellesskap

moderation-epoch = Epoke { $epoch }

moderation-close = Lukk

moderation-tab-members = Medlemer

moderation-tab-policies = Regelsett

moderation-search = Søk etter medlemer...

moderation-ago-unknown = ukjent

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } t

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } år

moderation-raid = { $count ->
    [one] Raid: { $count } konto er flagga.
   *[other] Raid: { $count } kontoar er flagga.
}

moderation-raid-cohort = { $count } la ut «{ $sample }».

moderation-raid-burst = { $count } blei med innanfor { $span }.

moderation-raid-unticked = Dei har ikkje hake frå starten av, så det er dei som blir fjerna.

moderation-publishing = Publiserer. Lat dette stå ope til det er ferdig.

moderation-stat-members = Medlemer

moderation-stat-trusted = Tiltrudde

moderation-stat-staff = Stab

moderation-stat-flagged = Flagga

moderation-filter-all = Alle

moderation-filter-removing = Blir fjerna

moderation-filter-staying = Blir verande

moderation-kept-note = Alle blir verande om du ikkje gjer noko. Ta bort haken ved nokon for å stenge dei ute ved neste nøkkelbyte.

moderation-no-match = Ingen medlemer passar med søket.

moderation-protected = Verna

moderation-badge-owner = Eigar

moderation-badge-you = Du

moderation-badge-staff = Stab

moderation-badge-regular = Fast

moderation-badge-check = Sjekk

moderation-meta-here = her i <b>{ $age }</b>

moderation-meta-age-unknown = ukjend alder

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> melding
   *[other] <b>{ $count }</b> meldingar
}

moderation-meta-distinct = <b>{ $count }</b> ulike

moderation-meta-via = via { $label }

moderation-staying = <b>{ $count }</b> blir verande

moderation-removing = <b>{ $count }</b> blir fjerna

moderation-banlist = utestengde { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Trekk tilbake { $count } invitasjon
   *[other] Trekk tilbake { $count } invitasjonar
}

moderation-no-invites = Ingen invitasjonslenkjer

moderation-remove-rotate = Fjern { $count } og byt nøklar

moderation-rotate = Byt nøklar

moderation-ban-rotate-count = Utesteng { $count } og byt nøklar

moderation-ban-rotate = Utesteng og byt nøklar

moderation-banlist-full = { $room ->
    [one] Utestengingslista har plass til { $max }, og berre { $room } plass er ledig. Byt nøklar i staden, det har inga grense.
   *[other] Utestengingslista har plass til { $max }, og berre { $room } plassar er ledige. Byt nøklar i staden, det har inga grense.
}

moderation-revoke-title = Trekk tilbake alle invitasjonslenkjer

moderation-revoke-text = { $count ->
    [one] Trekke tilbake den offentlege invitasjonslenkja? Dei som har ho, kan ikkje bli med lenger. Det endrar ingenting for medlemene.
   *[other] Trekke tilbake alle dei { $count } offentlege invitasjonslenkjene? Dei som har ei av dei, kan ikkje bli med lenger. Det endrar ingenting for medlemene.
}

moderation-remove-title = Fjern medlemer og byt nøklar

moderation-remove-text = { $count ->
    [one] Fjern { $count } medlem frå fellesskapet, og start så ein ny epoke som berre dei { $kept } som er att, kan følgje. Medlemen forsvinn frå medlemslista hos alle og mistar tilgangen, men blir ikkje utestengd.
   *[other] Fjern { $count } medlemer frå fellesskapet, og start så ein ny epoke som berre dei { $kept } som er att, kan følgje. Dei forsvinn frå medlemslista hos alle og mistar tilgangen, men blir ikkje utestengde.
}

moderation-remove-slow = Kvar medlem blir fjerna for seg, så { $count } kjem til å ta ei stund.

moderation-rotate-title = Byt nøklar

moderation-rotate-text = Start ein ny epoke for alle som er i fellesskapet no. Bruk dette når ei invitasjonslenkje har kome på avvegar, men alle medlemene er ekte.

moderation-links-live = { $count ->
    [one] 1 invitasjonslenkje verkar framleis. Dei som har ho, kan bli med igjen rett etterpå. Trekk ho tilbake først.
   *[other] { $count } invitasjonslenkjer verkar framleis. Dei som har ei av dei, kan bli med igjen rett etterpå. Trekk dei tilbake først.
}

moderation-ban-title = Utesteng og byt nøklar

moderation-ban-text = { $count ->
    [one] Utesteng { $count } medlem og byt nøklane for alle andre. Medlemen kjem på utestengingslista, mistar alle roller og kan ikkje bli med igjen før utestenginga er oppheva.
   *[other] Utesteng { $count } medlemer og byt nøklane for alle andre. Dei kjem på utestengingslista, mistar alle roller og kan ikkje bli med igjen før utestenginga er oppheva.
}

moderation-revoking = Trekker tilbake invitasjonslenkjer…

moderation-revoked = { $count ->
    [one] Trekte tilbake { $count } invitasjonslenkje
   *[other] Trekte tilbake { $count } invitasjonslenkjer
}

moderation-revoked-some = Trekte tilbake { $count }, { $failed } feila

moderation-revoke-failed = Klarte ikkje å trekke tilbake

moderation-banning = Utestenger { $count }…

moderation-removing-progress = Fjernar { $done }/{ $total }

moderation-removing-percent = { $percent } % – lat dette stå ope til det er ferdig.

moderation-rotating = Byter nøklar…

moderation-banned = Utestengde { $count } og bytte nøklar.

moderation-removed = Fjerna { $count } og bytte nøklar.

moderation-removed-refused = Fjerna { $count } og bytte nøklar. { $refused } kunne ikkje fjernast.

moderation-rotated = Nøklane er bytte.

moderation-ban-failed = Klarte ikkje å utestenge

moderation-ban-unrotated = Utestengde, men nøklane blei IKKJE bytte

moderation-ban-unrotated-text = { $count ->
    [one] Den utestengde kontoen ({ $count }) kan ikkje skrive, men har framleis den gjeldande nøkkelen og kan LESE til nøklane er bytte. Bruk Byt nøklar for å gjere det ferdig.
   *[other] Dei { $count } utestengde kontoane kan ikkje skrive, men har framleis den gjeldande nøkkelen og kan LESE til nøklane er bytte. Bruk Byt nøklar for å gjere det ferdig.
}

moderation-remove-failed = Klarte ikkje å fullføre fjerninga

moderation-no-data = Ingen modereringsdata.
