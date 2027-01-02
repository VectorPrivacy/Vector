### sr-Latn: machine-drafted, awaiting review by native speakers.

moderation-title = Moderacija

moderation-unnamed = Zajednica

moderation-epoch = Epoha { $epoch }

moderation-close = Zatvori

moderation-tab-members = Članovi

moderation-tab-policies = Pravila

moderation-search = Pretraži članove...

moderation-ago-unknown = nepoznato

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } god.

moderation-raid = { $count ->
    [one] Rejd: označen je { $count } nalog.
    [few] Rejd: označena su { $count } naloga.
   *[other] Rejd: označeno je { $count } naloga.
}

moderation-raid-cohort = Broj naloga koji su objavili „{ $sample }”: { $count }.

moderation-raid-burst = Pridruživanja u razmaku od { $span }: { $count }.

moderation-raid-unticked = Na početku nisu štiklirani, pa se uklanjaju upravo oni.

moderation-publishing = Objavljivanje je u toku. Ne zatvaraj ovo dok se ne završi.

moderation-stat-members = Članovi

moderation-stat-trusted = Pouzdani

moderation-stat-staff = Osoblje

moderation-stat-flagged = Označeni

moderation-filter-all = Svi

moderation-filter-removing = Uklanjaju se

moderation-filter-staying = Ostaju

moderation-kept-note = Ako ništa ne menjaš, svi ostaju. Skini kvačicu nekome da pri sledećoj zameni ključeva izgubi pristup.

moderation-no-match = Nema takvih članova.

moderation-protected = Zaštićen član

moderation-badge-owner = Vlasnik

moderation-badge-you = Ti

moderation-badge-staff = Osoblje

moderation-badge-regular = Redovan član

moderation-badge-check = Proveri

moderation-meta-here = ovde <b>{ $age }</b>

moderation-meta-age-unknown = ne zna se od kada

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> poruka
    [few] <b>{ $count }</b> poruke
   *[other] <b>{ $count }</b> poruka
}

moderation-meta-distinct = različitih: <b>{ $count }</b>

moderation-meta-via = preko: { $label }

moderation-staying = ostaje <b>{ $count }</b>

moderation-removing = uklanja se <b>{ $count }</b>

moderation-banlist = lista banovanih { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Opozovi { $count } pozivnicu
    [few] Opozovi { $count } pozivnice
   *[other] Opozovi { $count } pozivnica
}

moderation-no-invites = Nema linkova pozivnica

moderation-remove-rotate = Ukloni ({ $count }) i zameni ključeve

moderation-rotate = Zameni ključeve

moderation-ban-rotate-count = Banuj ({ $count }) i zameni ključeve

moderation-ban-rotate = Banuj i zameni ključeve

moderation-banlist-full = { $room ->
    [one] Na listu banovanih staje { $max }, a slobodno je još samo { $room } mesto. Bolje zameni ključeve: tu nema ograničenja.
    [few] Na listu banovanih staje { $max }, a slobodna su još samo { $room } mesta. Bolje zameni ključeve: tu nema ograničenja.
   *[other] Na listu banovanih staje { $max }, a slobodno je još samo { $room } mesta. Bolje zameni ključeve: tu nema ograničenja.
}

moderation-revoke-title = Opoziv svih linkova pozivnica

moderation-revoke-text = { $count ->
    [1] Opozvati javni link pozivnice? Ko god ga ima, više neće moći da se pridruži. Sadašnje članove to ne dira.
    [one] Opozvati sve javne linkove pozivnica ({ $count })? Ko god ih ima, više neće moći da se pridruži. Sadašnje članove to ne dira.
    [few] Opozvati sva { $count } javna linka pozivnica? Ko god ih ima, više neće moći da se pridruži. Sadašnje članove to ne dira.
   *[other] Opozvati svih { $count } javnih linkova pozivnica? Ko god ih ima, više neće moći da se pridruži. Sadašnje članove to ne dira.
}

moderation-remove-title = Uklanjanje članova i zamena ključeva

moderation-remove-text = { $count ->
    [one] Ukloniti { $count } člana iz zajednice i započeti novu epohu, u koju prelaze samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
    [few] Ukloniti { $count } člana iz zajednice i započeti novu epohu, u koju prelaze samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
   *[other] Ukloniti { $count } članova iz zajednice i započeti novu epohu, u koju prelaze samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
}

moderation-remove-slow = Svako uklanjanje se objavljuje posebno, pa će ovo potrajati (ukupno: { $count }).

moderation-rotate-title = Zamena ključeva

moderation-rotate-text = Započni novu epohu za sve koji su trenutno u zajednici. Koristi ovo kad link pozivnice procuri, a svi članovi su pravi ljudi.

moderation-links-live = { $count ->
    [1] Link pozivnice je i dalje aktivan. Ko god ga ima, može da se vrati odmah posle ovoga. Prvo ga opozovi.
    [one] I dalje je aktivan { $count } link pozivnice. Ko god ga ima, može da se vrati odmah posle ovoga. Prvo opozovi sve linkove.
    [few] I dalje su aktivna { $count } linka pozivnica. Ko god ih ima, može da se vrati odmah posle ovoga. Prvo ih opozovi.
   *[other] I dalje je aktivno { $count } linkova pozivnica. Ko god ih ima, može da se vrati odmah posle ovoga. Prvo ih opozovi.
}

moderation-ban-title = Banovanje i zamena ključeva

moderation-ban-text = { $count ->
    [one] Banovati { $count } člana i zameniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu da se vrate dok im se ban ne skine.
    [few] Banovati { $count } člana i zameniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu da se vrate dok im se ban ne skine.
   *[other] Banovati { $count } članova i zameniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu da se vrate dok im se ban ne skine.
}

moderation-revoking = Opozivanje linkova pozivnica…

moderation-revoked = { $count ->
    [one] Opozvan je { $count } link pozivnice
    [few] Opozvana su { $count } linka pozivnica
   *[other] Opozvano je { $count } linkova pozivnica
}

moderation-revoked-some = Opozvano: { $count }, nije uspelo: { $failed }

moderation-revoke-failed = Opozivanje nije uspelo

moderation-banning = Banovanje ({ $count })…

moderation-removing-progress = Uklanjanje { $done }/{ $total }

moderation-removing-percent = { $percent }%. Ne zatvaraj ovo dok se ne završi.

moderation-rotating = Zamena ključeva…

moderation-banned = Banovano: { $count }. Ključevi su zamenjeni.

moderation-removed = Uklonjeno: { $count }. Ključevi su zamenjeni.

moderation-removed-refused = Uklonjeno: { $count }. Ključevi su zamenjeni. Odbijeno: { $refused }.

moderation-rotated = Ključevi su zamenjeni.

moderation-ban-failed = Banovanje nije uspelo

moderation-ban-unrotated = Ban važi, ali ključevi NISU zamenjeni

moderation-ban-unrotated-text = { $count ->
    [one] Banovan je { $count } nalog i ne može da piše. Još ima trenutni ključ i može da ČITA dok se ključevi ne zamene. Da završiš, izaberi „Zameni ključeve”.
    [few] Banovana su { $count } naloga i ne mogu da pišu. Još imaju trenutni ključ i mogu da ČITAJU dok se ključevi ne zamene. Da završiš, izaberi „Zameni ključeve”.
   *[other] Banovano je { $count } naloga i ne mogu da pišu. Još imaju trenutni ključ i mogu da ČITAJU dok se ključevi ne zamene. Da završiš, izaberi „Zameni ključeve”.
}

moderation-remove-failed = Uklanjanje nije dovršeno

moderation-no-data = Nema podataka o moderaciji.
