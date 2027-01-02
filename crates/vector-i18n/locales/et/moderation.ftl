### et: machine-drafted, awaiting review by native speakers.

moderation-title = Modereerimine

moderation-unnamed = Kogukond

moderation-epoch = Võtmeversioon { $epoch }

moderation-close = Sulge

moderation-tab-members = Liikmed

moderation-tab-policies = Reeglistikud

moderation-search = Otsi liikmeid…

moderation-ago-unknown = teadmata

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } t

moderation-ago-days = { $count } p

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } a

moderation-raid = { $count ->
    [one] Reid: { $count } kahtlane konto.
   *[other] Reid: { $count } kahtlast kontot.
}

moderation-raid-cohort = { $count } kontot postitas „{ $sample }“.

moderation-raid-burst = { $count } liitus üksteise järel { $span } jooksul.

moderation-raid-unticked = Neil pole linnukest ees, seega eemaldatakse just nemad.

moderation-publishing = Avaldamine. Jäta see aken lahti, kuni kõik on valmis.

moderation-stat-members = Liikmed

moderation-stat-trusted = Usaldatud

moderation-stat-staff = Meeskond

moderation-stat-flagged = Kahtlased

moderation-filter-all = Kõik

moderation-filter-removing = Eemaldatavad

moderation-filter-staying = Jäävad

moderation-kept-note = Vaikimisi jäävad kõik alles. Kui võtad kelleltki linnukese ära, kaotab ta võtmete järgmisel vahetamisel ligipääsu.

moderation-no-match = Selliseid liikmeid ei leitud.

moderation-protected = Kaitstud

moderation-badge-owner = Omanik

moderation-badge-you = Sina

moderation-badge-staff = Meeskond

moderation-badge-regular = Püsiliige

moderation-badge-check = Kontrolli

moderation-meta-here = siin <b>{ $age }</b>

moderation-meta-age-unknown = liitumisaeg teadmata

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> sõnum
   *[other] <b>{ $count }</b> sõnumit
}

moderation-meta-distinct = <b>{ $count }</b> erinevat

moderation-meta-via = link: { $label }

moderation-staying = <b>{ $count }</b> jääb

moderation-removing = <b>{ $count }</b> eemaldatakse

moderation-banlist = bänniloend { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Tühista { $count } kutse
   *[other] Tühista { $count } kutset
}

moderation-no-invites = Kutselinke pole

moderation-remove-rotate = Eemalda { $count } ja vaheta võtmed

moderation-rotate = Vaheta võtmed välja

moderation-ban-rotate-count = Bänni { $count } ja vaheta võtmed

moderation-ban-rotate = Bänni ja vaheta võtmed

moderation-banlist-full = { $room ->
    [one] Bänniloendisse mahub { $max }, vaba on ainult { $room } koht. Vaheta parem võtmed välja: sellel piirangut pole.
   *[other] Bänniloendisse mahub { $max }, vaba on ainult { $room } kohta. Vaheta parem võtmed välja: sellel piirangut pole.
}

moderation-revoke-title = Tühista kõik kutselingid

moderation-revoke-text = { $count ->
    [one] Kas tühistada avalik kutselink? Selle lingiga ei saa siis enam liituda. Praeguseid liikmeid see ei mõjuta.
   *[other] Kas tühistada kõik { $count } avalikku kutselinki? Nende linkidega ei saa siis enam liituda. Praeguseid liikmeid see ei mõjuta.
}

moderation-remove-title = Eemalda liikmed ja vaheta võtmed

moderation-remove-text = { $count ->
    [one] Kogukonnast eemaldatakse { $count } liige ja võtmed vahetatakse välja. Uued võtmed saavad ainult allesjäävad liikmed ({ $kept }). Eemaldatu kaob kõigi liikmeloendist ja kaotab ligipääsu, kuid bänni ta ei saa.
   *[other] Kogukonnast eemaldatakse { $count } liiget ja võtmed vahetatakse välja. Uued võtmed saavad ainult allesjäävad liikmed ({ $kept }). Eemaldatud kaovad kõigi liikmeloendist ja kaotavad ligipääsu, kuid bänni nad ei saa.
}

moderation-remove-slow = Iga liikme eemaldamine avaldatakse eraldi, seega võtab see aega (liikmeid: { $count }).

moderation-rotate-title = Vaheta võtmed välja

moderation-rotate-text = Kõik praegused kogukonna liikmed saavad uued võtmed. Tee seda siis, kui kutselink on lekkinud, aga kõik liikmed on päris inimesed.

moderation-links-live = { $count ->
    [one] 1 kutselink kehtib veel. Kellel see on, saab kohe pärast seda uuesti liituda. Tühista kõigepealt link.
   *[other] { $count } kutselinki kehtib veel. Kellel mõni neist on, saab kohe pärast seda uuesti liituda. Tühista kõigepealt lingid.
}

moderation-ban-title = Bänni ja vaheta võtmed

moderation-ban-text = { $count ->
    [one] Kas bännida { $count } liige ja vahetada võtmed välja? Ta lisatakse bänniloendisse, kaotab kõik rollid ja saab tagasi tulla alles pärast bänni eemaldamist.
   *[other] Kas bännida { $count } liiget ja vahetada võtmed välja? Nad lisatakse bänniloendisse, kaotavad kõik rollid ja saavad tagasi tulla alles pärast bänni eemaldamist.
}

moderation-revoking = Kutselinkide tühistamine…

moderation-revoked = { $count ->
    [one] { $count } kutselink tühistatud
   *[other] { $count } kutselinki tühistatud
}

moderation-revoked-some = Tühistatud: { $count }, ebaõnnestus: { $failed }

moderation-revoke-failed = Tühistamine ebaõnnestus

moderation-banning = Bännimine ({ $count })…

moderation-removing-progress = Eemaldamine: { $done }/{ $total }

moderation-removing-percent = { $percent }% – jäta see aken lahti, kuni kõik on valmis.

moderation-rotating = Võtmete vahetamine…

moderation-banned = Bännitud: { $count }. Võtmed on vahetatud.

moderation-removed = Eemaldatud: { $count }. Võtmed on vahetatud.

moderation-removed-refused = Eemaldatud: { $count }. Võtmed on vahetatud. Keeldunud: { $refused }.

moderation-rotated = Võtmed on vahetatud.

moderation-ban-failed = Bännimine ebaõnnestus

moderation-ban-unrotated = Bännitud, kuid võtmeid EI vahetatud

moderation-ban-unrotated-text = { $count ->
    [one] { $count } konto on bännitud ega saa postitada. Praegune võti on tal alles ja ta saab sõnumeid LUGEDA, kuni võtmed vahetatakse. Selleks vali „Vaheta võtmed välja“.
   *[other] { $count } kontot on bännitud ega saa postitada. Praegune võti on neil alles ja nad saavad sõnumeid LUGEDA, kuni võtmed vahetatakse. Selleks vali „Vaheta võtmed välja“.
}

moderation-remove-failed = Eemaldamist ei õnnestunud lõpule viia

moderation-no-data = Modereerimise andmeid pole.
