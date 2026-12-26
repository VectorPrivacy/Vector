### eu: machine-drafted, awaiting review by native speakers.

moderation-title = Moderazioa

moderation-unnamed = Komunitatea

moderation-epoch = Gakoen bertsioa: { $epoch }

moderation-close = Itxi

moderation-tab-members = Kideak

moderation-tab-policies = Politikak

moderation-search = Bilatu kideak…

moderation-ago-unknown = ezezaguna

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } egun

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } urte

moderation-raid = { $count ->
    [one] Erasoa: kontu { $count } markatuta.
   *[other] Erasoa: { $count } kontu markatuta.
}

moderation-raid-cohort = { $count } kontuk hau bidali dute: “{ $sample }”.

moderation-raid-burst = { $count } kontu sartu dira tarte honetan: { $span }.

moderation-raid-unticked = Hautatu gabe daude hasieratik; beraz, horiek dira kenduko direnak.

moderation-publishing = Argitaratzen. Utzi hau irekita amaitu arte.

moderation-stat-members = Kideak

moderation-stat-trusted = Fidagarriak

moderation-stat-staff = Arduradunak

moderation-stat-flagged = Markatuak

moderation-filter-all = Denak

moderation-filter-removing = Kentzekoak

moderation-filter-staying = Geratzekoak

moderation-kept-note = Hasiera batean denak geratzen dira. Kendu hautapena norbaiti, gakoak berritzean kanpoan uzteko.

moderation-no-match = Ez dago bat datorren kiderik.

moderation-protected = Babestuta

moderation-badge-owner = Jabea

moderation-badge-you = Zu

moderation-badge-staff = Arduraduna

moderation-badge-regular = Ohikoa

moderation-badge-check = Begiratzekoa

moderation-meta-here = hemen: <b>{ $age }</b>

moderation-meta-age-unknown = antzinatasun ezezaguna

moderation-meta-messages = { $count ->
    [one] mezu <b>{ $count }</b>
   *[other] <b>{ $count }</b> mezu
}

moderation-meta-distinct = <b>{ $count }</b> desberdin

moderation-meta-via = esteka: { $label }

moderation-staying = <b>{ $count }</b> geratzeko

moderation-removing = <b>{ $count }</b> kentzeko

moderation-banlist = debekuak: { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Baliogabetu gonbidapen { $count }
   *[other] Baliogabetu { $count } gonbidapen
}

moderation-no-invites = Ez dago gonbidapen-estekarik

moderation-remove-rotate = Kendu { $count } eta berritu

moderation-rotate = Berritu gakoak

moderation-ban-rotate-count = Debekatu { $count } eta berritu

moderation-ban-rotate = Debekatu eta berritu

moderation-banlist-full = { $room ->
    [one] Debekuen zerrendan { $max } sartzen dira, eta leku libre { $room } dago. Horren ordez, berritu gakoak: horrek ez du mugarik.
   *[other] Debekuen zerrendan { $max } sartzen dira, eta { $room } leku libre daude. Horren ordez, berritu gakoak: horrek ez du mugarik.
}

moderation-revoke-title = Baliogabetu gonbidapen-esteka guztiak

moderation-revoke-text = { $count ->
    [one] Gonbidapen-esteka publikoa baliogabetu nahi duzu? Esteka duenik ezingo da gehiago sartu. Oraingo kideei ez die eragiten.
   *[other] { $count } gonbidapen-esteka publiko baliogabetu nahi dituzu? Estekaren bat duenik ezingo da gehiago sartu. Oraingo kideei ez die eragiten.
}

moderation-remove-title = Kendu kideak eta berritu gakoak

moderation-remove-text = { $count ->
    [one] Kide { $count } komunitatetik kendu eta gakoak berritu nahi dituzu? Geratzen direnek bakarrik jasoko dituzte gako berriak ({ $kept }). Kendutakoa kide guztien zerrendatik desagertuko da eta sarbidea galduko du, baina ez da debekatuta egongo.
   *[other] { $count } kide komunitatetik kendu eta gakoak berritu nahi dituzu? Geratzen direnek bakarrik jasoko dituzte gako berriak ({ $kept }). Kendutakoak kide guztien zerrendatik desagertuko dira eta sarbidea galduko dute, baina ez dira debekatuta egongo.
}

moderation-remove-slow = Kideak banan-banan kentzen dira; { $count } kentzeko, denbora beharko da.

moderation-rotate-title = Berritu gakoak

moderation-rotate-text = Gako berriak sortzen ditu orain komunitatean dauden guztientzat. Erabili gonbidapen-esteka bat zabaldu bada baina kide guztiak benetakoak badira.

moderation-links-live = { $count ->
    [one] Gonbidapen-esteka { $count } aktibo dago oraindik. Hori duen edonor berriro sar daiteke hau egin eta berehala. Baliogabetu lehenik.
   *[other] { $count } gonbidapen-esteka aktibo daude oraindik. Horietakoren bat duen edonor berriro sar daiteke hau egin eta berehala. Baliogabetu lehenik.
}

moderation-ban-title = Debekatu eta berritu gakoak

moderation-ban-text = { $count ->
    [one] Kide { $count } debekatu eta gakoak berritu nahi dituzu, sarbiderik gabe uzteko? Debekuen zerrendan sartuko da, rol guztiak galduko ditu eta ezingo da itzuli debekua kendu arte.
   *[other] { $count } kide debekatu eta gakoak berritu nahi dituzu, sarbiderik gabe uzteko? Debekuen zerrendan sartuko dira, rol guztiak galduko dituzte eta ezingo dira itzuli debekua kendu arte.
}

moderation-revoking = Gonbidapen-estekak baliogabetzen…

moderation-revoked = { $count ->
    [one] Gonbidapen-esteka { $count } baliogabetuta
   *[other] { $count } gonbidapen-esteka baliogabetuta
}

moderation-revoked-some = { $count } baliogabetuta, { $failed } huts eginda

moderation-revoke-failed = Ezin izan da baliogabetu

moderation-banning = Debekatzen: { $count }…

moderation-removing-progress = Kentzen: { $done }/{ $total }

moderation-removing-percent = % { $percent }. Utzi hau irekita amaitu arte.

moderation-rotating = Gakoak berritzen…

moderation-banned = { $count } debekatuta, eta gakoak berrituta.

moderation-removed = { $count } kenduta, eta gakoak berrituta.

moderation-removed-refused = { $count } kenduta, eta gakoak berrituta. Kendu ezinik: { $refused }.

moderation-rotated = Gakoak berrituta.

moderation-ban-failed = Ezin izan da debekatu

moderation-ban-unrotated = Debekatuta, baina gakoak EZ dira berritu

moderation-ban-unrotated-text = { $count ->
    [one] Kontu { $count } debekatuta dago eta ezin du idatzi. Oraingo gakoa du oraindik, eta IRAKURRI dezake gakoak berritu arte. Amaitzeko, erabili “Berritu gakoak”.
   *[other] { $count } kontu debekatuta daude eta ezin dute idatzi. Oraingo gakoa dute oraindik, eta IRAKURRI dezakete gakoak berritu arte. Amaitzeko, erabili “Berritu gakoak”.
}

moderation-remove-failed = Ezin izan da kentzea osatu

moderation-no-data = Ez dago moderazio-daturik.
