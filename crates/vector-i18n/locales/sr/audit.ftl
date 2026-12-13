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

audit-community-create = { $actor } је направио(ла) заједницу
audit-community-update = { $actor } је ажурирао(ла) заједницу
audit-roles-activate = { $actor } је пребацио(ла) заједницу на њене нове улоге
audit-everyone-update = { $actor } је променио(ла) шта може { $role }
audit-role-create = { $actor } је направио(ла) улогу { $role }
audit-role-update = { $actor } је ажурирао(ла) улогу { $role }
audit-role-delete = { $actor } је обрисао(ла) улогу { $role }
audit-member-role-give = { $actor } је дао(ла) члану { $member } улогу { $role }
audit-member-role-take = { $actor } је одузео(ла) улогу { $role } члану { $member }
audit-member-roles-update = { $actor } је променио(ла) улоге члана { $member }
audit-member-ban = { $actor } је забранио(ла) приступ члану { $member }
audit-member-unban = { $actor } је вратио(ла) приступ члану { $member }
audit-banlist-update = { $actor } је ажурирао(ла) списак забрана
audit-member-kick = { $actor } је избацио(ла) члана { $member }
audit-member-timeout = { $actor } је ућуткао(ла) члана { $member }
audit-member-timeout-until = { $actor } је ућуткао(ла) члана { $member } до { $until }
audit-member-timeout-remove = { $actor } је скинуо(ла) ућуткавање члану { $member }
audit-nick-set-own = { $actor } је поставио(ла) себи надимак { $nick }
audit-nick-set = { $actor } је члану { $member } поставио(ла) надимак { $nick }
audit-nick-remove-own = { $actor } је уклонио(ла) свој надимак
audit-nick-remove = { $actor } је уклонио(ла) надимак члану { $member }
audit-channel-create = { $actor } је направио(ла) канал { $channel }
audit-channel-create-private = { $actor } је направио(ла) приватни канал { $channel }
audit-channel-create-voice = { $actor } је направио(ла) гласовни канал { $channel }
audit-channel-create-private-voice = { $actor } је направио(ла) приватни гласовни канал { $channel }
audit-channel-update = { $actor } је ажурирао(ла) { $channel }
audit-channel-delete = { $actor } је обрисао(ла) канал { $channel }
audit-category-create = { $actor } је направио(ла) категорију { $category }
audit-category-update = { $actor } је ажурирао(ла) категорију { $category }
audit-category-delete = { $actor } је обрисао(ла) категорију { $category }
audit-overwrite-create = { $actor } је поставио(ла) дозволе за { $target } у { $channel }
audit-overwrite-update = { $actor } је променио(ла) дозволе за { $target } у { $channel }
audit-overwrite-delete = { $actor } је обрисао(ла) дозволе за { $target } у { $channel }
audit-channel-sync = { $actor } је ускладио(ла) { $channel } са категоријом { $category }
audit-channel-unsync = { $actor } је раскинуо(ла) усклађеност канала { $channel } са његовом категоријом
audit-message-pin = { $actor } је закачио(ла) поруку корисника { $author } у { $channel }
audit-message-unpin = { $actor } је откачио(ла) поруку корисника { $author } у { $channel }
audit-pins-update = { $actor } је променио(ла) закачене поруке у { $channel }
audit-message-delete = { $actor } је обрисао(ла) поруку корисника { $author } у { $channel }
audit-invite-create = { $count ->
    [one] { $actor } је направио(ла) једну позивницу
    [few] { $actor } је направио(ла) { $count } позивнице
   *[other] { $actor } је направио(ла) { $count } позивница
}
audit-invite-delete = { $count ->
    [one] { $actor } је опозвао(ла) једну позивницу
    [few] { $actor } је опозвао(ла) { $count } позивнице
   *[other] { $actor } је опозвао(ла) { $count } позивница
}
audit-keys-lockdown = { $actor } је закључао(ла) заједницу и заменио(ла) њене кључеве
audit-keys-rotate = { $actor } је заменио(ла) кључеве заједнице
audit-voice-mute = { $actor } је утишао(ла) члана { $member } у { $channel }
audit-voice-unmute = { $actor } је вратио(ла) глас члану { $member } у { $channel }
audit-voice-deafen = { $actor } је заглушио(ла) члана { $member } у { $channel }
audit-voice-undeafen = { $actor } је одглушио(ла) члана { $member } у { $channel }
audit-voice-move = { $actor } је преместио(ла) члана { $member } у { $channel }
audit-voice-disconnect = { $actor } је искључио(ла) члана { $member } из { $channel }
audit-unknown = { $actor } је направио(ла) промену

audit-view-chat = Текст
audit-view-voice = Глас
audit-view-forum = Форум
audit-colour-none = нема
audit-detail-rename = Назив: { $old } → { $new }
audit-detail-name = Назив: { $new }
audit-detail-description = Променио(ла) опис
audit-detail-description-removed = Уклонио(ла) опис
audit-detail-topic = Тема: { $topic }
audit-detail-topic-removed = Уклонио(ла) тему
audit-detail-icon-added = Додао(ла) икону
audit-detail-icon-removed = Уклонио(ла) икону
audit-detail-icon-changed = Променио(ла) икону
audit-detail-banner-added = Додао(ла) банер
audit-detail-banner-removed = Уклонио(ла) банер
audit-detail-banner-changed = Променио(ла) банер
audit-detail-landing = Нови чланови почињу у { $channel }
audit-detail-landing-default = Нови чланови почињу у подразумеваном каналу
audit-detail-system-off = Искључио(ла) поруке о придруживању и одласку
audit-detail-system = Поруке о придруживању и одласку иду у { $channel }
audit-detail-system-default = Поруке о придруживању и одласку иду у подразумевани канал
audit-detail-relay-added = Додао(ла) релеј { $relay }
audit-detail-relay-removed = Уклонио(ла) релеј { $relay }
audit-detail-voice-relay-added = Додао(ла) гласовни релеј { $relay }
audit-detail-voice-relay-removed = Уклонио(ла) гласовни релеј { $relay }
audit-detail-recolour = Боја: { $old } → { $new }
audit-detail-colour = Боја: { $new }
audit-detail-permissions = Дозволе: { $list }
audit-detail-granted = Додељено: { $list }
audit-detail-revoked = Опозвано: { $list }
audit-detail-allowed = Дозвољено: { $list }
audit-detail-unallowed = Више није дозвољено: { $list }
audit-detail-denied = Забрањено: { $list }
audit-detail-undenied = Више није забрањено: { $list }
audit-detail-position = Померено на листи
audit-detail-display = Приказује се засебно на листи чланова
audit-detail-display-off = Више се не приказује засебно на листи чланова
audit-detail-mentionable = Свако може да је помене
audit-detail-mentionable-off = Више је не може помињати свако
audit-detail-view = Врста: { $old } → { $new }
audit-detail-private = Постало приватно
audit-detail-moved = Премештено у { $category }
audit-detail-uncategorised = Премештено из своје категорије
audit-detail-role-added = Додата улога { $role }
audit-detail-role-removed = Уклоњена улога { $role }
audit-detail-no-roles = Нема улоге
audit-detail-roles = Има: { $roles }
audit-detail-renick = Надимак: { $old } → { $new }
audit-detail-nick-removed = Био је { $old }
audit-detail-no-bans = Нико није забрањен
audit-detail-bans = Забрањени: { $members }
audit-detail-partial = Оно што је претходило овоме збијено је када су кључеви заједнице замењени, па није познато шта је промењено.

audit-just-now = Управо сада
audit-minutes-ago = { $count ->
    [one] Пре { $count } минут
    [few] Пре { $count } минута
   *[other] Пре { $count } минута
}
audit-today-at = Данас у { $time }
audit-yesterday-at = Јуче у { $time }
