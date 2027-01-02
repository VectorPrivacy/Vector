### uk: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Список ролей
    .keys = ролі список ролей порядок ранг створити дозволи roles role list order rank create permissions
roles-section-everyone-permissions = Дозволи
    .keys = усі всі роль дозволи бан блокування вилучити керувати everyone role permissions ban kick manage
roles-section-role-display = Відображення
    .keys = роль назва колір доступ канал область role name colour color access channel scope
roles-section-role-permissions = Дозволи
    .keys = роль дозволи бан блокування вилучити керувати role permissions ban kick manage
roles-section-role-members = Учасники
    .keys = роль учасники власники призначити надати role members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Керувати спільнотою
    .desc = Змінювати назву, значок та опис спільноти.
roles-perm-manage-channels = Керувати каналами
    .desc = Створювати, перейменовувати й видаляти канали.
roles-perm-manage-roles = Керувати ролями
    .desc = Створювати й редагувати ролі нижче за власні та надавати їх учасникам.
roles-perm-create-invites = Створювати запрошення
    .desc = Створювати посилання-запрошення й запрошувати людей напряму.
roles-perm-view-audit-log = Переглядати журнал аудиту
    .desc = Бачити записи про дії модерації та керування.
roles-perm-kick = Вилучати учасників
    .desc = Вилучати учасників нижче за себе. Вилучений учасник може приєднатися знову.
roles-perm-ban = Блокувати учасників
    .desc = Блокувати учасників нижче за себе, заглушаючи їх і назавжди відрізаючи від спільноти.
roles-perm-manage-messages = Керувати повідомленнями
    .desc = Приховувати повідомлення учасників нижче за себе.
roles-perm-pin = Закріплювати повідомлення
    .desc = Закріплювати повідомлення в каналі, щоб їх бачили всі.
roles-perm-manage-threads = Керувати гілками
    .desc = Блокувати дописи, змінювати назву й теги будь-якого допису.
roles-perm-timeout = Тайм-аут для учасників
    .desc = Тимчасово заглушати учасників нижче за себе.
roles-perm-manage-nicknames = Керувати псевдонімами
    .desc = Змінювати псевдоніми учасників нижче за себе.
roles-perm-view-channels = Переглядати канали
    .desc = Бачити канали й читати, що в них опубліковано.
roles-perm-view-channels-locks = Поки вимкнено, канали стають приватними: читати їх можуть лише ролі та учасники, яким це дозволяє канал.
roles-perm-send = Надсилати повідомлення
    .desc = Писати в каналах.
roles-perm-threads = Писати в гілках
    .desc = Відповідати в гілках.
roles-perm-attach = Додавати файли
    .desc = Ділитися зображеннями, відео та файлами.
roles-perm-react = Додавати реакції
    .desc = Реагувати на повідомлення.
roles-perm-history = Читати історію повідомлень
    .desc = Читати те, що було опубліковано до того, як вони побачили канал.
roles-perm-connect = Підключатися
    .desc = Приєднуватися до викликів.
roles-perm-speak = Говорити
    .desc = Говорити у викликах.
roles-perm-video = Відео
    .desc = Показувати камеру або екран у викликах.
roles-perm-priority = Пріоритетний мовець
    .desc = Бути почутим понад іншими, поки говорить.
roles-perm-mute = Вимикати мікрофон учасникам
    .desc = Вимикати мікрофон учасникам нижче за себе у викликах.
roles-perm-deafen = Вимикати прослуховування учасникам
    .desc = Вимикати прослуховування учасникам нижче за себе у викликах.
roles-perm-move = Переміщувати учасників
    .desc = Переміщувати учасників нижче за себе між викликами.
roles-perm-mention-everyone = Згадувати @everyone
    .desc = Сповіщати всіх одразу та згадувати будь-яку роль.
roles-perm-change-nickname = Змінювати псевдонім
    .desc = Обирати, як вас називають у цій спільноті.

## The groups the permissions are listed under

roles-group-community = Спільнота
roles-group-moderation = Модерація
roles-group-channels = Канали
roles-group-voice = Голос
roles-group-chat = Чат

## The role list

roles-title = Ролі
roles-loading = Завантаження...
roles-private-channel = приватний канал
roles-owner = Власник
roles-none = Ролей ще немає. Створіть одну, щоб почати надавати учасникам дозволи.
roles-unnamed = Роль без назви
roles-held = { $count ->
    [one] { $count } учасник
    [few] { $count } учасники
    [many] { $count } учасників
   *[other] { $count } учасника
}
roles-held-everyone = усі учасники
roles-upgrade-title = Доступні нові ролі
roles-upgrade-text = @everyone, дозволи для каналів і голосу та ролі, які можна видаляти. Усі ролі переносяться, а приватні канали зберігають, хто може їх читати.
roles-upgrade = Перейти
roles-create = Створити роль
roles-lede = Учасники отримують дозволи кожної ролі, яку мають. Роль може керувати лише ролями нижче за себе, тому порядок має значення: перетягуйте, щоб упорядкувати.
roles-count = { $max ->
    [one] { $count } з { $max } ролі
    [few] { $count } з { $max } ролей
    [many] { $count } з { $max } ролей
   *[other] { $count } з { $max } ролі
}

## One role's pages

roles-back = Усі ролі
roles-everyone-lede = Що має кожен учасник до будь-яких ролей. Роль може це доповнити, але ніколи не забрати.
roles-custom-colour = Власний колір
roles-preview-unnamed = нова роль
roles-new = Нова роль
roles-read-only = Ця роль на рівні вашої або вище, тож її можна переглядати, але не змінювати.
roles-name = Назва ролі
roles-colour = Колір ролі
roles-display-separately = Показувати учасників окремо
    .desc = Перелічувати її учасників під назвою ролі в списку учасників.
roles-mentionable = Дозволити всім згадувати цю роль
    .desc = Інакше її сповіщають лише учасники, які можуть згадувати @everyone.
roles-access = Доступ
roles-access-every-channel = Кожен канал
roles-access-only = Лише #{ $channel }
roles-access-hint = Роль, прив’язана до приватного каналу, — це список доступу до цього каналу: саме її наявність дозволяє читати там. Після створення ролі це не можна змінити.
roles-access-scoped = Лише #{ $channel }. Наявність цієї ролі дозволяє читати цей канал.
roles-access-everywhere = Кожен канал.
roles-permissions-lede = Увімкнути можна лише ті дозволи, які ви маєте самі.
roles-all-hold = Усі вже мають цю роль.
roles-no-matches = Збігів немає.
roles-cancel = Скасувати
roles-adding = Додавання...
roles-add = Додати
roles-add-count = Додати: { $count }
roles-nobody = Цієї ролі ще ніхто не має.
roles-remove = Забрати з ролі
roles-members = Учасники
roles-add-members = Додати учасників
roles-delete = Видалити роль

## Deleting a role, and switching a community to the new roles

roles-new-name = нова роль
roles-this-role = ця роль
roles-delete-title = Видалити роль
roles-delete-text = { $holders ->
    [0] Видалити { $name }? Цю дію не можна скасувати.
    [1] Видалити { $name }? Учасник, який її має, втратить її дозволи. Цю дію не можна скасувати.
   *[other] Видалити { $name }? Учасники, які її мають ({ $holders }), втратять її дозволи. Цю дію не можна скасувати.
}
roles-switch-title = Перейти на нові ролі
roles-switch-text = Додає @everyone, дозволи для каналів і видалення ролей. Усі ролі переносяться. Учасники зі старішою версією Vector зберігають ролі, що були до переходу, і не бачитимуть пізніших змін, доки не оновляться.
roles-switch = Перейти
roles-name-required = Ролі потрібна назва
roles-change-failed = Не вдалося змінити ролі
roles-holders-failed = Не вдалося змінити, хто має цю роль
