### lv: machine-drafted, awaiting review by native speakers.

moderation-title = Moderēšana

moderation-unnamed = Kopiena

moderation-epoch = Atslēgu paaudze: { $epoch }

moderation-close = Aizvērt

moderation-tab-members = Dalībnieki

moderation-tab-policies = Noteikumi

moderation-search = Meklēt dalībniekus…

moderation-ago-unknown = nav zināms

moderation-ago-seconds = { $count } s

moderation-ago-minutes = { $count } min

moderation-ago-hours = { $count } h

moderation-ago-days = { $count } d.

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } g.

moderation-raid = { $count ->
    [zero] Masveida uzbrukums: { $count } aizdomīgu kontu.
    [one] Masveida uzbrukums: { $count } aizdomīgs konts.
   *[other] Masveida uzbrukums: { $count } aizdomīgi konti.
}

moderation-raid-cohort = { $count ->
    [zero] { $count } kontu publicēja „{ $sample }”.
    [one] { $count } konts publicēja „{ $sample }”.
   *[other] { $count } konti publicēja „{ $sample }”.
}

moderation-raid-burst = { $count ->
    [zero] { $count } kontu pievienojās { $span } laikā.
    [one] { $count } konts pievienojās { $span } laikā.
   *[other] { $count } konti pievienojās { $span } laikā.
}

moderation-raid-unticked = Šie konti sākumā nav atzīmēti, tāpēc tiks noņemti tieši tie.

moderation-publishing = Publicē. Neaizver šo logu, līdz viss ir pabeigts.

moderation-stat-members = Dalībnieki

moderation-stat-trusted = Uzticami

moderation-stat-staff = Komanda

moderation-stat-flagged = Aizdomīgi

moderation-filter-all = Visi

moderation-filter-removing = Tiks noņemti

moderation-filter-staying = Paliek

moderation-kept-note = Pēc noklusējuma paliek visi. Noņem atzīmi tiem, kam nākamajā atslēgu maiņā jāzaudē piekļuve.

moderation-no-match = Neviens dalībnieks neatbilst.

moderation-protected = Aizsargāts konts

moderation-badge-owner = Īpašnieks

moderation-badge-you = Tu

moderation-badge-staff = Komanda

moderation-badge-regular = Pastāvīgs

moderation-badge-check = Jāpārbauda

moderation-meta-here = šeit jau <b>{ $age }</b>

moderation-meta-age-unknown = pievienošanās laiks nav zināms

moderation-meta-messages = { $count ->
    [zero] <b>{ $count }</b> ziņu
    [one] <b>{ $count }</b> ziņa
   *[other] <b>{ $count }</b> ziņas
}

moderation-meta-distinct = atšķirīgas: <b>{ $count }</b>

moderation-meta-via = saite: { $label }

moderation-staying = paliek <b>{ $count }</b>

moderation-removing = tiks noņemti <b>{ $count }</b>

moderation-banlist = bloķēti { $count }/{ $max }

moderation-revoke = { $count ->
    [zero] Atsaukt { $count } ielūgumu
    [one] Atsaukt { $count } ielūgumu
   *[other] Atsaukt { $count } ielūgumus
}

moderation-no-invites = Nav ielūguma saišu

moderation-remove-rotate = Noņemt ({ $count }) un nomainīt atslēgas

moderation-rotate = Nomainīt atslēgas

moderation-ban-rotate-count = Bloķēt ({ $count }) un nomainīt atslēgas

moderation-ban-rotate = Bloķēt un nomainīt atslēgas

moderation-banlist-full = { $room ->
    [zero] Bloķēto sarakstā ietilpst ne vairāk kā { $max }, un tajā ir vēl { $room } brīvu vietu. Labāk nomaini atslēgas: tur ierobežojuma nav.
    [one] Bloķēto sarakstā ietilpst ne vairāk kā { $max }, un tajā ir vēl { $room } brīva vieta. Labāk nomaini atslēgas: tur ierobežojuma nav.
   *[other] Bloķēto sarakstā ietilpst ne vairāk kā { $max }, un tajā ir vēl { $room } brīvas vietas. Labāk nomaini atslēgas: tur ierobežojuma nav.
}

moderation-revoke-title = Atsaukt visas ielūguma saites

moderation-revoke-text = { $count ->
    [1] Atsaukt publisko ielūguma saiti? Ar to vairs neviens nevarēs pievienoties. Esošos dalībniekus tas neietekmēs.
    [zero] Atsaukt visas { $count } publisko ielūguma saišu? Ar tām vairs neviens nevarēs pievienoties. Esošos dalībniekus tas neietekmēs.
    [one] Atsaukt visas publiskās ielūguma saites ({ $count })? Ar tām vairs neviens nevarēs pievienoties. Esošos dalībniekus tas neietekmēs.
   *[other] Atsaukt visas { $count } publiskās ielūguma saites? Ar tām vairs neviens nevarēs pievienoties. Esošos dalībniekus tas neietekmēs.
}

moderation-remove-title = Noņemt dalībniekus un nomainīt atslēgas

moderation-remove-text = { $count ->
    [zero] Noņemt no kopienas { $count } dalībnieku un izveidot jaunas atslēgas, kuras saņems tikai palikušie ({ $kept })? Noņemtie pazudīs no dalībnieku saraksta un zaudēs piekļuvi, bet netiks bloķēti.
    [one] Noņemt no kopienas { $count } dalībnieku un izveidot jaunas atslēgas, kuras saņems tikai palikušie ({ $kept })? Noņemtie pazudīs no dalībnieku saraksta un zaudēs piekļuvi, bet netiks bloķēti.
   *[other] Noņemt no kopienas { $count } dalībniekus un izveidot jaunas atslēgas, kuras saņems tikai palikušie ({ $kept })? Noņemtie pazudīs no dalībnieku saraksta un zaudēs piekļuvi, bet netiks bloķēti.
}

moderation-remove-slow = Katra noņemšana tiek publicēta atsevišķi, tāpēc tas aizņems kādu laiku (kopā: { $count }).

moderation-rotate-title = Nomainīt atslēgas

moderation-rotate-text = Visi pašreizējie kopienas dalībnieki saņems jaunas atslēgas. Tas noder, ja ir noplūdusi ielūguma saite, bet visi dalībnieki ir īsti.

moderation-links-live = { $count ->
    [zero] Joprojām darbojas { $count } ielūguma saišu. Ikviens, kam tās ir, varēs uzreiz atkal pievienoties. Vispirms atsauc tās.
    [one] Joprojām darbojas { $count } ielūguma saite. Ikviens, kam tā ir, varēs uzreiz atkal pievienoties. Vispirms to atsauc.
   *[other] Joprojām darbojas { $count } ielūguma saites. Ikviens, kam kāda no tām ir, varēs uzreiz atkal pievienoties. Vispirms tās atsauc.
}

moderation-ban-title = Bloķēt un nomainīt atslēgas

moderation-ban-text = { $count ->
    [zero] Bloķēt { $count } dalībnieku un nomainīt atslēgas pārējiem? Bloķētie zaudēs visas lomas un nevarēs atgriezties, līdz tiks atbloķēti.
    [one] Bloķēt { $count } dalībnieku un nomainīt atslēgas pārējiem? Bloķētie zaudēs visas lomas un nevarēs atgriezties, līdz tiks atbloķēti.
   *[other] Bloķēt { $count } dalībniekus un nomainīt atslēgas pārējiem? Bloķētie zaudēs visas lomas un nevarēs atgriezties, līdz tiks atbloķēti.
}

moderation-revoking = Atsauc ielūguma saites…

moderation-revoked = { $count ->
    [zero] Atsauktas { $count } ielūguma saišu
    [one] Atsaukta { $count } ielūguma saite
   *[other] Atsauktas { $count } ielūguma saites
}

moderation-revoked-some = Atsaukts: { $count }, neizdevās: { $failed }

moderation-revoke-failed = Neizdevās atsaukt

moderation-banning = Bloķē ({ $count })…

moderation-removing-progress = Noņem: { $done }/{ $total }

moderation-removing-percent = { $percent }% – neaizver šo logu, līdz viss ir pabeigts.

moderation-rotating = Maina atslēgas…

moderation-banned = Bloķēti: { $count }. Atslēgas nomainītas.

moderation-removed = Noņemti: { $count }. Atslēgas nomainītas.

moderation-removed-refused = Noņemti: { $count }. Atslēgas nomainītas. Neizdevās noņemt: { $refused }.

moderation-rotated = Atslēgas nomainītas.

moderation-ban-failed = Neizdevās bloķēt

moderation-ban-unrotated = Bloķēts, bet atslēgas NAV nomainītas

moderation-ban-unrotated-text = { $count ->
    [zero] { $count } kontu ir bloķēti un nevar publicēt. Tiem joprojām ir pašreizējā atslēga, un tie var LASĪT, līdz atslēgas tiks nomainītas. Lai to pabeigtu, izvēlies „Nomainīt atslēgas”.
    [one] { $count } konts ir bloķēts un nevar publicēt. Tam joprojām ir pašreizējā atslēga, un tas var LASĪT, līdz atslēgas tiks nomainītas. Lai to pabeigtu, izvēlies „Nomainīt atslēgas”.
   *[other] { $count } konti ir bloķēti un nevar publicēt. Tiem joprojām ir pašreizējā atslēga, un tie var LASĪT, līdz atslēgas tiks nomainītas. Lai to pabeigtu, izvēlies „Nomainīt atslēgas”.
}

moderation-remove-failed = Neizdevās pabeigt noņemšanu

moderation-no-data = Nav moderēšanas datu.
