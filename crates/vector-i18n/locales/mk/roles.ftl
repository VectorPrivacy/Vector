### mk: machine-drafted, awaiting review by native speakers.

roles-section-role-list = Листа на улоги
    .keys = улоги листа редослед ранг создај улога дозволи role

roles-section-everyone-permissions = Дозволи
    .keys = сите everyone улога дозволи бан банирај исфрли управување

roles-section-role-display = Приказ
    .keys = улога име боја пристап канал опсег color

roles-section-role-permissions = Дозволи
    .keys = улога дозволи бан банирај исфрли управување permissions

roles-section-role-members = Членови
    .keys = улога членови кој ја има додели дај members

roles-perm-manage-community = Управување со заедницата
    .desc = Менување на името, иконата и описот на заедницата.

roles-perm-manage-channels = Управување со канали
    .desc = Создавање, преименување и бришење канали.

roles-perm-manage-roles = Управување со улоги
    .desc = Создавање и уредување улоги под својата и нивно доделување на членови.

roles-perm-create-invites = Создавање покани
    .desc = Правење линкови за покана и директно канење луѓе.

roles-perm-view-audit-log = Гледање на дневникот на промени
    .desc = Увид во дејствата за модерирање и управување.

roles-perm-kick = Исфрлање членови
    .desc = Отстранување членови со пониска улога. Исфрлен член може повторно да се приклучи.

roles-perm-ban = Банирање членови
    .desc = Банирање членови со пониска улога: веќе не може да пишуваат и трајно го губат пристапот.

roles-perm-manage-messages = Управување со пораки
    .desc = Криење пораки од членови со пониска улога.

roles-perm-pin = Закачување пораки
    .desc = Закачување пораки во канал за да ги гледаат сите.

roles-perm-manage-threads = Управување со нишки
    .desc = Заклучување објави и менување на насловот и ознаките на секоја објава.

roles-perm-timeout = Тајм-аут на членови
    .desc = Привремена забрана за пишување на членови со пониска улога.

roles-perm-manage-nicknames = Управување со прекари
    .desc = Менување на прекарите на членови со пониска улога.

roles-perm-view-channels = Гледање на каналите
    .desc = Каналите се гледаат и се чита напишаното во нив.
roles-perm-view-channels-locks = Додека е исклучено, каналите стануваат приватни: можат да ги читаат само улогите и членовите на кои каналот им дозволува.

roles-perm-send = Испраќање пораки
    .desc = Пишување во каналите.

roles-perm-threads = Испраќање во нишки
    .desc = Одговарање во нишки.

roles-perm-attach = Прикачување датотеки
    .desc = Споделување слики, видеа и датотеки.

roles-perm-react = Додавање реакции
    .desc = Реагирање на пораки.

roles-perm-history = Читање на историјата на пораки
    .desc = Читање на она што е напишано пред да се добие пристап до каналот.

roles-perm-connect = Поврзување
    .desc = Влегување во повици.

roles-perm-speak = Зборување
    .desc = Зборување во повици.

roles-perm-video = Видео
    .desc = Споделување камера или екран во повици.

roles-perm-priority = Приоритетен говорник
    .desc = Стишување на другите додека трае говорот.

roles-perm-mute = Исклучување микрофон на членови
    .desc = Исклучување на микрофонот на членови со пониска улога во повици.

roles-perm-deafen = Исклучување звук на членови
    .desc = Исклучување на звукот на членови со пониска улога во повици.

roles-perm-move = Преместување членови
    .desc = Преместување членови со пониска улога од повик во повик.

roles-perm-mention-everyone = Споменување на @everyone
    .desc = Известување на сите одеднаш и споменување на која било улога.

roles-perm-change-nickname = Менување на својот прекар
    .desc = Избор на сопственото име во заедницата.

roles-group-community = Заедница

roles-group-moderation = Модерирање

roles-group-channels = Канали

roles-group-voice = Глас

roles-group-chat = Разговор

roles-title = Улоги

roles-loading = Се вчитува...

roles-private-channel = приватен канал

roles-owner = Сопственик

roles-none = Сè уште нема улоги. Создај една за да почнеш да им даваш дозволи на членовите.

roles-unnamed = Улога без име

roles-held = { $count ->
    [one] { $count } член
   *[other] { $count } членови
}

roles-held-everyone = сите членови

roles-upgrade-title = Достапни се новите улоги

roles-upgrade-text = @everyone, дозволи за канали и за глас, и улоги што може да се бришат. Сите улоги се пренесуваат, а приватните канали ги читаат истите луѓе.

roles-upgrade = Префрли се

roles-create = Создај улога

roles-lede = Членот ги добива дозволите од сите улоги што ги има. Секоја улога управува само со улогите под неа, затоа редоследот е важен: влечи за да ги подредиш.

roles-count = { $max ->
    [one] { $count } од { $max } улога
   *[other] { $count } од { $max } улоги
}

roles-back = Сите улоги

roles-everyone-lede = Она што секој член го има и без улога. Улогата може само да додаде, никогаш да одземе.

roles-custom-colour = Своја боја

roles-preview-unnamed = нова улога

roles-new = Нова улога

roles-read-only = Улогата е еднаква на твојата или повисока, па можеш да ја видиш, но не и да ја смениш.

roles-name = Име на улогата

roles-colour = Боја на улогата

roles-display-separately = Прикажувај ги членовите одделно
    .desc = Во листата на членови се прикажуваат под името на улогата.

roles-mentionable = Секој може да ја спомне улогава
    .desc = Инаку известување праќаат само членовите што може да спомнат @everyone.

roles-access = Пристап

roles-access-every-channel = Сите канали

roles-access-only = Само #{ $channel }

roles-access-hint = Улога врзана за приватен канал е всушност неговата листа за пристап: кој ја има, може да го чита каналот. Ова не може да се смени откако улогата ќе се создаде.

roles-access-scoped = Само #{ $channel }. Кој ја има улогава, може да го чита каналот.

roles-access-everywhere = Сите канали.

roles-permissions-lede = Можеш да вклучуваш само дозволи што и ти ги имаш.

roles-all-hold = Улогава веќе ја имаат сите.

roles-no-matches = Нема резултати.

roles-cancel = Откажи

roles-adding = Се додава...

roles-add = Додај

roles-add-count = Додај ({ $count })

roles-nobody = Сè уште никој ја нема улогава.

roles-remove = Отстрани од улогата

roles-members = Членови

roles-add-members = Додај членови

roles-delete = Избриши улога

roles-new-name = нова улога

roles-this-role = оваа улога

roles-delete-title = Избриши улога

roles-delete-text = { $holders ->
    [0] Да се избрише { $name }? Ова не може да се врати.
    [one] Да се избрише { $name }? Дозволите од неа ќе ги изгуби { $holders } член. Ова не може да се врати.
   *[other] Да се избрише { $name }? Дозволите од неа ќе ги изгубат { $holders } членови. Ова не може да се врати.
}

roles-switch-title = Префрли се на новите улоги

roles-switch-text = Додава @everyone, дозволи за канали и бришење улоги. Сите улоги се пренесуваат. Членовите со постара верзија на Vector ги задржуваат улогите од пред префрлањето и нема да ги гледаат подоцнежните промени додека не ја ажурираат апликацијата.

roles-switch = Префрли се

roles-name-required = Улогата мора да има име

roles-change-failed = Улогите не се сменија

roles-holders-failed = Не се смени кој ја има улогата
