### ru: machine-drafted, awaiting review by native speakers.

day-today = Сегодня
day-yesterday = Вчера

typing-dm = Печатает…

typing-group = { $count ->
    [1] { $first } печатает…
    [2] { $first } и { $second } печатают…
    [3] { $first }, { $second } и { $third } печатают…
   *[other] Печатают несколько человек…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> печатает
    [2] <b>{ $first }</b> и <b>{ $second }</b> печатают
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> печатают
    [one] { $count } человек печатает
    [few] { $count } человека печатают
    [many] { $count } человек печатают
   *[other] { $count } человека печатают
}
doing-recording = <b>{ $name }</b> записывает голосовое сообщение
doing-recording-short = <b>{ $name }</b> записывает
doing-sending-file = <b>{ $name }</b> отправляет файл
doing-sending-image = <b>{ $name }</b> отправляет картинку
doing-sending-video = <b>{ $name }</b> отправляет видео
doing-sending-audio = <b>{ $name }</b> отправляет аудиофайл
doing-sending-voice = <b>{ $name }</b> отправляет голосовое сообщение
doing-and-others = { $said }, { $count ->
    [one] ещё { $count } человек печатает
    [few] ещё { $count } человека печатают
    [many] ещё { $count } человек печатают
   *[other] ещё { $count } человека печатают
}
doing-as-yapping = <b>{ $name }</b> тараторит
doing-as-scribing = <b>{ $name }</b> скрипит пером
doing-as-pondering = <b>{ $name }</b> размышляет
doing-as-waffling = <b>{ $name }</b> льёт воду
doing-as-spilling-tea = <b>{ $name }</b> несёт сплетни
doing-as-ranting = <b>{ $name }</b> бушует
doing-as-cooking = <b>{ $name }</b> что-то варит
doing-as-scheming = <b>{ $name }</b> плетёт интриги
doing-as-strongly-debating = <b>{ $name }</b> яростно спорит
doing-as-daydreaming = <b>{ $name }</b> витает в облаках
doing-as-overthinking = <b>{ $name }</b> накручивает себя
doing-as-typing-with-paws = <b>{ $name }</b> печатает лапками
doing-words-typing = печатает
doing-words-yapping = тараторит
doing-words-scribing = скрипит пером
doing-words-pondering = размышляет
doing-words-waffling = льёт воду
doing-words-spilling-tea = несёт сплетни
doing-words-ranting = бушует
doing-words-cooking = что-то варит
doing-words-scheming = плетёт интриги
doing-words-strongly-debating = яростно спорит
doing-words-daydreaming = витает в облаках
doing-words-overthinking = накручивает себя
doing-words-typing-with-paws = печатает лапками
doing-own-hint = замышляет месть
doing-preview-recording = Записывает голосовое сообщение…
doing-preview-file = Отправляет файл…
doing-preview-image = Отправляет картинку…
doing-preview-video = Отправляет видео…
doing-preview-audio = Отправляет аудиофайл…
doing-preview-voice = Отправляет голосовое сообщение…

hidden-blocked = Заблокированное сообщение
hidden-unauthorized = Автор без прав на отправку
hidden-no-send = Отправлено туда, где писать нельзя
hidden-timed-out = Отправлено во время тайм-аута
hidden-blocked-run = { $count ->
    [one] { $count } заблокированное сообщение
    [few] { $count } заблокированных сообщения
    [many] { $count } заблокированных сообщений
   *[other] { $count } заблокированного сообщения
}
hidden-hide = { $what } · Скрыть

system-left = <b>{ $name }</b> больше не с нами
system-joined = <b>{ $name }</b> теперь с нами
system-joined-via = <b>{ $name }</b> теперь с нами. Ссылка: { $link }
system-removed = Исключён участник: <b>{ $name }</b>
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b>: обои изменены
    [one] <b>{ $name }</b>: обои изменены { $count } раз
    [few] <b>{ $name }</b>: обои изменены { $count } раза
    [many] <b>{ $name }</b>: обои изменены { $count } раз
   *[other] <b>{ $name }</b>: обои изменены { $count } раза
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b>: обои убраны
    [one] <b>{ $name }</b>: обои убраны { $count } раз
    [few] <b>{ $name }</b>: обои убраны { $count } раза
    [many] <b>{ $name }</b>: обои убраны { $count } раз
   *[other] <b>{ $name }</b>: обои убраны { $count } раза
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b>: изменён список закреплённых
    [one] <b>{ $name }</b>: список закреплённых изменён { $count } раз
    [few] <b>{ $name }</b>: список закреплённых изменён { $count } раза
    [many] <b>{ $name }</b>: список закреплённых изменён { $count } раз
   *[other] <b>{ $name }</b>: список закреплённых изменён { $count } раза
}
system-hide-title = { $count ->
    [1] Скрыть это системное сообщение?
    [one] Скрыть эти { $count } системное сообщение?
    [few] Скрыть эти { $count } системных сообщения?
    [many] Скрыть эти { $count } системных сообщений?
   *[other] Скрыть эти { $count } системного сообщения?
}
system-hide-text = { $count ->
    [1] Это системное сообщение навсегда скроется у всех в сообществе. Отменить это нельзя.
    [one] Эти системные сообщения навсегда скроются у всех в сообществе. Отменить это нельзя.
    [few] Эти системные сообщения навсегда скроются у всех в сообществе. Отменить это нельзя.
    [many] Эти системные сообщения навсегда скроются у всех в сообществе. Отменить это нельзя.
   *[other] Эти системные сообщения навсегда скроются у всех в сообществе. Отменить это нельзя.
}
system-timer-set = <b>{ $name }</b>: таймер самоуничтожения, { $duration }
system-timer-off = <b>{ $name }</b>: таймер самоуничтожения выключен
system-via-tip = Ссылка-приглашение от { $name }

compose-lock-blocked = Разблокируйте, чтобы написать
compose-lock-dissolved = Это сообщество распущено.
compose-lock-no-permission = Вы не можете писать в этот канал
compose-lock-key-pending = Ключ, с которым вы сможете здесь писать, скоро придёт
compose-lock-timed-out = У вас тайм-аут до { $until }

chat-end-blocked = Заблокировано: новые сообщения от этого пользователя не придут
chat-end-dissolved = Это сообщество распущено владельцем.
chat-end-dissolved-named = Сообщество «{ $name }» распущено владельцем.

wallpaper-remove-title = Убрать обои?
wallpaper-remove-text = Обои будут убраны, вернётся обычный фон темы. Это увидит и ваш собеседник, и вы на других своих устройствах.
wallpaper-uploading = Загрузка…
wallpaper-uploading-percent = Загрузка… { $percent }%

block-user-title = Заблокировать пользователя
block-user-text = Точно заблокировать? Личные сообщения от этого пользователя приходить не будут.

chat-notify-failed = Настройки уведомлений
chat-mute-failed = Без звука

unread-jump-syncing = Синхронизация…
unread-jump-syncing-percent = Синхронизация… { $percent }%
unread-jump-unreachable = Не удалось перейти к первому непрочитанному сообщению.

emoji-unavailable-title = Эмодзи недоступно
emoji-unavailable-text = Не удалось загрузить это эмодзи (сервер недоступен или файл удалён).
emoji-unavailable-why = Не удалось загрузить это эмодзи ({ $why }).

block-user-done = Пользователь заблокирован
unblock-user-done = Пользователь разблокирован
unblock-user-title = Разблокировать пользователя
unblock-user-text = Точно разблокировать { $name }?
request-accept-failed = Не удалось принять
wallpaper-remove-failed = Обои не удалось убрать
self-destruct-share-failed = Таймер самоуничтожения не изменился
self-destruct-unshared = Последнее сообщение от { $name } не исчезнет. Возможно, приложение собеседника ещё не поддерживает общий таймер.
wallpaper-processing = Обработка изображения…
wallpaper-bad-image = Не удалось использовать это изображение
wallpaper-edit-mode = Режим редактирования включён.
wallpaper-static-title = Только неподвижные обои
wallpaper-static-text = Обои в Vector не бывают анимированными. Мы взяли первый кадр вашей картинки.
wallpaper-hidden-title = Обои чата
wallpaper-hidden-text = Обои установлены. Чтобы увидеть их, включите <b>Настройки → Отображение → Фоновые обои</b>.
wallpaper-not-sent = Обои не отправлены

chat-notes = Заметки
chat-notes-subtitle = Зашифрованные заметки для себя
chat-call = Звонок
chat-options = Параметры чата
chat-menu-self-destruct = Таймер самоуничтожения
chat-menu-auto-translate = Автоперевод
chat-menu-edit-channel = Изменить канал
chat-menu-wallpaper-change = Сменить обои
chat-menu-wallpaper-remove = Убрать обои

self-destruct-permanent = Навсегда
self-destruct-channel = Таймер канала ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } год
    [few] { $count } года
    [many] { $count } лет
   *[other] { $count } года
}
self-destruct-weeks = { $count ->
    [one] { $count } неделя
    [few] { $count } недели
    [many] { $count } недель
   *[other] { $count } недели
}
self-destruct-days = { $count ->
    [one] { $count } день
    [few] { $count } дня
    [many] { $count } дней
   *[other] { $count } дня
}
self-destruct-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
    [many] { $count } часов
   *[other] { $count } часа
}
self-destruct-minutes = { $count ->
    [one] { $count } минута
    [few] { $count } минуты
    [many] { $count } минут
   *[other] { $count } минуты
}
self-destruct-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}

chat-timeline = Сообщения
day-divider = <b>{ $day }</b>, { $time }
history-loading = Загрузка старых сообщений…
history-failed = Не удалось загрузить старые сообщения
history-retry = Повторить
chat-unread-divider = Новые
chat-start-channel-title = Добро пожаловать в #{ $name }
chat-start-channel = Здесь начинается этот канал.
chat-start-channel-alone = Это самое начало канала. Поздоровайтесь! 👋
chat-start-limited = Здесь начинается ваша история.
chat-start-notes = Здесь начинаются ваши заметки.
chat-start-dm = Здесь начинается ваша переписка.
unread-jump-lots = Непрочитанного очень много. Загружать дальше?
unread-jump-count = { NUMBER($count) }+ новых сообщений

request-title = Запрос на переписку
request-load-pictures = Примите запрос, чтобы увидеть медиа и профиль
request-load = Примите запрос, чтобы увидеть медиа
request-block = Заблокировать
request-accept = Принять
emoji-why-cancelled = Отменено
emoji-why-not-found = Не найдено
emoji-why-invalid = Не удалось открыть изображение
emoji-why-too-large = Изображение слишком большое
emoji-why-no-cache = Папка кэша не найдена
emoji-why-bad-url = Неверный адрес эмодзи
emoji-why-integrity = Изображение повреждено
wallpaper-blur = Размытие
wallpaper-brightness = Яркость

react-by-1 = реакция: { $a }
react-by-2 = реакция: { $a } и { $b }
react-by-3 = реакция: { $a }, { $b } и { $c }
react-by-more = { $count ->
    [one] реакция: { $a }, { $b }, { $c } и ещё { $count } человек
    [few] реакция: { $a }, { $b }, { $c } и ещё { $count } человека
    [many] реакция: { $a }, { $b }, { $c } и ещё { $count } человек
   *[other] реакция: { $a }, { $b }, { $c } и ещё { $count } человека
}
react-details = Подробнее: правая кнопка мыши

jump-present = К последним
jump-new = { $count ->
    [one] { $count } новое сообщение
    [few] { $count } новых сообщения
    [many] { $count } новых сообщений
   *[other] { $count } нового сообщения
}
jump-new-many = 99+ новых сообщений
share-choose-chat = Куда переслать?
