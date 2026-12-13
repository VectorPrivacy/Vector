day-today = Данас
day-yesterday = Јуче

typing-dm = Куца...

typing-group = { $count ->
    [1] { $first } куца...
    [2] { $first } и { $second } куцају...
    [3] { $first }, { $second } и { $third } куцају...
   *[other] Неколико људи куца...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> куца
    [2] <b>{ $first }</b> и <b>{ $second }</b> куцају
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> куцају
   *[other] Неколико људи куца
}

hidden-blocked = Блокирана порука
hidden-unauthorized = Неовлашћени пошиљалац
hidden-no-send = Послато тамо где не може да шаље
hidden-timed-out = Послато док је био(ла) ућуткан(а)
hidden-blocked-run = { $count ->
    [one] { $count } блокирана порука
    [few] { $count } блокиране поруке
   *[other] { $count } блокираних порука
}
hidden-hide = { $what } · Сакриј

system-left = <b>{ $name }</b> је отишао(ла)
system-joined = <b>{ $name }</b> се придружио(ла)
system-joined-via = <b>{ $name }</b> се придружио(ла) преко: { $link }
system-removed = <b>{ $name }</b> је уклоњен(а)
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> је променио(ла) тапету
    [few] <b>{ $name }</b> је променио(ла) тапету { $count } пута
   *[other] <b>{ $name }</b> је променио(ла) тапету { $count } пута
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> је уклонио(ла) тапету
    [few] <b>{ $name }</b> је уклонио(ла) тапету { $count } пута
   *[other] <b>{ $name }</b> је уклонио(ла) тапету { $count } пута
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> је изменио(ла) закачене поруке
    [few] <b>{ $name }</b> је изменио(ла) закачене поруке { $count } пута
   *[other] <b>{ $name }</b> је изменио(ла) закачене поруке { $count } пута
}
system-timer-set = <b>{ $name }</b> је поставио(ла) тајмер самоуништења на { $duration }
system-timer-off = <b>{ $name }</b> је искључио(ла) тајмер самоуништења
system-via-tip = Позивница корисника { $name }

compose-lock-blocked = Деблокирај да шаљеш поруке
compose-lock-dissolved = Ова заједница је распуштена.
compose-lock-no-permission = Не можеш да шаљеш поруке у овом каналу
compose-lock-key-pending = Твој кључ за објављивање овде је на путу
compose-lock-timed-out = Ућуткан(а) си до { $until }

chat-end-blocked = Блокирано: нећеш примати нове поруке од ове особе
chat-end-dissolved = Власник је распустио ову заједницу.
chat-end-dissolved-named = Власник је распустио заједницу { $name }.

wallpaper-remove-title = Уклонити тапету?
wallpaper-remove-text = Ово ће уклонити тапету и вратити подразумевану тему. Ова промена се синхронизује са твојим контактом и осталим уређајима.
wallpaper-uploading = Отпремање…
wallpaper-uploading-percent = Отпремање… { $percent }%

block-user-title = Блокирај корисника
block-user-text = Јеси ли сигуран(на) да желиш да блокираш овог корисника? Више нећеш примати његове поруке.

chat-notify-failed = Подешавања обавештења
chat-mute-failed = Утишавање

unread-jump-syncing = Синхронизујем…
unread-jump-syncing-percent = Синхронизујем… { $percent }%
unread-jump-unreachable = Прва непрочитана порука није могла да се досегне.

emoji-unavailable-title = Емоџи није доступан
emoji-unavailable-text = Овај емоџи није могао да се учита (домаћин је можда ван мреже или је датотека уклоњена).
emoji-unavailable-why = Овај емоџи није могао да се учита ({ $why }).

block-user-done = Корисник је блокиран
unblock-user-done = Корисник је деблокиран
unblock-user-title = Деблокирај корисника
unblock-user-text = Јеси ли сигуран(на) да желиш да деблокираш: { $name }?
request-accept-failed = Прихватање није успело
wallpaper-remove-failed = Тапета није уклоњена
wallpaper-processing = Обрађујем слику...
wallpaper-bad-image = Та слика није могла да се користи
wallpaper-edit-mode = Режим уређивања је укључен.
wallpaper-static-title = Само статичне тапете
wallpaper-static-text = Vector тапете се не анимирају. Узели смо први кадар твоје слике да га користимо уместо тога.
wallpaper-hidden-title = Позадинска тапета
wallpaper-hidden-text = Твоја тапета је постављена. Ако желиш да је видиш, укључи <b>Подешавања → Приказ → Позадинска тапета</b>.
wallpaper-not-sent = Тапета није послата

chat-notes = Белешке
chat-notes-subtitle = Шифроване белешке за себе
chat-call = Позови
chat-options = Опције ћаскања
chat-menu-self-destruct = Тајмер самоуништења
chat-menu-auto-translate = Аутоматски преведи
chat-menu-edit-channel = Уреди канал
chat-menu-wallpaper-change = Промени тапету
chat-menu-wallpaper-remove = Уклони тапету

self-destruct-permanent = Трајно
self-destruct-channel = Тајмер канала ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } година
    [few] { $count } године
   *[other] { $count } година
}
self-destruct-weeks = { $count ->
    [one] { $count } недеља
    [few] { $count } недеље
   *[other] { $count } недеља
}
self-destruct-days = { $count ->
    [one] { $count } дан
    [few] { $count } дана
   *[other] { $count } дана
}
self-destruct-hours = { $count ->
    [one] { $count } сат
    [few] { $count } сата
   *[other] { $count } сати
}
self-destruct-minutes = { $count ->
    [one] { $count } минут
    [few] { $count } минута
   *[other] { $count } минута
}
self-destruct-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунде
   *[other] { $count } секунди
}

chat-timeline = Поруке
day-divider = <b>{ $day }</b>, { $time }
history-loading = Учитавам старије поруке…
history-failed = Старије поруке нису могле да се учитају
history-retry = Покушај поново
chat-unread-divider = Ново
chat-start-channel-title = Добродошао(ла) у #{ $name }
chat-start-channel = Ово је почетак канала.
chat-start-channel-alone = Ово је сам почетак канала, поздрави се! 👋
chat-start-limited = Ово је почетак твоје историје.
chat-start-notes = Ово је почетак твојих белешки.
chat-start-dm = Ово је почетак вашег разговора.
unread-jump-lots = Много непрочитане историје: наставити са учитавањем?
unread-jump-count = { NUMBER($count) }+ нових порука

request-title = Захтев за поруку
request-load-pictures = Прихвати да учиташ медије и профил
request-load = Прихвати да учиташ медије
request-block = Блокирај
request-accept = Прихвати
emoji-why-cancelled = Отказано
emoji-why-not-found = Није пронађено
emoji-why-invalid = Неисправна слика
emoji-why-too-large = Слика је превелика
emoji-why-no-cache = Нема директоријума кеша
emoji-why-bad-url = Неисправан URL емоџија
emoji-why-integrity = Слика није прошла проверу интегритета
wallpaper-blur = Замућење
wallpaper-brightness = Осветљеност

react-by-1 = реаговао(ла): { $a }
react-by-2 = реаговали: { $a } и { $b }
react-by-3 = реаговали: { $a }, { $b } и { $c }
react-by-more = { $count ->
    [one] реаговали: { $a }, { $b }, { $c } и још { $count }
    [few] реаговали: { $a }, { $b }, { $c } и још { $count }
   *[other] реаговали: { $a }, { $b }, { $c } и још { $count }
}
react-details = Десни клик за детаље

jump-present = Скочи на најновије
jump-new = { $count ->
    [one] { $count } нова порука
    [few] { $count } нове поруке
   *[other] { $count } нових порука
}
jump-new-many = 99+ нових порука
share-choose-chat = Изабери ћаскање коме да проследиш
