### sw: machine-drafted, awaiting review by native speakers.

moderation-title = Usimamizi
moderation-unnamed = Jumuiya
moderation-epoch = Funguo toleo { $epoch }
moderation-close = Funga
moderation-tab-members = Wanachama
moderation-tab-policies = Sera
moderation-search = Tafuta wanachama...

moderation-ago-unknown = haijulikani
moderation-ago-seconds = sek { $count }
moderation-ago-minutes = dk { $count }
moderation-ago-hours = saa { $count }
moderation-ago-days = siku { $count }
moderation-ago-years = miaka { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }

moderation-raid = { $count ->
    [one] Uvamizi: akaunti { $count } ina shaka.
   *[other] Uvamizi: akaunti { $count } zina shaka.
}
moderation-raid-cohort = { $count } wameandika “{ $sample }”.
moderation-raid-burst = { $count } wamejiunga ndani ya { $span }.
moderation-raid-unticked = Hawa hawana tiki mwanzoni, kwa hiyo ndio wanaoondolewa.
moderation-publishing = Inatuma. Usifunge hadi imalize.

moderation-stat-members = Wanachama
moderation-stat-trusted = Wanaoaminika
moderation-stat-staff = Usimamizi
moderation-stat-flagged = Wenye Shaka

moderation-filter-all = Kila mtu
moderation-filter-removing = Wanaoondolewa
moderation-filter-staying = Wanaobaki
moderation-kept-note = Kila mtu anabaki usipogusa kitu. Mtoe mtu tiki ili asiingie tena funguo zikibadilishwa.
moderation-no-match = Hakuna mwanachama anayelingana.
moderation-protected = Amelindwa
moderation-badge-owner = Mmiliki
moderation-badge-you = Wewe
moderation-badge-staff = Usimamizi
moderation-badge-regular = Wa kawaida
moderation-badge-check = Wa kuangaliwa
moderation-meta-here = hapa kwa <b>{ $age }</b>
moderation-meta-age-unknown = muda haujulikani
moderation-meta-messages = { $count ->
    [one] Ujumbe <b>{ $count }</b>
   *[other] Jumbe <b>{ $count }</b>
}
moderation-meta-distinct = tofauti <b>{ $count }</b>
moderation-meta-via = kupitia { $label }

moderation-staying = <b>{ $count }</b> wanabaki
moderation-removing = <b>{ $count }</b> wanaondolewa
moderation-banlist = marufuku { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Batilisha mwaliko { $count }
   *[other] Batilisha mialiko { $count }
}
moderation-no-invites = Hakuna viungo vya mwaliko
moderation-remove-rotate = Waondoe { $count } na ubadilishe funguo
moderation-rotate = Badilisha funguo
moderation-ban-rotate-count = Wapige marufuku { $count } na ubadilishe funguo
moderation-ban-rotate = Piga marufuku na ubadilishe funguo
moderation-banlist-full = { $room ->
    [one] Orodha ya marufuku ina nafasi { $max }; imebaki { $room } tu. Badilisha funguo badala yake: hakuna kikomo.
   *[other] Orodha ya marufuku ina nafasi { $max }; zimebaki { $room } tu. Badilisha funguo badala yake: hakuna kikomo.
}

moderation-revoke-title = Batilisha viungo vyote vya mwaliko
moderation-revoke-text = { $count ->
    [one] Ukibatilishe kiungo cha mwaliko cha umma? Aliye nacho hataweza kujiunga tena. Wanachama waliopo hawaguswi.
   *[other] Uvibatilishe viungo vyote { $count } vya mwaliko vya umma? Aliye navyo hataweza kujiunga tena. Wanachama waliopo hawaguswi.
}
moderation-remove-title = Ondoa wanachama na ubadilishe funguo
moderation-remove-text = { $count ->
    [one] Mwanachama { $count } anaondolewa kwenye jumuiya, kisha funguo zinabadilishwa kwa ajili ya { $kept } wanaobaki tu. Anatoweka kwenye orodha ya wanachama ya kila mtu na hawezi kuingia, lakini hapigwi marufuku.
   *[other] Wanachama { $count } wanaondolewa kwenye jumuiya, kisha funguo zinabadilishwa kwa ajili ya { $kept } wanaobaki tu. Wanatoweka kwenye orodha ya wanachama ya kila mtu na hawawezi kuingia, lakini hawapigwi marufuku.
}
moderation-remove-slow = Kila mwanachama huondolewa peke yake, kwa hiyo { $count } watachukua muda.
moderation-rotate-title = Badilisha funguo
moderation-rotate-text = Tengeneza funguo mpya kwa kila aliye kwenye jumuiya sasa. Tumia hii kiungo cha mwaliko kikivuja lakini wanachama wote ni watu halisi.
moderation-links-live = { $count ->
    [one] Kiungo 1 cha mwaliko bado kinafanya kazi. Aliye nacho anaweza kujiunga tena mara tu baada ya hili. Kibatilishe kwanza.
   *[other] Viungo { $count } vya mwaliko bado vinafanya kazi. Aliye navyo anaweza kujiunga tena mara tu baada ya hili. Vibatilishe kwanza.
}
moderation-ban-title = Piga marufuku na ubadilishe funguo
moderation-ban-text = { $count ->
    [one] Mwanachama { $count } anapigwa marufuku na funguo zinabadilishwa bila yeye. Anaingia kwenye orodha ya marufuku, anapoteza majukumu yote, na hawezi kujiunga tena hadi marufuku iondolewe.
   *[other] Wanachama { $count } wanapigwa marufuku na funguo zinabadilishwa bila wao. Wanaingia kwenye orodha ya marufuku, wanapoteza majukumu yote, na hawawezi kujiunga tena hadi marufuku iondolewe.
}

moderation-revoking = Inabatilisha viungo vya mwaliko…
moderation-revoked = { $count ->
    [one] Kiungo { $count } cha mwaliko kimebatilishwa
   *[other] Viungo { $count } vya mwaliko vimebatilishwa
}
moderation-revoked-some = { $count } vimebatilishwa, { $failed } havikubatilishwa
moderation-revoke-failed = Havikubatilishwa
moderation-banning = Inawapiga marufuku { $count }…
moderation-removing-progress = Inaondoa { $done }/{ $total }
moderation-removing-percent = { $percent }%. Usifunge hadi imalize.
moderation-rotating = Inabadilisha funguo…
moderation-banned = { $count } wamepigwa marufuku na funguo zimebadilishwa.
moderation-removed = { $count } wameondolewa na funguo zimebadilishwa.
moderation-removed-refused = { $count } wameondolewa na funguo zimebadilishwa. { $refused } hawakuweza kuondolewa.
moderation-rotated = Funguo zimebadilishwa.
moderation-ban-failed = Imeshindwa kupiga marufuku
moderation-ban-unrotated = Marufuku imewekwa, lakini funguo HAZIJABADILISHWA
moderation-ban-unrotated-text = { $count ->
    [one] Akaunti { $count } imepigwa marufuku na haiwezi kuandika. Bado ina ufunguo wa sasa na inaweza KUSOMA hadi funguo zibadilishwe. Tumia "Badilisha funguo" kumalizia.
   *[other] Akaunti { $count } zimepigwa marufuku na haziwezi kuandika. Bado zina ufunguo wa sasa na zinaweza KUSOMA hadi funguo zibadilishwe. Tumia "Badilisha funguo" kumalizia.
}
moderation-remove-failed = Hawakuondolewa wote
moderation-no-data = Hakuna data ya usimamizi.
