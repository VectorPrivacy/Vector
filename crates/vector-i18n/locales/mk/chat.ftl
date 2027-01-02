### mk: machine-drafted, awaiting review by native speakers.

day-today = Денес

day-yesterday = Вчера

typing-dm = Пишува...

typing-group = { $count ->
    [1] { $first } пишува...
    [2] { $first } и { $second } пишуваат...
    [3] { $first }, { $second } и { $third } пишуваат...
   *[other] Повеќемина пишуваат...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> пишува
    [2] <b>{ $first }</b> и <b>{ $second }</b> пишуваат
    [3] <b>{ $first }</b>, <b>{ $second }</b> и <b>{ $third }</b> пишуваат
    [one] { $count } лице пишува
   *[other] { $count } луѓе пишуваат
}
doing-recording = <b>{ $name }</b> снима гласовна порака
doing-recording-short = <b>{ $name }</b> снима
doing-sending-file = <b>{ $name }</b> испраќа датотека
doing-sending-image = <b>{ $name }</b> испраќа слика
doing-sending-video = <b>{ $name }</b> испраќа видео
doing-sending-audio = <b>{ $name }</b> испраќа аудиодатотека
doing-sending-voice = <b>{ $name }</b> испраќа гласовна порака
doing-and-others = { $said }, { $count ->
    [one] уште { $count } лице пишува
   *[other] уште { $count } луѓе пишуваат
}
doing-as-yapping = <b>{ $name }</b> дрдори
doing-as-scribing = <b>{ $name }</b> чкрта со перо
doing-as-pondering = <b>{ $name }</b> мудрува
doing-as-waffling = <b>{ $name }</b> меле празно
doing-as-spilling-tea = <b>{ $name }</b> шири трач
doing-as-ranting = <b>{ $name }</b> се пени
doing-as-cooking = <b>{ $name }</b> нешто готви
doing-as-scheming = <b>{ $name }</b> кова заговор
doing-as-strongly-debating = <b>{ $name }</b> жестоко дебатира
doing-as-daydreaming = <b>{ $name }</b> сонува будно
doing-as-overthinking = <b>{ $name }</b> преанализира
doing-as-typing-with-paws = <b>{ $name }</b> пишува со шепи
doing-words-typing = пишува
doing-words-yapping = дрдори
doing-words-scribing = чкрта со перо
doing-words-pondering = мудрува
doing-words-waffling = меле празно
doing-words-spilling-tea = шири трач
doing-words-ranting = се пени
doing-words-cooking = нешто готви
doing-words-scheming = кова заговор
doing-words-strongly-debating = жестоко дебатира
doing-words-daydreaming = сонува будно
doing-words-overthinking = преанализира
doing-words-typing-with-paws = пишува со шепи
doing-own-hint = планира одмазда
doing-preview-recording = Снима гласовна порака...
doing-preview-file = Испраќа датотека...
doing-preview-image = Испраќа слика...
doing-preview-video = Испраќа видео...
doing-preview-audio = Испраќа аудиодатотека...
doing-preview-voice = Испраќа гласовна порака...

hidden-blocked = Блокирана порака

hidden-unauthorized = Објавено без дозвола

hidden-no-send = Објавено без право на пишување

hidden-timed-out = Испратено за време на тајм-аут

hidden-blocked-run = { $count ->
    [one] { $count } блокирана порака
   *[other] { $count } блокирани пораки
}

hidden-hide = { $what } · Скриј

system-left = <b>{ $name }</b> ја напушти заедницата

system-joined = <b>{ $name }</b> се приклучи

system-joined-via = <b>{ $name }</b> се приклучи преку { $link }

system-removed = Членот <b>{ $name }</b> е отстранет

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> ја смени позадината
    [one] <b>{ $name }</b> ја смени позадината { $count } пат
   *[other] <b>{ $name }</b> ја смени позадината { $count } пати
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> ја отстрани позадината
    [one] <b>{ $name }</b> ја отстрани позадината { $count } пат
   *[other] <b>{ $name }</b> ја отстрани позадината { $count } пати
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> ги смени закачените пораки
    [one] <b>{ $name }</b> ги смени закачените пораки { $count } пат
   *[other] <b>{ $name }</b> ги смени закачените пораки { $count } пати
}

system-hide-title = { $count ->
    [1] Да се скрие оваа системска порака?
    [one] Да се скрие { $count } системска порака?
   *[other] Да се скријат овие { $count } системски пораки?
}

system-hide-text = { $count ->
    [1] Оваа системска порака трајно ќе се скрие за сите во заедницата. Ова не може да се врати.
    [one] Овие системски пораки трајно ќе се скријат за сите во заедницата. Ова не може да се врати.
   *[other] Овие системски пораки трајно ќе се скријат за сите во заедницата. Ова не може да се врати.
}

system-timer-set = <b>{ $name }</b> го постави тајмерот за самобришење на { $duration }

system-timer-off = <b>{ $name }</b> го исклучи тајмерот за самобришење

system-via-tip = Линк за покана од { $name }

compose-lock-blocked = Одблокирај за да испраќаш пораки

compose-lock-dissolved = Заедницата е распуштена.

compose-lock-no-permission = Не можеш да испраќаш пораки во овој канал

compose-lock-key-pending = Клучот со кој ќе пишуваш овде е на пат

compose-lock-timed-out = Имаш тајм-аут до { $until }

chat-end-blocked = Блокирано: нема да добиваш нови пораки од оваа личност

chat-end-dissolved = Сопственикот ја распушти заедницата.

chat-end-dissolved-named = Сопственикот ја распушти заедницата { $name }.

wallpaper-remove-title = Да се отстрани позадината?

wallpaper-remove-text = Позадината ќе се отстрани и ќе се врати стандардната тема. Промената се синхронизира и кај твојот соговорник и на твоите други уреди.

wallpaper-uploading = Се прикачува…

wallpaper-uploading-percent = Се прикачува… { $percent }%

block-user-title = Блокирај корисник

block-user-text = Да се блокира корисникот? Веќе нема да добиваш директни пораки од оваа личност.

chat-notify-failed = Поставки за известувања

chat-mute-failed = Стивнување

unread-jump-syncing = Се синхронизира…

unread-jump-syncing-percent = Се синхронизира… { $percent }%

unread-jump-unreachable = Првата непрочитана порака не е достапна.

emoji-unavailable-title = Емоџито не е достапно

emoji-unavailable-text = Емоџито не може да се вчита (серверот можеби не работи или датотеката е отстранета).

emoji-unavailable-why = Емоџито не може да се вчита ({ $why }).

block-user-done = Корисникот е блокиран

unblock-user-done = Корисникот е одблокиран

unblock-user-title = Одблокирај корисник

unblock-user-text = Да се одблокира { $name }?

request-accept-failed = Прифаќањето не успеа

wallpaper-remove-failed = Позадината не е отстранета

wallpaper-processing = Се обработува сликата...

wallpaper-bad-image = Сликата не може да се употреби

wallpaper-edit-mode = Вклучен е режимот за уредување.

wallpaper-static-title = Само статични позадини

wallpaper-static-text = Позадините во Vector не се анимираат. Затоа го зедовме првиот кадар од сликата.

wallpaper-hidden-title = Позадинска слика

wallpaper-hidden-text = Позадината е поставена. За да ја гледаш, вклучи <b>Поставки → Приказ → Позадинска слика</b>.

wallpaper-not-sent = Позадината не е испратена

chat-notes = Белешки

chat-notes-subtitle = Шифрирани белешки за себе

chat-call = Повикај

chat-options = Опции за разговорот

chat-menu-self-destruct = Тајмер за самобришење

chat-menu-auto-translate = Автоматски превод

chat-menu-edit-channel = Уреди канал

chat-menu-wallpaper-change = Смени позадина

chat-menu-wallpaper-remove = Отстрани позадина

self-destruct-permanent = Трајно

self-destruct-channel = Тајмер на каналот ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } година
   *[other] { $count } години
}

self-destruct-weeks = { $count ->
    [one] { $count } недела
   *[other] { $count } недели
}

self-destruct-days = { $count ->
    [one] { $count } ден
   *[other] { $count } дена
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

chat-timeline = Пораки

day-divider = <b>{ $day }</b>, { $time }

history-loading = Се вчитуваат постари пораки…

history-failed = Постарите пораки не се вчитаа

history-retry = Обиди се повторно

chat-unread-divider = Ново

chat-start-channel-title = Добре дојде во #{ $name }

chat-start-channel = Ова е почетокот на каналот.

chat-start-channel-alone = Ова е самиот почеток на каналот, поздрави ги сите! 👋

chat-start-limited = Ова е почетокот на твојата историја.

chat-start-notes = Ова е почетокот на твоите белешки.

chat-start-dm = Ова е почетокот на вашиот разговор.

unread-jump-lots = Има многу непрочитани пораки: да се вчитува понатаму?

unread-jump-count = { NUMBER($count) }+ нови пораки

request-title = Барање за порака

request-load-pictures = Прифати за да се вчитаат медиумите и профилот

request-load = Прифати за да се вчитаат медиумите

request-block = Блокирај

request-accept = Прифати

emoji-why-cancelled = Откажано

emoji-why-not-found = Не е пронајдено

emoji-why-invalid = Неважечка слика

emoji-why-too-large = Сликата е преголема

emoji-why-no-cache = Нема папка за кеш

emoji-why-bad-url = Неважечка адреса на емоџито

emoji-why-integrity = Сликата не ја помина проверката на интегритет

wallpaper-blur = Заматување

wallpaper-brightness = Осветленост

react-by-1 = реакција од { $a }

react-by-2 = реакција од { $a } и { $b }

react-by-3 = реакција од { $a }, { $b } и { $c }

react-by-more = { $count ->
    [1] реакција од { $a }, { $b }, { $c } и уште еден корисник
    [one] реакција од { $a }, { $b }, { $c } и уште { $count } корисник
   *[other] реакција од { $a }, { $b }, { $c } и уште { $count } корисници
}

react-details = Десен клик за детали

jump-present = Кон најновите

jump-new = { $count ->
    [one] { $count } нова порака
   *[other] { $count } нови пораки
}

jump-new-many = 99+ нови пораки

share-choose-chat = Избери разговор за препраќање

self-destruct-share-failed = Тајмерот за самобришење не е сменет
self-destruct-unshared = Најновата порака од { $name } не е поставена да исчезне. Можеби нивната апликација сè уште не го споделува тајмерот.
