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

audit-community-create = { $actor }: сообщество создано
audit-community-update = { $actor }: сообщество изменено
audit-roles-activate = { $actor }: сообщество переведено на новые роли
audit-everyone-update = { $actor }: изменены права роли { $role }
audit-role-create = { $actor }: создана роль { $role }
audit-role-update = { $actor }: изменена роль { $role }
audit-role-delete = { $actor }: удалена роль { $role }
audit-member-role-give = { $actor }: участнику { $member } выдана роль { $role }
audit-member-role-take = { $actor }: у участника { $member } отозвана роль { $role }
audit-member-roles-update = { $actor }: изменены роли участника { $member }
audit-member-ban = { $actor }: участник { $member } заблокирован
audit-member-unban = { $actor }: участник { $member } разблокирован
audit-banlist-update = { $actor }: список блокировок обновлён
audit-member-kick = { $actor }: участник { $member } исключён
audit-member-timeout = { $actor }: участнику { $member } назначен тайм-аут
audit-member-timeout-until = { $actor }: участнику { $member } назначен тайм-аут до { $until }
audit-member-timeout-remove = { $actor }: с участника { $member } снят тайм-аут
audit-nick-set-own = { $actor }: установлен собственный псевдоним { $nick }
audit-nick-set = { $actor }: участнику { $member } установлен псевдоним { $nick }
audit-nick-remove-own = { $actor }: собственный псевдоним убран
audit-nick-remove = { $actor }: у участника { $member } убран псевдоним
audit-channel-create = { $actor }: создан канал { $channel }
audit-channel-create-private = { $actor }: создан приватный канал { $channel }
audit-channel-create-voice = { $actor }: создан голосовой канал { $channel }
audit-channel-create-private-voice = { $actor }: создан приватный голосовой канал { $channel }
audit-channel-update = { $actor }: изменён канал { $channel }
audit-channel-delete = { $actor }: удалён канал { $channel }
audit-category-create = { $actor }: создана категория { $category }
audit-category-update = { $actor }: изменена категория { $category }
audit-category-delete = { $actor }: удалена категория { $category }
audit-overwrite-create = { $actor }: заданы права для { $target } в { $channel }
audit-overwrite-update = { $actor }: изменены права для { $target } в { $channel }
audit-overwrite-delete = { $actor }: сброшены права для { $target } в { $channel }
audit-channel-sync = { $actor }: синхронизированы { $channel } и { $category }
audit-channel-unsync = { $actor }: синхронизация { $channel } с категорией отключена
audit-message-pin = { $actor }: закреплено сообщение от { $author } в { $channel }
audit-message-unpin = { $actor }: откреплено сообщение от { $author } в { $channel }
audit-pins-update = { $actor }: изменены закреплённые в { $channel }
audit-message-delete = { $actor }: удалено сообщение от { $author } в { $channel }
audit-invite-create = { $count ->
    [one] { $actor }: создана { $count } ссылка-приглашение
    [few] { $actor }: созданы { $count } ссылки-приглашения
    [many] { $actor }: создано { $count } ссылок-приглашений
   *[other] { $actor }: созданы { $count } ссылки-приглашения
}
audit-invite-delete = { $count ->
    [one] { $actor }: отозвана { $count } ссылка-приглашение
    [few] { $actor }: отозваны { $count } ссылки-приглашения
    [many] { $actor }: отозвано { $count } ссылок-приглашений
   *[other] { $actor }: отозваны { $count } ссылки-приглашения
}
audit-keys-lockdown = { $actor }: сообщество закрыто, его ключи сменены
audit-keys-rotate = { $actor }: ключи сообщества сменены
audit-voice-mute = { $actor }: у { $member } отключён микрофон в { $channel }
audit-voice-unmute = { $actor }: у { $member } включён микрофон в { $channel }
audit-voice-deafen = { $actor }: у { $member } отключено прослушивание в { $channel }
audit-voice-undeafen = { $actor }: у { $member } включено прослушивание в { $channel }
audit-voice-move = { $actor }: { $member } перемещён в { $channel }
audit-voice-disconnect = { $actor }: { $member } отключён от { $channel }
audit-unknown = { $actor }: внесено изменение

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
    [one] { $count } минуту назад
    [few] { $count } минуты назад
    [many] { $count } минут назад
   *[other] { $count } минуты назад
}
audit-today-at = Сегодня в { $time }
audit-yesterday-at = Вчера в { $time }
