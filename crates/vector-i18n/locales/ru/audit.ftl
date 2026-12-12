### ru: machine-drafted, awaiting review by native speakers.

audit-family-all = Все действия
audit-family-community = Сообщество
audit-family-roles = Роли
audit-family-members = Участники
audit-family-channels = Каналы
audit-family-messages = Сообщения
audit-family-voice = Голос

audit-someone = Кто-то
audit-deleted-role = удалённая роль
audit-private-channel = приватный канал
audit-unknown-category = категория
audit-permission-unknown = Разрешение { $bit }

audit-community-create = { $actor } создал(а) сообщество
audit-community-update = { $actor } изменил(а) сообщество
audit-roles-activate = { $actor } перевёл(а) сообщество на новые роли
audit-everyone-update = { $actor } изменил(а) права { $role }
audit-role-create = { $actor } создал(а) роль { $role }
audit-role-update = { $actor } изменил(а) роль { $role }
audit-role-delete = { $actor } удалил(а) роль { $role }
audit-member-role-give = { $actor } выдал(а) { $member } роль { $role }
audit-member-role-take = { $actor } забрал(а) роль { $role } у { $member }
audit-member-roles-update = { $actor } изменил(а) роли { $member }
audit-member-ban = { $actor } заблокировал(а) { $member }
audit-member-unban = { $actor } разблокировал(а) { $member }
audit-banlist-update = { $actor } обновил(а) список блокировок
audit-member-kick = { $actor } исключил(а) { $member }
audit-member-timeout = { $actor } назначил(а) тайм-аут для { $member }
audit-member-timeout-until = { $actor } назначил(а) тайм-аут для { $member } до { $until }
audit-member-timeout-remove = { $actor } снял(а) тайм-аут с { $member }
audit-nick-set-own = { $actor } установил(а) себе псевдоним { $nick }
audit-nick-set = { $actor } установил(а) псевдоним { $nick } для { $member }
audit-nick-remove-own = { $actor } убрал(а) свой псевдоним
audit-nick-remove = { $actor } убрал(а) псевдоним у { $member }
audit-channel-create = { $actor } создал(а) канал { $channel }
audit-channel-create-private = { $actor } создал(а) приватный канал { $channel }
audit-channel-create-voice = { $actor } создал(а) голосовой канал { $channel }
audit-channel-create-private-voice = { $actor } создал(а) приватный голосовой канал { $channel }
audit-channel-update = { $actor } изменил(а) { $channel }
audit-channel-delete = { $actor } удалил(а) канал { $channel }
audit-category-create = { $actor } создал(а) категорию { $category }
audit-category-update = { $actor } изменил(а) категорию { $category }
audit-category-delete = { $actor } удалил(а) категорию { $category }
audit-overwrite-create = { $actor } задал(а) права для { $target } в { $channel }
audit-overwrite-update = { $actor } изменил(а) права для { $target } в { $channel }
audit-overwrite-delete = { $actor } сбросил(а) права для { $target } в { $channel }
audit-channel-sync = { $actor } синхронизировал(а) { $channel } с { $category }
audit-channel-unsync = { $actor } отключил(а) синхронизацию { $channel } с категорией
audit-message-pin = { $actor } закрепил(а) сообщение от { $author } в { $channel }
audit-message-unpin = { $actor } открепил(а) сообщение от { $author } в { $channel }
audit-pins-update = { $actor } изменил(а) закреплённые в { $channel }
audit-message-delete = { $actor } удалил(а) сообщение от { $author } в { $channel }
audit-invite-create = { $count ->
    [one] { $actor } создал(а) ссылку-приглашение
    [few] { $actor } создал(а) { $count } ссылки-приглашения
    [many] { $actor } создал(а) { $count } ссылок-приглашений
   *[other] { $actor } создал(а) { $count } ссылки-приглашения
}
audit-invite-delete = { $count ->
    [one] { $actor } отозвал(а) ссылку-приглашение
    [few] { $actor } отозвал(а) { $count } ссылки-приглашения
    [many] { $actor } отозвал(а) { $count } ссылок-приглашений
   *[other] { $actor } отозвал(а) { $count } ссылки-приглашения
}
audit-keys-lockdown = { $actor } закрыл(а) сообщество и сменил(а) его ключи
audit-keys-rotate = { $actor } сменил(а) ключи сообщества
audit-voice-mute = { $actor } отключил(а) микрофон у { $member } в { $channel }
audit-voice-unmute = { $actor } включил(а) микрофон у { $member } в { $channel }
audit-voice-deafen = { $actor } отключил(а) прослушивание у { $member } в { $channel }
audit-voice-undeafen = { $actor } включил(а) прослушивание у { $member } в { $channel }
audit-voice-move = { $actor } переместил(а) { $member } в { $channel }
audit-voice-disconnect = { $actor } отключил(а) { $member } от { $channel }
audit-unknown = { $actor } внёс(-ла) изменение

audit-view-chat = Текст
audit-view-voice = Голос
audit-view-forum = Форум
audit-colour-none = нет
audit-detail-rename = Название: { $old } → { $new }
audit-detail-name = Название: { $new }
audit-detail-description = Изменено описание
audit-detail-description-removed = Описание удалено
audit-detail-topic = Тема: { $topic }
audit-detail-topic-removed = Тема удалена
audit-detail-icon-added = Добавлен значок
audit-detail-icon-removed = Значок удалён
audit-detail-icon-changed = Значок изменён
audit-detail-banner-added = Добавлен баннер
audit-detail-banner-removed = Баннер удалён
audit-detail-banner-changed = Баннер изменён
audit-detail-landing = Новые участники попадают в { $channel }
audit-detail-landing-default = Новые участники попадают в канал по умолчанию
audit-detail-system-off = Сообщения о входе и выходе выключены
audit-detail-system = Сообщения о входе и выходе идут в { $channel }
audit-detail-system-default = Сообщения о входе и выходе идут в канал по умолчанию
audit-detail-relay-added = Добавлен релей { $relay }
audit-detail-relay-removed = Релей { $relay } удалён
audit-detail-voice-relay-added = Добавлен голосовой релей { $relay }
audit-detail-voice-relay-removed = Голосовой релей { $relay } удалён
audit-detail-recolour = Цвет: { $old } → { $new }
audit-detail-colour = Цвет: { $new }
audit-detail-permissions = Разрешения: { $list }
audit-detail-granted = Выдано: { $list }
audit-detail-revoked = Отозвано: { $list }
audit-detail-allowed = Разрешено: { $list }
audit-detail-unallowed = Больше не разрешено: { $list }
audit-detail-denied = Запрещено: { $list }
audit-detail-undenied = Больше не запрещено: { $list }
audit-detail-position = Перемещено в списке
audit-detail-display = Показывается в списке участников отдельно
audit-detail-display-off = Больше не показывается в списке участников отдельно
audit-detail-mentionable = Упоминать может любой
audit-detail-mentionable-off = Больше не упоминается всеми
audit-detail-view = Тип: { $old } → { $new }
audit-detail-private = Сделан приватным
audit-detail-moved = Перемещено в { $category }
audit-detail-uncategorised = Убрано из категории
audit-detail-role-added = Добавлена роль { $role }
audit-detail-role-removed = Убрана роль { $role }
audit-detail-no-roles = Ролей нет
audit-detail-roles = Роли: { $roles }
audit-detail-renick = Псевдоним: { $old } → { $new }
audit-detail-nick-removed = Был { $old }
audit-detail-no-bans = Заблокированных нет
audit-detail-bans = Заблокированы: { $members }
audit-detail-partial = Предыдущие записи были сжаты при смене ключей сообщества, поэтому неизвестно, что именно изменилось.

audit-just-now = Только что
audit-minutes-ago = { $count ->
    [one] Минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
}
audit-today-at = Сегодня в { $time }
audit-yesterday-at = Вчера в { $time }
