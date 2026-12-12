### ru: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Модерация
moderation-unnamed = Сообщество
moderation-epoch = Эпоха { $epoch }
moderation-close = Закрыть
moderation-tab-members = Участники
moderation-tab-policies = Политики
moderation-search = Поиск участников...

## Lengths of time, written short

moderation-ago-unknown = неизвестно
moderation-ago-seconds = { $count } с
moderation-ago-minutes = { $count } мин
moderation-ago-hours = { $count } ч
moderation-ago-days = { $count } д
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } г

## The raid warning

moderation-raid = { $count ->
    [one] Рейд: отмечена { $count } учётная запись.
    [few] Рейд: отмечено { $count } учётные записи.
    [many] Рейд: отмечено { $count } учётных записей.
   *[other] Рейд: отмечено { $count } учётной записи.
}
moderation-raid-cohort = { $count } написали «{ $sample }».
moderation-raid-burst = { $count } вступили с интервалом не более { $span }.
moderation-raid-unticked = Галочки у них сняты, поэтому именно их исключат.
moderation-publishing = Публикация. Не закрывайте это окно до завершения.

## Counts across the top

moderation-stat-members = Участники
moderation-stat-trusted = Доверенные
moderation-stat-staff = Персонал
moderation-stat-flagged = Отмечены

## The member list

moderation-filter-all = Все
moderation-filter-removing = Исключаются
moderation-filter-staying = Остаются
moderation-kept-note = По умолчанию остаются все. Снимите галочку, чтобы отключить участника при следующей смене ключей.
moderation-no-match = Подходящих участников нет.
moderation-protected = Защищён
moderation-badge-owner = Владелец
moderation-badge-you = Вы
moderation-badge-staff = Персонал
moderation-badge-regular = Постоянный
moderation-badge-check = Проверить
moderation-meta-here = здесь <b>{ $age }</b>
moderation-meta-age-unknown = возраст неизвестен
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> сообщ.
    [few] <b>{ $count }</b> сообщ.
    [many] <b>{ $count }</b> сообщ.
   *[other] <b>{ $count }</b> сообщ.
}
moderation-meta-distinct = <b>{ $count }</b> разных
moderation-meta-via = через { $label }

## The footer

moderation-staying = остаются: <b>{ $count }</b>
moderation-removing = исключаются: <b>{ $count }</b>
moderation-banlist = список блокировок { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Отозвать { $count } приглашение
    [few] Отозвать { $count } приглашения
    [many] Отозвать { $count } приглашений
   *[other] Отозвать { $count } приглашения
}
moderation-no-invites = Нет ссылок-приглашений
moderation-remove-rotate = Исключить { $count } и сменить ключи
moderation-rotate = Сменить ключи
moderation-ban-rotate-count = Заблокировать { $count } и сменить ключи
moderation-ban-rotate = Заблокировать и сменить ключи
moderation-banlist-full = { $room ->
    [one] В списке блокировок максимум { $max }; свободно только { $room } место. Лучше смените ключи: у этого способа нет предела.
    [few] В списке блокировок максимум { $max }; свободно только { $room } места. Лучше смените ключи: у этого способа нет предела.
    [many] В списке блокировок максимум { $max }; свободно только { $room } мест. Лучше смените ключи: у этого способа нет предела.
   *[other] В списке блокировок максимум { $max }; свободно только { $room } места. Лучше смените ключи: у этого способа нет предела.
}

## Confirming an action

moderation-revoke-title = Отозвать все ссылки-приглашения
moderation-revoke-text = { $count ->
    [one] Закрыть публичную ссылку-приглашение? Те, у кого она есть, больше не смогут вступить. Нынешних участников это не затронет.
    [few] Закрыть все { $count } публичные ссылки-приглашения? Те, у кого они есть, больше не смогут вступить. Нынешних участников это не затронет.
    [many] Закрыть все { $count } публичных ссылок-приглашений? Те, у кого они есть, больше не смогут вступить. Нынешних участников это не затронет.
   *[other] Закрыть все { $count } публичной ссылки-приглашения? Те, у кого они есть, больше не смогут вступить. Нынешних участников это не затронет.
}
moderation-remove-title = Исключить участников и сменить ключи
moderation-remove-text = { $count ->
    [one] Исключить { $count } участника из сообщества, а затем создать новую эпоху, которой смогут следовать только { $kept } оставшихся. Он исчезнет из списка участников у всех и потеряет доступ, но не будет заблокирован.
    [few] Исключить { $count } участников из сообщества, а затем создать новую эпоху, которой смогут следовать только { $kept } оставшихся. Они исчезнут из списка участников у всех и потеряют доступ, но не будут заблокированы.
    [many] Исключить { $count } участников из сообщества, а затем создать новую эпоху, которой смогут следовать только { $kept } оставшихся. Они исчезнут из списка участников у всех и потеряют доступ, но не будут заблокированы.
   *[other] Исключить { $count } участника из сообщества, а затем создать новую эпоху, которой смогут следовать только { $kept } оставшихся. Они исчезнут из списка участников у всех и потеряют доступ, но не будут заблокированы.
}
moderation-remove-slow = Для каждого участника публикуется отдельное исключение, поэтому { $count } займёт много времени.
moderation-rotate-title = Сменить ключи
moderation-rotate-text = Создать новую эпоху для всех, кто сейчас в сообществе. Используйте, если ссылка-приглашение утекла, но все участники настоящие.
moderation-links-live = { $count ->
    [one] 1 ссылка-приглашение всё ещё действует. Тот, у кого она есть, сможет вступить снова сразу после этого. Сначала отзовите её.
    [few] { $count } ссылки-приглашения всё ещё действуют. Те, у кого они есть, смогут вступить снова сразу после этого. Сначала отзовите их.
    [many] { $count } ссылок-приглашений всё ещё действуют. Те, у кого они есть, смогут вступить снова сразу после этого. Сначала отзовите их.
   *[other] { $count } ссылки-приглашения всё ещё действуют. Те, у кого они есть, смогут вступить снова сразу после этого. Сначала отзовите их.
}
moderation-ban-title = Блокировка и смена ключей
moderation-ban-text = { $count ->
    [one] Заблокировать { $count } участника и сменить ключи без него. Он будет добавлен в список блокировок, лишён всех ролей и не сможет вступить снова, пока его не разблокируют.
    [few] Заблокировать { $count } участников и сменить ключи без них. Они будут добавлены в список блокировок, лишены всех ролей и не смогут вступить снова, пока их не разблокируют.
    [many] Заблокировать { $count } участников и сменить ключи без них. Они будут добавлены в список блокировок, лишены всех ролей и не смогут вступить снова, пока их не разблокируют.
   *[other] Заблокировать { $count } участника и сменить ключи без них. Они будут добавлены в список блокировок, лишены всех ролей и не смогут вступить снова, пока их не разблокируют.
}

## Progress and results

moderation-revoking = Отзыв ссылок-приглашений…
moderation-revoked = { $count ->
    [one] Отозвана { $count } ссылка-приглашение
    [few] Отозвано { $count } ссылки-приглашения
    [many] Отозвано { $count } ссылок-приглашений
   *[other] Отозвано { $count } ссылки-приглашения
}
moderation-revoked-some = Отозвано: { $count }, не удалось: { $failed }
moderation-revoke-failed = Не удалось отозвать
moderation-banning = Блокировка: { $count }…
moderation-removing-progress = Исключение { $done }/{ $total }
moderation-removing-percent = { $percent }% — не закрывайте это окно до завершения.
moderation-rotating = Смена ключей…
moderation-banned = Заблокировано: { $count }, ключи сменены.
moderation-removed = Исключено: { $count }, ключи сменены.
moderation-removed-refused = Исключено: { $count }, ключи сменены. Отказались: { $refused }.
moderation-rotated = Ключи сменены.
moderation-ban-failed = Не удалось заблокировать
moderation-ban-unrotated = Заблокировано, но ключи НЕ сменены
moderation-ban-unrotated-text = { $count ->
    [one] { $count } учётная запись заблокирована и не может писать. У неё всё ещё текущий ключ, и она может ЧИТАТЬ, пока не будет смены ключей. Завершите это кнопкой «Сменить ключи».
    [few] { $count } учётные записи заблокированы и не могут писать. У них всё ещё текущий ключ, и они могут ЧИТАТЬ, пока не будет смены ключей. Завершите это кнопкой «Сменить ключи».
    [many] { $count } учётных записей заблокированы и не могут писать. У них всё ещё текущий ключ, и они могут ЧИТАТЬ, пока не будет смены ключей. Завершите это кнопкой «Сменить ключи».
   *[other] { $count } учётной записи заблокированы и не могут писать. У них всё ещё текущий ключ, и они могут ЧИТАТЬ, пока не будет смены ключей. Завершите это кнопкой «Сменить ключи».
}
moderation-remove-failed = Не удалось завершить исключение
moderation-no-data = Данных модерации нет.
