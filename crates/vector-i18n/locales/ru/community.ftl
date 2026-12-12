### ru: machine-drafted, awaiting review by native speakers.

community-hide-banner = Скрыть баннер
community-show-banner = Показать баннер

## The community's menu

community-invite = Пригласить людей
community-nickname = Сменить псевдоним
community-settings = Настройки сообщества
community-moderation = Модерация
community-flagged = Отмечено: { $count }
community-delete = Удалить сообщество
community-leave = Покинуть сообщество

## A channel's or category's menu

channel-menu-delete = Удалить канал
channel-menu-edit-category = Изменить категорию
channel-menu-delete-category = Удалить категорию

## Leaving or deleting a community

community-delete-title = Удалить это сообщество?
community-delete-text = Это навсегда закроет «<b>{ $name }</b>» для всех, включая вас. Новые сообщения отправлять будет нельзя, и никто не сможет вступить снова. Люди по-прежнему смогут удалять свои прошлые сообщения. Это нельзя отменить.<br><br>Введите название сообщества для подтверждения:
community-leave-text = Покинуть «<b>{ $name }</b>»? Чтобы вернуться, понадобится новое приглашение.

## A member posting without a membership on record

community-departed-title = Вышедший участник
community-departed-text = Этот участник вышел или был исключён, но всё ещё пишет. Это может быть подозрительно, понаблюдайте за ним.
community-unannounced-title = Незаявленный участник
community-unannounced-text = Этот участник пишет, ни разу не опубликовав событие о вступлении. Это может быть подозрительно, понаблюдайте за ним.

community-private-channel = приватный канал
community-name-placeholder = Название сообщества
community-description-placeholder = Расскажите, что всех здесь объединяет

## Setting a nickname in a community

community-nickname-title = Сменить псевдоним
community-nickname-title-other = Сменить псевдоним: { $name }
community-nickname-placeholder = Псевдоним
community-nickname-text-mine = Его видят все в этом сообществе. Оставьте пустым, чтобы использовать своё имя.
community-nickname-text-theirs = Его видят все в этом сообществе. Оставьте пустым, чтобы использовать его собственное имя.
community-nickname-failed = Не удалось задать псевдоним

## Joining

community-invalid-invite = Недействительное приглашение
community-invalid-invite-text = Не удалось загрузить эту ссылку-приглашение.
community-invalid-invite-why = Не удалось загрузить эту ссылку-приглашение.

    { $error }
community-invite-loading = Загрузка приглашения в сообщество…
community-join-title = Вступить в «{ $name }»?
community-join-text = Вас пригласили вступить в «{ $name }».
community-joining = Вступление в «{ $name }»…
community-join-failed = Не удалось вступить
community-join-refused = Не удалось вступить
community-removed-by-admin = Администратор исключил вас из этого сообщества
community-move-failed = Не удалось перенести

## Opening a go link

go-broken = Эта ссылка не работает
go-not-member = Вы не состоите в этом сообществе
go-channel-unavailable = Этот канал вам недоступен
go-message-deleted = Это сообщение удалено
go-message-not-yet = Этого сообщения пока нет на этом устройстве
go-message-missing = Этого сообщения нет на этом устройстве

## A channel row's buttons, and the header's

community-channel-invite = Пригласить людей
community-channel-edit = Изменить канал
community-channel-chat = Открыть чат
community-add-channel-to = Добавить канал в «{ $category }»
community-chat-options = Параметры чата
community-details-hide = Скрыть сведения
community-details-show = Показать сведения
community-member-count = { $count ->
    [one] { $count } участник
    [few] { $count } участника
    [many] { $count } участников
   *[other] { $count } участника
}

## Unread hints

community-unread-messages = Непрочитанные сообщения
community-unread-mentions = Непрочитанные упоминания

## The member list

community-section-admin = Администраторы
community-section-members = Участники
community-owner = Владелец
community-bot = Бот
community-departed = Пишет после выхода
community-unannounced = Не объявлял о вступлении
community-members-loading = Загрузка участников…
community-members-quiet = Пока никто не писал. Участники появятся здесь, как только напишут.
community-members-no-matches = Ничего не найдено.

## An invite to a community

community-invite-card = Приглашение в сообщество
community-invite-accept = Принять приглашение
community-invite-decline = Отклонить приглашение
community-invite-from = От
community-invite-owner = Владелец
community-invite-sent = Отправлено
community-invite-received = Получено
community-invite-expires = Истекает
community-invite-accept-short = Принять
community-invite-decline-short = Отклонить

## Why a community step failed

community-not-found = Сообщество не найдено
community-unknown-channel = Неизвестный канал сообщества
community-channel-not-found = Канал не найден в сообществе
community-channel-needs-name = Каналу нужно название
community-no-relays = Нет релеев для размещения сообщества
community-no-media-servers = Серверы Blossom не настроены.
community-first-channel = Первый канал сообщества нельзя удалить
community-empty-attachment = Пустое вложение
community-signer-unavailable = Подписывающее приложение недоступно: { $error }
community-upload-failed = Не удалось загрузить: { $error }
