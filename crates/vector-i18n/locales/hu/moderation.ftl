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
    [one] Raid: { $count } gyanús fiók.
   *[other] Raid: { $count } gyanús fiók.
}

moderation-raid-cohort = { $count } fiók ezt írta: „{ $sample }”.

moderation-raid-burst = { $count } fiók szinte egyszerre lépett be. Időtartam: { $span }.

moderation-raid-unticked = Az ő jelölőnégyzetük üres, vagyis őket fogod eltávolítani.

moderation-publishing = Közzététel folyamatban. Ne zárd be, amíg be nem fejeződik.

moderation-stat-members = Tagok

moderation-stat-trusted = Megbízható

moderation-stat-staff = Stáb

moderation-stat-flagged = Gyanús

moderation-filter-all = Mindenki

moderation-filter-removing = Eltávolítandók

moderation-filter-staying = Maradók

moderation-kept-note = Alapból mindenki marad. Akinél kiveszed a pipát, az a következő kulcscserénél kikerül.

moderation-no-match = Nincs ilyen tag.

moderation-protected = Védett

moderation-badge-owner = Tulajdonos

moderation-badge-you = Te

moderation-badge-staff = Stáb

moderation-badge-regular = Törzstag

moderation-badge-check = Nézd meg

moderation-meta-here = itt van: <b>{ $age }</b>

moderation-meta-age-unknown = nem tudni, mióta van itt

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> üz.
   *[other] <b>{ $count }</b> üz.
}

moderation-meta-distinct = <b>{ $count }</b> különböző

moderation-meta-via = meghívó: { $label }

moderation-staying = <b>{ $count }</b> marad

moderation-removing = <b>{ $count }</b> eltávolítandó

moderation-banlist = kitiltások: { $count }/{ $max }

moderation-revoke = { $count ->
    [one] { $count } meghívó visszavonása
   *[other] { $count } meghívó visszavonása
}

moderation-no-invites = Nincs meghívólink

moderation-remove-rotate = Eltávolítás és kulcscsere ({ $count })

moderation-rotate = Kulcscsere

moderation-ban-rotate-count = Kitiltás és kulcscsere ({ $count })

moderation-ban-rotate = Kitiltás és kulcscsere

moderation-banlist-full = { $room ->
    [one] A kitiltások listáján legfeljebb { $max } név lehet, és már csak { $room } hely szabad. Inkább cserélj kulcsot, annak nincs korlátja.
   *[other] A kitiltások listáján legfeljebb { $max } név lehet, és már csak { $room } hely szabad. Inkább cserélj kulcsot, annak nincs korlátja.
}

moderation-revoke-title = Összes meghívólink visszavonása

moderation-revoke-text = { $count ->
    [one] Visszavonod a nyilvános meghívólinket? Utána már senki sem léphet be vele. A mostani tagokat ez nem érinti.
   *[other] Visszavonod az összes nyilvános meghívólinket ({ $count })? Utána már senki sem léphet be velük. A mostani tagokat ez nem érinti.
}

moderation-remove-title = Tagok eltávolítása és kulcscsere

moderation-remove-text = { $count ->
    [one] { $count } tagot eltávolítasz a közösségből, majd új kulcs készül, amelyet csak a megmaradó { $kept } tag kap meg. Az eltávolított tag mindenkinél lekerül a taglistáról, és elveszíti a hozzáférését, de nem lesz kitiltva.
   *[other] { $count } tagot eltávolítasz a közösségből, majd új kulcs készül, amelyet csak a megmaradó { $kept } tag kap meg. Az eltávolított tagok mindenkinél lekerülnek a taglistáról, és elveszítik a hozzáférésüket, de nem lesznek kitiltva.
}

moderation-remove-slow = Minden eltávolítást külön kell közzétenni, ezért ez ennyi tagnál ({ $count }) eltart egy ideig.

moderation-rotate-title = Kulcscsere

moderation-rotate-text = Új kulcsot készít mindenkinek, aki most a közösség tagja. Akkor hasznos, ha kiszivárgott egy meghívólink, de a tagok mind valódiak.

moderation-links-live = { $count ->
    [one] 1 meghívólink még működik. Akinél megvan, ezután rögtön visszaléphet. Előbb vond vissza.
   *[other] { $count } meghívólink még működik. Akinél megvan valamelyik, ezután rögtön visszaléphet. Előbb vond vissza őket.
}

moderation-ban-title = Kitiltás és kulcscsere

moderation-ban-text = { $count ->
    [one] { $count } tagot kitiltasz, és lecseréled a kulcsokat. Felkerül a kitiltottak listájára, elveszíti a rangjait, és csak a kitiltás feloldása után térhet vissza.
   *[other] { $count } tagot kitiltasz, és lecseréled a kulcsokat. Felkerülnek a kitiltottak listájára, elveszítik a rangjaikat, és csak a kitiltás feloldása után térhetnek vissza.
}

moderation-revoking = Meghívólinkek visszavonása…

moderation-revoked = { $count ->
    [one] { $count } meghívólink visszavonva
   *[other] { $count } meghívólink visszavonva
}

moderation-revoked-some = Visszavonva: { $count }, sikertelen: { $failed }

moderation-revoke-failed = Nem sikerült visszavonni

moderation-banning = Kitiltás ({ $count })…

moderation-removing-progress = Eltávolítás { $done }/{ $total }

moderation-removing-percent = { $percent }% – ne zárd be, amíg be nem fejeződik.

moderation-rotating = Kulcscsere…

moderation-banned = Kitiltva: { $count }. A kulcscsere kész.

moderation-removed = Eltávolítva: { $count }. A kulcscsere kész.

moderation-removed-refused = Eltávolítva: { $count }. A kulcscsere kész. Elutasítva: { $refused }.

moderation-rotated = A kulcscsere kész.

moderation-ban-failed = Nem sikerült kitiltani

moderation-ban-unrotated = Ki vannak tiltva, de a kulcscsere NEM sikerült

moderation-ban-unrotated-text = { $count ->
    [one] { $count } fiókot kitiltottál, és már nem írhat. A mostani kulcs viszont még megvan nála, így a kulcscseréig továbbra is OLVASHAT. A befejezéshez válaszd a „Kulcscsere” lehetőséget.
   *[other] { $count } fiókot kitiltottál, és már nem írhatnak. A mostani kulcs viszont még megvan náluk, így a kulcscseréig továbbra is OLVASHATNAK. A befejezéshez válaszd a „Kulcscsere” lehetőséget.
}

moderation-remove-failed = Nem sikerült befejezni az eltávolítást

moderation-no-data = Nincs moderálási adat.
