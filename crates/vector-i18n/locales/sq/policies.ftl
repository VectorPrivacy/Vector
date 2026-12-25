### sq: machine-drafted, awaiting review by native speakers.

policies-relaxed = I butë
    .desc = Duhen dy përputhje në një mesazh para se të reagojë, me besueshmëri më të ulët.

policies-balanced = I balancuar
    .desc = Mjafton një përputhje, me besueshmërinë e vetë shabllonit.

policies-strict = I rreptë
    .desc = Mjafton një përputhje, me besueshmëri më të lartë.

policies-sensitivity = Ndjeshmëria

policies-sensitivity-intro = Ndjeshmëria përcakton sa duhet që të aktivizohet një kusht dhe sa i besueshëm është rezultati.

policies-sensitivity-relaxed = I butë: dy përputhje në një mesazh, me besueshmëri më të ulët.

policies-sensitivity-balanced = I balancuar: një përputhje, me besueshmërinë e vetë shabllonit.

policies-sensitivity-strict = I rreptë: një përputhje, me besueshmëri më të lartë.

policies-not-ready = Ky rregull nuk është ende gati.

policies-no-rules = Shto të paktën një kusht para se ta provosh.

policies-no-domains = Një nga kushtet e tua nuk ka asnjë domen.

policies-no-words = Një nga kushtet e tua nuk ka asnjë fjalë.

policies-invalid = Ky rregull nuk është i vlefshëm.

policies-save-failed = Rregulli nuk u ruajt dot

policies-builtin = Të parazgjedhurat e Vector

policies-builtin-running = Ruan nga sulmet masive · aktiv

policies-builtin-replaced = Zëvendësuar nga versioni yt më poshtë.

policies-inspect = Shiko kushtet

policies-active = { $count ->
    [one] { $count } kusht · aktiv
   *[other] { $count } kushte · aktiv
}

policies-paused = { $count ->
    [one] { $count } kusht · në pauzë
   *[other] { $count } kushte · në pauzë
}

policies-not-running = Nuk po punon: { $reason }

policies-not-running-invalid = Nuk po punon: i pavlefshëm

policies-templates = Fillo nga një shabllon

policies-catches = Kap: { $example }

policies-after-another = vetëm pasi aktivizohet një kusht tjetër

policies-no-channels = Ky komunitet nuk ka kanale.

policies-loading-channels = Po ngarkohen kanalet…

policies-words-placeholder = një fjalë për rresht

policies-spoiler-placeholder = Filtri i spoilerëve

policies-preview-failed = Nuk është gati: { $reason }

policies-preview-head = Në 7 ditët e fundit ky rregull do të kishte sinjalizuar { $count ->
    [one] <b>{ $count }</b> anëtar
   *[other] <b>{ $count }</b> anëtarë
} dhe do të kishte cituar { $cited ->
    [one] <b>{ $cited }</b> mesazh
   *[other] <b>{ $cited }</b> mesazhe
}.

policies-preview-nothing = { $count ->
    [one] U kontrollua { $count } mesazh dhe asgjë nuk e aktivizoi këtë rregull. Zakonisht është lajm i mirë, por do të thotë edhe se prova nuk mund të tregojë nëse rregulli funksionon. Provo një fjalë që e di se dikush e ka përdorur.
   *[other] U kontrolluan { $count } mesazhe dhe asgjë nuk e aktivizoi këtë rregull. Zakonisht është lajm i mirë, por do të thotë edhe se prova nuk mund të tregojë nëse rregulli funksionon. Provo një fjalë që e di se dikush e ka përdorur.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mesazh)
   *[other] { $name } ({ $count } mesazhe)
}

policies-shielded = { $count ->
    [one] Edhe { $count } anëtar i besuar përputhet me këtë rregull dhe shpëtoi vetëm falë reputacionit: { $names }. Nëse ky rregull është për sulmuesit, po kap biseda të zakonshme.
   *[other] Edhe { $count } anëtarë të besuar përputhen me këtë rregull dhe shpëtuan vetëm falë reputacionit: { $names }. Nëse ky rregull është për sulmuesit, po kap biseda të zakonshme.
}

policies-unchecked = Nuk u kontrolluan këtu: { $rules }

policies-suspected = { $score } · i dyshuar

policies-provable = { $score } · i provueshëm

policies-checking = Po kontrollohet historiku i vërtetë…

policies-preview = Provo me historikun e vërtetë

policies-enable = Aktivizo këtë rregull

policies-preview-first = Provoje para se ta aktivizosh
