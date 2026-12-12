### uk: machine-drafted, awaiting review by native speakers.

audit-family-all = Усі дії
audit-family-community = Спільнота
audit-family-roles = Ролі
audit-family-members = Учасники
audit-family-channels = Канали
audit-family-messages = Повідомлення
audit-family-voice = Голос

audit-someone = Хтось
audit-deleted-role = видалена роль
audit-private-channel = приватний канал
audit-unknown-category = категорія
audit-permission-unknown = Дозвіл { $bit }

audit-community-create = { $actor }: створено спільноту
audit-community-update = { $actor }: оновлено спільноту
audit-roles-activate = { $actor }: спільноту переведено на нові ролі
audit-everyone-update = { $actor }: змінено, що може { $role }
audit-role-create = { $actor }: створено роль { $role }
audit-role-update = { $actor }: оновлено роль { $role }
audit-role-delete = { $actor }: видалено роль { $role }
audit-member-role-give = { $actor }: учаснику { $member } надано роль { $role }
audit-member-role-take = { $actor }: у учасника { $member } забрано роль { $role }
audit-member-roles-update = { $actor }: змінено ролі учасника { $member }
audit-member-ban = { $actor }: заблоковано { $member }
audit-member-unban = { $actor }: розблоковано { $member }
audit-banlist-update = { $actor }: оновлено список блокувань
audit-member-kick = { $actor }: вилучено { $member }
audit-member-timeout = { $actor }: тайм-аут для { $member }
audit-member-timeout-until = { $actor }: тайм-аут для { $member } до { $until }
audit-member-timeout-remove = { $actor }: знято тайм-аут з { $member }
audit-nick-set-own = { $actor }: встановлено собі псевдонім { $nick }
audit-nick-set = { $actor }: учаснику { $member } встановлено псевдонім { $nick }
audit-nick-remove-own = { $actor }: прибрано власний псевдонім
audit-nick-remove = { $actor }: прибрано псевдонім учасника { $member }
audit-channel-create = { $actor }: створено канал { $channel }
audit-channel-create-private = { $actor }: створено приватний канал { $channel }
audit-channel-create-voice = { $actor }: створено голосовий канал { $channel }
audit-channel-create-private-voice = { $actor }: створено приватний голосовий канал { $channel }
audit-channel-update = { $actor }: оновлено { $channel }
audit-channel-delete = { $actor }: видалено канал { $channel }
audit-category-create = { $actor }: створено категорію { $category }
audit-category-update = { $actor }: оновлено категорію { $category }
audit-category-delete = { $actor }: видалено категорію { $category }
audit-overwrite-create = { $actor }: встановлено дозволи для { $target } у { $channel }
audit-overwrite-update = { $actor }: змінено дозволи для { $target } у { $channel }
audit-overwrite-delete = { $actor }: скинуто дозволи для { $target } у { $channel }
audit-channel-sync = { $actor }: { $channel } синхронізовано з { $category }
audit-channel-unsync = { $actor }: { $channel } більше не синхронізується зі своєю категорією
audit-message-pin = { $actor }: закріплено повідомлення від { $author } у { $channel }
audit-message-unpin = { $actor }: відкріплено повідомлення від { $author } у { $channel }
audit-pins-update = { $actor }: змінено закріплені повідомлення у { $channel }
audit-message-delete = { $actor }: видалено повідомлення від { $author } у { $channel }
audit-invite-create = { $count ->
    [1] { $actor }: створено запрошення
    [one] { $actor }: створено { $count } запрошення
    [few] { $actor }: створено { $count } запрошення
    [many] { $actor }: створено { $count } запрошень
   *[other] { $actor }: створено { $count } запрошення
}
audit-invite-delete = { $count ->
    [1] { $actor }: відкликано запрошення
    [one] { $actor }: відкликано { $count } запрошення
    [few] { $actor }: відкликано { $count } запрошення
    [many] { $actor }: відкликано { $count } запрошень
   *[other] { $actor }: відкликано { $count } запрошення
}
audit-keys-lockdown = { $actor }: спільноту заблоковано, ключі змінено
audit-keys-rotate = { $actor }: змінено ключі спільноти
audit-voice-mute = { $actor }: вимкнено мікрофон учасника { $member } у { $channel }
audit-voice-unmute = { $actor }: увімкнено мікрофон учасника { $member } у { $channel }
audit-voice-deafen = { $actor }: вимкнено прослуховування учасника { $member } у { $channel }
audit-voice-undeafen = { $actor }: увімкнено прослуховування учасника { $member } у { $channel }
audit-voice-move = { $actor }: { $member } переміщено до { $channel }
audit-voice-disconnect = { $actor }: { $member } відключено від { $channel }
audit-unknown = { $actor }: внесено зміну

audit-view-chat = Текст
audit-view-voice = Голос
audit-view-forum = Форум
audit-colour-none = немає
audit-detail-rename = Назва: { $old } → { $new }
audit-detail-name = Назва: { $new }
audit-detail-description = Змінено опис
audit-detail-description-removed = Опис прибрано
audit-detail-topic = Тема: { $topic }
audit-detail-topic-removed = Тему прибрано
audit-detail-icon-added = Додано значок
audit-detail-icon-removed = Значок прибрано
audit-detail-icon-changed = Значок змінено
audit-detail-banner-added = Додано банер
audit-detail-banner-removed = Банер прибрано
audit-detail-banner-changed = Банер змінено
audit-detail-landing = Нові учасники починають у { $channel }
audit-detail-landing-default = Нові учасники починають у каналі за замовчуванням
audit-detail-system-off = Повідомлення про приєднання й вихід вимкнено
audit-detail-system = Повідомлення про приєднання й вихід надходять у { $channel }
audit-detail-system-default = Повідомлення про приєднання й вихід надходять у канал за замовчуванням
audit-detail-relay-added = Додано реле { $relay }
audit-detail-relay-removed = Реле { $relay } прибрано
audit-detail-voice-relay-added = Додано голосове реле { $relay }
audit-detail-voice-relay-removed = Голосове реле { $relay } прибрано
audit-detail-recolour = Колір: { $old } → { $new }
audit-detail-colour = Колір: { $new }
audit-detail-permissions = Дозволи: { $list }
audit-detail-granted = Надано: { $list }
audit-detail-revoked = Відкликано: { $list }
audit-detail-allowed = Дозволено: { $list }
audit-detail-unallowed = Більше не дозволено: { $list }
audit-detail-denied = Заборонено: { $list }
audit-detail-undenied = Більше не заборонено: { $list }
audit-detail-position = Змінено місце в списку
audit-detail-display = Показується окремо в списку учасників
audit-detail-display-off = Більше не показується окремо в списку учасників
audit-detail-mentionable = Будь-хто може згадувати
audit-detail-mentionable-off = Більше не можна згадувати всім
audit-detail-view = Тип: { $old } → { $new }
audit-detail-private = Зроблено приватним
audit-detail-moved = Переміщено до { $category }
audit-detail-uncategorised = Виведено з категорії
audit-detail-role-added = Додано { $role }
audit-detail-role-removed = Прибрано { $role }
audit-detail-no-roles = Ролей немає
audit-detail-roles = Ролі: { $roles }
audit-detail-renick = Псевдонім: { $old } → { $new }
audit-detail-nick-removed = Було: { $old }
audit-detail-no-bans = Заблокованих немає
audit-detail-bans = Заблоковано: { $members }
audit-detail-partial = Те, що було до цього, стиснуто під час зміни ключів спільноти, тож відомості про зміни не збереглися.

audit-just-now = Щойно
audit-minutes-ago = { $count ->
    [one] { $count } хвилину тому
    [few] { $count } хвилини тому
    [many] { $count } хвилин тому
   *[other] { $count } хвилини тому
}
audit-today-at = Сьогодні о { $time }
audit-yesterday-at = Учора о { $time }
