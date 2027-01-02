### mk: machine-drafted, awaiting review by native speakers.

audit-family-all = Сите дејства

audit-family-community = Заедница

audit-family-roles = Улоги

audit-family-members = Членови

audit-family-channels = Канали

audit-family-messages = Пораки

audit-family-voice = Глас

audit-someone = Некој

audit-deleted-role = избришана улога

audit-private-channel = приватен канал

audit-unknown-category = категорија

audit-permission-unknown = Дозвола { $bit }

audit-community-create = { $actor } ја создаде заедницата

audit-community-update = { $actor } ја измени заедницата

audit-roles-activate = { $actor } ја префрли заедницата на новите улоги

audit-everyone-update = { $actor } смени што може да прави { $role }

audit-role-create = { $actor } ја создаде улогата { $role }

audit-role-update = { $actor } ја измени улогата { $role }

audit-role-delete = { $actor } ја избриша улогата { $role }

audit-member-role-give = { $actor } му ја додели улогата { $role } на членот { $member }

audit-member-role-take = { $actor } му ја одзеде улогата { $role } на членот { $member }

audit-member-roles-update = { $actor } ги смени улогите на { $member }

audit-member-ban = { $actor } го банираше членот { $member }

audit-member-unban = { $actor } го тргна банот на { $member }

audit-banlist-update = { $actor } ја измени листата на банирани

audit-member-kick = { $actor } го исфрли членот { $member }

audit-member-timeout = { $actor } му даде тајм-аут на членот { $member }

audit-member-timeout-until = { $actor } му даде тајм-аут на членот { $member } до { $until }

audit-member-timeout-remove = { $actor } го тргна тајм-аутот на { $member }

audit-nick-set-own = { $actor } си стави прекар { $nick }

audit-nick-set = { $actor } го смени прекарот на { $member } во { $nick }

audit-nick-remove-own = { $actor } си го отстрани прекарот

audit-nick-remove = { $actor } го отстрани прекарот на { $member }

audit-channel-create = { $actor } го создаде каналот { $channel }

audit-channel-create-private = { $actor } го создаде приватниот канал { $channel }

audit-channel-create-voice = { $actor } го создаде гласовниот канал { $channel }

audit-channel-create-private-voice = { $actor } го создаде приватниот гласовен канал { $channel }

audit-channel-update = { $actor } го измени каналот { $channel }

audit-channel-delete = { $actor } го избриша каналот { $channel }

audit-category-create = { $actor } ја создаде категоријата { $category }

audit-category-update = { $actor } ја измени категоријата { $category }

audit-category-delete = { $actor } ја избриша категоријата { $category }

audit-overwrite-create = { $actor } постави дозволи за { $target } во { $channel }

audit-overwrite-update = { $actor } ги смени дозволите за { $target } во { $channel }

audit-overwrite-delete = { $actor } ги тргна дозволите за { $target } во { $channel }

audit-channel-sync = { $actor } го усогласи каналот { $channel } со категоријата { $category }

audit-channel-unsync = { $actor } го одвои каналот { $channel } од дозволите на категоријата

audit-message-pin = { $actor } закачи порака од { $author } во { $channel }

audit-message-unpin = { $actor } откачи порака од { $author } во { $channel }

audit-pins-update = { $actor } ги смени закачените пораки во { $channel }

audit-message-delete = { $actor } избриша порака од { $author } во { $channel }

audit-invite-create = { $count ->
    [1] { $actor } создаде линк за покана
    [one] { $actor } создаде { $count } линк за покана
   *[other] { $actor } создаде { $count } линкови за покана
}

audit-invite-delete = { $count ->
    [1] { $actor } поништи линк за покана
    [one] { $actor } поништи { $count } линк за покана
   *[other] { $actor } поништи { $count } линкови за покана
}

audit-keys-lockdown = { $actor } ја заклучи заедницата и ги смени клучевите

audit-keys-rotate = { $actor } ги смени клучевите на заедницата

audit-voice-mute = { $actor } го исклучи микрофонот на { $member } во { $channel }

audit-voice-unmute = { $actor } го вклучи микрофонот на { $member } во { $channel }

audit-voice-deafen = { $actor } го исклучи звукот на { $member } во { $channel }

audit-voice-undeafen = { $actor } го вклучи звукот на { $member } во { $channel }

audit-voice-move = { $actor } го премести членот { $member } во { $channel }

audit-voice-disconnect = { $actor } ја прекина врската на { $member } со { $channel }

audit-unknown = { $actor } направи промена

audit-view-chat = Текст

audit-view-voice = Глас

audit-view-forum = Форум

audit-colour-none = нема

audit-detail-rename = Име: { $old } → { $new }

audit-detail-name = Име: { $new }

audit-detail-description = Сменет е описот

audit-detail-description-removed = Отстранет е описот

audit-detail-topic = Тема: { $topic }

audit-detail-topic-removed = Отстранета е темата

audit-detail-icon-added = Додадена е икона

audit-detail-icon-removed = Отстранета е иконата

audit-detail-icon-changed = Сменета е иконата

audit-detail-banner-added = Додаден е банер

audit-detail-banner-removed = Отстранет е банерот

audit-detail-banner-changed = Сменет е банерот

audit-detail-landing = Новите членови почнуваат во { $channel }

audit-detail-landing-default = Новите членови почнуваат во стандардниот канал

audit-detail-system-off = Исклучени се пораките за влегување и напуштање

audit-detail-system = Пораките за влегување и напуштање одат во { $channel }

audit-detail-system-default = Пораките за влегување и напуштање одат во стандардниот канал

audit-detail-relay-added = Додаден е релејот { $relay }

audit-detail-relay-removed = Отстранет е релејот { $relay }

audit-detail-voice-relay-added = Додаден е гласовниот релеј { $relay }

audit-detail-voice-relay-removed = Отстранет е гласовниот релеј { $relay }

audit-detail-recolour = Боја: { $old } → { $new }

audit-detail-colour = Боја: { $new }

audit-detail-permissions = Дозволи: { $list }

audit-detail-granted = Доделено: { $list }

audit-detail-revoked = Одземено: { $list }

audit-detail-allowed = Дозволено: { $list }

audit-detail-unallowed = Веќе не е дозволено: { $list }

audit-detail-denied = Забрането: { $list }

audit-detail-undenied = Веќе не е забрането: { $list }

audit-detail-position = Сменето е местото во листата

audit-detail-display = Се прикажува одделно во листата на членови

audit-detail-display-off = Веќе не се прикажува одделно во листата на членови

audit-detail-mentionable = Секој може да ја спомне

audit-detail-mentionable-off = Веќе не може секој да ја спомне

audit-detail-view = Тип: { $old } → { $new }

audit-detail-private = Направен е приватен

audit-detail-moved = Преместено во { $category }

audit-detail-uncategorised = Преместено надвор од категоријата

audit-detail-role-added = Додадена: { $role }

audit-detail-role-removed = Отстранета: { $role }

audit-detail-no-roles = Нема улоги

audit-detail-roles = Улоги: { $roles }

audit-detail-renick = Прекар: { $old } → { $new }

audit-detail-nick-removed = Претходно: { $old }

audit-detail-no-bans = Нема банирани

audit-detail-bans = Банирани: { $members }

audit-detail-partial = Претходните записи беа збиени кога се сменија клучевите на заедницата, па не се знае што точно е сменето.

audit-just-now = Штотуку

audit-minutes-ago = { $count ->
    [1] Пред една минута
    [one] Пред { $count } минута
   *[other] Пред { $count } минути
}

audit-today-at = Денес во { $time }

audit-yesterday-at = Вчера во { $time }
