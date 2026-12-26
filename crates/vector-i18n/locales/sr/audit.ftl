### sr: machine-drafted, awaiting review by native speakers.

audit-family-all = Све радње

audit-family-community = Заједница

audit-family-roles = Улоге

audit-family-members = Чланови

audit-family-channels = Канали

audit-family-messages = Поруке

audit-family-voice = Глас

audit-someone = Неко

audit-deleted-role = обрисана улога

audit-private-channel = приватни канал

audit-unknown-category = категорија

audit-permission-unknown = Дозвола { $bit }

audit-community-create = { $actor } прави заједницу

audit-community-update = { $actor } мења податке о заједници

audit-roles-activate = { $actor } пребацује заједницу на нове улоге

audit-everyone-update = { $actor } мења шта сме улога { $role }

audit-role-create = { $actor } прави улогу { $role }

audit-role-update = { $actor } мења улогу { $role }

audit-role-delete = { $actor } брише улогу { $role }

audit-member-role-give = { $actor } додељује улогу { $role } члану { $member }

audit-member-role-take = { $actor } одузима улогу { $role } члану { $member }

audit-member-roles-update = { $actor } мења улоге које има { $member }

audit-member-ban = { $actor } банује члана { $member }

audit-member-unban = { $actor } скида бан члану { $member }

audit-banlist-update = { $actor } мења листу банованих

audit-member-kick = { $actor } избацује члана { $member }

audit-member-timeout = { $actor } ућуткава члана { $member }

audit-member-timeout-until = { $actor } ућуткава члана { $member } до { $until }

audit-member-timeout-remove = { $actor } укида ућуткавање члану { $member }

audit-nick-set-own = { $actor } мења свој надимак у { $nick }

audit-nick-set = { $actor } поставља надимак { $nick } члану { $member }

audit-nick-remove-own = { $actor } уклања свој надимак

audit-nick-remove = { $actor } уклања надимак члану { $member }

audit-channel-create = { $actor } прави канал { $channel }

audit-channel-create-private = { $actor } прави приватни канал { $channel }

audit-channel-create-voice = { $actor } прави гласовни канал { $channel }

audit-channel-create-private-voice = { $actor } прави приватни гласовни канал { $channel }

audit-channel-update = { $actor } мења канал { $channel }

audit-channel-delete = { $actor } брише канал { $channel }

audit-category-create = { $actor } прави категорију { $category }

audit-category-update = { $actor } мења категорију { $category }

audit-category-delete = { $actor } брише категорију { $category }

audit-overwrite-create = { $actor } поставља дозволе за { $target } ({ $channel })

audit-overwrite-update = { $actor } мења дозволе за { $target } ({ $channel })

audit-overwrite-delete = { $actor } поништава дозволе за { $target } ({ $channel })

audit-channel-sync = { $actor } усклађује канал { $channel } са категоријом { $category }

audit-channel-unsync = { $actor } одваја дозволе канала { $channel } од категорије

audit-message-pin = { $actor } качи поруку у каналу { $channel } (аутор: { $author })

audit-message-unpin = { $actor } откачује поруку у каналу { $channel } (аутор: { $author })

audit-pins-update = { $actor } мења закачене поруке у каналу { $channel }

audit-message-delete = { $actor } брише поруку у каналу { $channel } (аутор: { $author })

audit-invite-create = { $count ->
    [1] { $actor } прави линк позивнице
    [one] { $actor } прави { $count } позивницу
    [few] { $actor } прави { $count } позивнице
   *[other] { $actor } прави { $count } позивница
}

audit-invite-delete = { $count ->
    [1] { $actor } опозива линк позивнице
    [one] { $actor } опозива { $count } позивницу
    [few] { $actor } опозива { $count } позивнице
   *[other] { $actor } опозива { $count } позивница
}

audit-keys-lockdown = { $actor } закључава заједницу и мења њене кључеве

audit-keys-rotate = { $actor } мења кључеве заједнице

audit-voice-mute = { $actor } искључује микрофон члану { $member } у каналу { $channel }

audit-voice-unmute = { $actor } укључује микрофон члану { $member } у каналу { $channel }

audit-voice-deafen = { $actor } искључује звук члану { $member } у каналу { $channel }

audit-voice-undeafen = { $actor } укључује звук члану { $member } у каналу { $channel }

audit-voice-move = { $actor } премешта члана { $member } у канал { $channel }

audit-voice-disconnect = { $actor } избацује члана { $member } из позива у каналу { $channel }

audit-unknown = { $actor } уноси измену

audit-view-chat = Текст

audit-view-voice = Глас

audit-view-forum = Форум

audit-colour-none = без боје

audit-detail-rename = Назив: { $old } → { $new }

audit-detail-name = Назив: { $new }

audit-detail-description = Опис је промењен

audit-detail-description-removed = Опис је уклоњен

audit-detail-topic = Тема: { $topic }

audit-detail-topic-removed = Тема је уклоњена

audit-detail-icon-added = Додата је иконица

audit-detail-icon-removed = Иконица је уклоњена

audit-detail-icon-changed = Иконица је промењена

audit-detail-banner-added = Додат је банер

audit-detail-banner-removed = Банер је уклоњен

audit-detail-banner-changed = Банер је промењен

audit-detail-landing = Нови чланови почињу у каналу { $channel }

audit-detail-landing-default = Нови чланови почињу у подразумеваном каналу

audit-detail-system-off = Искључене су поруке о доласку и одласку чланова

audit-detail-system = Поруке о доласку и одласку чланова иду у канал { $channel }

audit-detail-system-default = Поруке о доласку и одласку чланова иду у подразумевани канал

audit-detail-relay-added = Додат је релеј { $relay }

audit-detail-relay-removed = Уклоњен је релеј { $relay }

audit-detail-voice-relay-added = Додат је гласовни релеј { $relay }

audit-detail-voice-relay-removed = Уклоњен је гласовни релеј { $relay }

audit-detail-recolour = Боја: { $old } → { $new }

audit-detail-colour = Боја: { $new }

audit-detail-permissions = Дозволе: { $list }

audit-detail-granted = Додељено: { $list }

audit-detail-revoked = Одузето: { $list }

audit-detail-allowed = Дозвољено: { $list }

audit-detail-unallowed = Више није дозвољено: { $list }

audit-detail-denied = Забрањено: { $list }

audit-detail-undenied = Више није забрањено: { $list }

audit-detail-position = Промењено је место на листи

audit-detail-display = Приказује се засебно на листи чланова

audit-detail-display-off = Више се не приказује засебно на листи чланова

audit-detail-mentionable = Свако може да је помене

audit-detail-mentionable-off = Више не може свако да је помене

audit-detail-view = Врста: { $old } → { $new }

audit-detail-private = Канал је сада приватан

audit-detail-moved = Премештено у категорију { $category }

audit-detail-uncategorised = Извучено из категорије

audit-detail-role-added = Додата улога { $role }

audit-detail-role-removed = Уклоњена улога { $role }

audit-detail-no-roles = Без иједне улоге

audit-detail-roles = Улоге: { $roles }

audit-detail-renick = Надимак: { $old } → { $new }

audit-detail-nick-removed = Претходни надимак: { $old }

audit-detail-no-bans = Нико није банован

audit-detail-bans = Бановани: { $members }

audit-detail-partial = Старији подаци су сажети при замени кључева заједнице, па се не зна шта је ова измена променила.

audit-just-now = Управо сада

audit-minutes-ago = { $count ->
    [1] Пре минут
    [one] Пре { $count } минут
    [few] Пре { $count } минута
   *[other] Пре { $count } минута
}

audit-today-at = Данас у { $time }

audit-yesterday-at = Јуче у { $time }
