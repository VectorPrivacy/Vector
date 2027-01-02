### bs: machine-drafted, awaiting review by native speakers.

moderation-title = Moderacija

moderation-unnamed = Zajednica

moderation-epoch = Epoha { $epoch }

moderation-close = Zatvori

moderation-tab-members = Članovi

moderation-tab-policies = Zaštita

moderation-search = Traži članove...

moderation-ago-unknown = nepoznato

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } g.

moderation-raid = { $count ->
    [one] Raid: označen je { $count } račun.
    [few] Raid: označena su { $count } računa.
   *[other] Raid: označeno je { $count } računa.
}

moderation-raid-cohort = Broj računa koji su objavili „{ $sample }”: { $count }.

moderation-raid-burst = Pridruživanja u razmaku od { $span }: { $count }.

moderation-raid-unticked = Na početku nisu štiklirani, pa se uklanjaju upravo oni.

moderation-publishing = Objavljivanje je u toku. Ne zatvaraj ovo dok ne završi.

moderation-stat-members = Članovi

moderation-stat-trusted = Pouzdani

moderation-stat-staff = Osoblje

moderation-stat-flagged = Označeni

moderation-filter-all = Svi

moderation-filter-removing = Uklanjaju se

moderation-filter-staying = Ostaju

moderation-kept-note = Svi ostaju ako ne odabereš drugačije. Skini kvačicu onome kome želiš ukinuti pristup pri sljedećoj zamjeni ključeva.

moderation-no-match = Nema takvih članova.

moderation-protected = Zaštićen član

moderation-badge-owner = Vlasnik

moderation-badge-you = Ti

moderation-badge-staff = Osoblje

moderation-badge-regular = Redovan član

moderation-badge-check = Provjeri

moderation-meta-here = ovdje <b>{ $age }</b>

moderation-meta-age-unknown = ne zna se od kada

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> poruka
    [few] <b>{ $count }</b> poruke
   *[other] <b>{ $count }</b> poruka
}

moderation-meta-distinct = <b>{ $count }</b> različitih

moderation-meta-via = preko: { $label }

moderation-staying = ostaje <b>{ $count }</b>

moderation-removing = uklanja se <b>{ $count }</b>

moderation-banlist = lista banovanih { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Opozovi { $count } pozivnicu
    [few] Opozovi { $count } pozivnice
   *[other] Opozovi { $count } pozivnica
}

moderation-no-invites = Nema pozivnih linkova

moderation-remove-rotate = Ukloni ({ $count }) i zamijeni ključeve

moderation-rotate = Zamijeni ključeve

moderation-ban-rotate-count = Banuj ({ $count }) i zamijeni ključeve

moderation-ban-rotate = Banuj i zamijeni ključeve

moderation-banlist-full = { $room ->
    [one] Na listu banovanih staje { $max }, a slobodno je još samo { $room } mjesto. Radije zamijeni ključeve: tu nema ograničenja.
    [few] Na listu banovanih staje { $max }, a slobodna su još samo { $room } mjesta. Radije zamijeni ključeve: tu nema ograničenja.
   *[other] Na listu banovanih staje { $max }, a slobodno je još samo { $room } mjesta. Radije zamijeni ključeve: tu nema ograničenja.
}

moderation-revoke-title = Opoziv svih pozivnih linkova

moderation-revoke-text = { $count ->
    [1] Povući javni pozivni link? Ko god ga ima, više se neće moći pridružiti. Postojeće članove to ne dira.
    [one] Povući sve javne pozivne linkove ({ $count })? Ko god ih ima, više se neće moći pridružiti. Postojeće članove to ne dira.
    [few] Povući sva { $count } javna pozivna linka? Ko god ih ima, više se neće moći pridružiti. Postojeće članove to ne dira.
   *[other] Povući svih { $count } javnih pozivnih linkova? Ko god ih ima, više se neće moći pridružiti. Postojeće članove to ne dira.
}

moderation-remove-title = Uklanjanje članova i zamjena ključeva

moderation-remove-text = { $count ->
    [one] Ukloniti { $count } člana iz zajednice, pa započeti novu epohu u koju mogu preći samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
    [few] Ukloniti { $count } člana iz zajednice, pa započeti novu epohu u koju mogu preći samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
   *[other] Ukloniti { $count } članova iz zajednice, pa započeti novu epohu u koju mogu preći samo preostali ({ $kept })? Uklonjeni nestaju sa svih lista članova i gube pristup, ali bez bana.
}

moderation-remove-slow = Svako uklanjanje se objavljuje zasebno, pa će ovo potrajati (ukupno: { $count }).

moderation-rotate-title = Zamjena ključeva

moderation-rotate-text = Započni novu epohu za sve koji su trenutno u zajednici. Koristi ovo kad je pozivni link procurio, a svi članovi su stvarni.

moderation-links-live = { $count ->
    [1] Pozivni link je i dalje aktivan. Ko god ga ima, može se odmah nakon ovoga vratiti. Prvo ga opozovi.
    [one] I dalje je aktivan { $count } pozivni link. Ko god ga ima, može se odmah nakon ovoga vratiti. Prvo opozovi sve linkove.
    [few] I dalje su aktivna { $count } pozivna linka. Ko god ih ima, može se odmah nakon ovoga vratiti. Prvo ih opozovi.
   *[other] I dalje je aktivno { $count } pozivnih linkova. Ko god ih ima, može se odmah nakon ovoga vratiti. Prvo ih opozovi.
}

moderation-ban-title = Banovanje i zamjena ključeva

moderation-ban-text = { $count ->
    [one] Banovati { $count } člana i zamijeniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu se vratiti dok im se ban ne skine.
    [few] Banovati { $count } člana i zamijeniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu se vratiti dok im se ban ne skine.
   *[other] Banovati { $count } članova i zamijeniti ključeve? Banovani idu na listu banovanih, gube sve uloge i ne mogu se vratiti dok im se ban ne skine.
}

moderation-revoking = Opozivanje pozivnih linkova…

moderation-revoked = { $count ->
    [one] Opozvan je { $count } pozivni link
    [few] Opozvana su { $count } pozivna linka
   *[other] Opozvano je { $count } pozivnih linkova
}

moderation-revoked-some = Opozvano: { $count }, neuspjelo: { $failed }

moderation-revoke-failed = Opozivanje nije uspjelo

moderation-banning = Banovanje ({ $count })…

moderation-removing-progress = Uklanjanje { $done }/{ $total }

moderation-removing-percent = { $percent }% — ne zatvaraj ovo dok ne završi.

moderation-rotating = Zamjena ključeva…

moderation-banned = Banovano: { $count }. Ključevi su zamijenjeni.

moderation-removed = Uklonjeno: { $count }. Ključevi su zamijenjeni.

moderation-removed-refused = Uklonjeno: { $count }. Ključevi su zamijenjeni. Odbilo: { $refused }.

moderation-rotated = Ključevi su zamijenjeni.

moderation-ban-failed = Banovanje nije uspjelo

moderation-ban-unrotated = Ban je na snazi, ali ključevi NISU zamijenjeni

moderation-ban-unrotated-text = { $count ->
    [one] Banovan je { $count } račun i ne može pisati. Još ima trenutni ključ i može ČITATI dok se ključevi ne zamijene. Dovrši to pomoću „Zamijeni ključeve”.
    [few] Banovana su { $count } računa i ne mogu pisati. Još imaju trenutni ključ i mogu ČITATI dok se ključevi ne zamijene. Dovrši to pomoću „Zamijeni ključeve”.
   *[other] Banovano je { $count } računa i ne mogu pisati. Još imaju trenutni ključ i mogu ČITATI dok se ključevi ne zamijene. Dovrši to pomoću „Zamijeni ključeve”.
}

moderation-remove-failed = Uklanjanje nije dovršeno

moderation-no-data = Nema podataka o moderaciji.
