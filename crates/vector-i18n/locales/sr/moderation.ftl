### sr: machine-drafted, awaiting review by native speakers.

moderation-title = Модерација

moderation-unnamed = Заједница

moderation-epoch = Епоха { $epoch }

moderation-close = Затвори

moderation-tab-members = Чланови

moderation-tab-policies = Правила

moderation-search = Претражи чланове...

moderation-ago-unknown = непознато

moderation-ago-seconds = { $count } с

moderation-ago-minutes = { $count } мин

moderation-ago-hours = { $count } ч

moderation-ago-days = { $count } д

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } год.

moderation-raid = { $count ->
    [one] Рејд: означен је { $count } налог.
    [few] Рејд: означена су { $count } налога.
   *[other] Рејд: означено је { $count } налога.
}

moderation-raid-cohort = Број налога који су објавили „{ $sample }”: { $count }.

moderation-raid-burst = Придруживања у размаку од { $span }: { $count }.

moderation-raid-unticked = На почетку нису штиклирани, па се уклањају управо они.

moderation-publishing = Објављивање је у току. Не затварај ово док се не заврши.

moderation-stat-members = Чланови

moderation-stat-trusted = Поуздани

moderation-stat-staff = Особље

moderation-stat-flagged = Означени

moderation-filter-all = Сви

moderation-filter-removing = Уклањају се

moderation-filter-staying = Остају

moderation-kept-note = Ако ништа не мењаш, сви остају. Скини квачицу некоме да при следећој замени кључева изгуби приступ.

moderation-no-match = Нема таквих чланова.

moderation-protected = Заштићен члан

moderation-badge-owner = Власник

moderation-badge-you = Ти

moderation-badge-staff = Особље

moderation-badge-regular = Редован члан

moderation-badge-check = Провери

moderation-meta-here = овде <b>{ $age }</b>

moderation-meta-age-unknown = не зна се од када

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> порука
    [few] <b>{ $count }</b> поруке
   *[other] <b>{ $count }</b> порука
}

moderation-meta-distinct = различитих: <b>{ $count }</b>

moderation-meta-via = преко: { $label }

moderation-staying = остаје <b>{ $count }</b>

moderation-removing = уклања се <b>{ $count }</b>

moderation-banlist = листа банованих { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Опозови { $count } позивницу
    [few] Опозови { $count } позивнице
   *[other] Опозови { $count } позивница
}

moderation-no-invites = Нема линкова позивница

moderation-remove-rotate = Уклони ({ $count }) и замени кључеве

moderation-rotate = Замени кључеве

moderation-ban-rotate-count = Бануј ({ $count }) и замени кључеве

moderation-ban-rotate = Бануј и замени кључеве

moderation-banlist-full = { $room ->
    [one] На листу банованих стаје { $max }, а слободно је још само { $room } место. Боље замени кључеве: ту нема ограничења.
    [few] На листу банованих стаје { $max }, а слободна су још само { $room } места. Боље замени кључеве: ту нема ограничења.
   *[other] На листу банованих стаје { $max }, а слободно је још само { $room } места. Боље замени кључеве: ту нема ограничења.
}

moderation-revoke-title = Опозив свих линкова позивница

moderation-revoke-text = { $count ->
    [1] Опозвати јавни линк позивнице? Ко год га има, више неће моћи да се придружи. Садашње чланове то не дира.
    [one] Опозвати све јавне линкове позивница ({ $count })? Ко год их има, више неће моћи да се придружи. Садашње чланове то не дира.
    [few] Опозвати сва { $count } јавна линка позивница? Ко год их има, више неће моћи да се придружи. Садашње чланове то не дира.
   *[other] Опозвати свих { $count } јавних линкова позивница? Ко год их има, више неће моћи да се придружи. Садашње чланове то не дира.
}

moderation-remove-title = Уклањање чланова и замена кључева

moderation-remove-text = { $count ->
    [one] Уклонити { $count } члана из заједнице и започети нову епоху, у коју прелазе само преостали ({ $kept })? Уклоњени нестају са свих листа чланова и губе приступ, али без бана.
    [few] Уклонити { $count } члана из заједнице и започети нову епоху, у коју прелазе само преостали ({ $kept })? Уклоњени нестају са свих листа чланова и губе приступ, али без бана.
   *[other] Уклонити { $count } чланова из заједнице и започети нову епоху, у коју прелазе само преостали ({ $kept })? Уклоњени нестају са свих листа чланова и губе приступ, али без бана.
}

moderation-remove-slow = Свако уклањање се објављује посебно, па ће ово потрајати (укупно: { $count }).

moderation-rotate-title = Замена кључева

moderation-rotate-text = Започни нову епоху за све који су тренутно у заједници. Користи ово кад линк позивнице процури, а сви чланови су прави људи.

moderation-links-live = { $count ->
    [1] Линк позивнице је и даље активан. Ко год га има, може да се врати одмах после овога. Прво га опозови.
    [one] И даље је активан { $count } линк позивнице. Ко год га има, може да се врати одмах после овога. Прво опозови све линкове.
    [few] И даље су активна { $count } линка позивница. Ко год их има, може да се врати одмах после овога. Прво их опозови.
   *[other] И даље је активно { $count } линкова позивница. Ко год их има, може да се врати одмах после овога. Прво их опозови.
}

moderation-ban-title = Бановање и замена кључева

moderation-ban-text = { $count ->
    [one] Бановати { $count } члана и заменити кључеве? Бановани иду на листу банованих, губе све улоге и не могу да се врате док им се бан не скине.
    [few] Бановати { $count } члана и заменити кључеве? Бановани иду на листу банованих, губе све улоге и не могу да се врате док им се бан не скине.
   *[other] Бановати { $count } чланова и заменити кључеве? Бановани иду на листу банованих, губе све улоге и не могу да се врате док им се бан не скине.
}

moderation-revoking = Опозивање линкова позивница…

moderation-revoked = { $count ->
    [one] Опозван је { $count } линк позивнице
    [few] Опозвана су { $count } линка позивница
   *[other] Опозвано је { $count } линкова позивница
}

moderation-revoked-some = Опозвано: { $count }, није успело: { $failed }

moderation-revoke-failed = Опозивање није успело

moderation-banning = Бановање ({ $count })…

moderation-removing-progress = Уклањање { $done }/{ $total }

moderation-removing-percent = { $percent }%. Не затварај ово док се не заврши.

moderation-rotating = Замена кључева…

moderation-banned = Бановано: { $count }. Кључеви су замењени.

moderation-removed = Уклоњено: { $count }. Кључеви су замењени.

moderation-removed-refused = Уклоњено: { $count }. Кључеви су замењени. Одбијено: { $refused }.

moderation-rotated = Кључеви су замењени.

moderation-ban-failed = Бановање није успело

moderation-ban-unrotated = Бан важи, али кључеви НИСУ замењени

moderation-ban-unrotated-text = { $count ->
    [one] Банован је { $count } налог и не може да пише. Још има тренутни кључ и може да ЧИТА док се кључеви не замене. Да завршиш, изабери „Замени кључеве”.
    [few] Банована су { $count } налога и не могу да пишу. Још имају тренутни кључ и могу да ЧИТАЈУ док се кључеви не замене. Да завршиш, изабери „Замени кључеве”.
   *[other] Бановано је { $count } налога и не могу да пишу. Још имају тренутни кључ и могу да ЧИТАЈУ док се кључеви не замене. Да завршиш, изабери „Замени кључеве”.
}

moderation-remove-failed = Уклањање није довршено

moderation-no-data = Нема података о модерацији.
