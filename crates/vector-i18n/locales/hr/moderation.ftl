### Konzola za moderiranje: njezini članovi, upozorenje o napadu i radnje uklanjanja i banovanja.

## Zaglavlje i kartice

moderation-title = Moderiranje
moderation-unnamed = Zajednica
moderation-epoch = Epoha { $epoch }
moderation-close = Zatvori
moderation-tab-members = Članovi
moderation-tab-policies = Pravila
moderation-search = Traži članove...

## Duljine vremena, kratko zapisane: 5s, 3m, 2h, 4d, 1.5y

moderation-ago-unknown = nepoznato
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }g

## Upozorenje o napadu

moderation-raid = { $count ->
    [one] Napad: { $count } račun označen.
    [few] Napad: { $count } računa označena.
   *[other] Napad: { $count } računa označeno.
}
moderation-raid-cohort = { $count } objavilo je „{ $sample }”.
moderation-raid-burst = { $count } se pridružilo unutar { $span } jedni od drugih.
moderation-raid-unticked = Počinju neoznačeni, pa su oni koji se uklanjaju.
moderation-publishing = Objavljivanje. Ostavi ovo otvoreno dok ne završi.

## Brojevi pri vrhu, prikazani velikim slovima

moderation-stat-members = Članovi
moderation-stat-trusted = Pouzdani
moderation-stat-staff = Osoblje
moderation-stat-flagged = Označeni

## Popis članova

moderation-filter-all = Svi
moderation-filter-removing = Uklanjaju se
moderation-filter-staying = Ostaju
moderation-kept-note = Svi se zadržavaju prema zadanom. Odznači nekoga da ga odsiječeš pri sljedećoj rotaciji.
moderation-no-match = Nijedan član se ne podudara.
moderation-protected = Zaštićen
moderation-badge-owner = Vlasnik
moderation-badge-you = Ti
moderation-badge-staff = Osoblje
moderation-badge-regular = Stalni
moderation-badge-check = Provjeri
moderation-meta-here = ovdje <b>{ $age }</b>
moderation-meta-age-unknown = starost nepoznata
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> por.
    [few] <b>{ $count }</b> por.
   *[other] <b>{ $count }</b> por.
}
moderation-meta-distinct = <b>{ $count }</b> različitih
moderation-meta-via = preko { $label }

## Podnožje

moderation-staying = <b>{ $count }</b> ostaje
moderation-removing = <b>{ $count }</b> se uklanja
moderation-banlist = popis banova { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Opozovi { $count } pozivnicu
    [few] Opozovi { $count } pozivnice
   *[other] Opozovi { $count } pozivnica
}
moderation-no-invites = Nema poveznica za pozivnice
moderation-remove-rotate = Ukloni { $count } i rotiraj
moderation-rotate = Rotiraj ključeve
moderation-ban-rotate-count = Banuj { $count } i rotiraj
moderation-ban-rotate = Banuj i rotiraj
moderation-banlist-full = { $room ->
    [one] Popis banova drži { $max }; slobodno je samo { $room } mjesto. Umjesto toga rotiraj: nema ograničenja.
    [few] Popis banova drži { $max }; slobodna su samo { $room } mjesta. Umjesto toga rotiraj: nema ograničenja.
   *[other] Popis banova drži { $max }; slobodno je samo { $room } mjesta. Umjesto toga rotiraj: nema ograničenja.
}

## Potvrda radnje

moderation-revoke-title = Opozovi svaku poveznicu za pozivnicu
moderation-revoke-text = { $count ->
    [one] Povući javnu poveznicu za pozivnicu? Tko je ima više se neće moći pridružiti. Postojeći članovi nisu pogođeni.
    [few] Povući svih { $count } javnih poveznica za pozivnice? Tko ih ima više se neće moći pridružiti. Postojeći članovi nisu pogođeni.
   *[other] Povući svih { $count } javnih poveznica za pozivnice? Tko ih ima više se neće moći pridružiti. Postojeći članovi nisu pogođeni.
}
moderation-remove-title = Ukloni članove i rotiraj
moderation-remove-text = { $count ->
    [one] Ukloni { $count } člana iz zajednice, zatim izradi novu epohu koju mogu slijediti samo preostalih { $kept }. Ispadaju s popisa članova svih i gube pristup, bez banovanja.
    [few] Ukloni { $count } člana iz zajednice, zatim izradi novu epohu koju mogu slijediti samo preostalih { $kept }. Ispadaju s popisa članova svih i gube pristup, bez banovanja.
   *[other] Ukloni { $count } članova iz zajednice, zatim izradi novu epohu koju mogu slijediti samo preostalih { $kept }. Ispadaju s popisa članova svih i gube pristup, bez banovanja.
}
moderation-remove-slow = Ovo objavljuje jedno uklanjanje po članu, pa će { $count } potrajati.
moderation-rotate-title = Rotiraj ključeve
moderation-rotate-text = Izradi novu epohu za sve koji su trenutno u zajednici. Koristi ovo kad je poveznica za pozivnicu procurila, a svi članovi su stvarni.
moderation-links-live = { $count ->
    [one] 1 poveznica za pozivnicu još je aktivna. Tko je ima može se odmah nakon ovoga ponovno pridružiti. Prvo je opozovi.
    [few] { $count } poveznice za pozivnice još su aktivne. Tko ih ima može se odmah nakon ovoga ponovno pridružiti. Prvo ih opozovi.
   *[other] { $count } poveznica za pozivnice još je aktivno. Tko ih ima može se odmah nakon ovoga ponovno pridružiti. Prvo ih opozovi.
}
moderation-ban-title = Banuj i rotiraj
moderation-ban-text = { $count ->
    [one] Banuj { $count } člana i rotiraj ključeve oko njega. Dodaje se na popis banova, ostaje bez svih uloga i ne može se vratiti dok se ne odbanuje.
    [few] Banuj { $count } člana i rotiraj ključeve oko njih. Dodaju se na popis banova, ostaju bez svih uloga i ne mogu se vratiti dok se ne odbanuju.
   *[other] Banuj { $count } članova i rotiraj ključeve oko njih. Dodaju se na popis banova, ostaju bez svih uloga i ne mogu se vratiti dok se ne odbanuju.
}

## Napredak i rezultati

moderation-revoking = Opoziv poveznica za pozivnice…
moderation-revoked = { $count ->
    [one] Opozvana { $count } poveznica za pozivnicu
    [few] Opozvane { $count } poveznice za pozivnice
   *[other] Opozvano { $count } poveznica za pozivnice
}
moderation-revoked-some = Opozvano { $count }, neuspjelo { $failed }
moderation-revoke-failed = Opoziv nije uspio
moderation-banning = Banovanje { $count }…
moderation-removing-progress = Uklanjanje { $done }/{ $total }
moderation-removing-percent = { $percent }% — ostavi ovo otvoreno dok ne završi.
moderation-rotating = Rotacija ključeva…
moderation-banned = Banovano { $count } i rotirano.
moderation-removed = Uklonjeno { $count } i rotirano.
moderation-removed-refused = Uklonjeno { $count } i rotirano. { $refused } odbilo.
moderation-rotated = Ključevi rotirani.
moderation-ban-failed = Banovanje nije uspjelo
moderation-ban-unrotated = Banovano, ali ključevi NISU rotirani
moderation-ban-unrotated-text = { $count ->
    [one] { $count } račun je banovan i ne može objavljivati. Još uvijek ima trenutni ključ i može ČITATI dok se rotacija ne primijeni. Koristi Rotiraj ključeve za dovršetak.
    [few] { $count } računa su banovana i ne mogu objavljivati. Još uvijek imaju trenutni ključ i mogu ČITATI dok se rotacija ne primijeni. Koristi Rotiraj ključeve za dovršetak.
   *[other] { $count } računa je banovano i ne mogu objavljivati. Još uvijek imaju trenutni ključ i mogu ČITATI dok se rotacija ne primijeni. Koristi Rotiraj ključeve za dovršetak.
}
moderation-remove-failed = Uklanjanje se nije moglo dovršiti
moderation-no-data = Nema podataka o moderiranju.
