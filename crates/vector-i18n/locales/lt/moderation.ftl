### lt: machine-drafted, awaiting review by native speakers.

moderation-title = Moderavimas

moderation-unnamed = Bendruomenė

moderation-epoch = Raktų versija { $epoch }

moderation-close = Uždaryti

moderation-tab-members = Nariai

moderation-tab-policies = Politikos

moderation-search = Ieškoti narių...

moderation-ago-unknown = nežinoma

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min.

moderation-ago-hours = { $count } val.

moderation-ago-days = { $count } d.

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } m.

moderation-raid = { $count ->
    [one] Reidas: { $count } įtartina paskyra.
    [few] Reidas: { $count } įtartinos paskyros.
    [many] Reidas: { $count } įtartinos paskyros.
   *[other] Reidas: { $count } įtartinų paskyrų.
}

moderation-raid-cohort = Paskyrų, paskelbusių „{ $sample }“: { $count }.

moderation-raid-burst = Per { $span } prisijungė: { $count }.

moderation-raid-unticked = Jų varnelės iš karto nuimtos, tad pašalinti bus būtent jie.

moderation-publishing = Skelbiama. Neuždaryk, kol nesibaigs.

moderation-stat-members = Nariai

moderation-stat-trusted = Patikimi

moderation-stat-staff = Komanda

moderation-stat-flagged = Įtartini

moderation-filter-all = Visi

moderation-filter-removing = Šalinami

moderation-filter-staying = Lieka

moderation-kept-note = Pagal numatytąją nuostatą lieka visi. Nuimk varnelę, ir atnaujinus raktus tas narys neteks prieigos.

moderation-no-match = Tinkamų narių nerasta.

moderation-protected = Apsaugota

moderation-badge-owner = Savininkas

moderation-badge-you = Tu

moderation-badge-staff = Komanda

moderation-badge-regular = Senbuvis

moderation-badge-check = Patikrinti

moderation-meta-here = čia jau <b>{ $age }</b>

moderation-meta-age-unknown = prisijungimo laikas nežinomas

moderation-meta-messages = <b>{ $count }</b> žin.

moderation-meta-distinct = skirtingų: <b>{ $count }</b>

moderation-meta-via = per „{ $label }“

moderation-staying = lieka: <b>{ $count }</b>

moderation-removing = šalinama: <b>{ $count }</b>

moderation-banlist = užblokuota: { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Atšaukti { $count } kvietimą
    [few] Atšaukti { $count } kvietimus
    [many] Atšaukti { $count } kvietimo
   *[other] Atšaukti { $count } kvietimų
}

moderation-no-invites = Kvietimo nuorodų nėra

moderation-remove-rotate = Pašalinti ({ $count }) ir atnaujinti raktus

moderation-rotate = Atnaujinti raktus

moderation-ban-rotate-count = Blokuoti ({ $count }) ir atnaujinti raktus

moderation-ban-rotate = Blokuoti ir atnaujinti raktus

moderation-banlist-full = { $room ->
    [one] Blokavimo sąraše telpa { $max }, o liko tik { $room } vieta. Verčiau atnaujink raktus: čia ribos nėra.
    [few] Blokavimo sąraše telpa { $max }, o liko tik { $room } vietos. Verčiau atnaujink raktus: čia ribos nėra.
    [many] Blokavimo sąraše telpa { $max }, o liko tik { $room } vietos. Verčiau atnaujink raktus: čia ribos nėra.
   *[other] Blokavimo sąraše telpa { $max }, o liko tik { $room } vietų. Verčiau atnaujink raktus: čia ribos nėra.
}

moderation-revoke-title = Atšaukti visas kvietimo nuorodas

moderation-revoke-text = { $count ->
    [1] Atšaukti viešą kvietimo nuorodą? Ją turintys žmonės nebegalės prisijungti. Esamiems nariams tai įtakos neturės.
    [one] Atšaukti { $count } viešą kvietimo nuorodą? Jas turintys žmonės nebegalės prisijungti. Esamiems nariams tai įtakos neturės.
    [few] Atšaukti { $count } viešas kvietimo nuorodas? Jas turintys žmonės nebegalės prisijungti. Esamiems nariams tai įtakos neturės.
    [many] Atšaukti { $count } viešos kvietimo nuorodos? Jas turintys žmonės nebegalės prisijungti. Esamiems nariams tai įtakos neturės.
   *[other] Atšaukti { $count } viešų kvietimo nuorodų? Jas turintys žmonės nebegalės prisijungti. Esamiems nariams tai įtakos neturės.
}

moderation-remove-title = Pašalinti narius ir atnaujinti raktus

moderation-remove-text = { $count ->
    [one] Iš bendruomenės bus pašalintas { $count } narys ir sukurti nauji raktai, kuriuos gaus tik likusieji ({ $kept }). Pašalinti nariai dings iš visų narių sąrašų ir neteks prieigos, bet nebus užblokuoti.
    [few] Iš bendruomenės bus pašalinti { $count } nariai ir sukurti nauji raktai, kuriuos gaus tik likusieji ({ $kept }). Pašalinti nariai dings iš visų narių sąrašų ir neteks prieigos, bet nebus užblokuoti.
    [many] Iš bendruomenės bus pašalinta { $count } nario ir sukurti nauji raktai, kuriuos gaus tik likusieji ({ $kept }). Pašalinti nariai dings iš visų narių sąrašų ir neteks prieigos, bet nebus užblokuoti.
   *[other] Iš bendruomenės bus pašalinta { $count } narių ir sukurti nauji raktai, kuriuos gaus tik likusieji ({ $kept }). Pašalinti nariai dings iš visų narių sąrašų ir neteks prieigos, bet nebus užblokuoti.
}

moderation-remove-slow = Kiekvieno nario pašalinimas skelbiamas atskirai, todėl tai šiek tiek užtruks. Iš viso: { $count }.

moderation-rotate-title = Atnaujinti raktus

moderation-rotate-text = Visi dabartiniai bendruomenės nariai gaus naujus raktus. Naudok tada, kai nutekėjo kvietimo nuoroda, bet visi nariai tikri.

moderation-links-live = { $count ->
    [1] Tebeveikia 1 kvietimo nuoroda. Ją turintys žmonės galės iškart vėl prisijungti. Pirmiausia ją atšauk.
    [one] Tebeveikia { $count } kvietimo nuoroda. Jas turintys žmonės galės iškart vėl prisijungti. Pirmiausia jas atšauk.
    [few] Tebeveikia { $count } kvietimo nuorodos. Jas turintys žmonės galės iškart vėl prisijungti. Pirmiausia jas atšauk.
    [many] Tebeveikia { $count } kvietimo nuorodos. Jas turintys žmonės galės iškart vėl prisijungti. Pirmiausia jas atšauk.
   *[other] Tebeveikia { $count } kvietimo nuorodų. Jas turintys žmonės galės iškart vėl prisijungti. Pirmiausia jas atšauk.
}

moderation-ban-title = Blokuoti ir atnaujinti raktus

moderation-ban-text = { $count ->
    [one] Bus užblokuotas { $count } narys ir atnaujinti raktai. Užblokuoti nariai pateks į blokavimo sąrašą, neteks visų rolių ir negalės sugrįžti, kol nebus atblokuoti.
    [few] Bus užblokuoti { $count } nariai ir atnaujinti raktai. Užblokuoti nariai pateks į blokavimo sąrašą, neteks visų rolių ir negalės sugrįžti, kol nebus atblokuoti.
    [many] Bus užblokuota { $count } nario ir atnaujinti raktai. Užblokuoti nariai pateks į blokavimo sąrašą, neteks visų rolių ir negalės sugrįžti, kol nebus atblokuoti.
   *[other] Bus užblokuota { $count } narių ir atnaujinti raktai. Užblokuoti nariai pateks į blokavimo sąrašą, neteks visų rolių ir negalės sugrįžti, kol nebus atblokuoti.
}

moderation-revoking = Atšaukiamos kvietimo nuorodos…

moderation-revoked = { $count ->
    [one] Atšaukta { $count } kvietimo nuoroda
    [few] Atšauktos { $count } kvietimo nuorodos
    [many] Atšaukta { $count } kvietimo nuorodos
   *[other] Atšaukta { $count } kvietimo nuorodų
}

moderation-revoked-some = Atšaukta: { $count }, nepavyko: { $failed }

moderation-revoke-failed = Nepavyko atšaukti

moderation-banning = Blokuojama: { $count }…

moderation-removing-progress = Šalinama: { $done }/{ $total }

moderation-removing-percent = { $percent } % – neuždaryk, kol nesibaigs.

moderation-rotating = Atnaujinami raktai…

moderation-banned = Užblokuota: { $count }. Raktai atnaujinti.

moderation-removed = Pašalinta: { $count }. Raktai atnaujinti.

moderation-removed-refused = Pašalinta: { $count }. Raktai atnaujinti. Atmesta: { $refused }.

moderation-rotated = Raktai atnaujinti.

moderation-ban-failed = Nepavyko užblokuoti

moderation-ban-unrotated = Užblokuota, bet raktai NEATNAUJINTI

moderation-ban-unrotated-text = { $count ->
    [one] { $count } paskyra užblokuota ir negali rašyti. Dabartinis raktas vis dar galioja, tad ji gali SKAITYTI, kol raktai nebus atnaujinti. Kad užbaigtum, pasirink „Atnaujinti raktus“.
    [few] { $count } paskyros užblokuotos ir negali rašyti. Dabartinis raktas vis dar galioja, tad jos gali SKAITYTI, kol raktai nebus atnaujinti. Kad užbaigtum, pasirink „Atnaujinti raktus“.
    [many] { $count } paskyros užblokuota ir negali rašyti. Dabartinis raktas vis dar galioja, tad jos gali SKAITYTI, kol raktai nebus atnaujinti. Kad užbaigtum, pasirink „Atnaujinti raktus“.
   *[other] { $count } paskyrų užblokuota, ir jos negali rašyti. Dabartinis raktas vis dar galioja, tad jos gali SKAITYTI, kol raktai nebus atnaujinti. Kad užbaigtum, pasirink „Atnaujinti raktus“.
}

moderation-remove-failed = Nepavyko užbaigti šalinimo

moderation-no-data = Moderavimo duomenų nėra.
