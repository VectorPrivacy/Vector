day-today = Днес
day-yesterday = Вчера

typing-dm = Пише...

typing-group = { $count ->
    [1] { $first } пише...
    [2] { $first } и { $second } пишат...
    [3] { $first }, { $second } и { $third } пишат...
   *[other] Няколко души пишат...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> пише
    [2] <b>{ $first }</b> и <b>{ $second }</b> пишат
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> пишат
   *[other] { $count } души пишат
}
doing-recording = <b>{ $name }</b> записва гласово съобщение
doing-recording-short = <b>{ $name }</b> записва
doing-sending-file = <b>{ $name }</b> изпраща файл
doing-sending-image = <b>{ $name }</b> изпраща снимка
doing-sending-video = <b>{ $name }</b> изпраща видео
doing-sending-audio = <b>{ $name }</b> изпраща аудиофайл
doing-sending-voice = <b>{ $name }</b> изпраща гласово съобщение
doing-and-others = { $said }, { $count ->
    [one] още { $count } пише
   *[other] още { $count } пишат
}
doing-as-yapping = <b>{ $name }</b> дрънка
doing-as-scribing = <b>{ $name }</b> драска
doing-as-pondering = <b>{ $name }</b> умува
doing-as-waffling = <b>{ $name }</b> плещи
doing-as-spilling-tea = <b>{ $name }</b> разнася клюки
doing-as-ranting = <b>{ $name }</b> се жалва
doing-as-cooking = <b>{ $name }</b> готви нещо
doing-as-scheming = <b>{ $name }</b> крои планове
doing-as-strongly-debating = <b>{ $name }</b> спори яко
doing-as-daydreaming = <b>{ $name }</b> мечтае
doing-as-overthinking = <b>{ $name }</b> премисля всичко
doing-as-typing-with-paws = <b>{ $name }</b> пише с лапи
doing-words-typing = пише
doing-words-yapping = дрънка
doing-words-scribing = драска
doing-words-pondering = умува
doing-words-waffling = плещи
doing-words-spilling-tea = разнася клюки
doing-words-ranting = се жалва
doing-words-cooking = готви нещо
doing-words-scheming = крои планове
doing-words-strongly-debating = спори яко
doing-words-daydreaming = мечтае
doing-words-overthinking = премисля всичко
doing-words-typing-with-paws = пише с лапи
doing-own-hint = крои отмъщение
doing-preview-recording = Записва гласово съобщение...
doing-preview-file = Изпраща файл...
doing-preview-image = Изпраща снимка...
doing-preview-video = Изпраща видео...
doing-preview-audio = Изпраща аудиофайл...
doing-preview-voice = Изпраща гласово съобщение...

hidden-blocked = Блокирано съобщение
hidden-unauthorized = Неоправомощен автор
hidden-no-send = Публикувано без право на писане
hidden-timed-out = Изпратено по време на ограничение
hidden-blocked-run = { $count ->
    [one] { $count } блокирано съобщение
   *[other] { $count } блокирани съобщения
}
hidden-hide = { $what } · Скрий

system-left = <b>{ $name }</b> напусна
system-joined = <b>{ $name }</b> се присъедини
system-joined-via = <b>{ $name }</b> се присъедини чрез { $link }
system-removed = <b>{ $name }</b> беше премахнат
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> смени тапета
   *[other] <b>{ $name }</b> смени тапета { $count } пъти
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> премахна тапета
   *[other] <b>{ $name }</b> премахна тапета { $count } пъти
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> промени закачените
   *[other] <b>{ $name }</b> промени закачените { $count } пъти
}
system-hide-title = { $count ->
    [one] Да скрия ли това системно съобщение?
   *[other] Да скрия ли тези { $count } системни съобщения?
}
system-hide-text = { $count ->
    [one] Системното съобщение ще бъде скрито завинаги за всички в общността. Действието не може да се отмени.
   *[other] Системните съобщения ще бъдат скрити завинаги за всички в общността. Действието не може да се отмени.
}
system-timer-set = <b>{ $name }</b> зададе таймера за самоунищожение на { $duration }
system-timer-off = <b>{ $name }</b> изключи таймера за самоунищожение
system-via-tip = Връзката за покана на { $name }

compose-lock-blocked = Отблокирай, за да пишеш
compose-lock-dissolved = Тази общност е закрита.
compose-lock-no-permission = Нямаш право да пишеш в този канал
compose-lock-key-pending = Ключът ти за писане тук е на път
compose-lock-timed-out = Ограничен си до { $until }

chat-end-blocked = Блокиран: няма да получаваш нови съобщения от него
chat-end-dissolved = Тази общност е закрита от собственика.
chat-end-dissolved-named = { $name } е закрита от собственика.

wallpaper-remove-title = Да се премахне ли тапетът?
wallpaper-remove-text = Тапетът ще бъде премахнат и ще се върне темата по подразбиране. Промяната се синхронизира с твоя контакт и другите ти устройства.
wallpaper-uploading = Качване…
wallpaper-uploading-percent = Качване… { $percent }%

block-user-title = Блокиране на потребител
block-user-text = Сигурен ли си, че искаш да блокираш този потребител? Повече няма да получаваш лични съобщения от него.

chat-notify-failed = Настройки за известия
chat-mute-failed = Заглушаване

unread-jump-syncing = Синхронизиране…
unread-jump-syncing-percent = Синхронизиране… { $percent }%
unread-jump-unreachable = Първото непрочетено съобщение не можа да се достигне.

emoji-unavailable-title = Емоджито не е налично
emoji-unavailable-text = Това емоджи не можа да се зареди (хостът може да е офлайн или файлът да е премахнат).
emoji-unavailable-why = Това емоджи не можа да се зареди ({ $why }).

block-user-done = Потребителят е блокиран
unblock-user-done = Потребителят е отблокиран
unblock-user-title = Отблокиране на потребител
unblock-user-text = Сигурен ли си, че искаш да отблокираш { $name }?
request-accept-failed = Неуспешно приемане
wallpaper-remove-failed = Тапетът не е премахнат
self-destruct-share-failed = Таймерът за самоунищожение не е променен
self-destruct-unshared = Най-новото съобщение от { $name } не е настроено да изчезне. Приложението отсреща може още да не споделя таймера.
wallpaper-processing = Обработка на изображението...
wallpaper-bad-image = Това изображение не може да се използва
wallpaper-edit-mode = Режимът на редактиране е включен.
wallpaper-static-title = Само статични тапети
wallpaper-static-text = Тапетите във Vector не са анимирани. Взехме първия кадър от изображението ти и го използвахме вместо него.
wallpaper-hidden-title = Тапет за фон
wallpaper-hidden-text = Тапетът ти е зададен. За да го виждаш, включи <b>Настройки → Показване → Тапет за фон</b>.
wallpaper-not-sent = Тапетът не е изпратен

chat-notes = Бележки
chat-notes-subtitle = Криптирани бележки към себе си
chat-call = Обаждане
chat-options = Опции на чата
chat-menu-self-destruct = Таймер за самоунищожение
chat-menu-auto-translate = Автоматичен превод
chat-menu-edit-channel = Редактирай канала
chat-menu-wallpaper-change = Смени тапета
chat-menu-wallpaper-remove = Премахни тапета

self-destruct-permanent = Постоянно
self-destruct-channel = Таймер на канала ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } година
   *[other] { $count } години
}
self-destruct-weeks = { $count ->
    [one] { $count } седмица
   *[other] { $count } седмици
}
self-destruct-days = { $count ->
    [one] { $count } ден
   *[other] { $count } дни
}
self-destruct-hours = { $count ->
    [one] { $count } час
   *[other] { $count } часа
}
self-destruct-minutes = { $count ->
    [one] { $count } минута
   *[other] { $count } минути
}
self-destruct-seconds = { $count ->
    [one] { $count } секунда
   *[other] { $count } секунди
}

chat-timeline = Съобщения
day-divider = <b>{ $day }</b>, { $time }
history-loading = Зареждане на по-стари съобщения…
history-failed = По-старите съобщения не се заредиха
history-retry = Опитай пак
chat-unread-divider = Нови
chat-start-channel-title = Добре дошъл в #{ $name }
chat-start-channel = Това е началото на канала.
chat-start-channel-alone = Това е самото начало на канала, кажи здравей! 👋
chat-start-limited = Това е началото на историята ти.
chat-start-notes = Това е началото на бележките ти.
chat-start-dm = Това е началото на разговора ви.
unread-jump-lots = Много непрочетена история: да продължа ли със зареждането?
unread-jump-count = { NUMBER($count) }+ нови съобщения

request-title = Заявка за съобщение
request-load-pictures = Приеми, за да се заредят медията и профилът
request-load = Приеми, за да се зареди медията
request-block = Блокирай
request-accept = Приеми
emoji-why-cancelled = Отказано
emoji-why-not-found = Не е намерено
emoji-why-invalid = Невалидно изображение
emoji-why-too-large = Изображението е твърде голямо
emoji-why-no-cache = Няма папка за кеш
emoji-why-bad-url = Невалиден URL на емоджито
emoji-why-integrity = Изображението не издържа проверката за цялост
wallpaper-blur = Размазване
wallpaper-brightness = Яркост

react-by-1 = реакция от { $a }
react-by-2 = реакция от { $a } и { $b }
react-by-3 = реакция от { $a }, { $b } и { $c }
react-by-more = { $count ->
    [one] реакция от { $a }, { $b }, { $c } и още { $count } човек
   *[other] реакция от { $a }, { $b }, { $c } и още { $count } души
}
react-details = Щракни с десния бутон за подробности

jump-present = Към последните
jump-new = { $count ->
    [one] { $count } ново съобщение
   *[other] { $count } нови съобщения
}
jump-new-many = 99+ нови съобщения
share-choose-chat = Избери чат, до който да го препратиш
