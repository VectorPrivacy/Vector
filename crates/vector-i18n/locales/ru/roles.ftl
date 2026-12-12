### ru: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Список ролей
    .keys = роли список ролей порядок ранг создать разрешения roles role list order rank create permissions
roles-section-everyone-permissions = Разрешения
    .keys = все everyone роль разрешения бан блокировка исключить управление permissions ban kick manage
roles-section-role-display = Отображение
    .keys = роль название цвет доступ канал область role name colour color access channel scope
roles-section-role-permissions = Разрешения
    .keys = роль разрешения права бан блокировка исключить управление role permissions ban kick manage
roles-section-role-members = Участники
    .keys = роль участники владельцы назначить выдать role members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Управление сообществом
    .desc = Менять название, значок и описание сообщества.
roles-perm-manage-channels = Управление каналами
    .desc = Создавать, переименовывать и удалять каналы.
roles-perm-manage-roles = Управление ролями
    .desc = Создавать и изменять роли ниже своей и выдавать их участникам.
roles-perm-create-invites = Создание приглашений
    .desc = Создавать ссылки-приглашения и приглашать людей напрямую.
roles-perm-view-audit-log = Просмотр журнала аудита
    .desc = Видеть запись действий модерации и управления.
roles-perm-kick = Исключение участников
    .desc = Исключать участников с ролями ниже своей. Исключённый участник может вступить снова.
roles-perm-ban = Блокировка участников
    .desc = Блокировать участников с ролями ниже своей: лишать их голоса и навсегда отключать от сообщества.
roles-perm-manage-messages = Управление сообщениями
    .desc = Скрывать сообщения участников с ролями ниже своей.
roles-perm-pin = Закрепление сообщений
    .desc = Закреплять сообщения в канале, чтобы их видели все.
roles-perm-timeout = Тайм-аут для участников
    .desc = Ненадолго лишать голоса участников с ролями ниже своей.
roles-perm-manage-nicknames = Управление псевдонимами
    .desc = Менять псевдонимы участников с ролями ниже своей.
roles-perm-view-channels = Просмотр каналов
    .desc = Видеть каналы и читать написанное в них.
roles-perm-send = Отправка сообщений
    .desc = Писать в каналах.
roles-perm-threads = Отправка в ветках
    .desc = Отвечать в ветках.
roles-perm-attach = Прикрепление файлов
    .desc = Делиться изображениями, видео и файлами.
roles-perm-react = Добавление реакций
    .desc = Ставить реакции на сообщения.
roles-perm-history = Чтение истории сообщений
    .desc = Читать то, что было написано до того, как они увидели канал.
roles-perm-connect = Подключение
    .desc = Присоединяться к звонкам.
roles-perm-speak = Разговор
    .desc = Говорить в звонках.
roles-perm-video = Видео
    .desc = Показывать камеру или экран в звонках.
roles-perm-priority = Приоритетный голос
    .desc = Быть слышимым поверх других, пока говорит.
roles-perm-mute = Отключение микрофона участникам
    .desc = Отключать микрофон участникам с ролями ниже своей в звонках.
roles-perm-deafen = Отключение прослушивания участникам
    .desc = Отключать прослушивание участникам с ролями ниже своей в звонках.
roles-perm-move = Перемещение участников
    .desc = Перемещать участников с ролями ниже своей между звонками.
roles-perm-mention-everyone = Упоминание @everyone
    .desc = Уведомлять всех сразу и упоминать любую роль.
roles-perm-change-nickname = Смена псевдонима
    .desc = Выбирать, под каким именем они известны в этом сообществе.

## The groups the permissions are listed under

roles-group-community = Сообщество
roles-group-moderation = Модерация
roles-group-channels = Каналы
roles-group-voice = Голос
roles-group-chat = Чат

## The role list

roles-title = Роли
roles-loading = Загрузка...
roles-private-channel = приватный канал
roles-owner = Владелец
roles-none = Ролей пока нет. Создайте одну, чтобы начать выдавать участникам разрешения.
roles-unnamed = Роль без названия
roles-held = { $count ->
    [one] { $count } участник
    [few] { $count } участника
    [many] { $count } участников
   *[other] { $count } участника
}
roles-held-everyone = все участники
roles-upgrade-title = Доступны новые роли
roles-upgrade-text = @everyone, разрешения для каналов и голоса, а также роли, которые можно удалять. Все роли сохранятся, а приватные каналы сохранят список тех, кто может их читать.
roles-upgrade = Перейти
roles-create = Создать роль
roles-lede = Участники получают разрешения всех своих ролей. Роль может управлять только ролями ниже неё, поэтому порядок важен: перетаскивайте, чтобы расставить.
roles-count = { $max ->
    [one] { $count } из { $max } роли
    [few] { $count } из { $max } ролей
    [many] { $count } из { $max } ролей
   *[other] { $count } из { $max } ролей
}

## One role's pages

roles-back = Все роли
roles-everyone-lede = Что есть у каждого участника до любых ролей. Роль может это дополнить, но не отнять.
roles-custom-colour = Свой цвет
roles-preview-unnamed = новая роль
roles-new = Новая роль
roles-read-only = Эта роль находится на уровне вашей или выше, поэтому её можно просматривать, но не изменять.
roles-name = Название роли
roles-colour = Цвет роли
roles-display-separately = Показывать участников отдельно
    .desc = Перечислять участников этой роли под её названием в списке участников.
roles-mentionable = Разрешить всем упоминать эту роль
    .desc = Иначе её уведомляют только участники, которые могут упоминать @everyone.
roles-access = Доступ
roles-access-every-channel = Все каналы
roles-access-only = Только #{ $channel }
roles-access-hint = Роль, привязанная к приватному каналу, — это список доступа к нему: наличие роли позволяет читать там. После создания роли это изменить нельзя.
roles-access-scoped = Только #{ $channel }. Наличие этой роли позволяет читать этот канал.
roles-access-everywhere = Все каналы.
roles-permissions-lede = Включать можно только те разрешения, которые есть у вас самих.
roles-all-hold = Эта роль уже есть у всех.
roles-no-matches = Ничего не найдено.
roles-cancel = Отмена
roles-adding = Добавление...
roles-add = Добавить
roles-add-count = Добавить: { $count }
roles-nobody = Эта роль пока ни у кого нет.
roles-remove = Убрать из роли
roles-members = Участники
roles-add-members = Добавить участников
roles-delete = Удалить роль

## Deleting a role, and switching a community to the new roles

roles-new-name = новая роль
roles-this-role = эта роль
roles-delete-title = Удалить роль
roles-delete-text = { $holders ->
    [0] Удалить { $name }? Это нельзя отменить.
    [1] Удалить { $name }? Участник с этой ролью потеряет её разрешения. Это нельзя отменить.
    [one] Удалить { $name }? Участники с этой ролью ({ $holders }) потеряют её разрешения. Это нельзя отменить.
    [few] Удалить { $name }? Участники с этой ролью ({ $holders }) потеряют её разрешения. Это нельзя отменить.
    [many] Удалить { $name }? Участники с этой ролью ({ $holders }) потеряют её разрешения. Это нельзя отменить.
   *[other] Удалить { $name }? Участники с этой ролью ({ $holders }) потеряют её разрешения. Это нельзя отменить.
}
roles-switch-title = Перейти на новые роли
roles-switch-text = Добавляет @everyone, разрешения для каналов и удаление ролей. Все роли сохранятся. Участники со старой версией Vector сохранят роли, какими они были до перехода, и не увидят последующих изменений, пока не обновятся.
roles-switch = Перейти
roles-name-required = Роли нужно название
roles-change-failed = Не удалось изменить роли
roles-holders-failed = Не удалось изменить, у кого есть эта роль
