audit-family-all = Всички действия
audit-family-community = Общност
audit-family-roles = Роли
audit-family-members = Членове
audit-family-channels = Канали
audit-family-messages = Съобщения
audit-family-voice = Глас

audit-someone = Някой
audit-deleted-role = изтрита роля
audit-private-channel = личен канал
audit-unknown-category = категория
audit-permission-unknown = Разрешение { $bit }

audit-community-create = { $actor } създаде общността
audit-community-update = { $actor } обнови общността
audit-roles-activate = { $actor } премина към новите роли на общността
audit-everyone-update = { $actor } промени какво може { $role }
audit-role-create = { $actor } създаде ролята { $role }
audit-role-update = { $actor } обнови ролята { $role }
audit-role-delete = { $actor } изтри ролята { $role }
audit-member-role-give = { $actor } даде на { $member } ролята { $role }
audit-member-role-take = { $actor } махна { $role } от { $member }
audit-member-roles-update = { $actor } промени ролите на { $member }
audit-member-ban = { $actor } даде бан на { $member }
audit-member-unban = { $actor } вдигна бана на { $member }
audit-banlist-update = { $actor } обнови списъка с банове
audit-member-kick = { $actor } изгони { $member }
audit-member-timeout = { $actor } ограничи { $member }
audit-member-timeout-until = { $actor } ограничи { $member } до { $until }
audit-member-timeout-remove = { $actor } вдигна ограничението на { $member }
audit-nick-set-own = { $actor } си зададе прякор { $nick }
audit-nick-set = { $actor } зададе на { $member } прякор { $nick }
audit-nick-remove-own = { $actor } премахна прякора си
audit-nick-remove = { $actor } премахна прякора на { $member }
audit-channel-create = { $actor } създаде канала { $channel }
audit-channel-create-private = { $actor } създаде личния канал { $channel }
audit-channel-create-voice = { $actor } създаде гласовия канал { $channel }
audit-channel-create-private-voice = { $actor } създаде личния гласов канал { $channel }
audit-channel-update = { $actor } обнови { $channel }
audit-channel-delete = { $actor } изтри канала { $channel }
audit-category-create = { $actor } създаде категорията { $category }
audit-category-update = { $actor } обнови категорията { $category }
audit-category-delete = { $actor } изтри категорията { $category }
audit-overwrite-create = { $actor } зададе разрешения за { $target } в { $channel }
audit-overwrite-update = { $actor } промени разрешенията за { $target } в { $channel }
audit-overwrite-delete = { $actor } изчисти разрешенията за { $target } в { $channel }
audit-channel-sync = { $actor } синхронизира { $channel } с { $category }
audit-channel-unsync = { $actor } прекрати синхронизацията на { $channel } с категорията му
audit-message-pin = { $actor } закачи съобщение от { $author } в { $channel }
audit-message-unpin = { $actor } откачи съобщение от { $author } в { $channel }
audit-pins-update = { $actor } промени закачените в { $channel }
audit-message-delete = { $actor } изтри съобщение от { $author } в { $channel }
audit-invite-create = { $count ->
    [one] { $actor } създаде връзка за покана
   *[other] { $actor } създаде { $count } връзки за покана
}
audit-invite-delete = { $count ->
    [one] { $actor } отмени връзка за покана
   *[other] { $actor } отмени { $count } връзки за покана
}
audit-keys-lockdown = { $actor } заключи общността и ротира ключовете ѝ
audit-keys-rotate = { $actor } ротира ключовете на общността
audit-voice-mute = { $actor } заглуши { $member } в { $channel }
audit-voice-unmute = { $actor } включи отново { $member } в { $channel }
audit-voice-deafen = { $actor } оглуши { $member } в { $channel }
audit-voice-undeafen = { $actor } върна звука на { $member } в { $channel }
audit-voice-move = { $actor } премести { $member } в { $channel }
audit-voice-disconnect = { $actor } изключи { $member } от { $channel }
audit-unknown = { $actor } направи промяна

audit-view-chat = Текст
audit-view-voice = Глас
audit-view-forum = Форум
audit-colour-none = няма
audit-detail-rename = Име: { $old } → { $new }
audit-detail-name = Име: { $new }
audit-detail-description = Промени описанието
audit-detail-description-removed = Премахна описанието
audit-detail-topic = Тема: { $topic }
audit-detail-topic-removed = Премахна темата
audit-detail-icon-added = Добави иконата
audit-detail-icon-removed = Премахна иконата
audit-detail-icon-changed = Промени иконата
audit-detail-banner-added = Добави банера
audit-detail-banner-removed = Премахна банера
audit-detail-banner-changed = Промени банера
audit-detail-landing = Новите членове започват в { $channel }
audit-detail-landing-default = Новите членове започват в основния канал
audit-detail-system-off = Изключи съобщенията за влизане и излизане
audit-detail-system = Съобщенията за влизане и излизане отиват в { $channel }
audit-detail-system-default = Съобщенията за влизане и излизане отиват в основния канал
audit-detail-relay-added = Добави релея { $relay }
audit-detail-relay-removed = Премахна релея { $relay }
audit-detail-voice-relay-added = Добави гласовия релей { $relay }
audit-detail-voice-relay-removed = Премахна гласовия релей { $relay }
audit-detail-recolour = Цвят: { $old } → { $new }
audit-detail-colour = Цвят: { $new }
audit-detail-permissions = Разрешения: { $list }
audit-detail-granted = Дадени: { $list }
audit-detail-revoked = Отнети: { $list }
audit-detail-allowed = Разрешени: { $list }
audit-detail-unallowed = Вече не са разрешени: { $list }
audit-detail-denied = Забранени: { $list }
audit-detail-undenied = Вече не са забранени: { $list }
audit-detail-position = Премести я в списъка
audit-detail-display = Показва се отделно в списъка с членове
audit-detail-display-off = Вече не се показва отделно в списъка с членове
audit-detail-mentionable = Всеки може да я споменава
audit-detail-mentionable-off = Вече не може да се споменава от всеки
audit-detail-view = Вид: { $old } → { $new }
audit-detail-private = Направи го личен
audit-detail-moved = Преместен в { $category }
audit-detail-uncategorised = Изведен от категорията си
audit-detail-role-added = Добавена { $role }
audit-detail-role-removed = Премахната { $role }
audit-detail-no-roles = Няма роли
audit-detail-roles = Има { $roles }
audit-detail-renick = Прякор: { $old } → { $new }
audit-detail-nick-removed = Беше { $old }
audit-detail-no-bans = Никой няма бан
audit-detail-bans = С бан: { $members }
audit-detail-partial = Всичко преди това е сгъстено при ротирането на ключовете на общността, така че не е известно какво е променило.

audit-just-now = Току-що
audit-minutes-ago = { $count ->
    [one] Преди минута
   *[other] Преди { $count } минути
}
audit-today-at = Днес в { $time }
audit-yesterday-at = Вчера в { $time }
