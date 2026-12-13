moderation-title = Модерација
moderation-unnamed = Заједница
moderation-epoch = Епоха { $epoch }
moderation-close = Затвори
moderation-tab-members = Чланови
moderation-tab-policies = Политике
moderation-search = Претражи чланове...

moderation-ago-unknown = непознато
moderation-ago-seconds = { $count } с
moderation-ago-minutes = { $count } мин
moderation-ago-hours = { $count } ч
moderation-ago-days = { $count } д
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } г

moderation-raid = { $count ->
    [one] Рејд: означен { $count } налог.
    [few] Рејд: означена { $count } налога.
   *[other] Рејд: означено { $count } налога.
}
moderation-raid-cohort = { $count } је објавило „{ $sample }“.
moderation-raid-burst = { $count } се придружило у размаку од { $span }.
moderation-raid-unticked = Они почињу неозначени, па су они који се уклањају.
moderation-publishing = Објављујем. Остави ово отворено док се не заврши.

moderation-stat-members = Чланови
moderation-stat-trusted = Поверења
moderation-stat-staff = Особље
moderation-stat-flagged = Означени

moderation-filter-all = Сви
moderation-filter-removing = Уклањају се
moderation-filter-staying = Остају
moderation-kept-note = Сви се подразумевано задржавају. Поништи избор некоме да га одсечеш при следећој замени кључева.
moderation-no-match = Ниједан члан се не поклапа.
moderation-protected = Заштићен
moderation-badge-owner = Власник
moderation-badge-you = Ти
moderation-badge-staff = Особље
moderation-badge-regular = Стални
moderation-badge-check = Провери
moderation-meta-here = ту <b>{ $age }</b>
moderation-meta-age-unknown = старост непозната
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> пор.
    [few] <b>{ $count }</b> пор.
   *[other] <b>{ $count }</b> пор.
}
moderation-meta-distinct = <b>{ $count }</b> различитих
moderation-meta-via = преко { $label }

moderation-staying = <b>{ $count }</b> остаје
moderation-removing = <b>{ $count }</b> се уклања
moderation-banlist = списак забрана { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Опозови { $count } позивницу
    [few] Опозови { $count } позивнице
   *[other] Опозови { $count } позивница
}
moderation-no-invites = Нема позивница
moderation-remove-rotate = Уклони { $count } и замени кључеве
moderation-rotate = Замени кључеве
moderation-ban-rotate-count = Забрани { $count } и замени кључеве
moderation-ban-rotate = Забрани и замени кључеве
moderation-banlist-full = { $room ->
    [one] Списак забрана држи { $max }; слободно је само { $room } место. Уместо тога замени кључеве: то нема ограничење.
    [few] Списак забрана држи { $max }; слободна су само { $room } места. Уместо тога замени кључеве: то нема ограничење.
   *[other] Списак забрана држи { $max }; слободно је само { $room } места. Уместо тога замени кључеве: то нема ограничење.
}

moderation-revoke-title = Опозови све позивнице
moderation-revoke-text = { $count ->
    [one] Повући јавну позивницу? Ко је има више не може да се придружи. Постојећи чланови нису погођени.
    [few] Повући све { $count } јавне позивнице? Ко год има једну више не може да се придружи. Постојећи чланови нису погођени.
   *[other] Повући свих { $count } јавних позивница? Ко год има једну више не може да се придружи. Постојећи чланови нису погођени.
}
moderation-remove-title = Уклони чланове и замени кључеве
moderation-remove-text = { $count ->
    [one] Уклонити { $count } члана из заједнице, па направити нову епоху коју може да прати само преосталих { $kept }. Брише се са свачије листе чланова и губи приступ, без забране.
    [few] Уклонити { $count } члана из заједнице, па направити нову епоху коју може да прати само преосталих { $kept }. Бришу се са свачије листе чланова и губе приступ, без забране.
   *[other] Уклонити { $count } чланова из заједнице, па направити нову епоху коју може да прати само преосталих { $kept }. Бришу се са свачије листе чланова и губе приступ, без забране.
}
moderation-remove-slow = Ово објављује по једно уклањање за сваког члана, па ће { $count } потрајати.
moderation-rotate-title = Замена кључева
moderation-rotate-text = Прави нову епоху за све који су тренутно у заједници. Користи ово када је позивница процурела, а сви чланови су прави.
moderation-links-live = { $count ->
    [one] 1 позивница је још активна. Ко је има може да се придружи одмах после овога. Прво је опозови.
    [few] { $count } позивнице су још активне. Ко год има једну може да се придружи одмах после овога. Прво их опозови.
   *[other] { $count } позивница је још активно. Ко год има једну може да се придружи одмах после овога. Прво их опозови.
}
moderation-ban-title = Забрана и замена кључева
moderation-ban-text = { $count ->
    [one] Забранити приступ { $count } члану и заменити кључеве око њега. Додаје се на списак забрана, губи све улоге и не може поново да се придружи док се забрана не скине.
    [few] Забранити приступ { $count } члана и заменити кључеве око њих. Додају се на списак забрана, губе све улоге и не могу поново да се придруже док се забрана не скине.
   *[other] Забранити приступ { $count } чланова и заменити кључеве око њих. Додају се на списак забрана, губе све улоге и не могу поново да се придруже док се забрана не скине.
}

moderation-revoking = Опозивам позивнице…
moderation-revoked = { $count ->
    [one] Опозвана { $count } позивница
    [few] Опозване { $count } позивнице
   *[other] Опозвано { $count } позивница
}
moderation-revoked-some = Опозвано { $count }, неуспешно { $failed }
moderation-revoke-failed = Опозив није успео
moderation-banning = Забрањујем { $count }…
moderation-removing-progress = Уклањам { $done }/{ $total }
moderation-removing-percent = { $percent }% — остави ово отворено док се не заврши.
moderation-rotating = Мењам кључеве…
moderation-banned = Забрањено { $count } и кључеви замењени.
moderation-removed = Уклоњено { $count } и кључеви замењени.
moderation-removed-refused = Уклоњено { $count } и кључеви замењени. Одбило је { $refused }.
moderation-rotated = Кључеви су замењени.
moderation-ban-failed = Забрана није успела
moderation-ban-unrotated = Забрањено, али кључеви НИСУ замењени
moderation-ban-unrotated-text = { $count ->
    [one] { $count } налог је забрањен и не може да објављује. И даље има тренутни кључ и може да ЧИТА док се замена не заврши. Користи Замени кључеве да завршиш.
    [few] { $count } налога су забрањена и не могу да објављују. И даље имају тренутни кључ и могу да ЧИТАЈУ док се замена не заврши. Користи Замени кључеве да завршиш.
   *[other] { $count } налога је забрањено и не могу да објављују. И даље имају тренутни кључ и могу да ЧИТАЈУ док се замена не заврши. Користи Замени кључеве да завршиш.
}
moderation-remove-failed = Уклањање није могло да се заврши
moderation-no-data = Нема података модерације.
