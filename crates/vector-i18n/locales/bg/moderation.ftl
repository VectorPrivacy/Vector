moderation-title = Модерация
moderation-unnamed = Общност
moderation-epoch = Епоха { $epoch }
moderation-close = Затвори
moderation-tab-members = Членове
moderation-tab-policies = Политики
moderation-search = Търси членове...

moderation-ago-unknown = неизвестно
moderation-ago-seconds = { $count } сек.
moderation-ago-minutes = { $count }м
moderation-ago-hours = { $count }ч
moderation-ago-days = { $count }д
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }г

moderation-raid = { $count ->
    [one] Рейд: { $count } маркиран акаунт.
   *[other] Рейд: { $count } маркирани акаунта.
}
moderation-raid-cohort = { $count } публикуваха „{ $sample }“.
moderation-raid-burst = { $count } се присъединиха в рамките на { $span } един от друг.
moderation-raid-unticked = Започват без отметка, така че са тези, които ще бъдат премахнати.
moderation-publishing = Публикуване. Остави това отворено, докато приключи.

moderation-stat-members = Членове
moderation-stat-trusted = Доверени
moderation-stat-staff = Екип
moderation-stat-flagged = Маркирани

moderation-filter-all = Всички
moderation-filter-removing = Премахват се
moderation-filter-staying = Остават
moderation-kept-note = По подразбиране всички остават. Махни отметката на някого, за да го отрежеш при следващата ротация.
moderation-no-match = Няма съвпадащи членове.
moderation-protected = Защитен
moderation-badge-owner = Собственик
moderation-badge-you = Ти
moderation-badge-staff = Екип
moderation-badge-regular = Редовен
moderation-badge-check = Провери
moderation-meta-here = тук от <b>{ $age }</b>
moderation-meta-age-unknown = непозната възраст
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> съобщ.
   *[other] <b>{ $count }</b> съобщ.
}
moderation-meta-distinct = <b>{ $count }</b> различни
moderation-meta-via = през { $label }

moderation-staying = <b>{ $count }</b> остават
moderation-removing = <b>{ $count }</b> се премахват
moderation-banlist = списък с банове { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Отмени { $count } покана
   *[other] Отмени { $count } покани
}
moderation-no-invites = Няма връзки за покана
moderation-remove-rotate = Премахни { $count } и ротирай
moderation-rotate = Ротирай ключовете
moderation-ban-rotate-count = Бан на { $count } и ротация
moderation-ban-rotate = Бан и ротация
moderation-banlist-full = { $room ->
    [one] Списъкът с банове побира { $max }; свободно е само { $room } място. Ротирай вместо това: няма таван.
   *[other] Списъкът с банове побира { $max }; свободни са само { $room } места. Ротирай вместо това: няма таван.
}

moderation-revoke-title = Отмяна на всички връзки за покана
moderation-revoke-text = { $count ->
    [one] Да изтегля ли публичната връзка за покана? Който я държи, вече не може да се присъедини. Съществуващите членове не са засегнати.
   *[other] Да изтегля ли всичките { $count } публични връзки за покана? Който държи някоя, вече не може да се присъедини. Съществуващите членове не са засегнати.
}
moderation-remove-title = Премахване на членове и ротация
moderation-remove-text = { $count ->
    [one] Премахни { $count } член от общността, после създай нова епоха, която могат да следват само останалите { $kept }. Той се маха от списъка с членове на всички и губи достъп, без да получава бан.
   *[other] Премахни { $count } члена от общността, после създай нова епоха, която могат да следват само останалите { $kept }. Те се махат от списъка с членове на всички и губят достъп, без да получават бан.
}
moderation-remove-slow = Това публикува по едно премахване за всеки член, така че { $count } ще отнемат време.
moderation-rotate-title = Ротация на ключовете
moderation-rotate-text = Създай нова епоха за всички, които в момента са в общността. Използвай това, когато връзка за покана е изтекла, но членовете са истински.
moderation-links-live = { $count ->
    [one] 1 връзка за покана все още е активна. Който я държи, може да се върне веднага след това. Първо я отмени.
   *[other] { $count } връзки за покана все още са активни. Който държи някоя, може да се върне веднага след това. Първо ги отмени.
}
moderation-ban-title = Бан и ротация
moderation-ban-text = { $count ->
    [one] Дай бан на { $count } член и ротирай ключовете около него. Добавя се в списъка с банове, лишава се от всякакви роли и не може да се върне, докато не му се свали банът.
   *[other] Дай бан на { $count } члена и ротирай ключовете около тях. Добавят се в списъка с банове, лишават се от всякакви роли и не могат да се върнат, докато не им се свали банът.
}

moderation-revoking = Отмяна на връзките за покана…
moderation-revoked = { $count ->
    [one] Отменена е { $count } връзка за покана
   *[other] Отменени са { $count } връзки за покана
}
moderation-revoked-some = Отменени: { $count }, неуспешни: { $failed }
moderation-revoke-failed = Не можа да се отмени
moderation-banning = Бан на { $count }…
moderation-removing-progress = Премахване { $done }/{ $total }
moderation-removing-percent = { $percent }% — остави това отворено, докато приключи.
moderation-rotating = Ротация на ключовете…
moderation-banned = Бан на { $count } и ротация.
moderation-removed = Премахнати { $count } и ротация.
moderation-removed-refused = Премахнати { $count } и ротация. { $refused } отказаха.
moderation-rotated = Ключовете са ротирани.
moderation-ban-failed = Банът не успя
moderation-ban-unrotated = Банът е даден, но ключовете НЕ бяха ротирани
moderation-ban-unrotated-text = { $count ->
    [one] { $count } акаунт има бан и не може да пише. Все още държи текущия ключ и може да ЧЕТЕ, докато не се извърши ротация. Използвай „Ротирай ключовете“, за да довършиш.
   *[other] { $count } акаунта имат бан и не могат да пишат. Все още държат текущия ключ и могат да ЧЕТАТ, докато не се извърши ротация. Използвай „Ротирай ключовете“, за да довършиш.
}
moderation-remove-failed = Премахването не можа да се завърши
moderation-no-data = Няма данни за модерация.
