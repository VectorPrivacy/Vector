### sq: machine-drafted, awaiting review by native speakers.

moderation-title = Moderimi

moderation-unnamed = Komuniteti

moderation-epoch = Epoka { $epoch }

moderation-close = Mbyll

moderation-tab-members = Anëtarët

moderation-tab-policies = Rregullat

moderation-search = Kërko anëtarë…

moderation-ago-unknown = e panjohur

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } orë

moderation-ago-days = { $count } ditë

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } vjet

moderation-raid = { $count ->
    [one] Sulm masiv: { $count } llogari e sinjalizuar.
   *[other] Sulm masiv: { $count } llogari të sinjalizuara.
}

moderation-raid-cohort = { $count } postuan “{ $sample }”.

moderation-raid-burst = { $count } hynë brenda { $span } nga njëri-tjetri.

moderation-raid-unticked = Fillimisht janë pa shenjë, pra janë ata që do të hiqen.

moderation-publishing = Po publikohet. Mos e mbyll derisa të përfundojë.

moderation-stat-members = Anëtarë

moderation-stat-trusted = Të besuar

moderation-stat-staff = Stafi

moderation-stat-flagged = Të sinjalizuar

moderation-filter-all = Të gjithë

moderation-filter-removing = Po hiqen

moderation-filter-staying = Po mbeten

moderation-kept-note = Fillimisht mbeten të gjithë. Hiqi shenjën dikujt që t’i pritet qasja në rinovimin tjetër të çelësave.

moderation-no-match = Asnjë anëtar nuk përputhet.

moderation-protected = Nën mbrojtje

moderation-badge-owner = Pronar

moderation-badge-you = Ti

moderation-badge-staff = Stafi

moderation-badge-regular = Prej kohësh

moderation-badge-check = Kontrollo

moderation-meta-here = këtu: <b>{ $age }</b>

moderation-meta-age-unknown = kohë e panjohur

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> mesazh
   *[other] <b>{ $count }</b> mesazhe
}

moderation-meta-distinct = <b>{ $count }</b> të ndryshme

moderation-meta-via = nga { $label }

moderation-staying = <b>{ $count }</b> mbeten

moderation-removing = <b>{ $count }</b> hiqen

moderation-banlist = lista e përjashtimeve { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Çaktivizo { $count } ftesë
   *[other] Çaktivizo { $count } ftesa
}

moderation-no-invites = S’ka lidhje ftese

moderation-remove-rotate = Hiq { $count } dhe rinovo çelësat

moderation-rotate = Rinovo çelësat

moderation-ban-rotate-count = Përjashto { $count } dhe rinovo çelësat

moderation-ban-rotate = Përjashto dhe rinovo çelësat

moderation-banlist-full = { $room ->
    [one] Lista e përjashtimeve mban { $max }; ka mbetur vetëm { $room } vend i lirë. Më mirë rinovo çelësat: aty nuk ka kufi.
   *[other] Lista e përjashtimeve mban { $max }; kanë mbetur vetëm { $room } vende të lira. Më mirë rinovo çelësat: aty nuk ka kufi.
}

moderation-revoke-title = Çaktivizo të gjitha lidhjet e ftesës

moderation-revoke-text = { $count ->
    [one] Do ta çaktivizosh lidhjen publike të ftesës? Kush e ka nuk do të mund të bashkohet më. Anëtarët e tanishëm nuk preken.
   *[other] Do t’i çaktivizosh të { $count } lidhjet publike të ftesës? Kush i ka nuk do të mund të bashkohet më. Anëtarët e tanishëm nuk preken.
}

moderation-remove-title = Hiq anëtarë dhe rinovo çelësat

moderation-remove-text = { $count ->
    [one] Do të hiqet { $count } anëtar nga komuniteti, pastaj do të krijohet një epokë e re që mund ta ndjekin vetëm { $kept } që mbeten. Anëtari zhduket nga lista e anëtarëve për të gjithë dhe humb qasjen, por pa u përjashtuar.
   *[other] Do të hiqen { $count } anëtarë nga komuniteti, pastaj do të krijohet një epokë e re që mund ta ndjekin vetëm { $kept } që mbeten. Ata zhduken nga lista e anëtarëve për të gjithë dhe humbin qasjen, por pa u përjashtuar.
}

moderation-remove-slow = Për çdo anëtar publikohet një heqje më vete, prandaj për { $count } do të duhet pak kohë.

moderation-rotate-title = Rinovo çelësat

moderation-rotate-text = Krijo një epokë të re për të gjithë që janë tani në komunitet. Përdore kur ka rrjedhur një lidhje ftese, por anëtarët janë të gjithë të vërtetë.

moderation-links-live = { $count ->
    [one] { $count } lidhje ftese është ende aktive. Kush e ka mund të kthehet menjëherë pas kësaj. Çaktivizoje më parë.
   *[other] { $count } lidhje ftese janë ende aktive. Kush i ka mund të kthehet menjëherë pas kësaj. Çaktivizoji më parë.
}

moderation-ban-title = Përjashto dhe rinovo çelësat

moderation-ban-text = { $count ->
    [one] Do të përjashtohet { $count } anëtar dhe çelësat do të rinovohen pa të. Anëtari kalon në listën e përjashtimeve, humb çdo rol dhe nuk mund të kthehet derisa t’i hiqet përjashtimi.
   *[other] Do të përjashtohen { $count } anëtarë dhe çelësat do të rinovohen pa ta. Ata kalojnë në listën e përjashtimeve, humbin çdo rol dhe nuk mund të kthehen derisa t’u hiqet përjashtimi.
}

moderation-revoking = Po çaktivizohen lidhjet e ftesës…

moderation-revoked = { $count ->
    [one] U çaktivizua { $count } lidhje ftese
   *[other] U çaktivizuan { $count } lidhje ftese
}

moderation-revoked-some = Të çaktivizuara: { $count }, të dështuara: { $failed }

moderation-revoke-failed = Çaktivizimi dështoi

moderation-banning = Po përjashtohen: { $count }…

moderation-removing-progress = Po hiqen: { $done }/{ $total }

moderation-removing-percent = { $percent }% — mos e mbyll derisa të përfundojë.

moderation-rotating = Po rinovohen çelësat…

moderation-banned = Të përjashtuar: { $count }. Çelësat u rinovuan.

moderation-removed = Të hequr: { $count }. Çelësat u rinovuan.

moderation-removed-refused = Të hequr: { $count }. Çelësat u rinovuan. Refuzuan: { $refused }.

moderation-rotated = Çelësat u rinovuan.

moderation-ban-failed = Përjashtimi dështoi

moderation-ban-unrotated = Përjashtimi u bë, por çelësat NUK u rinovuan

moderation-ban-unrotated-text = { $count ->
    [one] { $count } llogari është e përjashtuar dhe nuk mund të postojë. Ajo e ka ende çelësin e tanishëm dhe mund të LEXOJË derisa të rinovohen çelësat. Për ta përfunduar, përdor Rinovo çelësat.
   *[other] { $count } llogari janë të përjashtuara dhe nuk mund të postojnë. Ato e kanë ende çelësin e tanishëm dhe mund të LEXOJNË derisa të rinovohen çelësat. Për ta përfunduar, përdor Rinovo çelësat.
}

moderation-remove-failed = Heqja nuk u përfundua dot

moderation-no-data = S’ka të dhëna moderimi.
