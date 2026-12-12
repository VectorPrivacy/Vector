### tl: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Moderation
moderation-unnamed = Komunidad
moderation-epoch = Epoch { $epoch }
moderation-close = Isara
moderation-tab-members = Mga Miyembro
moderation-tab-policies = Mga Patakaran
moderation-search = Maghanap ng miyembro...

## Lengths of time, written short

moderation-ago-unknown = hindi alam
moderation-ago-seconds = { $count }s
moderation-ago-minutes = { $count }m
moderation-ago-hours = { $count }h
moderation-ago-days = { $count }d
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }y

## The raid warning

moderation-raid = { $count ->
    [one] Raid: { $count } account ang na-flag.
   *[other] Raid: { $count } account ang na-flag.
}
moderation-raid-cohort = { $count } ang nag-post ng “{ $sample }”.
moderation-raid-burst = { $count } ang sumali sa loob ng { $span } sa isa't isa.
moderation-raid-unticked = Nagsisimula silang walang tsek, kaya sila ang aalisin.
moderation-publishing = Naglalathala. Iwanang bukas ito hanggang matapos.

## Counts across the top

moderation-stat-members = Mga Miyembro
moderation-stat-trusted = Pinagkakatiwalaan
moderation-stat-staff = Staff
moderation-stat-flagged = Na-flag

## The member list

moderation-filter-all = Lahat
moderation-filter-removing = Aalisin
moderation-filter-staying = Mananatili
moderation-kept-note = Pinananatili ang lahat bilang default. Alisan ng tsek ang isang tao para alisin sila sa susunod na rotation.
moderation-no-match = Walang tugmang miyembro.
moderation-protected = Protektado
moderation-badge-owner = Owner
moderation-badge-you = Ikaw
moderation-badge-staff = Staff
moderation-badge-regular = Regular
moderation-badge-check = Suriin
moderation-meta-here = narito nang <b>{ $age }</b>
moderation-meta-age-unknown = hindi alam ang tagal
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> msg
   *[other] <b>{ $count }</b> msg
}
moderation-meta-distinct = <b>{ $count }</b> magkakaiba
moderation-meta-via = sa pamamagitan ng { $label }

## The footer

moderation-staying = <b>{ $count }</b> ang mananatili
moderation-removing = <b>{ $count }</b> ang aalisin
moderation-banlist = listahan ng ban { $count }/{ $max }
moderation-revoke = { $count ->
    [one] I-revoke ang { $count } imbitasyon
   *[other] I-revoke ang { $count } imbitasyon
}
moderation-no-invites = Walang invite link
moderation-remove-rotate = Alisin ang { $count } at i-rotate
moderation-rotate = I-rotate ang mga key
moderation-ban-rotate-count = I-ban ang { $count } at i-rotate
moderation-ban-rotate = I-ban at i-rotate
moderation-banlist-full = { $room ->
    [one] { $max } ang kasya sa listahan ng ban; { $room } slot na lang ang bakante. I-rotate na lang: walang hangganan iyon.
   *[other] { $max } ang kasya sa listahan ng ban; { $room } slot na lang ang bakante. I-rotate na lang: walang hangganan iyon.
}

## Confirming an action

moderation-revoke-title = I-revoke ang bawat invite link
moderation-revoke-text = { $count ->
    [one] I-retiro ang pampublikong invite link? Hindi na makakasali ang sinumang may hawak nito. Hindi apektado ang mga kasalukuyang miyembro.
   *[other] I-retiro ang lahat ng { $count } pampublikong invite link? Hindi na makakasali ang sinumang may hawak ng isa. Hindi apektado ang mga kasalukuyang miyembro.
}
moderation-remove-title = Alisin ang mga miyembro at i-rotate
moderation-remove-text = { $count ->
    [one] Alisin ang { $count } miyembro sa komunidad, saka gumawa ng bagong epoch na masusundan lang ng { $kept } natitira. Aalisin sila sa listahan ng miyembro ng lahat at mawawalan ng access, nang hindi na-ban.
   *[other] Alisin ang { $count } miyembro sa komunidad, saka gumawa ng bagong epoch na masusundan lang ng { $kept } natitira. Aalisin sila sa listahan ng miyembro ng lahat at mawawalan ng access, nang hindi na-ban.
}
moderation-remove-slow = Isang pag-alis kada miyembro ang inilalathala nito, kaya matatagalan ang { $count }.
moderation-rotate-title = I-rotate ang mga key
moderation-rotate-text = Gumawa ng bagong epoch para sa lahat ng kasalukuyang nasa komunidad. Gamitin ito kapag may na-leak na invite link pero totoo ang lahat ng miyembro.
moderation-links-live = { $count ->
    [one] 1 invite link ang gumagana pa. Makakasali ulit agad ang sinumang may hawak nito pagkatapos nito. I-revoke muna ito.
   *[other] { $count } invite link ang gumagana pa. Makakasali ulit agad ang sinumang may hawak ng isa pagkatapos nito. I-revoke muna ang mga ito.
}
moderation-ban-title = I-ban at i-rotate
moderation-ban-text = { $count ->
    [one] I-ban ang { $count } miyembro at i-rotate ang mga key sa paligid niya. Idadagdag siya sa listahan ng ban, aalisan ng anumang role, at hindi makakasali ulit hangga't hindi inaalis ang ban.
   *[other] I-ban ang { $count } miyembro at i-rotate ang mga key sa paligid nila. Idadagdag sila sa listahan ng ban, aalisan ng anumang role, at hindi makakasali ulit hangga't hindi inaalis ang ban.
}

## Progress and results

moderation-revoking = Nire-revoke ang mga invite link…
moderation-revoked = { $count ->
    [one] Na-revoke ang { $count } invite link
   *[other] Na-revoke ang { $count } invite link
}
moderation-revoked-some = Na-revoke ang { $count }, { $failed } ang nabigo
moderation-revoke-failed = Hindi ma-revoke
moderation-banning = Bina-ban ang { $count }…
moderation-removing-progress = Inaalis ang { $done }/{ $total }
moderation-removing-percent = { $percent }% — iwanang bukas ito hanggang matapos.
moderation-rotating = Nire-rotate ang mga key…
moderation-banned = Na-ban ang { $count } at na-rotate.
moderation-removed = Naalis ang { $count } at na-rotate.
moderation-removed-refused = Naalis ang { $count } at na-rotate. { $refused } ang tumanggi.
moderation-rotated = Na-rotate ang mga key.
moderation-ban-failed = Hindi ma-ban
moderation-ban-unrotated = Na-ban, pero HINDI na-rotate ang mga key
moderation-ban-unrotated-text = { $count ->
    [one] Na-ban ang { $count } account at hindi na makakapag-post. Hawak pa rin nito ang kasalukuyang key at maaari pang MAKABASA hanggang may rotation na maganap. Gamitin ang I-rotate ang mga key para tapusin.
   *[other] Na-ban ang { $count } account at hindi na makakapag-post. Hawak pa rin nila ang kasalukuyang key at maaari pang MAKABASA hanggang may rotation na maganap. Gamitin ang I-rotate ang mga key para tapusin.
}
moderation-remove-failed = Hindi makumpleto ang pag-alis
moderation-no-data = Walang data ng moderation.
