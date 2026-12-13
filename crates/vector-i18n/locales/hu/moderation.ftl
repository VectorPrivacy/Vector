### hu: machine-drafted, awaiting review by native speakers.

moderation-title = Moderálás

moderation-unnamed = Közösség

moderation-epoch = { $epoch }. korszak

moderation-close = Bezárás

moderation-tab-members = Tagok

moderation-tab-policies = Szabályzatok

moderation-search = Tagok keresése...

moderation-ago-unknown = ismeretlen

moderation-ago-seconds = { $count } mp

moderation-ago-minutes = { $count } p

moderation-ago-hours = { $count } ó

moderation-ago-days = { $count } n

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } é

moderation-raid = { $count ->
    [one] Raid: { $count } fiók megjelölve.
   *[other] Raid: { $count } fiók megjelölve.
}

moderation-raid-cohort = { $count } ezt posztolta: „{ $sample }”.

moderation-raid-burst = { $count } csatlakozott egymástól { $span } távolságon belül.

moderation-raid-unticked = Kijelölés nélkül indulnak, vagyis ők lesznek eltávolítva.

moderation-publishing = Közzététel. Hagyd nyitva, amíg be nem fejeződik.

moderation-stat-members = Tagok

moderation-stat-trusted = Megbízható

moderation-stat-staff = Stáb

moderation-stat-flagged = Megjelölt

moderation-filter-all = Mindenki

moderation-filter-removing = Eltávolítandó

moderation-filter-staying = Marad

moderation-kept-note = Alapból mindenki marad. Vedd ki valakinek a jelölését, hogy a következő forgatáskor kizárd.

moderation-no-match = Nincs egyező tag.

moderation-protected = Védett

moderation-badge-owner = Tulajdonos

moderation-badge-you = Te

moderation-badge-staff = Stáb

moderation-badge-regular = Törzstag

moderation-badge-check = Ellenőrizd

moderation-meta-here = itt <b>{ $age }</b>

moderation-meta-age-unknown = ismeretlen kor

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> üz.
   *[other] <b>{ $count }</b> üz.
}

moderation-meta-distinct = <b>{ $count }</b> különböző

moderation-meta-via = ezen át: { $label }

moderation-staying = <b>{ $count }</b> marad

moderation-removing = <b>{ $count }</b> eltávolítva

moderation-banlist = tiltólista { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } meghívó visszavonása
   *[other] { $count } meghívó visszavonása
}

moderation-no-invites = Nincsenek meghívó linkek

moderation-remove-rotate = { $count } eltávolítása és forgatás

moderation-rotate = Kulcsok forgatása

moderation-ban-rotate-count = { $count } kitiltása és forgatás

moderation-ban-rotate = Kitiltás és forgatás

moderation-banlist-full = { $room ->
    [one] A tiltólista { $max } tételt tárol; csak { $room } hely szabad. Inkább forgass: annak nincs felső határa.
   *[other] A tiltólista { $max } tételt tárol; csak { $room } hely szabad. Inkább forgass: annak nincs felső határa.
}

moderation-revoke-title = Minden meghívó link visszavonása

moderation-revoke-text = { $count ->
    [one] Visszavonod a nyilvános meghívó linket? Aki birtokolja, többé nem csatlakozhat. A meglévő tagokat nem érinti.
   *[other] Visszavonod mind a(z) { $count } nyilvános meghívó linket? Aki birtokol egyet, többé nem csatlakozhat. A meglévő tagokat nem érinti.
}

moderation-remove-title = Tagok eltávolítása és forgatás

moderation-remove-text = { $count ->
    [one] Eltávolítasz { $count } tagot a közösségből, majd új korszakot hozol létre, amelyet csak a megmaradó { $kept } tag követhet. Lekerül mindenki taglistájáról és elveszíti a hozzáférését, kitiltás nélkül.
   *[other] Eltávolítasz { $count } tagot a közösségből, majd új korszakot hozol létre, amelyet csak a megmaradó { $kept } tag követhet. Lekerülnek mindenki taglistájáról és elveszítik a hozzáférésüket, kitiltás nélkül.
}

moderation-remove-slow = Ez tagonként egy eltávolítást tesz közzé, így { $count } eltávolítása eltart egy ideig.

moderation-rotate-title = Kulcsok forgatása

moderation-rotate-text = Új korszakot hoz létre mindenkinek, aki jelenleg a közösségben van. Akkor használd, ha egy meghívó link kiszivárgott, de a tagok mind valódiak.

moderation-links-live = { $count ->
    [one] 1 meghívó link még él. Aki birtokolja, közvetlenül utána újra csatlakozhat. Előbb vond vissza.
   *[other] { $count } meghívó link még él. Aki birtokol egyet, közvetlenül utána újra csatlakozhat. Előbb vond vissza őket.
}

moderation-ban-title = Kitiltás és forgatás

moderation-ban-text = { $count ->
    [one] Kitiltasz { $count } tagot, és elforgatod körülötte a kulcsokat. Felkerül a tiltólistára, minden rangját elveszíti, és a feloldásáig nem csatlakozhat újra.
   *[other] Kitiltasz { $count } tagot, és elforgatod körülöttük a kulcsokat. Felkerülnek a tiltólistára, minden rangjukat elveszítik, és a feloldásukig nem csatlakozhatnak újra.
}

moderation-revoking = Meghívó linkek visszavonása…

moderation-revoked = { $count ->
    [one] { $count } meghívó link visszavonva
   *[other] { $count } meghívó link visszavonva
}

moderation-revoked-some = { $count } visszavonva, { $failed } sikertelen

moderation-revoke-failed = A visszavonás nem sikerült

moderation-banning = { $count } kitiltása…

moderation-removing-progress = Eltávolítás { $done }/{ $total }

moderation-removing-percent = { $percent }% — hagyd nyitva, amíg be nem fejeződik.

moderation-rotating = Kulcsok forgatása…

moderation-banned = { $count } kitiltva és elforgatva.

moderation-removed = { $count } eltávolítva és elforgatva.

moderation-removed-refused = { $count } eltávolítva és elforgatva. { $refused } elutasította.

moderation-rotated = Kulcsok elforgatva.

moderation-ban-failed = A kitiltás nem sikerült

moderation-ban-unrotated = Kitiltva, de a kulcsok NEM lettek elforgatva

moderation-ban-unrotated-text = { $count ->
    [one] A(z) { $count } fiók ki van tiltva, és nem posztolhat. Még birtokolja a jelenlegi kulcsot, és OLVASHAT, amíg a forgatás meg nem történik. A befejezéshez használd a Kulcsok forgatása lehetőséget.
   *[other] A(z) { $count } fiók ki van tiltva, és nem posztolhat. Még birtokolják a jelenlegi kulcsot, és OLVASHATNAK, amíg a forgatás meg nem történik. A befejezéshez használd a Kulcsok forgatása lehetőséget.
}

moderation-remove-failed = Az eltávolítást nem sikerült befejezni

moderation-no-data = Nincs moderációs adat.
