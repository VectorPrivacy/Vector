### sw: machine-drafted, awaiting review by native speakers.

moderation-title = Usimamizi
moderation-unnamed = Jumuiya
moderation-epoch = Enzi { $epoch }
moderation-close = Funga
moderation-tab-members = Wanachama
moderation-tab-policies = Sera
moderation-search = Tafuta wanachama...

moderation-ago-unknown = haijulikani
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }y

moderation-raid = { $count ->
    [one] Shambulio: akaunti { $count } imealamishwa.
   *[other] Shambulio: akaunti { $count } zimealamishwa.
}
moderation-raid-cohort = { $count } walichapisha “{ $sample }”.
moderation-raid-burst = { $count } walijiunga ndani ya { $span } kati yao.
moderation-raid-unticked = Wanaanza bila tiki, kwa hiyo ndio wanaoondolewa.
moderation-publishing = Inachapisha. Acha hii wazi hadi imalize.

moderation-stat-members = Wanachama
moderation-stat-trusted = Wanaoaminika
moderation-stat-staff = Wafanyakazi
moderation-stat-flagged = Walioalamishwa

moderation-filter-all = Kila mtu
moderation-filter-removing = Wanaoondolewa
moderation-filter-staying = Wanaobaki
moderation-kept-note = Kila mtu anabaki kwa chaguomsingi. Ondoa tiki kwa mtu ili kumtenga wakati wa mzunguko ujao.
moderation-no-match = Hakuna wanachama wanaolingana.
moderation-protected = Analindwa
moderation-badge-owner = Mmiliki
moderation-badge-you = Wewe
moderation-badge-staff = Mfanyakazi
moderation-badge-regular = Wa kawaida
moderation-badge-check = Kagua
moderation-meta-here = yupo <b>{ $age }</b>
moderation-meta-age-unknown = muda haujulikani
moderation-meta-messages = Jumbe: <b>{ $count }</b>
moderation-meta-distinct = tofauti: <b>{ $count }</b>
moderation-meta-via = kupitia { $label }

moderation-staying = wanaobaki: <b>{ $count }</b>
moderation-removing = wanaoondolewa: <b>{ $count }</b>
moderation-banlist = orodha ya marufuku { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Batilisha mwaliko { $count }
   *[other] Batilisha mialiko { $count }
}
moderation-no-invites = Hakuna viungo vya mwaliko
moderation-remove-rotate = Ondoa { $count } na zungusha
moderation-rotate = Zungusha funguo
moderation-ban-rotate-count = Piga marufuku { $count } na zungusha
moderation-ban-rotate = Piga marufuku na zungusha
moderation-banlist-full = { $room ->
    [one] Orodha ya marufuku inashikilia { $max }; nafasi { $room } pekee iko wazi. Zungusha badala yake: haina kikomo.
   *[other] Orodha ya marufuku inashikilia { $max }; nafasi { $room } pekee ziko wazi. Zungusha badala yake: haina kikomo.
}

moderation-revoke-title = Batilisha kila kiungo cha mwaliko
moderation-revoke-text = { $count ->
    [one] Batilisha kiungo cha mwaliko cha umma? Yeyote anayekishikilia hawezi kujiunga tena. Wanachama waliopo hawaathiriki.
   *[other] Batilisha viungo vyote { $count } vya mwaliko vya umma? Yeyote anayeshikilia kimoja hawezi kujiunga tena. Wanachama waliopo hawaathiriki.
}
moderation-remove-title = Ondoa wanachama na zungusha
moderation-remove-text = { $count ->
    [one] Ondoa mwanachama { $count } kutoka kwenye jumuiya, kisha tengeneza enzi mpya ambayo wanachama { $kept } waliobaki pekee wanaweza kuifuata. Wanaondolewa kwenye orodha ya wanachama ya kila mtu na kupoteza ufikiaji, bila kupigwa marufuku.
   *[other] Ondoa wanachama { $count } kutoka kwenye jumuiya, kisha tengeneza enzi mpya ambayo wanachama { $kept } waliobaki pekee wanaweza kuifuata. Wanaondolewa kwenye orodha ya wanachama ya kila mtu na kupoteza ufikiaji, bila kupigwa marufuku.
}
moderation-remove-slow = Hii huchapisha uondoaji mmoja kwa kila mwanachama, kwa hiyo kuondoa { $count } kutachukua muda.
moderation-rotate-title = Zungusha funguo
moderation-rotate-text = Tengeneza enzi mpya kwa kila aliye kwenye jumuiya sasa. Itumie wakati kiungo cha mwaliko kimevuja lakini wanachama wote ni halisi.
moderation-links-live = { $count ->
    [one] Kiungo 1 cha mwaliko bado kinatumika. Yeyote anayekishikilia anaweza kujiunga tena mara baada ya hili. Kibatilishe kwanza.
   *[other] Viungo { $count } vya mwaliko bado vinatumika. Yeyote anayeshikilia kimoja anaweza kujiunga tena mara baada ya hili. Vibatilishe kwanza.
}
moderation-ban-title = Piga marufuku na zungusha
moderation-ban-text = { $count ->
    [one] Piga marufuku mwanachama { $count } na zungusha funguo kumzunguka. Anaongezwa kwenye orodha ya marufuku, anavuliwa jukumu lolote, na hawezi kujiunga tena hadi marufuku iondolewe.
   *[other] Piga marufuku wanachama { $count } na zungusha funguo kuwazunguka. Wanaongezwa kwenye orodha ya marufuku, wanavuliwa jukumu lolote, na hawawezi kujiunga tena hadi marufuku iondolewe.
}

moderation-revoking = Inabatilisha viungo vya mwaliko…
moderation-revoked = { $count ->
    [one] Kiungo { $count } cha mwaliko kimebatilishwa
   *[other] Viungo { $count } vya mwaliko vimebatilishwa
}
moderation-revoked-some = Vilivyobatilishwa: { $count }, vilivyoshindwa: { $failed }
moderation-revoke-failed = Haikuweza kubatilisha
moderation-banning = Inapiga marufuku { $count }…
moderation-removing-progress = Inaondoa { $done }/{ $total }
moderation-removing-percent = { $percent }% — acha hii wazi hadi imalize.
moderation-rotating = Inazungusha funguo…
moderation-banned = Waliopigwa marufuku: { $count }, funguo zimezungushwa.
moderation-removed = Walioondolewa: { $count }, funguo zimezungushwa.
moderation-removed-refused = Walioondolewa: { $count }, funguo zimezungushwa. Waliokataa: { $refused }.
moderation-rotated = Funguo zimezungushwa.
moderation-ban-failed = Haikuweza kupiga marufuku
moderation-ban-unrotated = Marufuku imewekwa, lakini funguo HAZIKUZUNGUSHWA
moderation-ban-unrotated-text = { $count ->
    [one] Akaunti { $count } imepigwa marufuku na haiwezi kuchapisha. Bado ina ufunguo wa sasa na inaweza KUSOMA hadi mzunguko ufanyike. Tumia Zungusha funguo kukamilisha.
   *[other] Akaunti { $count } zimepigwa marufuku na haziwezi kuchapisha. Bado zina ufunguo wa sasa na zinaweza KUSOMA hadi mzunguko ufanyike. Tumia Zungusha funguo kukamilisha.
}
moderation-remove-failed = Haikuweza kukamilisha uondoaji
moderation-no-data = Hakuna data ya usimamizi.
