### ru: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = Назовите эту ссылку
invite-label-text = Необязательно. Метка позволит видеть, по какой ссылке люди вступают (например, "Reddit", "Twitter"). Оставьте пустым, чтобы пропустить.
invite-label-create = Создать ссылку
invite-label-placeholder = Метка (необязательно)

## Progress

invite-creating = Создание ссылки...
invite-revoking = Отзыв…
invite-privatizing = Закрытие сообщества
invite-privatized = Сообщество теперь приватное
invite-privatize-failed = Не удалось сделать приватным

## Making a community public or private through its links

invite-public-title = Сделать сообщество публичным?
invite-public-text = Создание ссылки-приглашения делает это сообщество <b>публичным</b>: вступить может любой, у кого есть ссылка. Позже его можно снова сделать приватным, отозвав все ссылки.
invite-public-confirm = Сделать публичным
invite-private-title = Сделать сообщество приватным?
invite-private-text = Отзыв последней ссылки-приглашения снова делает это сообщество <b>приватным</b>. Это может занять несколько секунд.
invite-private-confirm = Сделать приватным

## Inviting people directly

invite-sending = { $count ->
    [one] Приглашение { $count } человека…
    [few] Приглашение { $count } человек…
    [many] Приглашение { $count } человек…
   *[other] Приглашение { $count } человека…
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
invite-private-tip = Только по приглашению — публичных ссылок нет
invite-view-others = { $count ->
    [one] Показать ещё { $count } приглашение
    [few] Показать ещё { $count } приглашения
    [many] Показать ещё { $count } приглашений
   *[other] Показать ещё { $count } приглашения
}
invite-member-links = { $count ->
    [one] У { $name } { $count } действующая ссылка-приглашение
    [few] У { $name } { $count } действующие ссылки-приглашения
    [many] У { $name } { $count } действующих ссылок-приглашений
   *[other] У { $name } { $count } действующей ссылки-приглашения
}
invite-none-yet = Действующих ссылок пока нет. Создайте одну, чтобы начать приглашать.
invite-none-own = У вас пока нет собственных ссылок. Создайте одну, чтобы начать приглашать.
invite-links-title = Ссылки-приглашения
invite-links-text = Вступить может любой, у кого есть ссылка. Отзовите все ссылки, чтобы снова стать приватным.
invite-link-unlabelled = Приглашение · { $tail }
invite-link-joins = { $count ->
    [one] { $count } участник вступил по этой ссылке
    [few] { $count } участника вступили по этой ссылке
    [many] { $count } участников вступили по этой ссылке
   *[other] { $count } участника вступили по этой ссылке
}
invite-copy-link = Скопировать ссылку
invite-revoke-link = Отозвать ссылку
invite-creating-short = Создание…
invite-create-link = Создать ссылку-приглашение
invite-title = Приглашение в «{ $name }»
invite-lead = Приведите людей в своё сообщество.
invite-direct-title = Прямые приглашения
invite-direct-text = Выберите контакты для приглашения или вставьте npub, чтобы добавить нового человека.
invite-send = Пригласить: { $count }
invite-done = Готово
