### ru: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Назовите эту ссылку
invite-label-text = Необязательно. По названию видно, по какой ссылке приходят люди (например, «Reddit» или «Телеграм»). Можно оставить пустым.
invite-label-create = Создать ссылку
invite-label-placeholder = Название (необязательно)

## Progress

invite-creating = Создаём ссылку…
invite-revoking = Отзываем…
invite-privatizing = Делаем сообщество приватным
invite-privatized = Сообщество теперь приватное
invite-privatize-failed = Не удалось сделать сообщество приватным

## Making a community public or private through its links

invite-public-title = Сделать сообщество публичным?
invite-public-text = Со ссылкой-приглашением сообщество станет <b>публичным</b>: вступить сможет любой, у кого она есть. Чтобы снова сделать его приватным, отзовите все ссылки.
invite-public-confirm = Сделать публичным
invite-private-title = Сделать сообщество приватным?
invite-private-text = Если отозвать последнюю ссылку-приглашение, сообщество снова станет <b>приватным</b>. Это займёт несколько секунд.
invite-private-confirm = Сделать приватным

## Inviting people directly

invite-sending = { $count ->
    [one] Приглашаем { $count } человека…
    [few] Приглашаем { $count } человек…
    [many] Приглашаем { $count } человек…
   *[other] Приглашаем { $count } человека…
}
invite-sent = { $count ->
    [one] Приглашён { $count } человек!
    [few] Приглашено { $count } человека!
    [many] Приглашено { $count } человек!
   *[other] Приглашено { $count } человека!
}
invite-partial = Приглашено: { $ok }, не удалось: { $failed }.

## A community link's visibility tag

invite-public = Публичное
invite-private = Приватное

## The invite screen

invite-public-tip = Вступить может любой, у кого есть ссылка
invite-private-tip = Только по приглашению, публичных ссылок нет
invite-view-others = { $count ->
    [one] Ещё { $count } приглашение
    [few] Ещё { $count } приглашения
    [many] Ещё { $count } приглашений
   *[other] Ещё { $count } приглашения
}
invite-member-links = { $count ->
    [one] У { $name } { $count } действующая ссылка-приглашение
    [few] У { $name } { $count } действующие ссылки-приглашения
    [many] У { $name } { $count } действующих ссылок-приглашений
   *[other] У { $name } { $count } действующей ссылки-приглашения
}
invite-none-yet = Ссылок пока нет. Создайте первую и зовите людей.
invite-none-own = Своих ссылок у вас пока нет. Создайте первую и зовите людей.
invite-links-title = Ссылки-приглашения
invite-links-text = Вступить может любой, у кого есть ссылка. Чтобы сообщество снова стало приватным, отзовите все ссылки.
invite-link-unlabelled = Приглашение · { $tail }
invite-link-joins = { $count ->
    [one] По этой ссылке пришёл { $count } участник
    [few] По этой ссылке пришли { $count } участника
    [many] По этой ссылке пришли { $count } участников
   *[other] По этой ссылке пришли { $count } участника
}
invite-copy-link = Скопировать ссылку
invite-revoke-link = Отозвать ссылку
invite-creating-short = Создание…
invite-create-link = Создать ссылку-приглашение
invite-title = Приглашение в «{ $name }»
invite-lead = Соберите в сообществе своих людей.
invite-direct-title = Пригласить лично
invite-direct-text = Выберите, кого пригласить, или вставьте npub, чтобы добавить кого-то нового.
invite-send = Пригласить: { $count }
invite-done = Готово
