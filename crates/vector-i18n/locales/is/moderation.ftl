### is: machine-drafted, awaiting review by native speakers.

moderation-title = Umsjón

moderation-unnamed = Samfélag

moderation-epoch = Lyklaútgáfa { $epoch }

moderation-close = Loka

moderation-tab-members = Meðlimir

moderation-tab-policies = Reglusett

moderation-search = Leita að meðlimum…

moderation-ago-unknown = óþekkt

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } mín.

moderation-ago-hours = { $count } klst.

moderation-ago-days = { $count } d.

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } ár

moderation-raid = { $count ->
    [one] Áhlaup: { $count } aðgangur flaggaður.
   *[other] Áhlaup: { $count } aðgangar flaggaðir.
}

moderation-raid-cohort = { $count } sendu „{ $sample }“.

moderation-raid-burst = { $count } bættust við á aðeins { $span }.

moderation-raid-unticked = Í upphafi er ekki hakað við þessa aðganga og því verða þeir fjarlægðir.

moderation-publishing = Birti breytingarnar. Hafðu þetta opið þar til því er lokið.

moderation-stat-members = Meðlimir

moderation-stat-trusted = Traustir

moderation-stat-staff = Umsjónarteymi

moderation-stat-flagged = Flaggaðir

moderation-filter-all = Allir

moderation-filter-removing = Fjarlægja

moderation-filter-staying = Halda

moderation-kept-note = Öllum er haldið nema þú breytir því. Taktu hakið af þeim sem eiga að missa aðgang við næstu lyklaskipti.

moderation-no-match = Engir meðlimir fundust.

moderation-protected = Nýtur verndar

moderation-badge-owner = Eigandi

moderation-badge-you = Þú

moderation-badge-staff = Umsjónarteymi

moderation-badge-regular = Fastagestur

moderation-badge-check = Athuga

moderation-meta-here = hér í <b>{ $age }</b>

moderation-meta-age-unknown = óvíst hversu lengi

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> skilaboð
   *[other] <b>{ $count }</b> skilaboð
}

moderation-meta-distinct = <b>{ $count }</b> mismunandi

moderation-meta-via = hlekkur: { $label }

moderation-staying = Halda: <b>{ $count }</b>

moderation-removing = Fjarlægja: <b>{ $count }</b>

moderation-banlist = bannlisti { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Afturkalla { $count } boð
   *[other] Afturkalla { $count } boð
}

moderation-no-invites = Engir boðshlekkir

moderation-remove-rotate = Fjarlægja { $count } og skipta um lykla

moderation-rotate = Skipta um lykla

moderation-ban-rotate-count = Banna { $count } og skipta um lykla

moderation-ban-rotate = Banna og skipta um lykla

moderation-banlist-full = { $room ->
    [one] Bannlistinn rúmar { $max } og aðeins { $room } pláss er laust. Skiptu frekar um lykla, þar er ekkert hámark.
   *[other] Bannlistinn rúmar { $max } og aðeins { $room } pláss eru laus. Skiptu frekar um lykla, þar er ekkert hámark.
}

moderation-revoke-title = Afturkalla alla boðshlekki

moderation-revoke-text = { $count ->
    [one] Afturkalla opna boðshlekkinn? Þá getur enginn lengur notað hann til að komast inn. Þetta hefur engin áhrif á núverandi meðlimi.
   *[other] Afturkalla alla opna boðshlekki ({ $count })? Þá getur enginn lengur notað þá til að komast inn. Þetta hefur engin áhrif á núverandi meðlimi.
}

moderation-remove-title = Fjarlægja meðlimi og skipta um lykla

moderation-remove-text = { $count ->
    [one] Fjarlægja { $count } meðlim úr samfélaginu og skipta svo um lykla? Aðeins þau sem eftir eru ({ $kept }) fá nýju lyklana. Viðkomandi hverfur af meðlimalistanum hjá öllum og missir aðgang en fer ekki í bann.
   *[other] Fjarlægja { $count } meðlimi úr samfélaginu og skipta svo um lykla? Aðeins þau sem eftir eru ({ $kept }) fá nýju lyklana. Þau sem eru fjarlægð hverfa af meðlimalistanum hjá öllum og missa aðgang en fara ekki í bann.
}

moderation-remove-slow = Hver meðlimur er fjarlægður fyrir sig og því tekur þetta dálitla stund (alls { $count }).

moderation-rotate-title = Skipta um lykla

moderation-rotate-text = Öll sem eru í samfélaginu núna fá nýja lykla. Notaðu þetta ef boðshlekkur hefur lekið út en allir meðlimirnir eru raunverulegir.

moderation-links-live = { $count ->
    [one] { $count } boðshlekkur er enn virkur. Hver sem er með hann getur komið strax aftur inn. Afturkallaðu hann fyrst.
   *[other] { $count } boðshlekkir eru enn virkir. Hver sem er með slíkan hlekk getur komið strax aftur inn. Afturkallaðu þá fyrst.
}

moderation-ban-title = Banna og skipta um lykla

moderation-ban-text = { $count ->
    [one] Banna { $count } meðlim og skipta um lykla hjá öllum hinum? Viðkomandi fer á bannlistann, missir öll hlutverk og getur ekki komið aftur fyrr en banninu er aflétt.
   *[other] Banna { $count } meðlimi og skipta um lykla hjá öllum hinum? Þau fara á bannlistann, missa öll hlutverk og geta ekki komið aftur fyrr en banninu er aflétt.
}

moderation-revoking = Afturkalla boðshlekki…

moderation-revoked = { $count ->
    [one] { $count } boðshlekkur afturkallaður
   *[other] { $count } boðshlekkir afturkallaðir
}

moderation-revoked-some = Afturkallað: { $count }, mistókst: { $failed }

moderation-revoke-failed = Ekki tókst að afturkalla

moderation-banning = Banna { $count }…

moderation-removing-progress = Fjarlægi { $done }/{ $total }

moderation-removing-percent = { $percent }% – hafðu þetta opið þar til því er lokið.

moderation-rotating = Skipti um lykla…

moderation-banned = Bannað: { $count }. Skipt var um lykla.

moderation-removed = Fjarlægt: { $count }. Skipt var um lykla.

moderation-removed-refused = Fjarlægt: { $count }, hafnað: { $refused }. Skipt var um lykla.

moderation-rotated = Skipt var um lykla.

moderation-ban-failed = Ekki tókst að banna

moderation-ban-unrotated = Bannið tók gildi en EKKI var skipt um lykla

moderation-ban-unrotated-text = { $count ->
    [one] { $count } aðgangur er í banni og getur ekki skrifað. Hann er enn með núverandi lykil og getur LESIÐ þar til skipt er um lykla. Notaðu „Skipta um lykla“ til að ljúka þessu.
   *[other] { $count } aðgangar eru í banni og geta ekki skrifað. Þeir eru enn með núverandi lykil og geta LESIÐ þar til skipt er um lykla. Notaðu „Skipta um lykla“ til að ljúka þessu.
}

moderation-remove-failed = Ekki tókst að ljúka við að fjarlægja

moderation-no-data = Engin umsjónargögn.
