### sr: machine-drafted, awaiting review by native speakers.

day-today = Данас

day-yesterday = Јуче

typing-dm = Пише...

typing-group = { $count ->
    [1] { $first } пише...
    [2] { $first } и { $second } пишу...
    [3] { $first }, { $second } и { $third } пишу...
    [one] Више људи пише...
    [few] Више људи пише...
   *[other] Више људи пише...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> пише
    [2] <b>{ $first }</b> и <b>{ $second }</b> пишу
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> пишу
    [one] { $count } особа пише
    [few] { $count } особе пишу
   *[other] { $count } особа пише
}
doing-recording = <b>{ $name }</b> снима гласовну поруку
doing-recording-short = <b>{ $name }</b> снима
doing-sending-file = <b>{ $name }</b> шаље фајл
doing-sending-image = <b>{ $name }</b> шаље слику
doing-sending-video = <b>{ $name }</b> шаље видео
doing-sending-audio = <b>{ $name }</b> шаље аудио фајл
doing-sending-voice = <b>{ $name }</b> шаље гласовну поруку
doing-and-others = { $said }, { $count ->
    [one] још { $count } особа пише
    [few] још { $count } особе пишу
   *[other] још { $count } особа пише
}
doing-as-yapping = <b>{ $name }</b> блебеће
doing-as-scribing = <b>{ $name }</b> шкраба пером
doing-as-pondering = <b>{ $name }</b> мудрује
doing-as-waffling = <b>{ $name }</b> меље без везе
doing-as-spilling-tea = <b>{ $name }</b> просипа трач
doing-as-ranting = <b>{ $name }</b> се жести
doing-as-cooking = <b>{ $name }</b> нешто кува
doing-as-scheming = <b>{ $name }</b> кује заверу
doing-as-strongly-debating = <b>{ $name }</b> жустро расправља
doing-as-daydreaming = <b>{ $name }</b> сањари
doing-as-overthinking = <b>{ $name }</b> превише мозга
doing-as-typing-with-paws = <b>{ $name }</b> куца шапама
doing-words-typing = пише
doing-words-yapping = блебеће
doing-words-scribing = шкраба пером
doing-words-pondering = мудрује
doing-words-waffling = меље без везе
doing-words-spilling-tea = просипа трач
doing-words-ranting = се жести
doing-words-cooking = нешто кува
doing-words-scheming = кује заверу
doing-words-strongly-debating = жустро расправља
doing-words-daydreaming = сањари
doing-words-overthinking = превише мозга
doing-words-typing-with-paws = куца шапама
doing-own-hint = спрема освету
doing-preview-recording = Снима гласовну поруку...
doing-preview-file = Шаље фајл...
doing-preview-image = Шаље слику...
doing-preview-video = Шаље видео...
doing-preview-audio = Шаље аудио фајл...
doing-preview-voice = Шаље гласовну поруку...

hidden-blocked = Порука блокиране особе

hidden-unauthorized = Аутор без дозволе

hidden-no-send = Послато без дозволе за писање

hidden-timed-out = Послато током ућуткавања

hidden-blocked-run = { $count ->
    [one] { $count } блокирана порука
    [few] { $count } блокиране поруке
   *[other] { $count } блокираних порука
}

hidden-hide = { $what } · Сакриј

system-left = <b>{ $name }</b> напушта заједницу

system-joined = <b>{ $name }</b> се придружује

system-joined-via = <b>{ $name }</b> се придружује преко: { $link }

system-removed = Уклоњен је члан <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> мења позадину
    [one] <b>{ $name }</b> мења позадину { $count } пут
    [few] <b>{ $name }</b> мења позадину { $count } пута
   *[other] <b>{ $name }</b> мења позадину { $count } пута
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> уклања позадину
    [one] <b>{ $name }</b> уклања позадину { $count } пут
    [few] <b>{ $name }</b> уклања позадину { $count } пута
   *[other] <b>{ $name }</b> уклања позадину { $count } пута
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> мења закачене поруке
    [one] <b>{ $name }</b> мења закачене поруке { $count } пут
    [few] <b>{ $name }</b> мења закачене поруке { $count } пута
   *[other] <b>{ $name }</b> мења закачене поруке { $count } пута
}

system-hide-title = { $count ->
    [1] Сакрити ову системску поруку?
    [one] Сакрити { $count } системску поруку?
    [few] Сакрити { $count } системске поруке?
   *[other] Сакрити { $count } системских порука?
}

system-hide-text = { $count ->
    [1] Ова системска порука биће трајно сакривена за све у заједници. То не може да се опозове.
    [one] Ове системске поруке ({ $count }) биће трајно сакривене за све у заједници. То не може да се опозове.
    [few] Ове системске поруке биће трајно сакривене за све у заједници. То не може да се опозове.
   *[other] Ове системске поруке биће трајно сакривене за све у заједници. То не може да се опозове.
}

system-timer-set = <b>{ $name }</b> мења Тајмер самоуништења: { $duration }

system-timer-off = <b>{ $name }</b> искључује Тајмер самоуништења

system-via-tip = Линк позивнице (аутор: { $name })

compose-lock-blocked = Одблокирај да пошаљеш поруку

compose-lock-dissolved = Ова заједница је распуштена.

compose-lock-no-permission = Не можеш да шаљеш поруке у овом каналу

compose-lock-key-pending = Твој кључ за писање овде је на путу

compose-lock-timed-out = Не можеш да пишеш до { $until }

chat-end-blocked = Блокирано: нове поруке од ове особе ти неће стизати

chat-end-dissolved = Власник је распустио ову заједницу.

chat-end-dissolved-named = Заједницу { $name } распустио је власник.

wallpaper-remove-title = Уклонити позадину?

wallpaper-remove-text = Позадина се уклања и враћа се подразумевана тема. Промена важи и код саговорника и на твојим другим уређајима.

wallpaper-uploading = Отпремање…

wallpaper-uploading-percent = Отпремање… { $percent }%

block-user-title = Блокирање корисника

block-user-text = Стварно желиш да блокираш овог корисника? Приватне поруке од ове особе ти више неће стизати.

chat-notify-failed = Подешавања обавештења

chat-mute-failed = Утишавање

unread-jump-syncing = Синхронизација…

unread-jump-syncing-percent = Синхронизација… { $percent }%

unread-jump-unreachable = Прва непрочитана порука није доступна.

emoji-unavailable-title = Емоџи није доступан

emoji-unavailable-text = Овај емоџи није могао да се учита (сервер је можда ван мреже или је фајл уклоњен).

emoji-unavailable-why = Овај емоџи није могао да се учита ({ $why }).

block-user-done = Корисник је блокиран

unblock-user-done = Корисник је одблокиран

unblock-user-title = Одблокирање корисника

unblock-user-text = Стварно желиш да одблокираш корисника { $name }?

request-accept-failed = Прихватање није успело

wallpaper-remove-failed = Позадина није уклоњена

wallpaper-processing = Обрада слике...

wallpaper-bad-image = Та слика не може да се користи

wallpaper-edit-mode = Укључен је режим за измене.

wallpaper-static-title = Само статичне позадине

wallpaper-static-text = Позадине у апликацији Vector се не анимирају, па смо узели први кадар твоје слике.

wallpaper-hidden-title = Позадина у ћаскању

wallpaper-hidden-text = Позадина је постављена. Да би се видела, укључи <b>Подешавања → Приказ → Позадина у ћаскању</b>.

wallpaper-not-sent = Позадина није послата

chat-notes = Белешке

chat-notes-subtitle = Шифроване белешке за себе

chat-call = Позови

chat-options = Опције ћаскања

chat-menu-self-destruct = Тајмер самоуништења

chat-menu-auto-translate = Аутоматски превод

chat-menu-edit-channel = Измени канал

chat-menu-wallpaper-change = Промени позадину

chat-menu-wallpaper-remove = Уклони позадину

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

history-loading = Учитавање старијих порука…

history-failed = Старије поруке нису учитане

history-retry = Покушај поново

chat-unread-divider = Ново

chat-start-channel-title = Добро дошли у #{ $name }

chat-start-channel = Ово је почетак канала.

chat-start-channel-alone = Ово је сам почетак канала. Јави се! 👋

chat-start-limited = Ово је почетак твоје историје.

chat-start-notes = Ово је почетак твојих бележака.

chat-start-dm = Ово је почетак вашег разговора.

unread-jump-lots = Има много непрочитаних порука. Наставити учитавање?

unread-jump-count = Нове поруке: { NUMBER($count) }+

request-title = Захтев за поруку

request-load-pictures = Прихвати да се учитају медији и профил

request-load = Прихвати да се учитају медији

request-block = Блокирај

request-accept = Прихвати

emoji-why-cancelled = Отказано

emoji-why-not-found = Није пронађено

emoji-why-invalid = Неисправна слика

emoji-why-too-large = Слика је превелика

emoji-why-no-cache = Нема фолдера за кеш

emoji-why-bad-url = Неисправан URL емоџија

emoji-why-integrity = Слика није прошла проверу исправности

wallpaper-blur = Замућење

wallpaper-brightness = Осветљеност

react-by-1 = реакција: { $a }

react-by-2 = реакције: { $a } и { $b }

react-by-3 = реакције: { $a }, { $b } и { $c }

react-by-more = { $count ->
    [one] реакције: { $a }, { $b }, { $c } и још { $count } особа
    [few] реакције: { $a }, { $b }, { $c } и још { $count } особе
   *[other] реакције: { $a }, { $b }, { $c } и још { $count } особа
}

react-details = Десни клик за детаље

jump-present = На најновије

jump-new = { $count ->
    [one] { $count } нова порука
    [few] { $count } нове поруке
   *[other] { $count } нових порука
}

jump-new-many = 99+ нових порука

share-choose-chat = Изабери ћаскање за прослеђивање

self-destruct-share-failed = Тајмер самоуништења није промењен
self-destruct-unshared = Најновија порука корисника { $name } није подешена да нестане. Можда апликација те особе још не дели тајмер.
