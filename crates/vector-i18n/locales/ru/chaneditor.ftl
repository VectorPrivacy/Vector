### ru: machine-drafted, awaiting review by native speakers.

## Pages

channel-editor-page-overview = Обзор
channel-editor-page-permissions = Права

## Sections

channel-editor-section-name = Название
    .keys = название имя переименовать name rename title
channel-editor-section-topic = Тема
    .keys = тема описание о канале topic description about
channel-editor-section-view = Открывать как
    .keys = вид текст голос открытие view text voice opens
channel-editor-section-private = Приватность
    .keys = приватный приватность публичный скрытый ключ private privacy public hidden key
channel-editor-section-timer = Таймер самоуничтожения
    .keys = самоуничтожение таймер исчезающие удаление срок self destruct timer disappearing expire ephemeral delete
channel-editor-section-forum = Форум
    .keys = форум теги посты сортировка порядок закрыть неактивность ветки forum tags posts sort order lock inactivity threads
channel-editor-section-sync = Синхронизация с категорией
    .keys = синхронизация категория наследовать sync category inherit
channel-editor-section-lock = Режим блокировки
    .keys = блокировка закрыть спам только чтение объявления lock lockdown locked spam read only announcements
channel-editor-section-targets = Роли и участники
    .keys = роли участники все исключения кто roles members everyone overwrite who
channel-editor-section-perm-channel = Канал
    .keys = просмотр отправка ветки файлы реакции история управление сообщениями скрыть view send threads attach files reactions history manage messages hide
channel-editor-section-perm-voice = Голос
    .keys = подключение говорить видео приоритет мут отключить звук перемещение тайм-аут connect speak video priority mute deafen move timeout

## Permissions

channel-editor-perm-view = Просматривать канал
    .desc = Видеть канал и читать его. Вместе с этим правом выдаётся ключ приватного канала.
channel-editor-perm-send = Отправлять сообщения
    .desc = Писать в канале. Если выключить для @everyone, писать смогут только те, кому вы разрешите.
channel-editor-perm-threads = Отправлять сообщения в ветках
    .desc = Отвечать внутри ветки.
channel-editor-perm-attach = Прикреплять файлы
    .desc = Отправлять фото, видео и файлы.
channel-editor-perm-react = Добавлять реакции
    .desc = Реагировать на сообщения.
channel-editor-perm-history = Читать историю сообщений
    .desc = Читать то, что писали до получения доступа к каналу.
channel-editor-perm-manage = Управлять сообщениями
    .desc = Скрывать в этом канале сообщения участников ниже по роли.
channel-editor-perm-manage-threads = Управлять ветками
    .desc = Закрывать посты, менять заголовок и теги любого поста.
channel-editor-perm-connect = Подключаться
    .desc = Входить в звонок канала.
channel-editor-perm-speak = Говорить
    .desc = Говорить в звонке.
channel-editor-perm-video = Видео
    .desc = Показывать камеру или экран.
channel-editor-perm-priority = Приоритетный режим речи
    .desc = Во время речи остальных слышно тише.
channel-editor-perm-mute = Выключать микрофон участникам
    .desc = Выключать другим микрофон в звонке.
channel-editor-perm-deafen = Отключать звук участникам
    .desc = Отключать другим звук звонка.
channel-editor-perm-move = Перемещать участников
    .desc = Перемещать других из звонка в звонок.
channel-editor-perm-timeout = Давать тайм-аут участникам
    .desc = Давать тайм-аут участникам ниже по роли.
channel-editor-perm-closed = Приватный канал открыт только для ролей и участников, которым вы разрешили.
channel-editor-perm-hides-only = Это только скрывает канал. Участники по-прежнему могут читать публичный канал: сделайте его приватным, чтобы закрыть им доступ.
channel-editor-perm-locks = Канал станет приватным: то, что напишут с этого момента, смогут читать только роли и участники, которым вы разрешили.

## Overview

channel-editor-view-chat = Чат
    .desc = Сначала сообщения.
channel-editor-view-voice = Голос
    .desc = Открывает звонок, чат рядом.
channel-editor-view-forum = Форум
    .desc = Посты с заголовками, у каждого свои комментарии.
channel-editor-category-name = Название категории
channel-editor-channel-name = Название канала
channel-editor-topic-hint = О чём этот канал
channel-editor-timer-lede = Новые сообщения будут удаляться у всех через это время: и на устройствах, и на релеях. Участники могут выбрать для своих сообщений таймер покороче. Уже отправленных сообщений это не касается.
channel-editor-timer-lede-category = Новые сообщения в каналах этой категории будут удаляться у всех через это время, если у канала нет своего таймера.
channel-editor-timer-inherit = Категория ({ $duration })
channel-editor-timer-inherit-off = Категория (выкл.)
channel-editor-timer-off = Выкл.
channel-editor-opens-as-lede = В каком виде канал открывается у участников. На права это не влияет.
channel-editor-private = Приватный канал
channel-editor-private-voice = Зайти могут только участники и роли, которым вы дали доступ.
channel-editor-private-text = Канал видят только участники и роли, которым вы дали доступ.

## Permissions page

channel-editor-loading = Загрузка…
channel-editor-needs-manage-roles = Чтобы менять права, нужно право «Управлять ролями».
channel-editor-not-activated = Права для каналов работают с новыми ролями. Перейти на них можно в настройках сообщества, в разделе «Роли».
channel-editor-synced = У канала те же права, что у категории. Меняйте их в категории или отключите синхронизацию, чтобы задать свои.
channel-editor-synced-held = У канала те же права, что у категории. Меняйте их в категории или отключите синхронизацию, чтобы задать свои. При отключении изменятся правила выше ваших ролей, поэтому это может сделать только тот, кто выше вас.
channel-editor-own = У канала свои права.
channel-editor-own-held = У канала свои права. Синхронизация заменит правила выше ваших ролей, поэтому включить её может только тот, кто выше вас.
channel-editor-stop-sync = Отключить синхронизацию
channel-editor-sync = Синхронизировать с категорией
channel-editor-locked = Закрыто. Писать, ставить реакции и заходить в звонки могут только те роли и участники, которым вы разрешили.
channel-editor-lock-note = Писать, ставить реакции и заходить в звонки смогут только те роли и участники, которым вы разрешили. Сообщения остальных никто не увидит.
channel-editor-unlock = Снять блокировку
channel-editor-lock-category = Закрыть категорию
channel-editor-lock-channel = Закрыть канал
channel-editor-add = Добавить
channel-editor-no-rules = правил пока нет
channel-editor-cant-change = Вы не можете менять эти правила
channel-editor-category-targets = Эти правила действуют в каналах, синхронизированных с этой категорией.
channel-editor-targets = Выберите, для кого задать правила. Для остальных действуют их обычные права в сообществе.
channel-editor-for = для: { $target }
channel-editor-roles = Роли
channel-editor-members = Участники
channel-editor-search-more = Остальных ({ $count }) можно найти через поиск.
channel-editor-no-match = По запросу «{ $query }» никого нет.
channel-editor-deleted-role = Удалённая роль
channel-editor-why-support = В этих правилах есть права, которых нет у ваших ролей, поэтому менять их может только тот, кто выше вас.
channel-editor-why-everyone = Чтобы менять @everyone здесь, одной из ваших ролей нужно право «Управлять ролями».
channel-editor-why-self = Это правила для вас самих, поэтому менять их может только тот, кто выше вас.
channel-editor-why-member = Роль этого участника не ниже вашей, поэтому его правила видны, но изменить их нельзя.
channel-editor-why-role = Эта роль не ниже вашей, поэтому её правила видны, но изменить их нельзя.

## The save bar and the footer

channel-editor-saving = Сохранение…
channel-editor-save-first = Сначала сохраните или сбросьте правила для: { $target }
channel-editor-save-first-unnamed = Сначала сохраните или сбросьте эти правила
channel-editor-save-before-closing = Прежде чем закрыть, сохраните или сбросьте изменения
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
channel-editor-delete-category-text = Удалить <b>{ $name }</b>? Каналы останутся, но без категории.
channel-editor-delete-text-channel-text = Удалить <b>#{ $name }</b>? Канал исчезнет у всех вместе с сообщениями и файлами.
channel-editor-delete-voice-channel-text = Удалить <b>{ $name }</b>? Канал исчезнет у всех вместе с сообщениями и файлами.
channel-editor-delete-category-failed = Не удалось удалить категорию
channel-editor-delete-channel-failed = Не удалось удалить канал
