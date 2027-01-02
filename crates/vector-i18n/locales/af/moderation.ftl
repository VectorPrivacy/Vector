### af: machine-drafted, awaiting review by native speakers.

moderation-title = Moderering

moderation-unnamed = Gemeenskap

moderation-epoch = Tydperk { $epoch }

moderation-close = Maak toe

moderation-tab-members = Lede

moderation-tab-policies = Beleide

moderation-search = Soek lede...

moderation-ago-unknown = onbekend

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min.

moderation-ago-hours = { $count } u.

moderation-ago-days = { $count } d.

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } j.

moderation-raid = { $count ->
    [one] Inval: { $count } rekening gemerk.
   *[other] Inval: { $count } rekeninge gemerk.
}

moderation-raid-cohort = { $count } het “{ $sample }” geplaas.

moderation-raid-burst = { $count } het binne { $span } ná mekaar aangesluit.

moderation-raid-unticked = Hulle is nie gemerk nie, so dit is hulle wat verwyder word.

moderation-publishing = Publiseer tans. Los dit oop totdat dit klaar is.

moderation-stat-members = Lede

moderation-stat-trusted = Vertrou

moderation-stat-staff = Personeel

moderation-stat-flagged = Verdag

moderation-filter-all = Almal

moderation-filter-removing = Word verwyder

moderation-filter-staying = Bly

moderation-kept-note = Almal bly by verstek. Verwyder iemand se regmerkie om hulle by die volgende sleutelvervanging af te sny.

moderation-no-match = Geen lede gevind nie.

moderation-protected = Beskerm

moderation-badge-owner = Eienaar

moderation-badge-you = Jy

moderation-badge-staff = Personeel

moderation-badge-regular = Gereeld

moderation-badge-check = Gaan na

moderation-meta-here = <b>{ $age }</b> hier

moderation-meta-age-unknown = ouderdom onbekend

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> boodskap
   *[other] <b>{ $count }</b> boodskappe
}

moderation-meta-distinct = <b>{ $count }</b> verskillend

moderation-meta-via = deur { $label }

moderation-staying = <b>{ $count }</b> bly

moderation-removing = <b>{ $count }</b> word verwyder

moderation-banlist = verbannings { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Herroep { $count } uitnodiging
   *[other] Herroep { $count } uitnodigings
}

moderation-no-invites = Geen uitnodigingskakels nie

moderation-remove-rotate = Verwyder { $count } en vervang sleutels

moderation-rotate = Vervang sleutels

moderation-ban-rotate-count = Verban { $count } en vervang sleutels

moderation-ban-rotate = Verban en vervang sleutels

moderation-banlist-full = { $room ->
    [one] Die lys kan { $max } verbannings hou; net { $room } plek is oor. Vervang eerder die sleutels: dit het geen perk nie.
   *[other] Die lys kan { $max } verbannings hou; net { $room } plekke is oor. Vervang eerder die sleutels: dit het geen perk nie.
}

moderation-revoke-title = Herroep elke uitnodigingskakel

moderation-revoke-text = { $count ->
    [one] Herroep die publieke uitnodigingskakel? Niemand wat dit het, kan meer aansluit nie. Dit raak nie bestaande lede nie.
   *[other] Herroep al { $count } publieke uitnodigingskakels? Niemand wat een het, kan meer aansluit nie. Dit raak nie bestaande lede nie.
}

moderation-remove-title = Verwyder lede en vervang sleutels

moderation-remove-text = { $count ->
    [one] Verwyder { $count } lid uit die gemeenskap en skep dan ’n nuwe tydperk wat net die oorblywende { $kept } kan volg. Die lid verdwyn uit almal se ledelys en verloor toegang, sonder om verban te word.
   *[other] Verwyder { $count } lede uit die gemeenskap en skep dan ’n nuwe tydperk wat net die oorblywende { $kept } kan volg. Hulle verdwyn uit almal se ledelys en verloor toegang, sonder om verban te word.
}

moderation-remove-slow = Elke lid se verwydering word apart gepubliseer, so { $count } sal ’n rukkie neem.

moderation-rotate-title = Vervang sleutels

moderation-rotate-text = Skep ’n nuwe tydperk vir almal wat tans in die gemeenskap is. Gebruik dit wanneer ’n uitnodigingskakel uitgelek het, maar al die lede eg is.

moderation-links-live = { $count ->
    [one] 1 uitnodigingskakel werk nog. Enigiemand wat dit het, kan dadelik hierna weer aansluit. Herroep dit eers.
   *[other] { $count } uitnodigingskakels werk nog. Enigiemand wat een het, kan dadelik hierna weer aansluit. Herroep hulle eers.
}

moderation-ban-title = Verban en vervang sleutels

moderation-ban-text = { $count ->
    [one] Verban { $count } lid en vervang die sleutels sonder hulle. Hulle kom op die lys verbannings, verloor enige rol en kan nie terugkom voordat die verbanning opgehef is nie.
   *[other] Verban { $count } lede en vervang die sleutels sonder hulle. Hulle kom op die lys verbannings, verloor enige rol en kan nie terugkom voordat die verbanning opgehef is nie.
}

moderation-revoking = Herroep uitnodigingskakels…

moderation-revoked = { $count ->
    [one] { $count } uitnodigingskakel herroep
   *[other] { $count } uitnodigingskakels herroep
}

moderation-revoked-some = { $count } herroep, { $failed } het misluk

moderation-revoke-failed = Kon nie herroep nie

moderation-banning = Verban { $count }…

moderation-removing-progress = Verwyder { $done }/{ $total }

moderation-removing-percent = { $percent }% – los dit oop totdat dit klaar is.

moderation-rotating = Vervang sleutels…

moderation-banned = { $count } verban en sleutels vervang.

moderation-removed = { $count } verwyder en sleutels vervang.

moderation-removed-refused = { $count } verwyder en sleutels vervang. { $refused } het geweier.

moderation-rotated = Sleutels vervang.

moderation-ban-failed = Kon nie verban nie

moderation-ban-unrotated = Verban, maar die sleutels is NIE vervang nie

moderation-ban-unrotated-text = { $count ->
    [one] Die { $count } rekening is verban en kan nie plaas nie. Dit het nog die huidige sleutel en kan LEES totdat die sleutels vervang word. Gebruik Vervang sleutels om klaar te maak.
   *[other] Die { $count } rekeninge is verban en kan nie plaas nie. Hulle het nog die huidige sleutel en kan LEES totdat die sleutels vervang word. Gebruik Vervang sleutels om klaar te maak.
}

moderation-remove-failed = Kon nie die verwydering voltooi nie

moderation-no-data = Geen modereringsdata nie.
