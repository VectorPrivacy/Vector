### ru: machine-drafted, awaiting review by native speakers.

## Pages

channel-editor-page-overview = Обзор
channel-editor-page-permissions = Права

## Sections

channel-editor-section-name = Название
    .keys = название имя переименовать name rename title
channel-editor-section-topic = Тема
    .keys = тема описание о канале topic description about
channel-editor-section-view = Вид канала
    .keys = вид текст голос открытие view text voice opens
channel-editor-section-private = Приватность
    .keys = приватный приватность публичный скрытый ключ private privacy public hidden key
channel-editor-section-timer = Таймер самоуничтожения
    .keys = самоуничтожение таймер исчезающие удаление срок self destruct timer disappearing expire ephemeral delete
channel-editor-section-sync = Синхронизация с категорией
    .keys = синхронизация категория наследовать sync category inherit
channel-editor-section-lock = Блокировка
    .keys = блокировка заблокирован спам только чтение объявления lock lockdown locked spam read only announcements
channel-editor-section-targets = Роли и участники
    .keys = роли участники все исключения кто roles members everyone overwrite who
channel-editor-section-perm-channel = Канал
    .keys = просмотр отправка ветки файлы реакции история управление сообщениями скрыть view send threads attach files reactions history manage messages hide
channel-editor-section-perm-voice = Голос
    .keys = подключение говорить видео приоритет мут отключить звук перемещение тайм-аут connect speak video priority mute deafen move timeout

## Permissions

channel-editor-perm-view = Просмотр канала
    .desc = Видеть канал и читать его. Ключ приватного канала выдаётся вместе с этим правом.
channel-editor-perm-send = Отправка сообщений
    .desc = Писать здесь. Если право отключено для @everyone, писать смогут только те, кому вы разрешите.
channel-editor-perm-threads = Отправка в ветках
    .desc = Отвечать внутри ветки.
channel-editor-perm-attach = Прикрепление файлов
    .desc = Делиться изображениями, видео и файлами.
channel-editor-perm-react = Добавление реакций
    .desc = Реагировать на сообщения.
channel-editor-perm-history = Чтение истории сообщений
    .desc = Читать то, что было написано до того, как канал стал виден.
channel-editor-perm-manage = Управление сообщениями
    .desc = Скрывать здесь сообщения участников, стоящих ниже.
channel-editor-perm-connect = Подключение
    .desc = Присоединяться к звонку канала.
channel-editor-perm-speak = Говорить
    .desc = Быть слышимым в звонке.
channel-editor-perm-video = Видео
    .desc = Показывать камеру или экран.
channel-editor-perm-priority = Приоритетный голос
    .desc = Приглушать остальных во время речи.
channel-editor-perm-mute = Отключение микрофона участникам
    .desc = Отключать микрофон другим в звонке.
channel-editor-perm-deafen = Отключение прослушивания участникам
    .desc = Не давать другим слышать звонок.
channel-editor-perm-move = Перемещение участников
    .desc = Перемещать других между звонками.
channel-editor-perm-timeout = Тайм-аут участникам
    .desc = Выдавать тайм-аут участникам, стоящим ниже.
channel-editor-perm-closed = Приватный канал открыт только для ролей и участников, которым вы разрешили.

## Overview

channel-editor-view-chat = Текст
    .desc = Сначала сообщения.
channel-editor-view-voice = Голос
    .desc = Открывает звонок, а чат рядом.
channel-editor-category-name = Название категории
channel-editor-channel-name = Название канала
channel-editor-topic-hint = Для чего этот канал
channel-editor-timer-lede = Новые сообщения здесь удаляются у всех по истечении этого срока, на всех устройствах и релеях. Участники могут выбрать более короткий таймер для своих сообщений. Изменения касаются только новых сообщений.
channel-editor-timer-lede-category = Новые сообщения в каналах этой категории удаляются у всех по истечении этого срока, если канал не задаёт свой.
channel-editor-timer-inherit = Категория ({ $duration })
channel-editor-timer-inherit-off = Категория (выкл.)
channel-editor-timer-off = Выкл.
channel-editor-opens-as-lede = Как клиент участника открывает канал. Это не меняет того, кто что может делать.
channel-editor-private = Приватный канал
channel-editor-private-voice = Присоединиться могут только участники и роли, которых вы впустили.
channel-editor-private-text = Увидеть его могут только участники и роли, которых вы впустили.

## Permissions page

channel-editor-loading = Загрузка…
channel-editor-needs-manage-roles = Чтобы менять здесь права, нужно право «Управление ролями».
channel-editor-not-activated = Права каналов появляются вместе с новыми ролями. Переключитесь на них в настройках сообщества, в разделе «Роли».
channel-editor-synced = Этот канал использует права своей категории. Меняйте их в категории или отключите синхронизацию, чтобы задать свои.
channel-editor-synced-held = Этот канал использует права своей категории. Меняйте их в категории или отключите синхронизацию, чтобы задать свои. Отключение изменит правила, заданные выше ваших ролей, поэтому это может сделать только тот, кто выше вас.
channel-editor-own = Этот канал задаёт собственные права.
channel-editor-own-held = Этот канал задаёт собственные права. Синхронизация заменит правила, заданные выше ваших ролей, поэтому это может сделать только тот, кто выше вас.
channel-editor-stop-sync = Отключить синхронизацию
channel-editor-sync = Синхронизировать с категорией
channel-editor-locked = Заблокировано. Писать, реагировать и присоединяться к звонкам здесь могут только роли и участники, которым вы разрешили.
channel-editor-lock-note = Писать, реагировать и присоединяться к звонкам могут только роли и участники, которым вы разрешили, а всё, что отправят остальные, не дойдёт до читателей.
channel-editor-unlock = Разблокировать
channel-editor-lock-category = Заблокировать категорию
channel-editor-lock-channel = Заблокировать канал
channel-editor-add = Добавить
channel-editor-no-rules = правил пока нет
channel-editor-cant-change = Вы не можете менять эти правила
channel-editor-category-targets = Каналы, синхронизированные с этой категорией, следуют этим правилам.
channel-editor-targets = Выберите, для кого задать правила. Всё нетронутое следует тому, что у них есть в сообществе.
channel-editor-for = для: { $target }
channel-editor-roles = Роли
channel-editor-members = Участники
channel-editor-search-more = Найдите остальных ({ $count }) через поиск.
channel-editor-no-match = Никто не подходит под «{ $query }».
channel-editor-deleted-role = Удалённая роль
channel-editor-why-support = Её правила здесь включают права, которых нет у ваших ролей, поэтому менять их может только тот, кто выше вас.
channel-editor-why-everyone = Чтобы менять @everyone здесь, одной из ваших ролей нужно право «Управление ролями».
channel-editor-why-self = Это ваши собственные правила здесь, поэтому менять их может только тот, кто выше вас.
channel-editor-why-member = У этого участника роль на вашем уровне или выше, поэтому вы видите его правила здесь, но не можете их менять.
channel-editor-why-role = Эта роль на вашем уровне или выше, поэтому вы видите её правила здесь, но не можете их менять.

## The save bar and the footer

channel-editor-saving = Сохранение…
channel-editor-save-first = Сначала сохраните или сбросьте правила для: { $target }
channel-editor-save-first-unnamed = Сначала сохраните или сбросьте правила для этого объекта
channel-editor-save-before-closing = Сохраните или сбросьте изменения перед закрытием
channel-editor-unsaved = Есть несохранённые изменения
channel-editor-reset = Сбросить
channel-editor-save = Сохранить
channel-editor-category = Категория
channel-editor-channel = Канал
channel-editor-delete-category = Удалить категорию
channel-editor-delete-channel = Удалить канал

## Placeholders

channel-editor-topic-placeholder = Показывается вверху канала
channel-editor-find-target = Найти роль или участника

## Deleting

channel-editor-delete-category-title = Удаление категории
channel-editor-delete-channel-title = Удаление канала
channel-editor-delete-category-text = Удалить <b>{ $name }</b>? Её каналы останутся без категории.
channel-editor-delete-text-channel-text = Удалить <b>#{ $name }</b>? Он будет удалён у всех вместе со всеми сообщениями и файлами.
channel-editor-delete-voice-channel-text = Удалить <b>{ $name }</b>? Он будет удалён у всех вместе со всеми сообщениями и файлами.
channel-editor-delete-category-failed = Не удалось удалить категорию
channel-editor-delete-channel-failed = Не удалось удалить канал
