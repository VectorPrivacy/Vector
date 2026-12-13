roles-section-role-list = Листа улога
    .keys = улоге листа улога редослед ранг направи дозволе roles role list order rank create permissions
roles-section-everyone-permissions = Дозволе
    .keys = сви улога дозволе забрана избацивање управљање everyone role permissions ban kick manage
roles-section-role-display = Приказ
    .keys = назив улоге боја приступ канал опсег role name colour color access channel scope
roles-section-role-permissions = Дозволе
    .keys = улога дозволе забрана избацивање управљање role permissions ban kick manage
roles-section-role-members = Чланови
    .keys = улога чланови носиоци додели дај role members holders assign give

roles-perm-manage-community = Управљање заједницом
    .desc = Мења назив, икону и опис заједнице.
roles-perm-manage-channels = Управљање каналима
    .desc = Прави, преименује и брише канале.
roles-perm-manage-roles = Управљање улогама
    .desc = Прави и уређује улоге испод својих и додељује их члановима.
roles-perm-create-invites = Прављење позивница
    .desc = Прави везе за позивање и директно позива људе.
roles-perm-view-audit-log = Преглед евиденције ревизије
    .desc = Види запис радњи модерације и управљања.
roles-perm-kick = Избацивање чланова
    .desc = Уклања чланове испод себе. Избачени члан може поново да се придружи.
roles-perm-ban = Забрана приступа члановима
    .desc = Забрањује приступ члановима испод себе, утишава их и трајно их одсеца.
roles-perm-manage-messages = Управљање порукама
    .desc = Скрива поруке чланова испод себе.
roles-perm-pin = Качење порука
    .desc = Закачи поруке на канал да их сви виде.
roles-perm-timeout = Ућуткавање чланова
    .desc = Привремено утишава чланове испод себе.
roles-perm-manage-nicknames = Управљање надимцима
    .desc = Мења надимке чланова испод себе.
roles-perm-view-channels = Преглед канала
    .desc = Види канале и чита шта се у њима објављује.
roles-perm-send = Слање порука
    .desc = Објављује у каналима.
roles-perm-threads = Слање у нитима
    .desc = Одговара у нитима.
roles-perm-attach = Прилагање датотека
    .desc = Дели слике, видео снимке и датотеке.
roles-perm-react = Додавање реакција
    .desc = Реагује на поруке.
roles-perm-history = Читање историје порука
    .desc = Чита шта је објављено пре него што је могао да види канал.
roles-perm-connect = Повезивање
    .desc = Придружује се позивима.
roles-perm-speak = Говор
    .desc = Прича у позивима.
roles-perm-video = Видео
    .desc = Дели своју камеру или екран у позивима.
roles-perm-priority = Приоритетни говорник
    .desc = Бити чуо преко осталих док причају.
roles-perm-mute = Утишавање чланова
    .desc = Утишава чланове испод себе у позивима.
roles-perm-deafen = Глушење чланова
    .desc = Глуши чланове испод себе у позивима.
roles-perm-move = Премештање чланова
    .desc = Премешта чланове испод себе између позива.
roles-perm-mention-everyone = Помињање @everyone
    .desc = Обавештава све одједном и помиње било коју улогу.
roles-perm-change-nickname = Промена надимка
    .desc = Бира како се зову у овој заједници.

roles-group-community = Заједница
roles-group-moderation = Модерација
roles-group-channels = Канали
roles-group-voice = Глас
roles-group-chat = Ћаскање

roles-title = Улоге
roles-loading = Учитавање...
roles-private-channel = приватни канал
roles-owner = Власник
roles-none = Још нема улога. Направи једну да почнеш да додељујеш дозволе члановима.
roles-unnamed = Улога без назива
roles-held = { $count ->
    [one] { $count } члан
    [few] { $count } члана
   *[other] { $count } чланова
}
roles-held-everyone = сви чланови
roles-upgrade-title = Нове улоге су доступне
roles-upgrade-text = @everyone, дозволе за канале и глас и улоге које можеш да обришеш. Свака улога се преноси, а приватни канали задржавају ко може да их чита.
roles-upgrade = Пређи
roles-create = Направи улогу
roles-lede = Чланови добијају дозволе свих улога које имају. Улога може да управља само улогама испод ње, па је редослед важан: превуци да прередиш.
roles-count = { $max ->
    [one] { $count } од { $max } улоге
    [few] { $count } од { $max } улоге
   *[other] { $count } од { $max } улога
}

roles-back = Све улоге
roles-everyone-lede = Оно што сваки члан има пре било које улоге. Улога може да дода, никада да одузме.
roles-custom-colour = Прилагођена боја
roles-preview-unnamed = нова улога
roles-new = Нова улога
roles-read-only = Ова улога је једнака твојој или виша, па можеш да је видиш, али не и да је мењаш.
roles-name = Назив улоге
roles-colour = Боја улоге
roles-display-separately = Прикажи чланове засебно
    .desc = Наводи њене чланове под називом улоге на листи чланова.
roles-mentionable = Дозволи свима да помену ову улогу
    .desc = Иначе је обавештавају само чланови који могу да помену @everyone.
roles-access = Приступ
roles-access-every-channel = Сваки канал
roles-access-only = Само #{ $channel }
roles-access-hint = Улога везана за приватни канал је листа приступа том каналу: њено поседовање омогућава да неко чита тамо. Ово не може да се промени када улога постоји.
roles-access-scoped = Само #{ $channel }. Поседовање ове улоге омогућава да неко чита тај канал.
roles-access-everywhere = Сваки канал.
roles-permissions-lede = Можеш да укључиш само дозволе које и сам(а) имаш.
roles-all-hold = Сви већ имају ову улогу.
roles-no-matches = Нема поклапања.
roles-cancel = Откажи
roles-adding = Додавање...
roles-add = Додај
roles-add-count = Додај { $count }
roles-nobody = Ову улогу још нико нема.
roles-remove = Уклони из улоге
roles-members = Чланови
roles-add-members = Додај чланове
roles-delete = Обриши улогу

roles-new-name = нова улога
roles-this-role = ова улога
roles-delete-title = Брисање улоге
roles-delete-text = { $holders ->
    [0] Обрисати { $name }? Ово не може да се поништи.
    [one] Обрисати { $name }? Члан који је има губи њене дозволе. Ово не може да се поништи.
    [few] Обрисати { $name }? Чланови који је имају ({ $holders }) губе њене дозволе. Ово не може да се поништи.
   *[other] Обрисати { $name }? Чланови који је имају ({ $holders }) губе њене дозволе. Ово не може да се поништи.
}
roles-switch-title = Пређи на нове улоге
roles-switch-text = Додаје @everyone, дозволе за канале и брисање улога. Свака улога се преноси. Чланови на старијем Vector-у задржавају улоге од пре преласка и неће видети касније промене док не ажурирају.
roles-switch = Пређи
roles-name-required = Улоги треба назив
roles-change-failed = Улоге нису могле да се промене
roles-holders-failed = Није могло да се промени ко има ову улогу
