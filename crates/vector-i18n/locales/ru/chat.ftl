### ru: machine-drafted, awaiting review by native speakers.

day-today = Сегодня
day-yesterday = Вчера

typing-dm = Печатает...

typing-group = { $count ->
    [1] { $first } печатает...
    [2] { $first } и { $second } печатают...
    [3] { $first }, { $second } и { $third } печатают...
   *[other] Печатают несколько человек...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> печатает
    [2] <b>{ $first }</b> и <b>{ $second }</b> печатают
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> печатают
   *[other] Печатают несколько человек
}

hidden-blocked = Заблокированное сообщение
hidden-unauthorized = Автор без прав
hidden-no-send = Отправлено там, где нельзя писать
hidden-timed-out = Отправлено во время тайм-аута
hidden-blocked-run = { $count ->
    [one] { $count } заблокированное сообщение
    [few] { $count } заблокированных сообщения
    [many] { $count } заблокированных сообщений
   *[other] { $count } заблокированного сообщения
}
hidden-hide = { $what } · Скрыть

system-left = <b>{ $name }</b> больше не в чате
system-joined = <b>{ $name }</b> теперь в чате
system-joined-via = <b>{ $name }</b> теперь в чате по ссылке { $link }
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
    [1] <b>{ $name }</b>: изменены закреплённые
    [one] <b>{ $name }</b>: изменены закреплённые { $count } раз
    [few] <b>{ $name }</b>: изменены закреплённые { $count } раза
    [many] <b>{ $name }</b>: изменены закреплённые { $count } раз
   *[other] <b>{ $name }</b>: изменены закреплённые { $count } раза
}
system-timer-set = <b>{ $name }</b>: Таймер самоуничтожения — { $duration }
system-timer-off = <b>{ $name }</b>: Таймер самоуничтожения выключен
system-via-tip = Ссылка-приглашение от { $name }

compose-lock-blocked = Разблокируйте, чтобы отправлять сообщения
compose-lock-dissolved = Это сообщество распущено.
compose-lock-no-permission = Вы не можете отправлять сообщения в этот канал
compose-lock-key-pending = Ваш ключ для публикации здесь уже в пути
compose-lock-timed-out = У вас тайм-аут до { $until }

chat-end-blocked = Заблокировано: вы не получите от этого пользователя новых сообщений
chat-end-dissolved = Это сообщество распущено владельцем.
chat-end-dissolved-named = Сообщество «{ $name }» распущено владельцем.

wallpaper-remove-title = Убрать обои?
wallpaper-remove-text = Обои будут убраны, и вернётся тема по умолчанию. Это изменение синхронизируется с вашим собеседником и другими вашими устройствами.
wallpaper-uploading = Загрузка…
wallpaper-uploading-percent = Загрузка… { $percent }%

block-user-title = Заблокировать пользователя
block-user-text = Точно заблокировать этого пользователя? Вы больше не будете получать от него личные сообщения.

chat-notify-failed = Настройки уведомлений
chat-mute-failed = Отключение звука

unread-jump-syncing = Синхронизация…
unread-jump-syncing-percent = Синхронизация… { $percent }%
unread-jump-unreachable = Не удалось добраться до первого непрочитанного сообщения.

emoji-unavailable-title = Эмодзи недоступно
emoji-unavailable-text = Не удалось загрузить это эмодзи (возможно, хост не в сети или файл удалён).
emoji-unavailable-why = Не удалось загрузить это эмодзи ({ $why }).

block-user-done = Пользователь заблокирован
unblock-user-done = Пользователь разблокирован
unblock-user-title = Разблокировать пользователя
unblock-user-text = Точно разблокировать пользователя «{ $name }»?
request-accept-failed = Не удалось принять
wallpaper-remove-failed = Обои не убраны
wallpaper-processing = Обработка изображения...
wallpaper-bad-image = Не удалось использовать это изображение
wallpaper-edit-mode = Режим редактирования включён.
wallpaper-static-title = Только статичные обои
wallpaper-static-text = Обои в Vector не анимируются. Вместо изображения мы взяли его первый кадр.
wallpaper-hidden-title = Фоновые обои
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
history-loading = Загрузка прежних сообщений…
history-failed = Не удалось загрузить прежние сообщения
history-retry = Повторить
chat-unread-divider = Новые
chat-start-channel-title = Добро пожаловать в #{ $name }
chat-start-channel = Здесь начинается канал.
chat-start-channel-alone = Это самое начало канала, поздоровайтесь! 👋
chat-start-limited = Здесь начинается ваша история.
chat-start-notes = Здесь начинаются ваши заметки.
chat-start-dm = Здесь начинается ваша беседа.
unread-jump-lots = Очень много непрочитанного: продолжить загрузку?
unread-jump-count = { NUMBER($count) }+ новых сообщений

request-title = Запрос на переписку
request-load-pictures = Примите, чтобы загрузить медиа и профиль
request-load = Примите, чтобы загрузить медиа
request-block = Заблокировать
request-accept = Принять
emoji-why-cancelled = Отменено
emoji-why-not-found = Не найдено
emoji-why-invalid = Недопустимое изображение
emoji-why-too-large = Изображение слишком большое
emoji-why-no-cache = Нет папки кэша
emoji-why-bad-url = Недопустимый URL эмодзи
emoji-why-integrity = Изображение не прошло проверку целостности
wallpaper-blur = Размытие
wallpaper-brightness = Яркость

react-by-1 = реакция от { $a }
react-by-2 = реакция от { $a } и { $b }
react-by-3 = реакция от { $a }, { $b } и { $c }
react-by-more = { $count ->
    [one] реакция от { $a }, { $b }, { $c } и ещё { $count } человек
    [few] реакция от { $a }, { $b }, { $c } и ещё { $count } человека
    [many] реакция от { $a }, { $b }, { $c } и ещё { $count } человек
   *[other] реакция от { $a }, { $b }, { $c } и ещё { $count } человека
}
react-details = Подробности: правый клик

jump-present = К последним
jump-new = { $count ->
    [one] { $count } новое сообщение
    [few] { $count } новых сообщения
    [many] { $count } новых сообщений
   *[other] { $count } нового сообщения
}
jump-new-many = 99+ новых сообщений
share-choose-chat = Выберите чат, куда переслать
