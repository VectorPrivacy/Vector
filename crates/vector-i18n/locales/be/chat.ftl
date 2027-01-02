### be: machine-drafted, awaiting review by native speakers.

day-today = Сёння

day-yesterday = Учора

typing-dm = Піша...

typing-group = { $count ->
    [1] { $first } піша...
    [2] { $first } і { $second } пішуць...
    [3] { $first }, { $second } і { $third } пішуць...
    [one] Некалькі чалавек пішуць...
    [few] Некалькі чалавек пішуць...
    [many] Некалькі чалавек пішуць...
   *[other] Некалькі чалавек пішуць...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> піша
    [2] <b>{ $first }</b> і <b>{ $second }</b> пішуць
    [3] <b>{ $first }</b>, <b>{ $second }</b> і <b>{ $third }</b> пішуць
    [one] { $count } чалавек піша
    [few] { $count } чалавекі пішуць
    [many] { $count } чалавек пішуць
   *[other] { $count } чалавека пішуць
}
doing-recording = <b>{ $name }</b> запісвае галасавое паведамленне
doing-recording-short = <b>{ $name }</b> запісвае
doing-sending-file = <b>{ $name }</b> адпраўляе файл
doing-sending-image = <b>{ $name }</b> адпраўляе выяву
doing-sending-video = <b>{ $name }</b> адпраўляе відэа
doing-sending-audio = <b>{ $name }</b> адпраўляе аўдыяфайл
doing-sending-voice = <b>{ $name }</b> адпраўляе галасавое паведамленне
doing-and-others = { $said }, { $count ->
    [one] яшчэ { $count } чалавек піша
    [few] яшчэ { $count } чалавекі пішуць
    [many] яшчэ { $count } чалавек пішуць
   *[other] яшчэ { $count } чалавека пішуць
}
doing-as-yapping = <b>{ $name }</b> балбоча
doing-as-scribing = <b>{ $name }</b> скрыпіць пяром
doing-as-pondering = <b>{ $name }</b> разважае
doing-as-waffling = <b>{ $name }</b> ліе ваду
doing-as-spilling-tea = <b>{ $name }</b> нясе плёткі
doing-as-ranting = <b>{ $name }</b> кіпіць
doing-as-cooking = <b>{ $name }</b> нешта варыць
doing-as-scheming = <b>{ $name }</b> пляце інтрыгі
doing-as-strongly-debating = <b>{ $name }</b> горача спрачаецца
doing-as-daydreaming = <b>{ $name }</b> лунае ў аблоках
doing-as-overthinking = <b>{ $name }</b> накручвае сябе
doing-as-typing-with-paws = <b>{ $name }</b> піша лапкамі
doing-words-typing = піша
doing-words-yapping = балбоча
doing-words-scribing = скрыпіць пяром
doing-words-pondering = разважае
doing-words-waffling = ліе ваду
doing-words-spilling-tea = нясе плёткі
doing-words-ranting = кіпіць
doing-words-cooking = нешта варыць
doing-words-scheming = пляце інтрыгі
doing-words-strongly-debating = горача спрачаецца
doing-words-daydreaming = лунае ў аблоках
doing-words-overthinking = накручвае сябе
doing-words-typing-with-paws = піша лапкамі
doing-own-hint = рыхтуе помсту
doing-preview-recording = Запісвае галасавое паведамленне...
doing-preview-file = Адпраўляе файл...
doing-preview-image = Адпраўляе выяву...
doing-preview-video = Адпраўляе відэа...
doing-preview-audio = Адпраўляе аўдыяфайл...
doing-preview-voice = Адпраўляе галасавое паведамленне...

hidden-blocked = Паведамленне ад заблакіраванага карыстальніка

hidden-unauthorized = Аўтар без права пісаць тут

hidden-no-send = Адпраўлена без дазволу пісаць у канале

hidden-timed-out = Адпраўлена падчас тайм-аўту

hidden-blocked-run = { $count ->
    [one] { $count } паведамленне ад заблакіраванага карыстальніка
    [few] { $count } паведамленні ад заблакіраванага карыстальніка
    [many] { $count } паведамленняў ад заблакіраванага карыстальніка
   *[other] { $count } паведамлення ад заблакіраванага карыстальніка
}

hidden-hide = { $what } · Схаваць

system-left = <b>{ $name }</b> пакідае супольнасць

system-joined = <b>{ $name }</b> далучаецца

system-joined-via = <b>{ $name }</b> далучаецца праз { $link }

system-removed = Выдалена з супольнасці: <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> змяняе шпалеры
    [one] <b>{ $name }</b> змяняе шпалеры { $count } раз
    [few] <b>{ $name }</b> змяняе шпалеры { $count } разы
    [many] <b>{ $name }</b> змяняе шпалеры { $count } разоў
   *[other] <b>{ $name }</b> змяняе шпалеры { $count } раза
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> прыбірае шпалеры
    [one] <b>{ $name }</b> прыбірае шпалеры { $count } раз
    [few] <b>{ $name }</b> прыбірае шпалеры { $count } разы
    [many] <b>{ $name }</b> прыбірае шпалеры { $count } разоў
   *[other] <b>{ $name }</b> прыбірае шпалеры { $count } раза
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> змяняе замацаваныя паведамленні
    [one] <b>{ $name }</b> змяняе замацаваныя паведамленні { $count } раз
    [few] <b>{ $name }</b> змяняе замацаваныя паведамленні { $count } разы
    [many] <b>{ $name }</b> змяняе замацаваныя паведамленні { $count } разоў
   *[other] <b>{ $name }</b> змяняе замацаваныя паведамленні { $count } раза
}

system-hide-title = { $count ->
    [1] Схаваць гэта сістэмнае паведамленне?
    [one] Схаваць { $count } сістэмнае паведамленне?
    [few] Схаваць { $count } сістэмныя паведамленні?
    [many] Схаваць { $count } сістэмных паведамленняў?
   *[other] Схаваць { $count } сістэмнага паведамлення?
}

system-hide-text = { $count ->
    [1] Сістэмнае паведамленне будзе назаўсёды схавана ад усіх у супольнасці. Гэта нельга адрабіць.
    [one] Сістэмныя паведамленні будуць назаўсёды схаваны ад усіх у супольнасці. Гэта нельга адрабіць.
    [few] Сістэмныя паведамленні будуць назаўсёды схаваны ад усіх у супольнасці. Гэта нельга адрабіць.
    [many] Сістэмныя паведамленні будуць назаўсёды схаваны ад усіх у супольнасці. Гэта нельга адрабіць.
   *[other] Сістэмныя паведамленні будуць назаўсёды схаваны ад усіх у супольнасці. Гэта нельга адрабіць.
}

system-timer-set = <b>{ $name }</b> усталёўвае таймер самазнішчэння: { $duration }

system-timer-off = <b>{ $name }</b> выключае таймер самазнішчэння

system-via-tip = Спасылка-запрашэнне ад { $name }

compose-lock-blocked = Разблакіруйце, каб пісаць паведамленні

compose-lock-dissolved = Гэта супольнасць распушчана.

compose-lock-no-permission = Вы не можаце адпраўляць паведамленні ў гэты канал

compose-lock-key-pending = Ключ, каб пісаць тут, ужо ў дарозе

compose-lock-timed-out = У вас тайм-аўт да { $until }

chat-end-blocked = Заблакіравана: новыя паведамленні адсюль не прыйдуць

chat-end-dissolved = Супольнасць распушчана ўладальнікам.

chat-end-dissolved-named = Супольнасць { $name } распушчана ўладальнікам.

wallpaper-remove-title = Прыбраць шпалеры?

wallpaper-remove-text = Шпалеры будуць прыбраны, і вернецца стандартная тэма афармлення. Змена сінхранізуецца з суразмоўцам і вашымі іншымі прыладамі.

wallpaper-uploading = Запампоўванне…

wallpaper-uploading-percent = Запампоўванне… { $percent }%

block-user-title = Заблакіраваць карыстальніка

block-user-text = Заблакіраваць гэтага карыстальніка? Вы больш не будзеце атрымліваць ад яго асабістыя паведамленні.

chat-notify-failed = Налады апавяшчэнняў

chat-mute-failed = Адключэнне апавяшчэнняў

unread-jump-syncing = Сінхранізацыя…

unread-jump-syncing-percent = Сінхранізацыя… { $percent }%

unread-jump-unreachable = Не ўдалося дайсці да першага непрачытанага паведамлення.

emoji-unavailable-title = Эмодзі недаступны

emoji-unavailable-text = Не ўдалося загрузіць гэты эмодзі: магчыма, сервер не ў сетцы або файл выдалены.

emoji-unavailable-why = Не ўдалося загрузіць гэты эмодзі ({ $why }).

block-user-done = Карыстальнік заблакіраваны

unblock-user-done = Карыстальнік разблакіраваны

unblock-user-title = Разблакіраваць карыстальніка

unblock-user-text = Разблакіраваць карыстальніка { $name }?

request-accept-failed = Не ўдалося прыняць

wallpaper-remove-failed = Не ўдалося прыбраць шпалеры

wallpaper-processing = Апрацоўка выявы...

wallpaper-bad-image = Не ўдалося выкарыстаць гэту выяву

wallpaper-edit-mode = Рэжым рэдагавання ўключаны.

wallpaper-static-title = Толькі статычныя шпалеры

wallpaper-static-text = Шпалеры ў Vector не бываюць анімаванымі, таму мы ўзялі першы кадр вашай выявы.

wallpaper-hidden-title = Шпалеры ў чатах

wallpaper-hidden-text = Шпалеры ўсталяваны. Каб бачыць іх, уключыце параметр <b>Налады → Экран → Шпалеры ў чатах</b>.

wallpaper-not-sent = Не ўдалося адправіць шпалеры

chat-notes = Нататкі

chat-notes-subtitle = Зашыфраваныя нататкі для сябе

chat-call = Пазваніць

chat-options = Параметры чата

chat-menu-self-destruct = Таймер самазнішчэння

chat-menu-auto-translate = Аўтапераклад

chat-menu-edit-channel = Рэдагаваць канал

chat-menu-wallpaper-change = Змяніць шпалеры

chat-menu-wallpaper-remove = Прыбраць шпалеры

self-destruct-permanent = Назаўсёды

self-destruct-channel = Таймер канала ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } год
    [few] { $count } гады
    [many] { $count } гадоў
   *[other] { $count } года
}

self-destruct-weeks = { $count ->
    [one] { $count } тыдзень
    [few] { $count } тыдні
    [many] { $count } тыдняў
   *[other] { $count } тыдня
}

self-destruct-days = { $count ->
    [one] { $count } дзень
    [few] { $count } дні
    [many] { $count } дзён
   *[other] { $count } дня
}

self-destruct-hours = { $count ->
    [one] { $count } гадзіна
    [few] { $count } гадзіны
    [many] { $count } гадзін
   *[other] { $count } гадзіны
}

self-destruct-minutes = { $count ->
    [one] { $count } хвіліна
    [few] { $count } хвіліны
    [many] { $count } хвілін
   *[other] { $count } хвіліны
}

self-destruct-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}

chat-timeline = Паведамленні

day-divider = <b>{ $day }</b>, { $time }

history-loading = Загрузка старых паведамленняў…

history-failed = Не ўдалося загрузіць старыя паведамленні

history-retry = Паўтарыць

chat-unread-divider = Новыя

chat-start-channel-title = Вітаем у канале #{ $name }

chat-start-channel = Гэта пачатак канала.

chat-start-channel-alone = Гэта самы пачатак канала, павітайцеся! 👋

chat-start-limited = Гэта пачатак вашай гісторыі.

chat-start-notes = Гэта пачатак вашых нататак.

chat-start-dm = Гэта пачатак вашай размовы.

unread-jump-lots = Непрачытанага вельмі шмат. Загружаць далей?

unread-jump-count = Новых паведамленняў: { NUMBER($count) }+

request-title = Запыт на перапіску

request-load-pictures = Прыміце, каб загрузіць медыя і профіль

request-load = Прыміце, каб загрузіць медыя

request-block = Заблакіраваць

request-accept = Прыняць

emoji-why-cancelled = Скасавана

emoji-why-not-found = Не знойдзена

emoji-why-invalid = Непрыдатная выява

emoji-why-too-large = Выява занадта вялікая

emoji-why-no-cache = Няма папкі кэша

emoji-why-bad-url = Няправільны URL-адрас эмодзі

emoji-why-integrity = Выява не прайшла праверку цэласнасці

wallpaper-blur = Размыццё

wallpaper-brightness = Яркасць

react-by-1 = рэакцыя: { $a }

react-by-2 = рэакцыя: { $a } і { $b }

react-by-3 = рэакцыя: { $a }, { $b } і { $c }

react-by-more = { $count ->
    [one] рэакцыя: { $a }, { $b }, { $c } і яшчэ { $count }
    [few] рэакцыя: { $a }, { $b }, { $c } і яшчэ { $count }
    [many] рэакцыя: { $a }, { $b }, { $c } і яшчэ { $count }
   *[other] рэакцыя: { $a }, { $b }, { $c } і яшчэ { $count }
}

react-details = Падрабязнасці — правай кнопкай мышы

jump-present = Да апошніх паведамленняў

jump-new = { $count ->
    [one] { $count } новае паведамленне
    [few] { $count } новыя паведамленні
    [many] { $count } новых паведамленняў
   *[other] { $count } новага паведамлення
}

jump-new-many = 99+ новых паведамленняў

share-choose-chat = Выберыце чат, куды пераслаць

self-destruct-share-failed = Таймер самазнішчэння не зменены

self-destruct-unshared = Апошняе паведамленне ад { $name } не знікне само. Магчыма, праграма суразмоўцы яшчэ не падтрымлівае агульны таймер.
