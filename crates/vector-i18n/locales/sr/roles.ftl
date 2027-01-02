### sr: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Листа улога
    .keys = улоге улога листа редослед ранг направи дозволе

roles-section-everyone-permissions = Дозволе
    .keys = everyone сви улога дозволе бан бановање избацивање управљање

roles-section-role-display = Приказ
    .keys = улога назив име боја приступ канал опсег

roles-section-role-permissions = Дозволе
    .keys = улога дозволе бан бановање избацивање управљање

roles-section-role-members = Чланови
    .keys = улога чланови ко има додели додела

roles-perm-manage-community = Управљање заједницом
    .desc = Промена назива, иконице и описа заједнице.

roles-perm-manage-channels = Управљање каналима
    .desc = Прављење, преименовање и брисање канала.

roles-perm-manage-roles = Управљање улогама
    .desc = Прављење и измена улога испод сопствене и њихово додељивање члановима.

roles-perm-create-invites = Прављење позивница
    .desc = Прављење линкова позивница и директно позивање људи.

roles-perm-view-audit-log = Преглед дневника активности
    .desc = Увид у све што раде модератори и администратори.

roles-perm-kick = Избацивање чланова
    .desc = Уклањање чланова са нижом улогом. Избачени могу да се врате.

roles-perm-ban = Бановање чланова
    .desc = Бановање чланова са нижом улогом: више не могу да пишу и трајно губе приступ.

roles-perm-manage-messages = Управљање порукама
    .desc = Сакривање порука чланова са нижом улогом.

roles-perm-pin = Качење порука
    .desc = Качење порука у каналу, тако да их сви виде.

roles-perm-manage-threads = Управљање нитима
    .desc = Закључавање објава и измена наслова и ознака сваке објаве.

roles-perm-timeout = Ућуткавање чланова
    .desc = Привремено ућуткавање чланова са нижом улогом.

roles-perm-manage-nicknames = Управљање надимцима
    .desc = Промена надимака члановима са нижом улогом.

roles-perm-view-channels = Преглед канала
    .desc = Приступ каналима и читање онога што се у њима објави.
roles-perm-view-channels-locks = Док је искључено, канали постају приватни: могу да их читају само улоге и чланови којима канал то дозволи.

roles-perm-send = Слање порука
    .desc = Писање у каналима.

roles-perm-threads = Слање у нитима
    .desc = Одговарање у нитима.

roles-perm-attach = Прилагање фајлова
    .desc = Дељење слика, видео-снимака и фајлова.

roles-perm-react = Додавање реакција
    .desc = Реаговање на поруке.

roles-perm-history = Читање историје порука
    .desc = Читање онога што је објављено пре него што је члан добио приступ каналу.

roles-perm-connect = Улазак у позиве
    .desc = Придруживање позивима.

roles-perm-speak = Говор
    .desc = Учешће у разговору током позива.

roles-perm-video = Видео
    .desc = Дељење камере или екрана у позивима.

roles-perm-priority = Приоритет у говору
    .desc = Остали се утишавају док овај члан говори.

roles-perm-mute = Искључивање микрофона члановима
    .desc = Искључивање микрофона у позивима члановима са нижом улогом.

roles-perm-deafen = Искључивање звука члановима
    .desc = Искључивање звука у позивима члановима са нижом улогом.

roles-perm-move = Премештање чланова
    .desc = Премештање чланова са нижом улогом из позива у позив.

roles-perm-mention-everyone = Помињање @everyone
    .desc = Слање обавештења свима одједном и помињање било које улоге.

roles-perm-change-nickname = Промена надимка
    .desc = Избор сопственог имена у овој заједници.

roles-group-community = Заједница

roles-group-moderation = Модерација

roles-group-channels = Канали

roles-group-voice = Глас

roles-group-chat = Ћаскање

roles-title = Улоге

roles-loading = Учитавање...

roles-private-channel = приватни канал

roles-owner = Власник

roles-none = Још нема улога. Направи прву да члановима доделиш дозволе.

roles-unnamed = Улога без назива

roles-held = { $count ->
    [one] { $count } члан
    [few] { $count } члана
   *[other] { $count } чланова
}

roles-held-everyone = сви чланови

roles-upgrade-title = Доступне су нове улоге

roles-upgrade-text = @everyone, дозволе за канале и глас, као и улоге које можеш да обришеш. Све улоге се преносе, а приватне канале и даље читају исти људи.

roles-upgrade = Пређи

roles-create = Направи улогу

roles-lede = Чланови имају дозволе свих улога које су им додељене. Улога може да управља само улогама испод себе, па је редослед важан: промени га превлачењем.

roles-count = Улоге: { $count } од { $max }

roles-back = Све улоге

roles-everyone-lede = Дозволе које сваки члан има и без иједне улоге. Улога може да дода нове, али не и да одузме ове.

roles-custom-colour = Прилагођена боја

roles-preview-unnamed = нова улога

roles-new = Нова улога

roles-read-only = Ова улога је у рангу твоје или изнад ње, па можеш да је видиш, али не и да је мењаш.

roles-name = Назив улоге

roles-colour = Боја улоге

roles-display-separately = Прикажи чланове одвојено
    .desc = На листи чланова стоје под називом ове улоге.

roles-mentionable = Дозволи свима да помињу ову улогу
    .desc = Иначе је обавештавају само чланови који могу да помену @everyone.

roles-access = Приступ

roles-access-every-channel = Сви канали

roles-access-only = Само #{ $channel }

roles-access-hint = Улога везана за приватни канал је његова листа приступа: ко има улогу, може да чита канал. То не може да се промени када се улога направи.

roles-access-scoped = Само #{ $channel }. Ко има ову улогу, може да чита тај канал.

roles-access-everywhere = Сви канали.

roles-permissions-lede = Можеш да укључиш само дозволе које и ти имаш.

roles-all-hold = Сви већ имају ову улогу.

roles-no-matches = Нема резултата.

roles-cancel = Откажи

roles-adding = Додавање...

roles-add = Додај

roles-add-count = Додај ({ $count })

roles-nobody = Још нико нема ову улогу.

roles-remove = Уклони из улоге

roles-members = Чланови

roles-add-members = Додај чланове

roles-delete = Обриши улогу

roles-new-name = нова улога

roles-this-role = без назива

roles-delete-title = Брисање улоге

roles-delete-text = { $holders ->
    [0] Обрисати улогу „{ $name }”? Ово не може да се опозове.
    [1] Обрисати улогу „{ $name }”? Члан који је има губи њене дозволе. Ово не може да се опозове.
    [one] Обрисати улогу „{ $name }”? Њене дозволе губи { $holders } члан. Ово не може да се опозове.
    [few] Обрисати улогу „{ $name }”? Њене дозволе губе { $holders } члана. Ово не може да се опозове.
   *[other] Обрисати улогу „{ $name }”? Њене дозволе губи { $holders } чланова. Ово не може да се опозове.
}

roles-switch-title = Прелазак на нове улоге

roles-switch-text = Добијаш @everyone, дозволе за канале и брисање улога. Све улоге се преносе. Чланови са старијом верзијом апликације Vector задржавају улоге од пре преласка, а касније измене виде тек кад је ажурирају.

roles-switch = Пређи

roles-name-required = Улога мора да има назив

roles-change-failed = Улоге нису промењене

roles-holders-failed = Чланови са овом улогом нису промењени
