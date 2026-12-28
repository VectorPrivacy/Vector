### ru: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Загрузка остановилась: { $server } ничего не принимает уже { $seconds } с (отправлено { $sent } из { $total } байт)
core-upload-stalled-received-all-bytes = Загрузка остановилась: { $server } получил весь файл ({ $total } байт), но не ответил за { $seconds } с
core-upload-request-failed = Не удалось отправить файл: { $error }
core-upload-no-upload-attempts-were = Загрузка даже не началась
core-upload-accepted-upload-but-blob = { $server } принял файл, но не отдаёт его обратно
core-upload-no-media-server-configured = Вы не добавили ни одного медиасервера.
core-upload-accept-files = { $host } не принимает файлы типа { $kind }.
core-upload-refused-files-before = { $host } уже отклонял файлы размером { $size }.
core-upload-today-upload-allowance-used = Дневной лимит на { $host } исчерпан: загружено { $used } из { $limit }. Он обновится в полночь по UTC.
core-upload-today-s-upload-allowance-on-is = Дневной лимит на { $host } исчерпан. Он обновится в полночь по UTC.
core-upload-storage-full-delete-some = На { $host } у вас закончилось место ({ $used } из { $limit }). Удалите там часть файлов или выберите другой сервер.
core-upload-storage-full = На { $host } у вас закончилось место.
core-upload-allows-files-up-account = Для вашего аккаунта { $host } принимает файлы до { $limit }.
core-upload-accept-file-large = { $host } не принимает файлы такого размера.
core-upload-accept-kind-file = { $host } не принимает файлы такого типа.
core-upload-only-takes-uploads-from = { $host } принимает файлы только от знакомых ему аккаунтов Vector. { $detail }
core-upload-rate-limiting-try-again = { $host } просит не спешить: попробуйте снова через { $seconds } с.
core-upload-is-rate-limiting-you-try-again = { $host } просит не спешить: попробуйте чуть позже.
core-upload-out-space = На { $host } закончилось место.
core-upload-blocked-file = { $host } заблокировал этот файл.
core-upload-vector-checking-time-relays = Vector сверяет время с вашими релеями, попробуйте через пару секунд.
core-upload-turn-decentralised-clock-settings = Включите «Часы по релеям» в настройках или настройте автоматическое обновление часов на этом устройстве.
core-upload-rejected-upload-signature-timestamp = { $host } не принял время в подписи. Возможно, часы на этом устройстве сбились.
core-upload-rejected-upload-authorization = { $host } не разрешил загрузку ({ $detail }).
core-upload-hit-internal-error = На { $host } произошла внутренняя ошибка.
core-upload-refused-vector-upload-signature = { $host } не принял подпись Vector ({ $detail }).
core-upload-having-trouble-http = На { $host } неполадки (HTTP { $status }).
core-upload-request-failed-short = Не удалось отправить файл
core-upload-cancelled = Загрузка отменена
core-upload-stalled = Загрузка остановилась
core-upload-stopped-accepting-file-mid = { $host } прервал приём файла на середине.
core-upload-could-not-reached = Не удалось связаться с { $host }.
core-upload-altered-file-instead-storing = { $host } не сохранил файл как есть, а изменил его.
core-upload-no-media-server-is-configured-add = Вы не добавили ни одного медиасервера. Это можно сделать в Настройки → Сеть.
core-upload-no-media-server-accepted = Ни один медиасервер не принял файл
core-upload-i2p-only-media-servers = Включён режим «Только I2P», поэтому ваши медиасерверы отключены.
core-upload-take-uploads-from-account = { $host } не принимает загрузки от этого аккаунта.
core-upload-allows-files-up = { $host } принимает файлы до { $bytes }.
core-upload-invalid-server-url = Неверный адрес сервера: { $error }
core-upload-clock-slow = Судя по { $host }, часы на этом устройстве отстают примерно на { $span }. { $hint }
core-upload-clock-fast = Судя по { $host }, часы на этом устройстве спешат примерно на { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } секунду
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}
core-span-minutes = { $count ->
    [one] { $count } минуту
    [few] { $count } минуты
    [many] { $count } минут
   *[other] { $count } минуты
}
core-span-hours = { $count ->
    [one] { $count } час
    [few] { $count } часа
    [many] { $count } часов
   *[other] { $count } часа
}
core-span-days = { $count ->
    [one] { $count } день
    [few] { $count } дня
    [many] { $count } дней
   *[other] { $count } дня
}

core-media-server-url-cannot-empty = Введите адрес
core-media-server-url-must-use-https = Адрес должен начинаться с https:// или http://
core-media-server-url-must-include-host = В адресе не хватает имени сервера
core-media-server-invalid-url = Неверный адрес: { $error }

core-reaction-message-reached-reaction-limit = Больше реакций к этому сообщению не добавить
core-reaction-used-all-new-reactions = Новых реакций к этому сообщению у вас больше нет

core-call-calls-not-available = Звонки недоступны
core-call-voice-available-platform-yet = На этой платформе звонков пока нет
core-call-not-available-platform = Недоступно на этой платформе
core-call-not-valid-npub = Это не npub
core-call-leave-voice-channel-first = Сначала выйдите из голосового канала
core-call-already-call = Вы уже в звонке
core-call-no-incoming-call-accept = Сейчас вам никто не звонит
core-call-no-call = Нет звонка
core-call-they-cannot-receive-video = Собеседник не может принимать видео
core-call-their-vector-cannot-play = Vector собеседника не может показать ваше видео. Нужна версия поновее.
core-call-screen-recording-off-vector = Vector запрещена запись экрана в системных настройках

core-voice-not-call = Вы не в этом звонке
core-voice-unavailable = Голосовая связь недоступна: { $error }
core-voice-end-call-first = Сначала завершите звонок
core-voice-channel = Это не голосовой канал
core-voice-channel-key-hasn-arrived = Ключ этого канала ещё не пришёл
core-voice-connect-channel = Вы не можете подключиться к этому каналу
core-voice-share-video-channel = В этом канале вам нельзя показывать видео
core-voice-not-in-that-call = Вы не в этом звонке
core-voice-moderator-muted-call = Модератор выключил вам микрофон в этом звонке
core-voice-moderator-deafened-call = Модератор отключил вам звук в этом звонке
core-voice-video-ready-call-yet = Видео в этом звонке пока не готово
core-voice-they-share-video-here = Здесь собеседник не может показывать видео
core-voice-no-such-channel = Такого канала нет

core-preset-one-message = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
} в одном сообщении
core-preset-window = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
} за выбранное время
core-preset-trips = Сработает: { $thresholds }.
core-preset-list-matched-whole-words = В списке { $count ->
    [one] { $count } слово
    [few] { $count } слова
    [many] { $count } слов
   *[other] { $count } слова
}. Ищутся целые слова, если не добавить к ним *.
core-preset-link-domains = Домены ссылок
core-preset-blocked-subdomains-included = { $count ->
    [one] Заблокирован { $count } домен
    [few] Заблокировано { $count } домена
    [many] Заблокировано { $count } доменов
   *[other] Заблокировано { $count } домена
}, вместе с поддоменами.
core-preset-same-message-repeated = Одно и то же сообщение
core-preset-one-account-posting-same = Один аккаунт повторяет одно и то же в течение { $minutes ->
    [one] { $minutes } минуты
    [few] { $minutes } минут
    [many] { $minutes } минут
   *[other] { $minutes } минуты
}. Заглавные буквы, знаки препинания и цифры не важны, так что менять их бесполезно.
core-preset-one-account-posting-the-same-thing = Один аккаунт повторяет одно и то же. Заглавные буквы, знаки препинания и цифры не важны, так что менять их бесполезно.
core-preset-posting-too-fast = Слишком частые сообщения
core-preset-one-account-messages-counted = Сколько сообщений один аккаунт отправил за { $seconds ->
    [one] { $seconds } секунду
    [few] { $seconds } секунды
    [many] { $seconds } секунд
   *[other] { $seconds } секунды
}, о чём бы они ни были.
core-preset-mass-tagging = Массовые упоминания
core-preset-how-many-distinct-people = Сколько РАЗНЫХ людей упомянуто в одном сообщении. Повторные упоминания одного человека не считаются.
core-preset-many-accounts-one-line = Много аккаунтов, одна фраза
core-preset-more-separate-accounts-posting = Не меньше { $count } разных аккаунтов одновременно пишут одно и то же. Так выглядит рейд.
core-preset-join-flood = Наплыв новичков
core-preset-more-joins-within-minutes = Не меньше { $count } новых участников за { $minutes ->
    [one] { $minutes } минуту
    [few] { $minutes } минуты
    [many] { $minutes } минут
   *[other] { $minutes } минуты
}.
core-preset-new-account = Новый аккаунт
core-preset-joined-less-than-hours = В сообществе меньше { $hours ->
    [one] { $hours } часа
    [few] { $hours } часов
    [many] { $hours } часов
   *[other] { $hours } часа
}.
core-preset-barely-posted = Почти нет сообщений
core-preset-posted-most = За всё время не больше { $count ->
    [one] { $count } сообщения
    [few] { $count } сообщений
    [many] { $count } сообщений
   *[other] { $count } сообщения
}.
core-preset-someone-posts-word-from = Кто-то написал слово из вашего списка.
core-preset-words-catch = Какие слова ловить
core-preset-one-per-line-use = По одному в строке. Напишите *слово*, чтобы находить его и внутри других слов.
core-preset-someone-posts-link-domain = Кто-то отправил ссылку на домен из вашего списка.
core-preset-domains-block = Домены для блокировки
core-preset-one-per-line-matches = По одному в строке. Поддомены тоже учитываются.
core-preset-one-account-posting-same-thing-over-over = Один аккаунт повторяет одно и то же в течение получаса. Заглавные буквы, знаки препинания и цифры не важны, так что менять их бесполезно.
core-preset-one-message-naming-crowd = Сообщение, в котором упомянута целая толпа. Считаются разные люди: двадцать упоминаний одного человека раздражают, но это не рейд.
core-preset-one-account-posting-faster = Аккаунт пишет быстрее, чем обычный человек успевает печатать. Так ловятся спамеры, которые каждый раз чуть меняют текст.
core-preset-over-how-many-seconds = За сколько секунд
core-preset-span-counts-within-10 = За какое время считать. 10 поймает короткий всплеск, 60 — долгий поток.
core-preset-separate-accounts-posting-same = Разные аккаунты одновременно пишут одно и то же. Так выглядит рейд.
core-preset-vector-defaults = Правила Vector по умолчанию
core-preset-raid-detection-running-here = Защита от рейдов здесь уже работает. Откройте, чтобы посмотреть все правила или сохранить свою версию.
core-preset-swarm-fresh-accounts-posting = Толпа новых аккаунтов пишет одно и то же
core-preset-built-anti-raid-policy = Встроенная защита от рейдов: вовремя замечает рейд и показывает вам список подозрительных аккаунтов, чтобы быстро навести порядок.
core-preset-what-these-rules-do = Что делают эти правила
core-preset-every-rule-runs-here = Все правила, которые здесь действуют, по порядку.
core-preset-how-much-takes-trip = Когда срабатывает правило и насколько можно верить результату.
core-preset-scam-links = Мошеннические ссылки
core-preset-blocks-link-shorteners-redirectors = Блокирует сокращённые ссылки и переадресации, за которыми прячутся мошенники.
core-preset-claim-airdrop-bit-ly = Забирай свой airdrop: bit.ly/…
core-preset-only-catches-shorteners-bundled = Ловит только сокращатели из встроенного списка и домены, которые вы добавите сами.
core-preset-also-block-these-domains = Заблокировать ещё и эти домены
core-preset-one-per-line-bundled = По одному в строке. Встроенный список сокращателей действует всегда.
core-preset-never-flag-these-domains = Эти домены не трогать
core-preset-own-links-docs-anything = Ваши ссылки, документы, всё, чему вы доверяете.
core-preset-no-spam = Без спама
core-preset-same-message-over-over = Одно и то же сообщение снова и снова, от одного аккаунта или от многих.
core-preset-same-pitch-twelve-times = Одна и та же реклама двенадцать раз
core-preset-counts-shapes-not-words = Важен сам текст, а не мелочи: замена заглавных букв, знаков или цифр спамеру не поможет.
core-preset-word-filter = Фильтр слов
core-preset-any-list-words-choose = Ваш список слов, при желании с исключениями для отдельных каналов.
core-preset-spoilers-slurs-scam-phrase = Спойлеры, оскорбления или фразы мошенников
core-preset-whole-words-default-filtering = По умолчанию ищутся целые слова: фильтр «кот» не тронет «который».
core-preset-allowed-these-channels = Разрешено в этих каналах
core-preset-filter-ignores-these-channels = В этих каналах фильтр не действует.
core-preset-mass-tagging-name = Массовые упоминания
core-preset-one-message-names-crowd = Сообщение, в котором упомянута толпа, а не один человек.
core-preset-post-tagging-twelve-people = Сообщение, где упомянуты сразу двенадцать человек
core-preset-counts-distinct-people-per = Считаются разные люди в одном сообщении: двадцать упоминаний одного человека считаются за одно.
core-preset-announcement-channels-where-tagging = Каналы с объявлениями, где упоминать всех и нужно.
core-preset-rate-limit = Слишком частые сообщения
core-preset-too-many-messages-too = Слишком много сообщений подряд от одного аккаунта, о чём бы они ни были.
core-preset-twelve-messages-ten-seconds = Двенадцать сообщений за десять секунд
core-preset-counts-messages-not-content = Считается количество, а не содержание. В бурном разговоре может попасться и обычный быстрый собеседник, поэтому сначала загляните в предпросмотр.
core-preset-start-from-scratch = С чистого листа
core-preset-empty-policy-name-add = Пустой набор правил. Назовите его, добавьте нужные правила и посмотрите, что они поймают, прежде чем включать.
core-preset-whatever-community-actually-needs = То, что нужно именно вашему сообществу
core-preset-policy-no-rules-catches = Набор без правил ничего не ловит, и предпросмотр об этом скажет.
core-preset-policy-name = Название набора
core-preset-what-will-see-list = Так он будет называться в списке.
core-preset-add-many-like-any = Добавьте сколько угодно правил. Чтобы отметить участника, хватит любого из них.
core-preset-these-channels-ignored-entirely = В этих каналах набор не действует.
core-preset-new-policy = Новый набор правил
core-preset-words = Слова
core-preset-patterns = Шаблоны
core-preset-rules = Правила
core-preset-expressions = С каждым сообщением { $count ->
    [one] сверяется { $count } выражение
    [few] сверяются { $count } выражения
    [many] сверяется { $count } выражений
   *[other] сверяется { $count } выражения
}.
core-preset-hits = { $count ->
    [one] { $count } совпадение
    [few] { $count } совпадения
    [many] { $count } совпадений
   *[other] { $count } совпадения
}
core-preset-then = { $first }, затем { $next }

core-policy-posted-same-message-other = Такое же сообщение у { $count } { $count ->
    [one] другого участника
    [few] других участников
    [many] других участников
   *[other] других участников
} — «{ $quoted }»
core-policy-joined-burst = Вступление вместе с толпой: { $count }
core-policy-barely-posted = Почти нет сообщений
core-policy-repeated-one-message-times = Одно сообщение повторено { $count ->
    [1] один раз
    [one] { $count } раз
    [few] { $count } раза
    [many] { $count } раз
   *[other] { $count } раза
}
core-policy-posted-flagged-link = { $count ->
    [one] Опубликована { $count } отмеченная ссылка
    [few] Опубликованы { $count } отмеченные ссылки
    [many] Опубликовано { $count } отмеченных ссылок
   *[other] Опубликовано { $count } отмеченной ссылки
}
core-policy-posted-flagged-link-s = { $count ->
    [one] Опубликована { $count } отмеченная ссылка
    [few] Опубликованы { $count } отмеченные ссылки
    [many] Опубликовано { $count } отмеченных ссылок
   *[other] Опубликовано { $count } отмеченной ссылки
}: { $domains }
core-policy-used-time = Использовано: { $name } { $count ->
    [1] (один раз)
    [one] ({ $count } раз)
    [few] ({ $count } раза)
    [many] ({ $count } раз)
   *[other] ({ $count } раза)
}
core-policy-matched-rule = Сработало правило { $rule }
core-policy-long-standing-member = Давно в сообществе
core-policy-sent-messages = Отправлено { $count ->
    [one] { $count } сообщение
    [few] { $count } сообщения
    [many] { $count } сообщений
   *[other] { $count } сообщения
} за { $seconds } с

core-raid-community-owner = Владелец сообщества
core-raid-holds-role = Имеет роль
core-raid-posted-same-message-other = Такое же сообщение у { $count } { $count ->
    [one] другого участника
    [few] других участников
    [many] других участников
   *[other] других участников
}
core-raid-joined-last-24h = Вступление за последние 24 ч
core-raid-never-posted = Ни одного сообщения
core-raid-only-message = Всего { $count ->
    [one] { $count } сообщение
    [few] { $count } сообщения
    [many] { $count } сообщений
   *[other] { $count } сообщения
}
core-raid-repeats-one-message = Повторяет одно сообщение
core-raid-long-standing-active-member = Давно в сообществе и часто пишет
core-raid-varied-conversation-history = Разные разговоры, не спам

core-community-svg-supported-community-icons = SVG не поддерживается для значков и баннеров сообщества
core-community-relay-stopped-answering = Релей перестал отвечать
core-community-still-connecting-wait-moment = { $network } всё ещё подключается. Подождите немного и повторите.
core-community-none-community-relays-reachable = Через { $network } не удаётся связаться ни с одним релеем этого сообщества.
core-community-no-relay-accepted-event = Ни один релей это не принял
core-community-no-relay-accepted-the-event-within = Ни один релей это не принял за { $seconds } с
core-community-only-community-staff-hold = Ключ для записи есть только у команды сообщества; попросите администратора ещё раз выдать вам роль
core-community-already-invite-link-labeled = Ссылка-приглашение с названием «{ $label }» у вас уже есть. Придумайте другое название.
core-community-needs-permission = Для действия «{ $action }» нужно право «{ $permission }»
core-community-category-needs-name = У категории должно быть название
core-community-holds-most-categories = В сообществе может быть не больше { $max } категорий
core-community-no-room-another-category = Для ещё одной категории нет места
core-community-no-room-between-those = Между этими категориями нет места
core-community-no-room-between-those-channels = Между этими каналами нет места
core-community-category-sets-own-permissions = У этой категории свои права, поэтому для канала в ней нужно право «Управлять ролями»
core-community-duplicate-private-channel-read = Нельзя дублировать приватный канал, к которому у вас нет доступа
core-community-channel-permissions-set-above = У этого канала права, заданные выше ваших ролей, поэтому дублировать его может только тот, кто выше вас
core-community-channel-made-but-not = Канал создан, но скопировать удалось не всё: { $error }
core-community-no-room-order-these = Расставить в таком порядке не получится
core-community-making-channel-private-needs = Чтобы сделать канал приватным, сначала переведите сообщество на новые роли
core-community-only-edit-private-channel = Изменить можно только тот приватный канал, который вам доступен
core-community-turn-view-channel-back = Снова включите «Просматривать канал» для всех, прежде чем делать этот канал публичным
core-community-channel-public-every-member = Это публичный канал: его и так читают все участники
core-community-channel-is-public-every-member-already = Это публичный канал: его и так читают все участники
core-community-not-authorized-manage-channel = У вас нет права управлять доступом к этому каналу
core-community-channel-no-permission-less = У канала нет роли, которая давала бы только доступ
core-community-channel-public-there-no = Это публичный канал: отзывать доступ не у кого
core-community-owner-supreme-cannot-removed = Владельца удалить нельзя
core-community-channel-access-role-not = Роль доступа к этому каналу ещё не дошла до этого устройства. Попробуйте чуть позже
core-community-we-hold-no-key = На этом устройстве нет ключа этого канала, поэтому сменить его нельзя
core-community-roster-read-whole-no = Список участников загрузился не целиком, поэтому ключи каналов пока не сменились
core-community-the-roster-couldn-t-be-read = Список участников загрузился не целиком, поэтому ключи каналов пока не сменились. Vector скоро попробует снова
core-community-too-many-invite-links = Слишком много ссылок-приглашений: отзовите часть или дождитесь, пока у них истечёт срок
core-community-private-channel-key-not = Ключ этого приватного канала ещё не пришёл
core-community-copy-invite-list-read = Не удалось прочитать копию вашего списка приглашений, поэтому она оставлена как есть: { $error }
core-community-channel-pins-sealed-under = Закреплённые сообщения этого канала зашифрованы ключом, которого у вас нет. Если закрепить что-то сейчас, они сотрутся
core-community-channel-already-holds-pins = В этом канале уже { $max } закреплённых. Сначала открепите что-нибудь
core-dm-already-holds-pins = В этом чате уже { $max } закреплённых. Сначала открепите что-нибудь.
core-community-message-not-found-device = Этого сообщения нет в истории на этом устройстве
core-community-message-wrap-no-longer = Релеи сообщества больше не хранят это сообщение
core-community-message-from-key-epoch = Это сообщение зашифровано старым ключом, которого на этом устройстве уже нет
core-community-message-seal-form-cannot = Такое сообщение закрепить нельзя
core-community-message-proof-did-not = Не удалось подтвердить подлинность этого сообщения
core-community-message-from-root-epoch = Это сообщение зашифровано старым ключом сообщества, которого на этом устройстве уже нет
core-community-no-invite-list-found = Не нашлось приглашений, которые можно отозвать
core-community-control-plane-read-whole = Данные управления сообществом загрузились не целиком
core-community-invite-expired = Срок действия этого приглашения истёк
core-community-invite-link-been-revoked = Эту ссылку-приглашение отозвали
core-community-invite-bundle-not-found = Релеи не нашли это приглашение
core-community-timed-out-here-until = У вас здесь тайм-аут до { $time }
core-community-not-authorized-kick-member = У вас нет права исключить этого участника
core-community-only-time-out-members = Дать тайм-аут можно только участникам ниже вас, и для этого нужно право «Давать тайм-аут участникам»
core-community-nickname-hold-line-breaks = В нике не может быть переносов строк и служебных символов
core-community-nickname-most-characters = Ник может быть не длиннее { $max } символов
core-community-change-nickname-here = Здесь вам нельзя менять ник
core-community-only-change-nicknames-members = Менять ники можно только участникам ниже вас, и для этого нужно право «Управлять никами»
core-community-do-not-outrank-member = Этот участник не ниже вас
core-community-rescuing-stranded-members-requires = Вернуть потерявших доступ участников может только владелец или тот, у кого есть право «Банить участников»
core-community-rescue-requires-split-community = Это нужно, только если сообщество разделилось
core-community-dissolved-accepts-no-new = Это сообщество распущено, модерировать его больше нельзя
core-community-hide-message-channel = В этом канале вы не можете скрыть это сообщение
core-community-hide-system-channel = Вы не можете скрывать системные сообщения в этом канале
core-community-only-owner-dissolve-community = Распустить сообщество может только владелец
core-community-been-dissolved-cannot-founded = Это сообщество распущено, ключи сменить уже нельзя
core-community-founding-requires-ban-permission = Чтобы сменить ключи сообщества, нужно право «Банить участников» и роль выше всех, кого вы удаляете
core-community-control-plane-too-deep = Сейчас не удаётся целиком прочитать данные управления сообществом. Смена ключей остановлена, чтобы никто из участников не потерял доступ.
core-community-do-member = С этим участником так нельзя
core-community-move-them-voice-channel = Перемещать можно только в голосовой канал
core-community-banned-from-community = Вы в бане в этом сообществе
core-community-fragment-would-not-open = Одна часть списка не открылась, а она может быть самой новой, поэтому ничего не записано
core-community-no-relay-we-write = Ни один из ваших релеев не ответил
core-community-hold-fragments-refusing-rewrite = Загрузилось { $count } из { $total } частей списка, поэтому ничего не перезаписано
core-community-tombstone-published-but-relays = Сообщение о роспуске отправлено, но на релеях его нет
core-community-admin-rights-synced-device = Ваши права администратора ещё не дошли до этого устройства. Откройте сообщество заново и попробуйте снова
core-community-founded-mid-action-epoch = Пока вы это делали, у сообщества сменились ключи ({ $old } -> { $new }). Попробуйте снова
core-community-hold-community-staff-write = У вас нет ключа команды этого сообщества, поэтому принять кого-то в команду пока нельзя
core-community-held-staff-write-key = Ключ команды этого сообщества повреждён. Синхронизируйте сообщество и попробуйте снова
core-community-only-community-owner-grant = Выдать @admin может только владелец сообщества
core-community-only-community-owner-revoke = Отозвать @admin может только владелец сообщества
core-community-managing-roles-needs-manage = Для этого нужно право «Управлять ролями»
core-community-role-current-state-could = Не удалось получить свежие данные об этой роли. Попробуйте чуть позже
core-community-holds-most-roles = В сообществе может быть не больше { $max } ролей
core-community-there-no-room-beneath = Под вашей ролью нет места для новой. Сначала поменяйте порядок ролей
core-community-give-role-permissions-hold = Нельзя дать роли права, которых нет у вас
core-community-only-edit-roles-beneath = Редактировать можно только роли ниже вашей
core-community-role-channel-changed-once = У созданной роли канал изменить нельзя
core-community-move-permissions-hold = Нельзя переместить «{ $role }»: у неё есть права, которых нет у вас
core-community-still-uses-legacy-roster = Это сообщество всё ещё на старых ролях
core-community-roles-read-try-again = Не удалось прочитать роли сообщества, попробуйте снова
core-community-no-room-left-bottom = Внизу не осталось места. Сначала поменяйте порядок ролей
core-community-only-move-roles-beneath = Перемещать можно только роли ниже вашей и только на место ниже вашей
core-community-no-room-between-those-roles-move = Между этими ролями нет места. Сначала сдвиньте соседнюю
core-community-moving-there-would-take = Если переместить «{ $role }» туда, её лишатся участники, которым вы не можете её вернуть
core-community-only-delete-roles-beneath = Удалять можно только роли ниже вашей
core-community-give-everyone-permissions-hold = Нельзя дать всем права, которых нет у вас
core-community-only-channel-permissions-set = Для отдельного канала можно задать только права канала
core-community-no-such-channel-category = Нет такого канала или категории
core-community-owner-holds-every-permission = У владельца есть все права везде
core-community-only-set-permissions-hold = Настраивать можно только те права, что есть у вас, и только для ролей и участников ниже вас
core-community-syncing-swaps-permissions-set = При синхронизации изменятся права, которые вам недоступны. Попросите того, кому доступны
core-community-change-who-see-private = Нельзя менять, кто видит этот приватный канал: у вас самих нет к нему доступа.
core-community-device-hold-channel-key = На этом устройстве нет ключа этого канала
core-community-active-signer-account = Подключено приложение для подписи от другого аккаунта
core-community-roster-read-whole-no-key-delivered = Список участников загрузился не целиком, поэтому ключ никому не отправлен
core-community-only-owner-moves-community = Перевести сообщество на новые роли может только владелец
core-community-already-uses-new-roles = Это сообщество уже использует новые роли
core-community-moves-new-roles-most = Сообщество можно перевести на новые роли, если в нём не более { $max } каналов
core-community-too-many-roles-carry = Слишком много ролей для переноса
core-community-the-control-plane-couldn-t-be = Данные управления сообществом загрузились не целиком, ничего не изменено
core-community-member-holds-permissions-their = У этого участника есть права, которых нет у вас, поэтому его изменения не сохранить. Попросите того, у кого они есть
core-community-member-decided-more-than = Этот участник изменил больше, чем помещается в одну запись. Ничего не изменено
core-community-member-earlier-record-being = Прежняя запись этого участника сейчас недоступна, поэтому ничего не изменено. Попробуйте чуть позже
core-community-only-owner-sets-owner = Роли владельца может менять только сам владелец
core-community-owner-holds-roles-only = У владельца могут быть роли, только если сообщество на новых ролях
core-community-only-change-roles-members = Менять роли можно только участникам ниже вас
core-community-grant-beneath-own-role = Нельзя выдать «{ $role }»: эта роль не ниже вашей
core-community-remove-beneath-own-role = Нельзя снять «{ $role }»: эта роль не ниже вашей
core-community-member-holds-most-roles = У участника может быть не больше { $max } ролей
core-community-give-opens-access-someone = Нельзя выдать { $what }: это откроет { $channels }, а у вас туда нет доступа. Попросите того, у кого он есть, или сначала получите его сами.
core-community-member-current-grant-could = Не удалось получить свежие данные о правах участника. Попробуйте чуть позже
core-community-editing-banlist-needs-ban = Чтобы менять список банов, нужно право «Банить участников»
core-community-you-do-not-outrank-a-member = Среди тех, кого вы хотите забанить, есть участник не ниже вас
core-community-private-channel-details-sealed = Данные этого приватного канала зашифрованы ключом, которого нет на этом устройстве
core-community-history-read-full-try = Историю сообщества не удалось прочитать целиком, попробуйте чуть позже

core-move-relay-address = { $address } — не адрес релея
core-move-community-needs-least-one = Сообществу нужен хотя бы один релей
core-move-community-lists-most-relays = У сообщества может быть не больше { $max } релеев
core-move-answer = { $relay } не ответил
core-move-account-changed-during-move = Во время переноса сменился аккаунт
core-move-accept-which-concord-community = { $relay } не принимает { $what }, а сообществу Concord это нужно, поэтому ничего не изменено. Ответ релея: { $error }
core-move-rate-limiting-check-relay = Релей ограничивал частоту запросов во время проверки. Когда в сообществе много общения, сообщения на нём могут теряться.
core-move-said-saved-test-but = { $relay } ответил, что сохранил проверочную запись ({ $what }), но не отдаёт её обратно, поэтому ничего не изменено. { $load }
core-move-only-reached-over-device = { $relay } доступен только через { $kind }, а это устройство сейчас не использует { $kind }. Проверить релей не удалось, ничего не изменено.
core-move-checking = Проверка { $relay }
core-move-checking-relays = Проверка: { $count ->
    [one] { $count } релей
    [few] { $count } релея
    [many] { $count } релеев
   *[other] { $count } релея
}
core-move-copying-message-history-far = Копирование истории сообщений (уже { $count })
core-move-refused-some-message-history = { $relay } принял не всю историю сообщений ({ $error })
core-move-catching-up-anything-posted = Переносим то, что написали за это время
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } историю канала
    [few] { $count } истории каналов
    [many] { $count } историй каналов
   *[other] { $count } истории каналов
} не удалось прочитать целиком на старых релеях, поэтому на новых может не хватать части старых сообщений
core-move-reading-community-from-relays = Чтение сообщества с релеев
core-move-none-relays-could-read = Не удалось прочитать данные ни с одного релея
core-move-read-end = Не удалось дочитать данные с { $relay }
core-move-read-whole = Удалось прочитать не всё
core-move-community-rules-read-full = Данные этого сообщества удалось прочитать не полностью ({ $error }), поэтому ничего не изменено.
core-move-parts-community-history-read = { $count ->
    [one] { $count } часть истории сообщества
    [few] { $count } части истории сообщества
    [many] { $count } частей истории сообщества
   *[other] { $count } части истории сообщества
} не удалось прочитать целиком на старых релеях
core-move-copying-community-structure = Копирование структуры сообщества
core-move-accept-all-community-events = { $relay } принял не все данные сообщества, поэтому ничего не изменено. Ответ релея: { $error }
core-move-confirming-holds = Проверяем, всё ли сохранилось на { $relay }
core-move-accepted-community-events-but = { $relay } принял данные сообщества, но отдаёт обратно не все, поэтому ничего не изменено.
core-move-announcing-move = Сообщаем о переносе
core-move-community-no-longer-held = Этого сообщества больше нет на этом устройстве
core-move-community-relays-changed-while = Пока шёл перенос, релеи сообщества изменились, поэтому объявления не было. Попробуйте снова
core-move-none-current-relays-took = Ни один из нынешних релеев не принял объявление. Участники не узнали бы о переносе, поэтому ничего не изменено ({ $error })
core-move-take-announcement = { $relay } не принял объявление ({ $error })
core-move-updating-community-list = Обновление вашего списка сообществ

core-channel-join-calls-channel = Вы не можете заходить в звонки в этом канале
core-channel-only-channel-writers-post = Писать здесь могут только те, кому это разрешено

core-crypto-account-changed-before-write = Аккаунт сменился, прежде чем это сохранилось
core-crypto-decryption-failed-wrong-key = Не удалось расшифровать (неверный ключ или повреждённые данные)
core-crypto-account-key-derivation-from = Этот аккаунт защищён в более новой версии Vector. Обновите приложение, чтобы его открыть
core-crypto-account-key-derivation-record = Данные для разблокировки этого аккаунта повреждены
core-crypto-account-encryption-changed-while = Во время разблокировки изменилось шифрование аккаунта. Введите PIN-код ещё раз
core-crypto-incorrect-password = Неверный пароль
core-crypto-encryption-failed = Не удалось зашифровать: { $error }
core-crypto-file-too-large-encrypt = Файл слишком большой для одного вложения (больше 64 ГиБ)
core-crypto-refusing-download-name-outside = Имя файла ведёт за пределы папки загрузок, поэтому он не скачан
core-crypto-file-changed-while-being = Файл изменился во время отправки. Прикрепите его снова, чтобы отправить.

core-delete-account-changed-before-deletion = Аккаунт сменился, прежде чем удаление было подписано

core-emoji-pack-not-found-any = Набора нет ни на одном релее
core-emoji-equip-most-packs-remove = Одновременно можно использовать не больше { $max } наборов. Уберите один, чтобы добавить другой.
core-emoji-pack-hold-most-emojis = В наборе может быть не больше { $max } эмодзи.
core-emoji-cannot-delete-pack-own = Чужой набор удалить нельзя
core-emoji-account-swapped-during-reorder = Во время сортировки сменился аккаунт, порядок не изменён

core-send-too-large-send-once = Слишком большое сообщение: { $size } после шифрования, а релеи принимают не больше 64 КБ
core-send-read-file = Не удалось прочитать файл: { $error }
core-send-upload-failed = Не удалось загрузить
core-send-upload-failed-error = Не удалось загрузить: { $error }
core-send-no-relay-accepted-message = Ни один релей не принял сообщение.
core-send-failed-send-dm-after = Личное сообщение не отправилось, хотя было { $max } попыток: его не принял ни один релей
core-send-invalid-npub = Неверный npub: { $error }

core-i2p-service-port-i2p-sam = На порту { $port } работает не мост I2P SAM.
core-i2p-sam-port = SAM { $version } на порту { $port }
core-i2p-not-answering = Не отвечает
core-i2p-building = Строится… { $seconds } с
core-i2p-off-i2p-only = Выкл. (только I2P)
core-i2p-no-outproxy-answering = Ни один outproxy не отвечает
core-i2p-through = Через { $name }
core-i2p-not-used-yet = Ещё не использовался
core-i2p-reach-i2p-router-127 = Нет связи с роутером I2P на 127.0.0.1:{ $port }.
core-i2p-router-open-session = Роутер не смог открыть сеанс: { $error }
core-i2p-lost-i2p-session-reconnecting = Сеанс I2P прервался. Подключаемся снова.
core-i2p-refused-port = Порт { $port } не разрешён ({ $code })
core-i2p-busy = Занят ({ $code })
core-i2p-router-closed-session = Роутер закрыл сеанс
core-i2p-router-closed-connection = Роутер закрыл соединение
core-i2p-no-router-answered-port = На порту { $port } роутера нет
core-i2p-found-router-sam = Роутер найден. SAM { $version }.
core-i2p-no-router-answered-on-this-port = На этом порту роутера нет.
core-i2p-port-sam-bridge = Этот порт — не мост SAM.
core-i2p-router-asks-sam-username = Роутер просит имя пользователя и пароль SAM.
core-i2p-router-turned-down-sam = Роутер не принял имя пользователя или пароль SAM.
core-i2p-router-sam-too-old = SAM в вашем роутере слишком старый. Vector нужна версия 3.2 или новее.
core-i2p-router-speaks-sam-vector = В вашем роутере SAM { $version }. Vector нужна версия 3.2 или новее.
core-i2p-looking = Поиск…
core-i2p-tunnels = Туннели
core-i2p-ready = Готово
core-i2p-waiting = Ожидание…

core-image-svg-images-supported-use = SVG не поддерживается: выберите PNG, JPEG, GIF или WebP
core-image-not-image-vector-read = Vector не может открыть этот файл как картинку (нужен PNG, JPEG, GIF или WebP)
core-image-read-strip-metadata = Не удалось прочитать { $format }, чтобы убрать из него метаданные
core-image-x-too-many-pixels = Изображение { $width }x{ $height } слишком большое для обработки
core-image-brought-under-kb = Это изображение не получается уменьшить до { $size } КБ
core-image-gif-declares-x-canvas = Размер этого GIF { $width }x{ $height }, а можно не больше 4096x4096

core-inbox-i2p-only-their-inbox = Включён режим «Только I2P», поэтому релеи, на которые собеседник получает сообщения, недоступны.
core-inbox-their-inbox-relays-only = Релеи, на которые собеседник получает сообщения, доступны только через { $network }.
core-inbox-none-their-inbox-relays = В этой сети недоступен ни один из релеев, на которые собеседник получает сообщения.
core-inbox-i2p-only-vector-find = Включён режим «Только I2P», поэтому Vector не может узнать, на какие релеи собеседник получает сообщения.
core-inbox-vector-find-their-inbox = В этой сети Vector не может узнать, на какие релеи собеседник получает сообщения.

core-app-dms-no-per-message = В личных чатах нельзя задать срок отдельному сообщению
core-app-only-own-author-withdraw = Убрать реакцию может только тот, кто её поставил
core-app-empty-image-file = Пустой файл изображения
core-app-no-blossom-servers-configured = Вы не добавили ни одного сервера Blossom
core-app-not-vector-invite-link = Это не ссылка-приглашение Vector
core-app-community-been-dissolved-invite = Это сообщество распущено, приглашение удалено
core-app-npub-hex-pubkey = { $bot }: это не npub и не hex-ключ
core-app-empty-file = Пустой файл
core-app-community-been-dissolved = Это сообщество распущено
core-app-reacted-message-not-found = Не найдено сообщение, к которому поставлена реакция
core-app-message-not-found-already = Сообщение не найдено. Возможно, его уже удалили
core-app-no-such-channel-community = В этом сообществе нет такого канала
core-app-private-channel-no-key = Ключ этого приватного канала ещё не пришёл
core-app-moderation-tools-require-concord = Модерация работает только в сообществах Concord v2
core-app-policies-require-concord-v2 = Наборы правил работают только в сообществах Concord v2
core-app-policy-exceeds-maximum-document = Набор правил слишком большой
core-app-none-relays-answered = Ни один из ваших релеев не ответил
core-app-founding-requires-concord-v2 = Сменить ключи можно только в сообществе Concord v2
core-app-kicking-requires-concord-v2 = Исключать участников можно только в сообществе Concord v2
core-app-pins-only-available-concord = Закреплять сообщения можно только в сообществах Concord v2
core-app-message-not-pinned = Это сообщение не закреплено
core-app-pin-carries-no-attachment = В этом закреплённом сообщении нет вложения
core-app-roles-need-concord-v2 = Роли есть только в сообществах Concord v2
core-app-new-roles-channel-access = С новыми ролями доступ настраивается в самом канале
core-app-needs-concord-v2-community = Это работает только в сообществах Concord v2
core-app-rescuing-requires-concord-v2 = Вернуть участников можно только в сообществе Concord v2
core-app-community-image-url-refused = Адрес картинки сообщества не принят: { $error }
core-app-community-image-too-large = Картинка сообщества слишком большая
core-app-community-image-failed-integrity = Картинка сообщества повреждена
core-app-relay-address = { $relay } — не адрес релея
core-app-voice-relay-https-address = { $relay }: адрес голосового релея начинается с https://
core-app-most-voice-relays = Не более { $max } голосовых релеев
core-app-join-leave-messages-go = Сообщения о новых и ушедших участниках можно отправлять только в текстовый канал
core-app-new-members-start-public = Новые участники могут попадать только в публичный текстовый канал или форум
core-app-send-uncompressed-share = { $error }. Отправьте без сжатия, чтобы файл ушёл как есть
core-app-invalid-nsec = Неверный nsec: { $error }

core-media-file-changed-while-being = Файл изменился, пока его переносили
core-media-keep-file = Не удалось сохранить файл: { $error }

core-net-only-http-urls-allowed = Адрес должен начинаться с http:// или https://
core-net-private-internal-ip-addresses = Частные и внутренние IP-адреса использовать нельзя
core-net-local-hostnames-not-allowed = Локальные имена серверов использовать нельзя
core-net-vector-open-local-proxy = Vector не смог открыть свой локальный прокси.
core-net-network-changed = Сеть изменилась.

core-embed-not-post-article-video = Это не ссылка на пост, статью или видео
core-embed-not-found-any-relay = Нет ни на одном релее
core-embed-repost-say-what-reposted = В репосте не указано, что именно репостнули
core-embed-reposted-post-wasn-found = Исходный пост не найден
core-embed-unsupported-nostr-event-kind = Vector не умеет показывать такие записи Nostr (тип { $kind })

core-notify-sent-message = Новое сообщение
core-notify-sent-you-a-message = Пишет вам
core-notify-new-message = Новое сообщение
core-notify-received-message = Вам пришло сообщение

core-pins-pin-up-chats-unpin = Закрепить можно не больше { $max } чатов. Сначала открепите какой-нибудь
core-pins-chat-not-pinned = Этот чат не закреплён

core-profile-relays-one-vector-read = Vector не может прочитать ваш профиль на релеях, поэтому он оставлен как есть
core-profile-find-profile-relays = На ваших релеях нет вашего профиля
core-profile-read-profile-from-relays = Не удалось прочитать ваш профиль с ваших релеев

core-rail-arranged-newer-version-vector = Эта панель настроена в более новой версии Vector
core-rail-holds-most-folders = На панели может быть не больше { $max } папок
core-rail-no-such-folder = Нет такой папки
core-rail-no-such-row = Нет такой строки
core-rail-no-such-community = Нет такого сообщества

core-download-file-exceeds-maximum-download = Файл слишком большой, чтобы его скачать
core-download-cancelled = Скачивание отменено
core-download-failed-prepare-download = Не удалось начать скачивание
core-download-failed-save-download = Не удалось сохранить скачанный файл

core-expiry-message-already-expired = Срок этого сообщения уже истёк

core-signer-network-changed-try-again = Сеть изменилась. Повторите попытку.
core-signer-connected-yet = Приложение для подписи ещё не подключено.
core-signer-invalid-bunker-url = Неверный адрес bunker: { $error }

core-start-pinned = Это нельзя закрепить
core-start-pins-were-arranged-newer = Закреплённое настроено в более новой версии Vector. Обновите приложение, чтобы это изменить
core-start-holds-up-pins = В «Пуск» можно закрепить не больше { $max } элементов

core-sync-archive-full-chats = Архив заполнен (чатов: { $max })
core-sync-still-syncing-settings-try = Настройки ещё синхронизируются, попробуйте чуть позже
core-sync-list-full-would-no = Список заполнен, больше не поместится

core-tor-exit-timed-out-reaching = Выходной узел Tor не дождался ответа от этого сервера.
core-tor-timed-out-building-path = Tor слишком долго строил цепочку. Попробуйте ещё раз.
core-tor-server-refused-connection-from = Этот сервер не принимает подключения через Tor.
core-tor-no-tor-exit-allows = Ни один выходной узел Tor не пропускает этот порт.
core-tor-exit-find-server = Выходной узел Tor не нашёл этот сервер.
core-tor-exit-reach-server = Выходной узел Tor не смог связаться с этим сервером.
core-tor-server-closed-connection = Этот сервер закрыл соединение.
core-tor-relays-busy-try-again = Релеи Tor заняты. Повторите попытку.
core-tor-onion-service-found = Этот onion-сервис не найден.
core-tor-onion-service-online-right = Этот onion-сервис сейчас не в сети.
core-tor-reach-onion-service = Не удалось связаться с этим onion-сервисом.
core-tor-onion-service-answered-incorrectly = Этот onion-сервис прислал непонятный ответ.
core-tor-onion-service-needs-key = Этому onion-сервису нужен ключ, которого у Vector нет.
core-tor-onion-address-valid = Недопустимый onion-адрес.
core-tor-reach-server = Tor не смог связаться с этим сервером.
core-tor-needs-data-directories = Tor не нашёл папок со своими данными.
core-tor-timed-out-after = Tor не ответил за { $seconds } с.
core-tor-closed-connection = Tor закрыл соединение.
core-tor-program-port-tor = Программа на этом порту не Tor.
core-tor-refused-vector-connection = Tor отклонил соединение Vector.
core-tor-answered-incorrectly = Tor прислал непонятный ответ.
core-tor-exit-policy-refused-connection = Выходные узлы Tor не пропускают такое соединение.
core-tor-exit-reach-server-network = Выходной узел Tor не смог связаться с сетью этого сервера.
core-tor-onion-service-descriptor-invalid = Данные этого onion-сервиса неверны.
core-tor-waiting-tor-port-open = Ждём Tor на порту { $port }. Откройте Tor Browser или запустите tor.
core-tor-waiting-tor-open-tor = Ждём Tor. Откройте Tor Browser или запустите tor.
core-tor-vector-built-without-tor = Эта версия Vector собрана без `tor`.
core-tor-install-via-brew-install = Установите командой `brew install obfs4proxy`.
core-tor-install-via-apt-install = Установите командой `apt install obfs4proxy` (или через менеджер пакетов вашего дистрибутива).
core-tor-download-obfs4proxy-exe-from = Скачайте `obfs4proxy.exe` с torproject.org и добавьте его в PATH.
core-tor-obfs4-supported-android-yet = Obfs4 пока не поддерживается на Android.
core-tor-install-obfs4proxy-platform-add = Установите `obfs4proxy` для своей системы и добавьте его в PATH.
core-tor-obfs4-bridges-configured-but = Мосты obfs4 заданы, но `obfs4proxy` (или `lyrebird`) не найден. { $hint }
core-tor-not-running = Tor не запущен

core-transfer-code-look-right-number = Похоже, код неверный. Это число и три слова, например 7-orbit-lemon-stage.
core-transfer-one-code-words-check = Слова «{ $word }» в кодах не бывает. Проверьте, нет ли опечатки.
core-transfer-account-no-key-device = На этом устройстве нет ключа этого аккаунта, поэтому переносить нечего
core-transfer-newer-transfer-replaced-one = Начался новый перенос, этот отменён
core-transfer-no-transfer-running = Сейчас ничего не переносится
core-transfer-codes-match-check-code = Коды не совпали. Проверьте код и попробуйте ещё раз.
core-transfer-another-device-tried-use = Этот код попыталось использовать другое устройство, поэтому перенос остановлен. Начните снова с новым кодом.
core-transfer-both-devices-signed-new = На обоих устройствах уже выполнен вход. На новом устройстве выберите на экране входа «Войти с другого устройства».
core-transfer-neither-device-signed-signed = Ни на одном из устройств вход не выполнен. На устройстве, где вы уже вошли, откройте настройки и выберите «Войти на другом устройстве».
core-transfer-other-device-running-different = На другом устройстве другая версия Vector. Обновите оба и попробуйте снова.
core-transfer-declined-other-device = Перенос отклонён на другом устройстве.
core-transfer-account-arrive-intact-nothing = Аккаунт дошёл с ошибками, поэтому ничего не сохранено. Попробуйте ещё раз.
core-transfer-number-entered-wrong-too = Число несколько раз введено неверно. Начните заново.
core-transfer-something-went-wrong-between = Устройства не смогли договориться. Попробуйте ещё раз.
core-transfer-both-devices-same-side = Оба устройства делают одно и то же. На одном вход должен быть уже выполнен, а другое должно быть новым.
core-transfer-the-number-was-entered-wrong-too = На другом устройстве число несколько раз введено неверно. Начните заново.
core-transfer-other-device-stopped-waiting = Другое устройство перестало ждать. Начните заново.
core-transfer-cancelled-other-device = Перенос отменён на другом устройстве.
core-transfer-lost-connection-relays-check = Связь с релеями прервалась. Проверьте интернет и время на устройстве.
core-transfer-nothing-happened-while-transfer = Довольно долго ничего не происходило, поэтому перенос остановлен. Начните снова, когда будете готовы.
core-transfer-code-expired-start-again = Срок действия кода истёк. Начните заново, чтобы получить новый.
core-transfer-reach-relays-check-connection = Нет связи с релеями. Проверьте интернет и попробуйте ещё раз.

core-network-valid-server-address = Это не адрес сервера.
core-network-enter-b32-i2p-address = Введите адрес .b32.i2p.
core-network-enter-onion-address = Введите адрес .onion.
core-network-addresses-supported-yet = Адреса { $kind } пока не поддерживаются.
core-network-already-running = Сеть уже запущена.
core-network-add-up-8-outproxies = Можно добавить не больше 8 outproxy.
core-network-enter-name-up-32 = Введите имя длиной до 32 символов.
core-network-enter-b32-i2p-i2p = Введите адрес .b32.i2p или .i2p.
core-network-outproxy-already-list = Этот outproxy уже в списке.
core-network-keep-one-outproxy-turn = Оставьте включённым хотя бы один outproxy или включите «Только I2P».
core-network-save-applies-until-vector = Не удалось сохранить. Настройка действует до перезапуска Vector.
core-network-vector-still-connecting = Vector всё ещё подключается.
core-network-still-connecting = { $network } всё ещё подключается.
core-network-cant-reach-tor = Не удаётся связаться с Tor по адресу 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Этого имени I2P нет в адресной книге вашего роутера. Используйте его адрес .b32.i2p.
core-network-i2p-address-online-right = Этот адрес I2P сейчас не в сети.
core-network-outproxy-reach-server = Outproxy «{ $name }» не смог связаться с этим сервером.
core-network-no-outproxy-here-allows = Ни один из ваших outproxy не пропускает порт { $port }.
core-network-timed-out = Слишком долго нет ответа.
core-network-use-wss-ws-i2p = Начните с wss://, а для адреса .i2p или .onion с ws://.
core-network-relay-url-must-include = В адресе релея не хватает имени сервера
core-network-server-only-reachable-over = Этот сервер доступен только через { $network }.
core-network-vector-reach-addresses-yet = Vector пока не умеет открывать адреса { $network }.
core-network-i2p-only-server-off = Включён режим «Только I2P», поэтому этот сервер отключён.
core-network-i2p-reach-bare-ip = Через I2P нельзя подключиться к простому IP-адресу.
core-network-local-addresses-reachable-over = Локальные адреса недоступны через I2P.
core-network-blocked = Заблокировано: { $detail }
core-network-inside = Внутри { $network }
core-network-through-onion-address = Через его onion-адрес
core-network-through-i2p-address = Через его адрес I2P
core-network-through-tor = Через Tor
core-network-through-outproxy = Через outproxy «{ $name }»
core-network-through-an-outproxy = Через outproxy
core-network-build-include = В этой сборке Vector нет { $network }.
core-network-look-up-i2p-only = В режиме «Только I2P» найти его нельзя.
core-network-relay-no-onion-address = У этого релея не указан onion-адрес.
core-network-relay-no-i2p-address = У этого релея не указан адрес I2P.
core-network-relay-onion-address = У этого релея указан onion-адрес.
core-network-relay-i2p-address = У этого релея указан адрес I2P.
core-network-checked-serves = Проверено: это действительно { $host }.
core-network-address-serve-vector-use = По этому адресу не { $host }. Vector не будет его использовать.
core-network-connect-check-address = Подключитесь к { $network }, чтобы проверить этот адрес.
core-network-server-no-onion-address = У этого сервера пока нет onion-адреса.
core-network-server-no-i2p-address = У этого сервера пока нет адреса I2P.
core-network-cancelled = Отменено.

core-wallpaper-image-too-large-mb = Изображение слишком большое ({ $size } МБ). Обои могут быть не больше { $max } МБ.
core-wallpaper-wallpapers-must-image-files = Для обоев нужна картинка.
core-wallpaper-svg-too-complex-use = Этот SVG слишком сложный для обоев.
core-wallpaper-no-wallpaper-preview-publish = Сначала выберите картинку для обоев.
core-wallpaper-upload-failed = Не удалось загрузить обои: { $error }
core-wallpaper-send-wallpaper-check-relays = Не удалось отправить обои. Проверьте, доступны ли релеи, общие у вас с собеседником, и попробуйте снова. ({ $error })
core-wallpaper-download-failed = Не удалось скачать обои: { $error }
core-wallpaper-remove-wallpaper-check-relays = Не удалось убрать обои. Проверьте, доступны ли релеи, общие у вас с собеседником, и попробуйте снова. ({ $error })

core-permission-read-clipboard = Чтение буфера обмена
core-permission-write-clipboard = Запись в буфер обмена
core-permission-autoplay-media = Автовоспроизведение медиа
core-permission-screen-capture = Захват экрана
core-permission-midi-devices = Устройства MIDI
core-permission-keep-screen = Не гасить экран
core-permission-speaker-selection = Выбор динамика
core-permission-light-sensor = Датчик света
core-permission-access-microphone-voice-chat = Доступ к микрофону для голосового чата или записи
core-permission-access-camera-video-calls = Доступ к камере для видеозвонков и фото
core-permission-access-device-location = Доступ к вашему местоположению
core-permission-read-text-from-clipboard = Чтение текста из буфера обмена
core-permission-copy-text-clipboard = Копирование текста в буфер обмена
core-permission-enter-fullscreen-mode = Переход в полноэкранный режим
core-permission-automatically-play-audio-video = Автоматическое воспроизведение аудио и видео
core-permission-capture-screen-window = Захват экрана или окна
core-permission-connect-midi-instruments-controllers = Подключение к инструментам и контроллерам MIDI
core-permission-play-video-floating-window = Видео в плавающем окне
core-permission-prevent-screen-from-sleeping = Не давать экрану гаснуть
core-permission-choose-which-speaker-use = Выбор, через что выводить звук
core-permission-detect-device-acceleration-movement = Датчики движения и ускорения устройства
core-permission-detect-device-rotation-orientation = Датчик поворота и положения устройства
core-permission-access-compass-magnetic-field = Компас и датчик магнитного поля
core-permission-detect-ambient-light-levels = Датчик освещённости
core-permission-connect-bluetooth-devices = Подключение к устройствам Bluetooth
core-permission-camera = Камера
core-permission-location = Местоположение
core-permission-fullscreen = Во весь экран
core-permission-accelerometer = Акселерометр
core-permission-gyroscope = Гироскоп
core-permission-magnetometer = Магнитометр
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = App ID у приложения в каталоге не меняется
core-miniapp-only-publisher-edit-listing = Менять карточку приложения может только тот, кто его опубликовал
core-miniapp-realtime-unavailable = Игра по сети сейчас недоступна: { $error }
core-miniapp-not-community-channel = Это не канал сообщества
core-miniapp-invalid-mini-app = Мини-приложение не работает: { $error }
core-miniapp-invalid-manifest-too-large = Слишком большой манифест
core-miniapp-invalid-manifest = Ошибка в манифесте: { $error }
core-search-prepare-failed = Не удалось выполнить поиск: { $error }
core-search-query-failed = Не удалось выполнить поиск: { $error }
core-signer-not-answering = Приложение для подписи не отвечает. Проверьте, что оно открыто и подключено к сети.
core-signer-undecided = Приложение для подписи не дождалось ответа. Подтвердите в нём запрос и попробуйте снова.
core-signer-relays-unreachable = Не удалось связаться ни с одним релеем приложения для подписи. Проверьте подключение.
core-signer-declined = Приложение для подписи отклонило запрос.
core-signer-dismissed = Приложение для подписи закрыли раньше, чем оно ответило.
core-signer-needs-foreground = Приложению для подписи нужно ваше подтверждение. Откройте Vector и попробуйте снова.
core-signer-missing = Приложение для подписи больше не установлено. Установите его заново и попробуйте снова.
