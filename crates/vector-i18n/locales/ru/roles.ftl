### ru: machine-drafted, awaiting review by native speakers.

## Sections

roles-section-role-list = Список ролей
    .keys = роли список ролей порядок ранг создать права разрешения roles role list order rank create permissions
roles-section-everyone-permissions = Разрешения
    .keys = все everyone роль права разрешения бан исключить управление permissions ban kick manage
roles-section-role-display = Внешний вид
    .keys = роль название цвет доступ канал область role name colour color access channel scope
roles-section-role-permissions = Разрешения
    .keys = роль права разрешения бан исключить управление role permissions ban kick manage
roles-section-role-members = Участники
    .keys = роль участники у кого есть назначить выдать role members holders assign give

## Permissions a role can hold

roles-perm-manage-community = Управлять сообществом
    .desc = Менять название, значок и описание сообщества.
roles-perm-manage-channels = Управлять каналами
    .desc = Создавать, переименовывать и удалять каналы.
roles-perm-manage-roles = Управлять ролями
    .desc = Создавать и менять роли ниже своей и выдавать их участникам.
roles-perm-create-invites = Создавать приглашения
    .desc = Создавать ссылки-приглашения и приглашать людей лично.
roles-perm-view-audit-log = Просматривать журнал действий
    .desc = Видеть, что делали модераторы и администраторы.
roles-perm-kick = Исключать участников
    .desc = Исключать участников ниже по роли. Исключённые могут вернуться.
roles-perm-ban = Банить участников
    .desc = Банить участников ниже по роли: они навсегда теряют доступ и не могут писать.
roles-perm-manage-messages = Управлять сообщениями
    .desc = Скрывать сообщения участников ниже по роли.
roles-perm-pin = Закреплять сообщения
    .desc = Закреплять сообщения в канале, чтобы их видели все.
roles-perm-manage-threads = Управлять ветками
    .desc = Закрывать посты, менять заголовок и теги любого поста.
roles-perm-timeout = Давать тайм-аут участникам
    .desc = На время запрещать писать участникам ниже по роли.
roles-perm-manage-nicknames = Управлять никами
    .desc = Менять ники участникам ниже по роли.
roles-perm-view-channels = Просматривать каналы
    .desc = Видеть каналы и читать их.
roles-perm-view-channels-locks = Пока выключено, каналы становятся приватными: читать их могут только роли и участники, которым это разрешено в канале.
roles-perm-send = Отправлять сообщения
    .desc = Писать в каналах.
roles-perm-threads = Отправлять сообщения в ветках
    .desc = Отвечать в ветках.
roles-perm-attach = Прикреплять файлы
    .desc = Отправлять фото, видео и файлы.
roles-perm-react = Добавлять реакции
    .desc = Ставить реакции на сообщения.
roles-perm-history = Читать историю сообщений
    .desc = Читать то, что писали до получения доступа к каналу.
roles-perm-connect = Подключаться
    .desc = Заходить в звонки.
roles-perm-speak = Говорить
    .desc = Говорить в звонках.
roles-perm-video = Видео
    .desc = Показывать камеру или экран в звонках.
roles-perm-priority = Приоритетный режим речи
    .desc = Во время речи остальных слышно тише.
roles-perm-mute = Выключать микрофон участникам
    .desc = Выключать микрофон в звонках участникам ниже по роли.
roles-perm-deafen = Отключать звук участникам
    .desc = Отключать звук в звонках участникам ниже по роли.
roles-perm-move = Перемещать участников
    .desc = Перемещать участников ниже по роли из звонка в звонок.
roles-perm-mention-everyone = Упоминать @everyone
    .desc = Отправлять уведомление сразу всем и упоминать любую роль.
roles-perm-change-nickname = Менять свой ник
    .desc = Выбирать себе имя в этом сообществе.

## The groups the permissions are listed under

roles-group-community = Сообщество
roles-group-moderation = Модерация
roles-group-channels = Каналы
roles-group-voice = Голос
roles-group-chat = Чат

## The role list

roles-title = Роли
roles-loading = Загрузка…
roles-private-channel = приватный канал
roles-owner = Владелец
roles-none = Ролей пока нет. Создайте первую и раздайте участникам права.
roles-unnamed = Роль без названия
roles-held = { $count ->
    [one] { $count } участник
    [few] { $count } участника
    [many] { $count } участников
   *[other] { $count } участника
}
roles-held-everyone = все участники
roles-upgrade-title = Появились новые роли
roles-upgrade-text = @everyone, права для отдельных каналов и звонков, роли, которые можно удалять. Все нынешние роли останутся, и приватные каналы будут читать те же люди.
roles-upgrade = Перейти
roles-create = Создать роль
roles-lede = Участник получает права всех своих ролей. Роль управляет только теми, что ниже неё, поэтому порядок важен. Чтобы его изменить, перетащите роль.
roles-count = { $max ->
    [one] { $count } из { $max } роли
    [few] { $count } из { $max } ролей
    [many] { $count } из { $max } ролей
   *[other] { $count } из { $max } ролей
}

## One role's pages

roles-back = Все роли
roles-everyone-lede = Что можно любому участнику, даже без ролей. Роль может добавить права, но не забрать их.
roles-custom-colour = Свой цвет
roles-preview-unnamed = новая роль
roles-new = Новая роль
roles-read-only = Эта роль не ниже вашей, поэтому её можно посмотреть, но не изменить.
roles-name = Название роли
roles-colour = Цвет роли
roles-display-separately = Показывать участников отдельно
    .desc = Участники с этой ролью будут в списке отдельной группой под её названием.
roles-mentionable = Разрешить всем упоминать эту роль
    .desc = Иначе позвать её смогут только те, кому можно упоминать @everyone.
roles-access = Доступ
roles-access-every-channel = Все каналы
roles-access-only = Только #{ $channel }
roles-access-hint = Роль приватного канала — это список тех, кому он открыт: читать его могут только участники с этой ролью. Потом это не изменить.
roles-access-scoped = Только #{ $channel }. Читать этот канал могут участники с этой ролью.
roles-access-everywhere = Все каналы.
roles-permissions-lede = Включить можно только те права, которые есть у вас.
roles-all-hold = Эта роль уже есть у всех.
roles-no-matches = Ничего не найдено.
roles-cancel = Отмена
roles-adding = Добавляем…
roles-add = Добавить
roles-add-count = Добавить: { $count }
roles-nobody = Этой роли пока ни у кого нет.
roles-remove = Забрать роль
roles-members = Участники
roles-add-members = Добавить участников
roles-delete = Удалить роль

## Deleting a role, and switching a community to the new roles

roles-new-name = новая роль
roles-this-role = эта роль
roles-delete-title = Удалить роль
roles-delete-text = { $holders ->
    [0] Удалить роль { $name }? Отменить это нельзя.
    [1] Удалить роль { $name }? Участник с этой ролью потеряет её права. Отменить это нельзя.
    [one] Удалить роль { $name }? Участники с этой ролью ({ $holders }) потеряют её права. Отменить это нельзя.
    [few] Удалить роль { $name }? Участники с этой ролью ({ $holders }) потеряют её права. Отменить это нельзя.
    [many] Удалить роль { $name }? Участники с этой ролью ({ $holders }) потеряют её права. Отменить это нельзя.
   *[other] Удалить роль { $name }? Участники с этой ролью ({ $holders }) потеряют её права. Отменить это нельзя.
}
roles-switch-title = Перейти на новые роли
roles-switch-text = Появятся @everyone, права для отдельных каналов и удаление ролей. Все нынешние роли останутся. У тех, кто ещё не обновил Vector, роли останутся такими, как были до перехода, а новые изменения они увидят только после обновления.
roles-switch = Перейти
roles-name-required = Дайте роли название
roles-change-failed = Не удалось изменить роли
roles-holders-failed = Не удалось изменить, у кого есть эта роль
