### mk: machine-drafted, awaiting review by native speakers.

moderation-title = Модерирање

moderation-unnamed = Заедница

moderation-epoch = Период { $epoch }

moderation-close = Затвори

moderation-tab-members = Членови

moderation-tab-policies = Политики

moderation-search = Пребарај членови...

moderation-ago-unknown = непознато

moderation-ago-seconds = { $count }с

moderation-ago-minutes = { $count }м

moderation-ago-hours = { $count }ч

moderation-ago-days = { $count }д

moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }г

moderation-raid = { $count ->
    [one] Рејд: означена е { $count } сметка.
   *[other] Рејд: означени се { $count } сметки.
}

moderation-raid-cohort = { $count } објавија „{ $sample }“.

moderation-raid-burst = { $count } се приклучија во рок од { $span }.

moderation-raid-unticked = На почеток не се штиклирани, па токму тие ќе се отстранат.

moderation-publishing = Се објавува. Остави го ова отворено додека не заврши.

moderation-stat-members = Членови

moderation-stat-trusted = Доверливи

moderation-stat-staff = Тим

moderation-stat-flagged = Означени

moderation-filter-all = Сите

moderation-filter-removing = За отстранување

moderation-filter-staying = Остануваат

moderation-kept-note = Стандардно остануваат сите. Тргни го штиклирањето од некого за да остане без пристап при следната смена на клучевите.

moderation-no-match = Нема такви членови.

moderation-protected = Под заштита

moderation-badge-owner = Сопственик

moderation-badge-you = Ти

moderation-badge-staff = Тим

moderation-badge-regular = Редовен член

moderation-badge-check = Провери

moderation-meta-here = тука <b>{ $age }</b>

moderation-meta-age-unknown = непознато колку долго

moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> порака
   *[other] <b>{ $count }</b> пораки
}

moderation-meta-distinct = <b>{ $count }</b> различни

moderation-meta-via = преку { $label }

moderation-staying = остануваат <b>{ $count }</b>

moderation-removing = се отстрануваат <b>{ $count }</b>

moderation-banlist = банови { $count }/{ $max }

moderation-revoke = { $count ->
    [one] Поништи { $count } покана
   *[other] Поништи { $count } покани
}

moderation-no-invites = Нема линкови за покана

moderation-remove-rotate = Отстрани { $count } и смени клучеви

moderation-rotate = Смени ги клучевите

moderation-ban-rotate-count = Банирај { $count } и смени клучеви

moderation-ban-rotate = Банирај и смени клучеви

moderation-banlist-full = { $room ->
    [one] Во листата на банирани има место за { $max }, а слободно е само { $room }. Наместо тоа, смени ги клучевите: за тоа нема граница.
   *[other] Во листата на банирани има место за { $max }, а слободни се само { $room }. Наместо тоа, смени ги клучевите: за тоа нема граница.
}

moderation-revoke-title = Поништи ги сите линкови за покана

moderation-revoke-text = { $count ->
    [1] Да се поништи јавниот линк за покана? Со него веќе никој нема да може да се приклучи. Сегашните членови остануваат.
    [one] Да се поништат сите јавни линкови за покана ({ $count })? Со нив веќе никој нема да може да се приклучи. Сегашните членови остануваат.
   *[other] Да се поништат сите јавни линкови за покана ({ $count })? Со нив веќе никој нема да може да се приклучи. Сегашните членови остануваат.
}

moderation-remove-title = Отстрани членови и смени клучеви

moderation-remove-text = { $count ->
    [one] Да се отстрани { $count } член од заедницата и да се создадат нови клучеви само за оние што остануваат ({ $kept })? Отстранетите исчезнуваат од листите на членови и губат пристап, но не се банирани.
   *[other] Да се отстранат { $count } членови од заедницата и да се создадат нови клучеви само за оние што остануваат ({ $kept })? Отстранетите исчезнуваат од листите на членови и губат пристап, но не се банирани.
}

moderation-remove-slow = За секој член се објавува посебно отстранување, па за { $count } ќе потрае.

moderation-rotate-title = Смени ги клучевите

moderation-rotate-text = Создај нови клучеви за сите што во моментов се во заедницата. Користи го ова кога линк за покана стигнал во погрешни раце, а сите членови се вистински.

moderation-links-live = { $count ->
    [1] Сè уште има еден активен линк за покана. Секој што го има може веднаш потоа пак да влезе. Прво поништи го.
    [one] Сè уште има { $count } активен линк за покана. Секој што има таков линк може веднаш потоа пак да влезе. Прво поништи ги.
   *[other] Сè уште има { $count } активни линкови за покана. Секој што има таков линк може веднаш потоа пак да влезе. Прво поништи ги.
}

moderation-ban-title = Банирај и смени клучеви

moderation-ban-text = { $count ->
    [one] Да се банира { $count } член и да се сменат клучевите? Банираните влегуваат во листата на банирани, ги губат сите улоги и не може да се вратат додека не им се тргне банот.
   *[other] Да се банираат { $count } членови и да се сменат клучевите? Банираните влегуваат во листата на банирани, ги губат сите улоги и не може да се вратат додека не им се тргне банот.
}

moderation-revoking = Се поништуваат линковите за покана…

moderation-revoked = { $count ->
    [one] Поништен е { $count } линк за покана
   *[other] Поништени се { $count } линкови за покана
}

moderation-revoked-some = Поништени: { $count }, неуспешни: { $failed }

moderation-revoke-failed = Поништувањето не успеа

moderation-banning = Се банираат { $count }…

moderation-removing-progress = Се отстранува { $done }/{ $total }

moderation-removing-percent = { $percent }% — остави го ова отворено додека не заврши.

moderation-rotating = Се менуваат клучевите…

moderation-banned = Банирани: { $count }. Клучевите се сменети.

moderation-removed = Отстранети: { $count }. Клучевите се сменети.

moderation-removed-refused = Отстранети: { $count }. Клучевите се сменети. Одбиени: { $refused }.

moderation-rotated = Клучевите се сменети.

moderation-ban-failed = Банирањето не успеа

moderation-ban-unrotated = Банот е ставен, но клучевите НЕ се сменети

moderation-ban-unrotated-text = { $count ->
    [one] { $count } сметка е банирана и не може да објавува. Сè уште го има сегашниот клуч и може да ЧИТА додека не се сменат клучевите. Заврши со „Смени ги клучевите“.
   *[other] { $count } сметки се банирани и не може да објавуваат. Сè уште го имаат сегашниот клуч и може да ЧИТААТ додека не се сменат клучевите. Заврши со „Смени ги клучевите“.
}

moderation-remove-failed = Отстранувањето не заврши

moderation-no-data = Нема податоци за модерирање.
