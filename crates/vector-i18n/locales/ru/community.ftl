### ru: machine-drafted, awaiting review by native speakers.

community-hide-banner = Скрыть баннер
community-show-banner = Показать баннер

## The community's menu

community-invite = Пригласить людей
community-nickname = Сменить ник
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
community-delete-text = Сообщество «<b>{ $name }</b>» закроется навсегда для всех, включая вас. Писать в нём и вступить снова будет нельзя. Свои прошлые сообщения участники всё ещё смогут удалить. Отменить это нельзя.<br><br>Для подтверждения введите название сообщества:
community-leave-text = Покинуть «<b>{ $name }</b>»? Чтобы вернуться, понадобится новое приглашение.

## A member posting without a membership on record

community-departed-title = Ушедший участник
community-departed-text = Этот участник вышел или был исключён, но всё ещё пишет. Это подозрительно, присмотритесь к нему.
community-unannounced-title = Участник без вступления
community-unannounced-text = Этот участник пишет, хотя сообщения о его вступлении не было. Это подозрительно, присмотритесь к нему.

community-private-channel = приватный канал
community-name-placeholder = Название сообщества
community-description-placeholder = Расскажите, что всех здесь объединяет

## Setting a nickname in a community

community-nickname-title = Сменить ник
community-nickname-title-other = Сменить ник: { $name }
community-nickname-placeholder = Ник
community-nickname-text-mine = Его видят все в этом сообществе. Оставьте поле пустым, чтобы осталось ваше имя.
community-nickname-text-theirs = Его видят все в этом сообществе. Оставьте поле пустым, чтобы осталось обычное имя участника.
community-nickname-failed = Не удалось изменить ник

## Joining

community-invalid-invite = Приглашение не работает
community-invalid-invite-text = Не удалось открыть эту ссылку-приглашение.
community-invalid-invite-why = Не удалось открыть эту ссылку-приглашение.

    { $error }
community-invite-loading = Загрузка приглашения в сообщество…
community-join-title = Вступить в «{ $name }»?
community-join-text = Вас приглашают в сообщество «{ $name }».
community-joining = Вступление в «{ $name }»…
community-join-failed = Не удалось вступить
community-join-refused = Не удалось вступить
community-removed-by-admin = Администратор исключил вас из этого сообщества
community-move-failed = Не удалось перенести

## Opening a go link

go-broken = Ссылка не работает
go-not-member = Вы не состоите в этом сообществе
go-channel-unavailable = У вас нет доступа к этому каналу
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

community-no-access-title = Пока нет доступа
community-no-access-text = Вы ещё не видите здесь ни одного канала. Они появятся, когда вам выдадут роль, которая их открывает.
community-keys-wait-title = Открываем ваши каналы
community-keys-wait-text = Вас впустили. Каналы появятся, когда их ключи дойдут до этого устройства.
community-no-channels-title = Каналов пока нет
community-no-channels-wait = В этом сообществе нет каналов. Они появятся здесь, когда кто-нибудь их добавит.
community-no-channels-create = Создайте первый канал, чтобы людям было где общаться.

## The member list

community-section-admin = Администраторы
community-section-members = Участники
community-owner = Владелец
community-bot = Бот
community-departed = Пишет после выхода
community-unannounced = Нет сообщения о вступлении
community-members-loading = Загрузка участников…
community-members-quiet = Пока никто ничего не написал. Участники появятся здесь после первого сообщения.
community-members-no-matches = Ничего не найдено.

## An invite to a community

community-invite-card = Приглашение в сообщество
community-invite-accept = Принять приглашение
community-invite-decline = Отклонить приглашение
community-invite-from = Отправитель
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
community-no-relays = Нет доступных релеев, чтобы разместить сообщество
community-no-media-servers = Вы не добавили ни одного сервера Blossom.
community-first-channel = Первый канал сообщества нельзя удалить
community-empty-attachment = Пустое вложение
community-signer-unavailable = Нет связи с приложением для подписи: { $error }
community-upload-failed = Не удалось загрузить: { $error }
