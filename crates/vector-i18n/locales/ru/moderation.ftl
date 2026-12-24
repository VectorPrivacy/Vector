### ru: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = Модерация
moderation-unnamed = Сообщество
moderation-epoch = Версия ключей { $epoch }
moderation-close = Закрыть
moderation-tab-members = Участники
moderation-tab-policies = Правила
moderation-search = Найти участника…

## Lengths of time, written short

moderation-ago-unknown = неизвестно
moderation-ago-seconds = { $count } с
moderation-ago-minutes = { $count } мин
moderation-ago-hours = { $count } ч
moderation-ago-days = { $count } д
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } г

## The raid warning

moderation-raid = { $count ->
    [one] Рейд: отмечен { $count } аккаунт.
    [few] Рейд: отмечено { $count } аккаунта.
    [many] Рейд: отмечено { $count } аккаунтов.
   *[other] Рейд: отмечено { $count } аккаунта.
}
moderation-raid-cohort = Написали «{ $sample }»: { $count }.
moderation-raid-burst = Вступили почти одновременно, в пределах { $span }: { $count }.
moderation-raid-unticked = Галочки с них уже сняты: именно их и исключат.
moderation-publishing = Публикуем. Не закрывайте окно, пока всё не закончится.

## Counts across the top

moderation-stat-members = Участники
moderation-stat-trusted = Доверенные
moderation-stat-staff = Команда
moderation-stat-flagged = Отмечены

## The member list

moderation-filter-all = Все
moderation-filter-removing = Уйдут
moderation-filter-staying = Остаются
moderation-kept-note = По умолчанию остаются все. Снимите галочку с тех, кто должен потерять доступ при смене ключей.
moderation-no-match = Никого не нашлось.
moderation-protected = Защищён
moderation-badge-owner = Владелец
moderation-badge-you = Вы
moderation-badge-staff = Персонал
moderation-badge-regular = Свой
moderation-badge-check = Проверить
moderation-meta-here = здесь уже <b>{ $age }</b>
moderation-meta-age-unknown = здесь неизвестно сколько
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> сообщ.
    [few] <b>{ $count }</b> сообщ.
    [many] <b>{ $count }</b> сообщ.
   *[other] <b>{ $count }</b> сообщ.
}
moderation-meta-distinct = <b>{ $count }</b> разных
moderation-meta-via = по ссылке «{ $label }»

## The footer

moderation-staying = останутся: <b>{ $count }</b>
moderation-removing = уйдут: <b>{ $count }</b>
moderation-banlist = баны { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Отозвать { $count } приглашение
    [few] Отозвать { $count } приглашения
    [many] Отозвать { $count } приглашений
   *[other] Отозвать { $count } приглашения
}
moderation-no-invites = Ссылок-приглашений нет
moderation-remove-rotate = Исключить { $count } и сменить ключи
moderation-rotate = Сменить ключи
moderation-ban-rotate-count = Забанить { $count } и сменить ключи
moderation-ban-rotate = Забанить и сменить ключи
moderation-banlist-full = { $room ->
    [one] В списке банов помещается { $max }, свободно только { $room } место. Лучше смените ключи: там ограничений нет.
    [few] В списке банов помещается { $max }, свободно только { $room } места. Лучше смените ключи: там ограничений нет.
    [many] В списке банов помещается { $max }, свободно только { $room } мест. Лучше смените ключи: там ограничений нет.
   *[other] В списке банов помещается { $max }, свободно только { $room } места. Лучше смените ключи: там ограничений нет.
}

## Confirming an action

moderation-revoke-title = Отозвать все ссылки-приглашения
moderation-revoke-text = { $count ->
    [1] Отозвать публичную ссылку-приглашение? Вступить по ней больше никто не сможет. Тех, кто уже в сообществе, это не коснётся.
    [one] Отозвать все публичные ссылки-приглашения ({ $count })? Вступить по ним больше никто не сможет. Тех, кто уже в сообществе, это не коснётся.
    [few] Отозвать все публичные ссылки-приглашения ({ $count })? Вступить по ним больше никто не сможет. Тех, кто уже в сообществе, это не коснётся.
    [many] Отозвать все публичные ссылки-приглашения ({ $count })? Вступить по ним больше никто не сможет. Тех, кто уже в сообществе, это не коснётся.
   *[other] Отозвать все публичные ссылки-приглашения ({ $count })? Вступить по ним больше никто не сможет. Тех, кто уже в сообществе, это не коснётся.
}
moderation-remove-title = Исключить участников и сменить ключи
moderation-remove-text = { $count ->
    [1] Исключить { $count } участника и сменить ключи: новые получат только остальные ({ $kept }). Этот участник пропадёт из списка у всех и потеряет доступ, но в бан не попадёт.
    [one] Исключить { $count } участника и сменить ключи: новые получат только остальные ({ $kept }). Исключённые пропадут из списка у всех и потеряют доступ, но в бан не попадут.
    [few] Исключить { $count } участников и сменить ключи: новые получат только остальные ({ $kept }). Исключённые пропадут из списка у всех и потеряют доступ, но в бан не попадут.
    [many] Исключить { $count } участников и сменить ключи: новые получат только остальные ({ $kept }). Исключённые пропадут из списка у всех и потеряют доступ, но в бан не попадут.
   *[other] Исключить { $count } участника и сменить ключи: новые получат только остальные ({ $kept }). Исключённые пропадут из списка у всех и потеряют доступ, но в бан не попадут.
}
moderation-remove-slow = Каждый участник исключается отдельно, поэтому на { $count } уйдёт время.
moderation-rotate-title = Сменить ключи
moderation-rotate-text = Выдать новые ключи всем, кто сейчас в сообществе. Пригодится, если ссылка-приглашение попала к посторонним, но чужих среди участников нет.
moderation-links-live = { $count ->
    [1] Одна ссылка-приглашение ещё работает. Любой, у кого она есть, сможет сразу вернуться. Сначала отзовите её.
    [one] Ещё работает { $count } ссылка-приглашение. Любой, у кого она есть, сможет сразу вернуться. Сначала отзовите все.
    [few] Ещё работают { $count } ссылки-приглашения. Любой, у кого есть хоть одна, сможет сразу вернуться. Сначала отзовите их.
    [many] Ещё работают { $count } ссылок-приглашений. Любой, у кого есть хоть одна, сможет сразу вернуться. Сначала отзовите их.
   *[other] Ещё работают { $count } ссылки-приглашения. Любой, у кого есть хоть одна, сможет сразу вернуться. Сначала отзовите их.
}
moderation-ban-title = Бан и смена ключей
moderation-ban-text = { $count ->
    [1] Забанить { $count } участника и сменить ключи. Этот участник попадёт в список банов, потеряет все роли и не сможет вернуться, пока бан не снимут.
    [one] Забанить { $count } участника и сменить ключи. Они попадут в список банов, потеряют все роли и не смогут вернуться, пока бан не снимут.
    [few] Забанить { $count } участников и сменить ключи. Они попадут в список банов, потеряют все роли и не смогут вернуться, пока бан не снимут.
    [many] Забанить { $count } участников и сменить ключи. Они попадут в список банов, потеряют все роли и не смогут вернуться, пока бан не снимут.
   *[other] Забанить { $count } участника и сменить ключи. Они попадут в список банов, потеряют все роли и не смогут вернуться, пока бан не снимут.
}

## Progress and results

moderation-revoking = Отзываем ссылки-приглашения…
moderation-revoked = { $count ->
    [one] Отозвана { $count } ссылка-приглашение
    [few] Отозвано { $count } ссылки-приглашения
    [many] Отозвано { $count } ссылок-приглашений
   *[other] Отозвано { $count } ссылки-приглашения
}
moderation-revoked-some = Отозвано: { $count }, не удалось: { $failed }
moderation-revoke-failed = Не удалось отозвать
moderation-banning = Баним: { $count }…
moderation-removing-progress = Исключаем: { $done }/{ $total }
moderation-removing-percent = { $percent }%. Не закрывайте окно, пока всё не закончится.
moderation-rotating = Меняем ключи…
moderation-banned = Забанено: { $count }, ключи сменены.
moderation-removed = Исключено: { $count }, ключи сменены.
moderation-removed-refused = Исключено: { $count }, ключи сменены. Не получилось: { $refused }.
moderation-rotated = Ключи сменены.
moderation-ban-failed = Не удалось заблокировать
moderation-ban-unrotated = Участники забанены, но ключи НЕ сменились
moderation-ban-unrotated-text = { $count ->
    [one] { $count } аккаунт забанен и не может писать. Но у него остался нынешний ключ, поэтому он может ЧИТАТЬ, пока ключи не сменятся. Нажмите «Сменить ключи», чтобы закончить.
    [few] { $count } аккаунта забанены и не могут писать. Но у них остался нынешний ключ, поэтому они могут ЧИТАТЬ, пока ключи не сменятся. Нажмите «Сменить ключи», чтобы закончить.
    [many] { $count } аккаунтов забанены и не могут писать. Но у них остался нынешний ключ, поэтому они могут ЧИТАТЬ, пока ключи не сменятся. Нажмите «Сменить ключи», чтобы закончить.
   *[other] { $count } аккаунта забанены и не могут писать. Но у них остался нынешний ключ, поэтому они могут ЧИТАТЬ, пока ключи не сменятся. Нажмите «Сменить ключи», чтобы закончить.
}
moderation-remove-failed = Не удалось довести исключение до конца
moderation-no-data = Данных для модерации нет.
