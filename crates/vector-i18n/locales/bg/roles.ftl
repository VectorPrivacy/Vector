roles-section-role-list = Списък с роли
    .keys = роли списък роли ред ранг създаване разрешения roles role list order rank create permissions
roles-section-everyone-permissions = Разрешения
    .keys = всички роля разрешения бан изгонване управление everyone role permissions ban kick manage
roles-section-role-display = Показване
    .keys = роля име цвят достъп канал обхват role name colour color access channel scope
roles-section-role-permissions = Разрешения
    .keys = роля разрешения бан изгонване управление role permissions ban kick manage
roles-section-role-members = Членове
    .keys = роля членове притежатели даване назначаване role members holders assign give

roles-perm-manage-community = Управление на общността
    .desc = Променя името, иконата и описанието на общността.
roles-perm-manage-channels = Управление на канали
    .desc = Създава, преименува и изтрива канали.
roles-perm-manage-roles = Управление на роли
    .desc = Създава и редактира роли под своята и ги дава на членове.
roles-perm-create-invites = Създаване на покани
    .desc = Прави връзки за покана и кани хора директно.
roles-perm-view-audit-log = Преглед на журнала
    .desc = Вижда записа на действията по модерация и управление.
roles-perm-kick = Изгонване на членове
    .desc = Премахва членове под своята роля. Изгонен член може да се върне.
roles-perm-ban = Бан на членове
    .desc = Дава бан на членове под своята роля, заглушава ги и ги отрязва завинаги.
roles-perm-manage-messages = Управление на съобщения
    .desc = Скрива съобщения на членове под своята роля.
roles-perm-pin = Закачане на съобщения
    .desc = Закача съобщения в канал, за да ги видят всички.
roles-perm-manage-threads = Управление на нишки
    .desc = Заключване на публикации, редактиране на заглавието и етикетите на всяка публикация.
roles-perm-timeout = Ограничаване на членове
    .desc = Заглушава членове под своята роля за известно време.
roles-perm-manage-nicknames = Управление на прякори
    .desc = Променя прякорите на членове под своята роля.
roles-perm-view-channels = Преглед на каналите
    .desc = Вижда каналите и чете какво се публикува в тях.
roles-perm-view-channels-locks = Докато е изключено, каналите стават лични: само ролите и членовете, които каналът допуска, могат да ги четат.
roles-perm-send = Изпращане на съобщения
    .desc = Пише в каналите.
roles-perm-threads = Изпращане в нишки
    .desc = Отговаря в нишки.
roles-perm-attach = Прикачване на файлове
    .desc = Споделя изображения, видеа и файлове.
roles-perm-react = Добавяне на реакции
    .desc = Реагира на съобщения.
roles-perm-history = Четене на историята
    .desc = Чете какво е публикувано, преди да може да вижда канала.
roles-perm-connect = Свързване
    .desc = Влиза в обаждания.
roles-perm-speak = Говорене
    .desc = Говори в обажданията.
roles-perm-video = Видео
    .desc = Споделя камерата или екрана си в обажданията.
roles-perm-priority = Приоритетен говорител
    .desc = Чува се над другите, докато говори.
roles-perm-mute = Заглушаване на членове
    .desc = Заглушава членове под своята роля в обажданията.
roles-perm-deafen = Оглушаване на членове
    .desc = Оглушава членове под своята роля в обажданията.
roles-perm-move = Преместване на членове
    .desc = Премества членове под своята роля между обажданията.
roles-perm-mention-everyone = Споменаване на @everyone
    .desc = Известява всички наведнъж и споменава всяка роля.
roles-perm-change-nickname = Смяна на прякора
    .desc = Избира как да се казва в тази общност.

roles-group-community = Общност
roles-group-moderation = Модерация
roles-group-channels = Канали
roles-group-voice = Глас
roles-group-chat = Чат

roles-title = Роли
roles-loading = Зареждане...
roles-private-channel = личен канал
roles-owner = Собственик
roles-none = Още няма роли. Създай една, за да започнеш да даваш разрешения на членове.
roles-unnamed = Роля без име
roles-held = { $count ->
    [one] { $count } член
   *[other] { $count } члена
}
roles-held-everyone = всички членове
roles-upgrade-title = Налични са нови роли
roles-upgrade-text = @everyone, разрешения за канали и глас и роли, които можеш да изтриваш. Всяка роля се пренася, а личните канали запазват кой може да ги чете.
roles-upgrade = Премини
roles-create = Създай роля
roles-lede = Членовете получават разрешенията на всяка роля, която имат. Една роля управлява само ролите под нея, така че редът е важен: влачи, за да подредиш.
roles-count = { $max ->
    [one] { $count } от { $max } роля
   *[other] { $count } от { $max } роли
}

roles-back = Всички роли
roles-everyone-lede = Какво има всеки член, преди каквато и да е роля. Роля може да добави към него, но никога да отнеме.
roles-custom-colour = Собствен цвят
roles-preview-unnamed = нова роля
roles-new = Нова роля
roles-read-only = Тази роля е на или над твоята, така че можеш да я виждаш, но не и да я променяш.
roles-name = Име на ролята
roles-colour = Цвят на ролята
roles-display-separately = Показвай членовете отделно
    .desc = Изброява членовете ѝ под името на ролята в списъка с членове.
roles-mentionable = Позволи на всеки да споменава тази роля
    .desc = Иначе я известяват само членове, които могат да споменават @everyone.
roles-access = Достъп
roles-access-every-channel = Всеки канал
roles-access-only = само #{ $channel }
roles-access-hint = Роля, обвързана с личен канал, е списъкът за достъп на този канал: който я има, може да чете там. Това не може да се промени, след като ролята е създадена.
roles-access-scoped = Само #{ $channel }. Който има тази роля, може да чете този канал.
roles-access-everywhere = Всеки канал.
roles-permissions-lede = Можеш да включваш само разрешения, които имаш самият ти.
roles-all-hold = Всички вече имат тази роля.
roles-no-matches = Няма съвпадения.
roles-cancel = Отказ
roles-adding = Добавяне...
roles-add = Добави
roles-add-count = Добави { $count }
roles-nobody = Още никой няма тази роля.
roles-remove = Махни от ролята
roles-members = Членове
roles-add-members = Добави членове
roles-delete = Изтрий ролята

roles-new-name = нова роля
roles-this-role = тази роля
roles-delete-title = Изтриване на роля
roles-delete-text = { $holders ->
    [0] Да изтрием ли { $name }? Това не може да се върне.
    [one] Да изтрием ли { $name }? Членът, който я има, губи разрешенията ѝ. Това не може да се върне.
   *[other] Да изтрием ли { $name }? Членовете ({ $holders }), които я имат, губят разрешенията ѝ. Това не може да се върне.
}
roles-switch-title = Преминаване към новите роли
roles-switch-text = Добавя @everyone, разрешения за канали и изтриване на роли. Всяка роля се пренася. Членове с по-стар Vector запазват ролите си от преди преминаването и няма да виждат по-късните промени, докато не актуализират.
roles-switch = Премини
roles-name-required = Ролята се нуждае от име
roles-change-failed = Ролите не можаха да се променят
roles-holders-failed = Не можа да се промени кой има тази роля
