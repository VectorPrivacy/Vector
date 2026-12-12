### ru: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Загрузка зависла: { $server } ничего не принимает уже { $seconds } с (отправлено { $sent } из { $total } байт)
core-upload-stalled-received-all-bytes = Загрузка зависла: { $server } получил все { $total } байт, но не ответил за { $seconds } с
core-upload-request-failed = Не удалось выполнить запрос на загрузку: { $error }
core-upload-no-upload-attempts-were = Попыток загрузки не было
core-upload-accepted-upload-but-blob = { $server } принял загрузку, но файл невозможно получить обратно
core-upload-no-media-server-configured = Медиасервер не настроен.
core-upload-accept-files = { $host } не принимает файлы типа { $kind }.
core-upload-refused-files-before = { $host } ранее отклонял файлы размером { $size }.
core-upload-today-upload-allowance-used = Сегодняшний лимит загрузки ({ $limit }) на { $host } исчерпан (загружено { $used }). Он сбросится в полночь по UTC.
core-upload-today-s-upload-allowance-on-is = Сегодняшний лимит загрузки на { $host } исчерпан. Он сбросится в полночь по UTC.
core-upload-storage-full-delete-some = Ваше хранилище на { $host } заполнено ({ $used } из { $limit }). Удалите там часть файлов или используйте другой сервер.
core-upload-storage-full = Ваше хранилище на { $host } заполнено.
core-upload-allows-files-up-account = { $host } разрешает вашему аккаунту файлы размером до { $limit }.
core-upload-accept-file-large = { $host } не принимает файлы такого размера.
core-upload-accept-kind-file = { $host } не принимает файлы такого типа.
core-upload-only-takes-uploads-from = { $host } принимает загрузки только от известных ему аккаунтов Vector. { $detail }
core-upload-rate-limiting-try-again = { $host } ограничивает частоту запросов; повторите через { $seconds } с.
core-upload-is-rate-limiting-you-try-again = { $host } ограничивает частоту запросов; повторите чуть позже.
core-upload-out-space = На { $host } закончилось место.
core-upload-blocked-file = { $host } заблокировал этот файл.
core-upload-vector-checking-time-relays = Vector сверяет время с вашими релеями; повторите через мгновение.
core-upload-turn-decentralised-clock-settings = Включите «Децентрализованные часы» в настройках или настройте автоматическое обновление часов на этом устройстве.
core-upload-rejected-upload-signature-timestamp = { $host } отклонил метку времени в подписи загрузки — возможно, часы этого устройства неверны.
core-upload-rejected-upload-authorization = { $host } отклонил авторизацию загрузки ({ $detail }).
core-upload-hit-internal-error = На { $host } произошла внутренняя ошибка.
core-upload-refused-vector-upload-signature = { $host } отклонил подпись загрузки Vector ({ $detail }).
core-upload-having-trouble-http = У { $host } неполадки (HTTP { $status }).
core-upload-request-failed-short = Не удалось выполнить запрос на загрузку
core-upload-cancelled = Загрузка отменена
core-upload-stalled = Загрузка зависла
core-upload-stopped-accepting-file-mid = { $host } перестал принимать файл на середине.
core-upload-could-not-reached = Не удалось связаться с { $host }.
core-upload-altered-file-instead-storing = { $host } изменил файл вместо того, чтобы сохранить его.
core-upload-no-media-server-is-configured-add = Медиасервер не настроен. Добавьте его в Настройки → Сеть.
core-upload-no-media-server-accepted = Ни один медиасервер не принял файл:
core-upload-i2p-only-media-servers = Включён режим «Только I2P», поэтому ваши медиасерверы отключены.
core-upload-take-uploads-from-account = { $host } не принимает загрузки от этого аккаунта.
core-upload-allows-files-up = { $host } разрешает файлы размером до { $bytes }.
core-upload-invalid-server-url = Недопустимый адрес сервера: { $error }
core-upload-clock-slow = По данным { $host }, часы этого устройства отстают примерно на { $span }. { $hint }
core-upload-clock-fast = По данным { $host }, часы этого устройства спешат примерно на { $span }. { $hint }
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

core-media-server-url-cannot-empty = Адрес не может быть пустым
core-media-server-url-must-use-https = Адрес должен начинаться с https:// или http://
core-media-server-url-must-include-host = В адресе должен быть указан хост
core-media-server-invalid-url = Недопустимый адрес: { $error }

core-reaction-message-reached-reaction-limit = Это сообщение достигло лимита реакций
core-reaction-used-all-new-reactions = Вы использовали все новые реакции на это сообщение

core-call-calls-not-available = Звонки недоступны
core-call-voice-available-platform-yet = Голос пока недоступен на этой платформе
core-call-not-available-platform = Недоступно на этой платформе
core-call-not-valid-npub = Недействительный npub
core-call-leave-voice-channel-first = Сначала выйдите из голосового канала
core-call-already-call = Вы уже в звонке
core-call-no-incoming-call-accept = Нет входящего звонка для ответа
core-call-no-call = Нет звонка
core-call-they-cannot-receive-video = Собеседник не может принимать видео
core-call-screen-recording-off-vector = Запись экрана для Vector отключена в системных настройках

core-voice-not-call = Вы не в этом звонке
core-voice-unavailable = Голос недоступен: { $error }
core-voice-end-call-first = Сначала завершите звонок
core-voice-channel = Это не голосовой канал
core-voice-channel-key-hasn-arrived = Ключ этого канала ещё не получен
core-voice-connect-channel = Вы не можете подключиться к этому каналу
core-voice-share-video-channel = Вы не можете делиться видео в этом канале
core-voice-not-in-that-call = Вы не в этом звонке
core-voice-moderator-muted-call = Модератор отключил вам микрофон в этом звонке
core-voice-moderator-deafened-call = Модератор отключил вам прослушивание в этом звонке
core-voice-video-ready-call-yet = Видео в этом звонке пока не готово
core-voice-they-share-video-here = Здесь собеседник не может делиться видео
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
} в рамках интервала
core-preset-trips = Срабатывает при: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } слово
    [few] { $count } слова
    [many] { $count } слов
   *[other] { $count } слова
} в списке, сравниваются как целые слова, если не заключить их в *.
core-preset-link-domains = Домены ссылок
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } домен
    [few] { $count } домена
    [many] { $count } доменов
   *[other] { $count } домена
} заблокировано, включая поддомены.
core-preset-same-message-repeated = Повтор одного сообщения
core-preset-one-account-posting-same = Один аккаунт снова и снова пишет одно и то же в течение { $minutes ->
    [one] { $minutes } минуты
    [few] { $minutes } минут
    [many] { $minutes } минут
   *[other] { $minutes } минуты
}. Регистр, знаки препинания и цифры не учитываются, поэтому их замена не поможет.
core-preset-one-account-posting-the-same-thing = Один аккаунт снова и снова пишет одно и то же. Регистр, знаки препинания и цифры не учитываются, поэтому их замена не поможет.
core-preset-posting-too-fast = Слишком частые сообщения
core-preset-one-account-messages-counted = Сообщения одного аккаунта считаются за любые { $seconds ->
    [one] { $seconds } секунду
    [few] { $seconds } секунды
    [many] { $seconds } секунд
   *[other] { $seconds } секунды
}, независимо от содержания.
core-preset-mass-tagging = Массовые упоминания
core-preset-how-many-distinct-people = Сколько РАЗНЫХ людей упомянуто в одном сообщении. Повторные упоминания одного человека считаются один раз.
core-preset-many-accounts-one-line = Много аккаунтов, одна фраза
core-preset-more-separate-accounts-posting = { $count } и более разных аккаунтов одновременно пишут одну и ту же фразу. Так выглядит рейд.
core-preset-join-flood = Наплыв вступлений
core-preset-more-joins-within-minutes = { $count } и более вступлений за { $minutes ->
    [one] { $minutes } минуту
    [few] { $minutes } минуты
    [many] { $minutes } минут
   *[other] { $minutes } минуты
}.
core-preset-new-account = Новый аккаунт
core-preset-joined-less-than-hours = Вступление менее { $hours ->
    [one] { $hours } часа
    [few] { $hours } часов
    [many] { $hours } часов
   *[other] { $hours } часа
} назад.
core-preset-barely-posted = Почти нет сообщений
core-preset-posted-most = Не более { $count ->
    [one] { $count } сообщения
    [few] { $count } сообщений
    [many] { $count } сообщений
   *[other] { $count } сообщения
}.
core-preset-someone-posts-word-from = Кто-то пишет слово из вашего списка.
core-preset-words-catch = Слова для отлова
core-preset-one-per-line-use = По одному в строке. Используйте *слово*, чтобы находить его внутри более длинных слов.
core-preset-someone-posts-link-domain = Кто-то публикует ссылку на домен из вашего списка.
core-preset-domains-block = Домены для блокировки
core-preset-one-per-line-matches = По одному в строке. Совпадает с доменом и его поддоменами.
core-preset-one-account-posting-same-thing-over-over = Один аккаунт снова и снова пишет одно и то же в течение получаса. Регистр, знаки препинания и цифры не учитываются, поэтому их замена не поможет.
core-preset-one-message-naming-crowd = Одно сообщение, упоминающее целую толпу. Считаются разные люди, поэтому двадцать упоминаний одному человеку — это один человек: неприятно, но не рейд.
core-preset-one-account-posting-faster = Один аккаунт пишет быстрее, чем человек способен печатать, независимо от содержания. Ловит спамера, который чуть меняет текст, чтобы каждый раз выглядеть иначе.
core-preset-over-how-many-seconds = За сколько секунд
core-preset-span-counts-within-10 = Интервал, в пределах которого идёт подсчёт. 10 ловит всплеск; 60 ловит затяжной поток.
core-preset-separate-accounts-posting-same = Разные аккаунты одновременно пишут одну и ту же фразу. Так выглядит рейд.
core-preset-vector-defaults = Настройки Vector по умолчанию
core-preset-raid-detection-running-here = Обнаружение рейдов уже работает здесь. Откройте, чтобы прочитать все правила, или сохраните собственную версию.
core-preset-swarm-fresh-accounts-posting = Рой новых аккаунтов, пишущих одну фразу
core-preset-built-anti-raid-policy = Встроенная антирейдовая политика: заранее обнаруживает рейды и оповещает вас списком подозреваемых для быстрых действий.
core-preset-what-these-rules-do = Что делают эти правила
core-preset-every-rule-runs-here = Все правила, действующие здесь, по порядку.
core-preset-how-much-takes-trip = Сколько нужно для срабатывания правила и насколько надёжен результат.
core-preset-scam-links = Мошеннические ссылки
core-preset-blocks-link-shorteners-redirectors = Блокирует сокращатели ссылок и редиректоры, за которыми прячутся мошенники.
core-preset-claim-airdrop-bit-ly = Получите свой airdrop на bit.ly/…
core-preset-only-catches-shorteners-bundled = Ловит только сокращатели из встроенного списка и домены, которые вы добавите.
core-preset-also-block-these-domains = Также блокировать эти домены
core-preset-one-per-line-bundled = По одному в строке. Встроенный список сокращателей всегда включён.
core-preset-never-flag-these-domains = Никогда не помечать эти домены
core-preset-own-links-docs-anything = Ваши собственные ссылки, документы — всё, чему вы доверяете.
core-preset-no-spam = Без спама
core-preset-same-message-over-over = Одно и то же сообщение снова и снова — от одного аккаунта или от многих.
core-preset-same-pitch-twelve-times = Одно и то же предложение двенадцать раз
core-preset-counts-shapes-not-words = Считает форму, а не слова: смена регистра, знаков препинания или цифр не поможет спамеру.
core-preset-word-filter = Фильтр слов
core-preset-any-list-words-choose = Любой выбранный вами список слов с исключениями для отдельных каналов.
core-preset-spoilers-slurs-scam-phrase = Спойлеры, оскорбления или мошенническая фраза
core-preset-whole-words-default-filtering = По умолчанию целые слова, поэтому фильтр «art» не заденет «start».
core-preset-allowed-these-channels = Разрешено в этих каналах
core-preset-filter-ignores-these-channels = Фильтр полностью игнорирует эти каналы.
core-preset-mass-tagging-name = Массовые упоминания
core-preset-one-message-names-crowd = Одно сообщение, упоминающее толпу, а не отдельного человека.
core-preset-post-tagging-twelve-people = Сообщение, упоминающее сразу двенадцать человек
core-preset-counts-distinct-people-per = Считает разных людей в сообщении: двадцать упоминаний одному человеку — это один человек, потому что так и есть.
core-preset-announcement-channels-where-tagging = Каналы объявлений, где упоминание всех — как раз цель.
core-preset-rate-limit = Ограничение частоты
core-preset-too-many-messages-too = Слишком много сообщений за короткое время от одного аккаунта, независимо от содержания.
core-preset-twelve-messages-ten-seconds = Двенадцать сообщений за десять секунд
core-preset-counts-messages-not-content = Считает сообщения, а не содержимое: быстрый печатающий в оживлённом канале может его задеть, поэтому перед включением посмотрите предпросмотр.
core-preset-start-from-scratch = Начать с нуля
core-preset-empty-policy-name-add = Пустая политика. Назовите её, добавьте нужные правила и посмотрите предпросмотр, прежде чем что-либо заработает.
core-preset-whatever-community-actually-needs = Всё, что действительно нужно этому сообществу
core-preset-policy-no-rules-catches = Политика без правил ничего не ловит, и предпросмотр вам об этом скажет.
core-preset-policy-name = Название политики
core-preset-what-will-see-list = Что вы увидите в списке.
core-preset-add-many-like-any = Добавляйте сколько угодно. Любого из них достаточно для осуждения.
core-preset-these-channels-ignored-entirely = Эти каналы полностью игнорируются.
core-preset-new-policy = Новая политика
core-preset-words = Слова
core-preset-patterns = Шаблоны
core-preset-rules = Правила
core-preset-expressions = { $count ->
    [one] { $count } выражение
    [few] { $count } выражения
    [many] { $count } выражений
   *[other] { $count } выражения
} сопоставляется с каждым сообщением.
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
core-policy-joined-burst = Вступление в составе наплыва из { $count }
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
core-policy-long-standing-member = Давний участник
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
core-raid-long-standing-active-member = Давний активный участник
core-raid-varied-conversation-history = Разнообразная история общения

core-community-svg-supported-community-icons = SVG не поддерживается для значков и баннеров сообщества
core-community-relay-stopped-answering = Релей перестал отвечать
core-community-still-connecting-wait-moment = { $network } всё ещё подключается. Подождите немного и повторите.
core-community-none-community-relays-reachable = Ни один из релеев этого сообщества недоступен через { $network }.
core-community-no-relay-accepted-event = Ни один релей не принял событие
core-community-no-relay-accepted-the-event-within = Ни один релей не принял событие за { $seconds } с
core-community-only-community-staff-hold = Ключ записи этого сообщества есть только у его персонала; попросите администратора повторно отправить ваше повышение
core-community-already-invite-link-labeled = У вас уже есть пригласительная ссылка с названием «{ $label }». Выберите другое название.
core-community-needs-permission = Для действия «{ $action }» нужно право «{ $permission }»
core-community-category-needs-name = У категории должно быть название
core-community-holds-most-categories = В сообществе может быть не более { $max } категорий
core-community-no-room-another-category = Нет места для ещё одной категории
core-community-no-room-between-those = Между этими категориями нет места
core-community-no-room-between-those-channels = Между этими каналами нет места
core-community-category-sets-own-permissions = У этой категории свои права, поэтому для канала в ней нужно право «Управление ролями»
core-community-duplicate-private-channel-read = Нельзя дублировать приватный канал, который вы не можете читать
core-community-channel-permissions-set-above = У этого канала права, заданные выше ваших ролей, поэтому дублировать его может только тот, кто выше вас
core-community-channel-made-but-not = Канал создан, но не всё удалось на него скопировать: { $error }
core-community-no-room-order-these = Нет места для их упорядочивания
core-community-making-channel-private-needs = Чтобы сделать канал приватным, сообщество должно использовать новые роли
core-community-only-edit-private-channel = Редактировать можно только приватный канал, который вы можете читать
core-community-channel-public-every-member = Канал публичный: все участники уже могут его читать
core-community-channel-is-public-every-member-already = Канал публичный — все участники уже могут его читать
core-community-not-authorized-manage-channel = Нет прав управлять доступом к этому каналу
core-community-channel-no-permission-less = У канала нет роли доступа без прав, которую можно выдать
core-community-channel-public-there-no = Канал публичный — отзывать нечего
core-community-owner-supreme-cannot-removed = Владелец неприкосновенен, его нельзя удалить
core-community-channel-access-role-not = Роль доступа этого канала ещё не применена — повторите, когда плоскость управления её выдаст
core-community-we-hold-no-key = У нас нет ключа этого канала, поэтому мы не можем его сменить
core-community-roster-read-whole-no = Список участников не удалось прочитать целиком, поэтому ни один канал ещё не сменил ключ
core-community-the-roster-couldn-t-be-read = Список участников не удалось прочитать целиком, поэтому ни один канал ещё не сменил ключ; повтор при следующей проверке
core-community-too-many-invite-links = Слишком много пригласительных ссылок для синхронизации: сначала отзовите часть или дождитесь истечения их срока
core-community-private-channel-key-not = Ключ этого приватного канала ещё не получен
core-community-copy-invite-list-read = Копию вашего списка приглашений не удалось прочитать, поэтому он не перезаписан: { $error }
core-community-channel-pins-sealed-under = Закрепления этого канала зашифрованы ключом, которого у вас нет; закрепление сотрёт их
core-community-channel-already-holds-pins = В этом канале уже { $max } закреплений; сначала открепите одно
core-community-message-not-found-device = Сообщение не найдено в истории этого устройства
core-community-message-wrap-no-longer = Обёртка сообщения больше не выдаётся релеями этого сообщества
core-community-message-from-key-epoch = Это сообщение из эпохи ключа, которой больше нет на этом устройстве
core-community-message-seal-form-cannot = Это сообщение в запечатанной форме нельзя закрепить
core-community-message-proof-did-not = Доказательство для этого сообщения не прошло проверку
core-community-message-from-root-epoch = Это сообщение из корневой эпохи, которой больше нет на этом устройстве
core-community-no-invite-list-found = Не найден список приглашений для отзыва
core-community-control-plane-read-whole = Плоскость управления не удалось прочитать целиком
core-community-invite-expired = Срок действия этого приглашения истёк
core-community-invite-link-been-revoked = Эта пригласительная ссылка отозвана
core-community-invite-bundle-not-found = Набор приглашения не найден на релеях
core-community-timed-out-here-until = Вы в тайм-ауте здесь до { $time }
core-community-not-authorized-kick-member = Нет прав исключить этого участника
core-community-only-time-out-members = Выдавать тайм-аут можно только участникам ниже вас, с правом «Тайм-аут участникам»
core-community-nickname-hold-line-breaks = Псевдоним не может содержать переносы строк и управляющие символы
core-community-nickname-most-characters = Псевдоним — не более { $max } символов
core-community-change-nickname-here = Вы не можете менять псевдоним здесь
core-community-only-change-nicknames-members = Менять псевдонимы можно только участникам ниже вас, с правом «Управление псевдонимами»
core-community-do-not-outrank-member = Вы не выше этого участника
core-community-rescuing-stranded-members-requires = Для спасения отрезанных участников нужны права на смену ключей (владелец или право «Блокировка участников»)
core-community-rescue-requires-split-community = Для спасения нужно разделённое сообщество (ключ управления не хранится)
core-community-dissolved-accepts-no-new = Это сообщество распущено — новые действия модерации не принимаются
core-community-hide-message-channel = Вы не можете скрыть это сообщение в этом канале
core-community-only-owner-dissolve-community = Распустить сообщество может только владелец
core-community-been-dissolved-cannot-founded = Это сообщество распущено; его нельзя основать заново
core-community-founding-requires-ban-permission = Для повторного основания нужно право «Блокировка участников» и положение выше всех удаляемых участников
core-community-control-plane-too-deep = Плоскость управления сообщества сейчас слишком глубока, чтобы прочитать её целиком; повторное основание остановлено, чтобы никто из участников не потерялся.
core-community-do-member = Вы не можете сделать это с этим участником
core-community-move-them-voice-channel = Переместите его в голосовой канал
core-community-banned-from-community = Вы заблокированы в этом сообществе
core-community-fragment-would-not-open = Фрагмент не открылся, и это может быть самая новая копия — запись отклонена
core-community-no-relay-we-write = Ни один релей, на который мы пишем, не ответил на чтение
core-community-hold-fragments-refusing-rewrite = Есть { $count } из { $total } фрагментов — отказ перезаписывать набор, который мы не прочитали полностью
core-community-tombstone-published-but-relays = Надгробие опубликовано, но его нет на релеях
core-community-admin-rights-synced-device = Ваши права администратора ещё не синхронизированы на этом устройстве — откройте сообщество заново и повторите
core-community-founded-mid-action-epoch = Сообщество было основано заново во время действия (эпоха { $old } -> { $new }); повторите
core-community-hold-community-staff-write = У вас нет ключа записи персонала этого сообщества, поэтому повысить до персонала пока нельзя
core-community-held-staff-write-key = Хранимый ключ записи персонала этого сообщества повреждён; синхронизируйте заново перед повышением
core-community-only-community-owner-grant = Выдать @admin может только владелец сообщества
core-community-only-community-owner-revoke = Отозвать @admin может только владелец сообщества
core-community-managing-roles-needs-manage = Для управления ролями нужно право «Управление ролями»
core-community-role-current-state-could = Не удалось получить текущее состояние этой роли; повторите, когда релеи отдадут плоскость управления
core-community-holds-most-roles = В сообществе может быть не более { $max } ролей
core-community-there-no-room-beneath = Под вашей ролью нет места для новой; сначала переупорядочьте роли
core-community-give-role-permissions-hold = Нельзя дать роли права, которых нет у вас
core-community-only-edit-roles-beneath = Редактировать можно только роли ниже вашей
core-community-role-channel-changed-once = Канал роли нельзя изменить после её создания
core-community-move-permissions-hold = Нельзя переместить «{ $role }»: у неё есть права, которых нет у вас
core-community-still-uses-legacy-roster = Это сообщество всё ещё использует устаревший список
core-community-roles-read-try-again = Не удалось прочитать роли сообщества; повторите
core-community-no-room-left-bottom = Внизу не осталось места; сначала переупорядочьте роли
core-community-only-move-roles-beneath = Перемещать можно только роли ниже вашей и только на место ниже вашей
core-community-no-room-between-those-roles-move = Между этими ролями нет места; сначала сдвиньте соседнюю
core-community-moving-there-would-take = Перемещение «{ $role }» туда лишило бы её участников, которым вы не можете её дать
core-community-only-delete-roles-beneath = Удалять можно только роли ниже вашей
core-community-give-everyone-permissions-hold = Нельзя дать всем права, которых нет у вас
core-community-only-channel-permissions-set = Для отдельного канала можно задать только права канала
core-community-no-such-channel-category = Нет такого канала или категории
core-community-owner-holds-every-permission = У владельца есть все права везде
core-community-only-set-permissions-hold = Задавать можно только права, которые есть у вас, для ролей и участников ниже вас
core-community-syncing-swaps-permissions-set = Синхронизация заменит права, которые вы не можете задать; попросите того, кто может
core-community-change-who-see-private = Вы не можете менять, кто видит этот приватный канал: у вас самих нет к нему доступа.
core-community-device-hold-channel-key = На этом устройстве нет ключа этого канала
core-community-active-signer-account = Активное подписывающее приложение — не этого аккаунта
core-community-roster-read-whole-no-key-delivered = Список участников не удалось прочитать целиком; ключ не доставлен
core-community-only-owner-moves-community = Перевести сообщество на новые роли может только владелец
core-community-already-uses-new-roles = Это сообщество уже использует новые роли
core-community-moves-new-roles-most = Сообщество можно перевести на новые роли, если в нём не более { $max } каналов
core-community-too-many-roles-carry = Слишком много ролей для переноса
core-community-the-control-plane-couldn-t-be = Плоскость управления не удалось прочитать целиком; ничего не изменено
core-community-member-holds-permissions-their = У этого участника есть права, которых нет у вас, поэтому решение за ним
core-community-member-decided-more-than = Этот участник решил больше, чем может сохранить одна запись; ничего не изменено
core-community-member-earlier-record-being = Предыдущая запись этого участника не выдаётся; ничего не изменено, повторите чуть позже
core-community-only-owner-sets-owner = Роли владельца задаёт только владелец
core-community-owner-holds-roles-only = У владельца роли есть только в новой системе ролей
core-community-only-change-roles-members = Менять роли можно только участникам ниже вас
core-community-grant-beneath-own-role = Нельзя выдать «{ $role }»: эта роль не ниже вашей
core-community-remove-beneath-own-role = Нельзя снять «{ $role }»: эта роль не ниже вашей
core-community-member-holds-most-roles = У участника может быть не более { $max } ролей
core-community-give-opens-access-someone = Нельзя выдать { $what }: это даёт доступ к: { $channels }, а у вас его нет. Это должен сделать тот, у кого есть доступ, или сначала получите доступ.
core-community-member-current-grant-could = Не удалось получить текущие права этого участника; повторите, когда релеи отдадут плоскость управления
core-community-editing-banlist-needs-ban = Для редактирования списка блокировок нужно право «Блокировка участников»
core-community-you-do-not-outrank-a-member = Вы не выше участника, на которого направлена эта блокировка
core-community-private-channel-details-sealed = Данные этого приватного канала зашифрованы ключом, которого нет на этом устройстве
core-community-history-read-full-try = Историю этого сообщества не удалось прочитать полностью; повторите через мгновение

core-move-relay-address = { $address } — не адрес релея
core-move-community-needs-least-one = Сообществу нужен хотя бы один релей
core-move-community-lists-most-relays = В сообществе может быть указано не более { $max } релеев
core-move-answer = { $relay } не ответил
core-move-account-changed-during-move = Аккаунт изменился во время переноса
core-move-accept-which-concord-community = { $relay } не принимает { $what }, а сообществу Concord это нужно, поэтому ничего не изменено. Ответ: { $error }
core-move-rate-limiting-check-relay = Он ограничивал частоту проверки, а релей, который под нагрузкой теряет принятое, потерял бы сообщения этого сообщества в загруженное время.
core-move-said-saved-test-but = { $relay } сообщил, что сохранил тестовое { $what }, но не отдаёт его обратно, поэтому ничего не изменено.{ $load }
core-move-only-reached-over-device = { $relay } доступен только через { $kind }, а это устройство сейчас не использует { $kind }, поэтому проверить его не удалось и ничего не изменено.
core-move-checking = Проверка { $relay }
core-move-checking-relays = Проверка: { $count ->
    [one] { $count } релей
    [few] { $count } релея
    [many] { $count } релеев
   *[other] { $count } релея
}
core-move-copying-message-history-far = Копирование истории сообщений (пока { $count })
core-move-refused-some-message-history = { $relay } отклонил часть истории сообщений ({ $error })
core-move-catching-up-anything-posted = Догоняем всё, что было опубликовано за это время
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } историю канала
    [few] { $count } истории каналов
    [many] { $count } историй каналов
   *[other] { $count } истории каналов
} не удалось прочитать целиком со старых релеев, поэтому часть старых сообщений может отсутствовать на новых
core-move-reading-community-from-relays = Чтение сообщества с его релеев
core-move-none-relays-could-read = Ни один из его релеев не удалось прочитать
core-move-read-end = { $relay } не удалось прочитать до конца
core-move-read-whole = Не удалось прочитать целиком
core-move-community-rules-read-full = Правила этого сообщества не удалось прочитать полностью ({ $error }), поэтому ничего не изменено.
core-move-parts-community-history-read = { $count ->
    [one] { $count } часть истории сообщества
    [few] { $count } части истории сообщества
    [many] { $count } частей истории сообщества
   *[other] { $count } части истории сообщества
} не удалось прочитать целиком со старых релеев
core-move-copying-community-structure = Копирование структуры сообщества
core-move-accept-all-community-events = { $relay } принял не все события сообщества, поэтому ничего не изменено. Ответ: { $error }
core-move-confirming-holds = Проверяем, что { $relay } хранит его
core-move-accepted-community-events-but = { $relay } принял события сообщества, но отдаёт обратно не все, поэтому ничего не изменено.
core-move-announcing-move = Объявление о переносе
core-move-community-no-longer-held = Это сообщество больше не хранится
core-move-community-relays-changed-while = Релеи сообщества изменились во время переноса, поэтому ничего не объявлено; повторите
core-move-none-current-relays-took = Ни один из текущих релеев не принял объявление, поэтому участники не узнали бы о переносе, и ничего не изменено ({ $error })
core-move-take-announcement = { $relay } не принял объявление ({ $error })
core-move-updating-community-list = Обновление вашего списка сообществ

core-channel-join-calls-channel = Вы не можете присоединяться к звонкам в этом канале
core-channel-only-channel-writers-post = Писать здесь могут только авторы этого канала

core-crypto-account-changed-before-write = Аккаунт изменился до этой записи; его ключ больше не разблокирован
core-crypto-decryption-failed-wrong-key = Не удалось расшифровать (неверный ключ или повреждённые данные)
core-crypto-account-key-derivation-from = Получение ключа этого аккаунта выполнено более новой версией Vector; обновите приложение, чтобы разблокировать его
core-crypto-account-key-derivation-record = Запись получения ключа этого аккаунта повреждена
core-crypto-account-encryption-changed-while = Шифрование этого аккаунта изменилось во время разблокировки; введите PIN снова
core-crypto-incorrect-password = Неверный пароль
core-crypto-encryption-failed = Не удалось зашифровать: { $error }
core-crypto-file-too-large-encrypt = Файл слишком велик, чтобы зашифровать его как одно вложение (более 64 ГиБ)
core-crypto-refusing-download-name-outside = Имя загружаемого файла вне папки загрузок отклонено
core-crypto-file-changed-while-being = Файл изменился во время отправки. Прикрепите его снова, чтобы отправить.

core-delete-account-changed-before-deletion = Аккаунт изменился до подписания удаления

core-emoji-pack-not-found-any = Набор не найден ни на одном релее
core-emoji-equip-most-packs-remove = Можно подключить не более { $max } наборов. Удалите один, чтобы добавить другой.
core-emoji-pack-hold-most-emojis = В наборе может быть не более { $max } эмодзи.
core-emoji-cannot-delete-pack-own = Нельзя удалить набор, который вам не принадлежит
core-emoji-account-swapped-during-reorder = Аккаунт сменился во время переупорядочивания — отменено

core-send-too-large-send-once = Слишком большой для отправки: { $size } после шифрования, релеи принимают не более 64 КБ
core-send-read-file = Не удалось прочитать файл: { $error }
core-send-upload-failed = Не удалось загрузить:
core-send-upload-failed-error = Не удалось загрузить: { $error }
core-send-no-relay-accepted-message = Ни один релей не принял сообщение.
core-send-failed-send-dm-after = Не удалось отправить личное сообщение за { $max } попыток (ни один релей не принял подарочную обёртку)
core-send-invalid-npub = Недействительный npub: { $error }

core-i2p-service-port-i2p-sam = Служба на порту { $port } — не мост I2P SAM.
core-i2p-sam-port = SAM { $version } на порту { $port }
core-i2p-not-answering = Не отвечает
core-i2p-building = Построение… { $seconds } с
core-i2p-off-i2p-only = Выключено (Только I2P)
core-i2p-no-outproxy-answering = Ни один аутпрокси не отвечает
core-i2p-through = Через { $name }
core-i2p-not-used-yet = Пока не используется
core-i2p-reach-i2p-router-127 = Не удаётся связаться с вашим маршрутизатором I2P на 127.0.0.1:{ $port }.
core-i2p-router-open-session = Ваш маршрутизатор не смог открыть сеанс: { $error }
core-i2p-lost-i2p-session-reconnecting = Сеанс I2P потерян. Переподключение.
core-i2p-refused-port = Порт { $port } отклонён ({ $code })
core-i2p-busy = Занято ({ $code })
core-i2p-router-closed-session = Маршрутизатор закрыл сеанс
core-i2p-router-closed-connection = Маршрутизатор закрыл соединение
core-i2p-no-router-answered-port = На порту { $port } ни один маршрутизатор не ответил
core-i2p-found-router-sam = Маршрутизатор найден. SAM { $version }.
core-i2p-no-router-answered-on-this-port = На этом порту ни один маршрутизатор не ответил.
core-i2p-port-sam-bridge = Этот порт — не мост SAM.
core-i2p-router-asks-sam-username = Ваш маршрутизатор запрашивает имя пользователя и пароль SAM.
core-i2p-router-turned-down-sam = Ваш маршрутизатор отклонил имя пользователя или пароль SAM.
core-i2p-router-sam-too-old = SAM вашего маршрутизатора слишком старый. Для Vector нужен 3.2 или новее.
core-i2p-router-speaks-sam-vector = Ваш маршрутизатор использует SAM { $version }. Для Vector нужен 3.2 или новее.
core-i2p-looking = Поиск…
core-i2p-tunnels = Туннели
core-i2p-ready = Готово
core-i2p-waiting = Ожидание…

core-image-svg-images-supported-use = Изображения SVG не поддерживаются; используйте PNG, JPEG, GIF или WebP
core-image-not-image-vector-read = Это не изображение, которое Vector может прочитать (PNG, JPEG, GIF или WebP)
core-image-read-strip-metadata = Не удалось прочитать этот файл { $format }, чтобы удалить его метаданные
core-image-x-too-many-pixels = Это изображение { $width }x{ $height }: слишком много пикселей для перекодирования
core-image-brought-under-kb = Это изображение не удаётся уменьшить до { $size } КБ
core-image-gif-declares-x-canvas = В этом GIF указан холст { $width }x{ $height }; допускается не более 4096x4096

core-inbox-i2p-only-their-inbox = Включён режим «Только I2P», поэтому входящие релеи собеседника отключены.
core-inbox-their-inbox-relays-only = Входящие релеи собеседника доступны только через { $network }.
core-inbox-none-their-inbox-relays = Ни один из входящих релеев собеседника недоступен в этой сети.
core-inbox-i2p-only-vector-find = Включён режим «Только I2P», поэтому Vector не может найти входящие релеи собеседника.
core-inbox-vector-find-their-inbox = Vector не может найти входящие релеи собеседника в этой сети.

core-app-dms-no-per-message = У личных сообщений нет срока действия для отдельных сообщений
core-app-only-own-author-withdraw = Отозвать реакцию может только её автор
core-app-empty-image-file = Пустой файл изображения
core-app-no-blossom-servers-configured = Серверы Blossom не настроены
core-app-not-vector-invite-link = Это не пригласительная ссылка Vector
core-app-community-been-dissolved-invite = Это сообщество распущено — приглашение удалено
core-app-npub-hex-pubkey = { $bot } — не npub и не публичный ключ в hex
core-app-empty-file = Пустой файл
core-app-community-been-dissolved = Это сообщество распущено
core-app-reacted-message-not-found = Сообщение, на которое поставлена реакция, не найдено
core-app-message-not-found-already = Сообщение не найдено (возможно, уже удалено)
core-app-no-such-channel-community = В этом сообществе нет такого канала
core-app-private-channel-no-key = У этого приватного канала пока нет ключа (ожидается доставка нового ключа)
core-app-moderation-tools-require-concord = Для инструментов модерации нужно сообщество Concord v2
core-app-policies-require-concord-v2 = Для политик нужно сообщество Concord v2
core-app-policy-exceeds-maximum-document = Политика превышает максимальный размер документа
core-app-none-relays-answered = Ни один из ваших релеев не ответил
core-app-founding-requires-concord-v2 = Для повторного основания нужно сообщество Concord v2
core-app-kicking-requires-concord-v2 = Для исключения нужно сообщество Concord v2
core-app-pins-only-available-concord = Закрепления доступны только в сообществах Concord v2
core-app-message-not-pinned = Это сообщение не закреплено
core-app-pin-carries-no-attachment = В этом закреплении нет вложения
core-app-roles-need-concord-v2 = Для ролей нужно сообщество Concord v2
core-app-new-roles-channel-access = В новой системе ролей доступ к каналу задаётся в самом канале
core-app-needs-concord-v2-community = Для этого нужно сообщество Concord v2
core-app-rescuing-requires-concord-v2 = Для спасения нужно сообщество Concord v2
core-app-community-image-url-refused = Адрес изображения сообщества отклонён: { $error }
core-app-community-image-too-large = Изображение сообщества слишком большое
core-app-community-image-failed-integrity = Изображение сообщества не прошло проверку целостности
core-app-relay-address = { $relay } — не адрес релея
core-app-voice-relay-https-address = { $relay }: голосовой релей — это адрес https://
core-app-most-voice-relays = Не более { $max } голосовых релеев
core-app-join-leave-messages-go = Сообщения о входе и выходе отправляются в чат-канал
core-app-new-members-start-public = Новые участники начинают в публичном текстовом канале или канале-форуме
core-app-send-uncompressed-share = { $error }; отправьте без сжатия, чтобы поделиться им как есть
core-app-invalid-nsec = Недействительный nsec: { $error }

core-media-file-changed-while-being = Файл изменился во время переноса
core-media-keep-file = Не удалось сохранить файл: { $error }

core-net-only-http-urls-allowed = Разрешены только адреса HTTP(S)
core-net-private-internal-ip-addresses = Частные и внутренние IP-адреса не разрешены
core-net-local-hostnames-not-allowed = Локальные имена хостов не разрешены
core-net-vector-open-local-proxy = Vector не смог открыть свой локальный прокси.
core-net-network-changed = Сеть изменилась.

core-embed-not-post-article-video = Это не ссылка на пост, статью или видео
core-embed-not-found-any-relay = Не найдено ни на одном релее
core-embed-repost-say-what-reposted = В этом репосте не сказано, что именно репостнули
core-embed-reposted-post-wasn-found = Репостнутый пост не найден
core-embed-unsupported-nostr-event-kind = Неподдерживаемое событие Nostr (тип { $kind })

core-notify-sent-message = Отправлено сообщение
core-notify-sent-you-a-message = Вам отправлено сообщение
core-notify-new-message = Новое сообщение
core-notify-received-message = Вы получили сообщение

core-pins-pin-up-chats-unpin = Можно закрепить до { $max } чатов — сначала открепите один
core-pins-chat-not-pinned = Этот чат не закреплён

core-profile-relays-one-vector-read = Ваш профиль на релеях в формате, который Vector не может прочитать, поэтому он оставлен как есть
core-profile-find-profile-relays = Не удалось найти ваш профиль на ваших релеях
core-profile-read-profile-from-relays = Не удалось прочитать ваш профиль с ваших релеев

core-rail-arranged-newer-version-vector = Эта панель настроена более новой версией Vector
core-rail-holds-most-folders = На панели может быть не более { $max } папок
core-rail-no-such-folder = Нет такой папки
core-rail-no-such-row = Нет такой строки
core-rail-no-such-community = Нет такого сообщества

core-download-file-exceeds-maximum-download = Файл превышает максимальный размер загрузки
core-download-cancelled = Загрузка отменена
core-download-failed-prepare-download = Не удалось подготовить загрузку
core-download-failed-save-download = Не удалось сохранить загрузку

core-expiry-message-already-expired = Срок действия этого сообщения уже истёк

core-signer-network-changed-try-again = Сеть изменилась. Повторите попытку.
core-signer-connected-yet = Ваше подписывающее приложение ещё не подключено.
core-signer-invalid-bunker-url = Недопустимый адрес bunker: { $error }

core-start-pinned = Это нельзя закрепить
core-start-pins-were-arranged-newer = Ваши закрепления упорядочены более новой версией Vector; обновите приложение, чтобы их изменить
core-start-holds-up-pins = В меню «Пуск» может быть до { $max } закреплений

core-sync-archive-full-chats = Архив заполнен ({ $max } чатов)
core-sync-still-syncing-settings-try = Настройки ещё синхронизируются, повторите через мгновение
core-sync-list-full-would-no = Этот список заполнен: он больше не поместился бы в одно событие

core-tor-exit-timed-out-reaching = Выходной узел Tor не дождался ответа этого сервера.
core-tor-timed-out-building-path = Tor не успел построить цепочку. Повторите попытку.
core-tor-server-refused-connection-from = Этот сервер отклонил соединение из Tor.
core-tor-no-tor-exit-allows = Ни один выходной узел Tor не разрешает этот порт.
core-tor-exit-find-server = Выходной узел Tor не смог найти этот сервер.
core-tor-exit-reach-server = Выходной узел Tor не смог связаться с этим сервером.
core-tor-server-closed-connection = Этот сервер закрыл соединение.
core-tor-relays-busy-try-again = Релеи Tor заняты. Повторите попытку.
core-tor-onion-service-found = Этот onion-сервис не найден.
core-tor-onion-service-online-right = Этот onion-сервис сейчас не в сети.
core-tor-reach-onion-service = Не удалось связаться с этим onion-сервисом.
core-tor-onion-service-answered-incorrectly = Этот onion-сервис ответил неправильно.
core-tor-onion-service-needs-key = Этому onion-сервису нужен ключ, которого у Vector нет.
core-tor-onion-address-valid = Недопустимый onion-адрес.
core-tor-reach-server = Tor не смог связаться с этим сервером.
core-tor-needs-data-directories = Tor нужны его каталоги данных.
core-tor-timed-out-after = Tor не ответил за { $seconds } с.
core-tor-closed-connection = Tor закрыл соединение.
core-tor-program-port-tor = Программа на этом порту — не Tor.
core-tor-refused-vector-connection = Tor отклонил соединение Vector.
core-tor-answered-incorrectly = Tor ответил неправильно.
core-tor-exit-policy-refused-connection = Политика выхода Tor отклонила это соединение.
core-tor-exit-reach-server-network = Выходной узел Tor не смог связаться с сетью этого сервера.
core-tor-onion-service-descriptor-invalid = Дескриптор этого onion-сервиса недействителен.
core-tor-waiting-tor-port-open = Ожидание Tor на порту { $port }. Откройте Tor Browser или запустите tor.
core-tor-waiting-tor-open-tor = Ожидание Tor. Откройте Tor Browser или запустите tor.
core-tor-vector-built-without-tor = Vector собран без функции `tor`.
core-tor-install-via-brew-install = Установите командой `brew install obfs4proxy`.
core-tor-install-via-apt-install = Установите командой `apt install obfs4proxy` (или через менеджер пакетов вашего дистрибутива).
core-tor-download-obfs4proxy-exe-from = Скачайте `obfs4proxy.exe` с torproject.org и добавьте его в PATH.
core-tor-obfs4-supported-android-yet = Obfs4 пока не поддерживается на Android.
core-tor-install-obfs4proxy-platform-add = Установите `obfs4proxy` для вашей платформы и добавьте его в PATH.
core-tor-obfs4-bridges-configured-but = Мосты obfs4 настроены, но `obfs4proxy` (или `lyrebird`) не найден. { $hint }
core-tor-not-running = Tor не запущен

core-transfer-code-look-right-number = Код выглядит неверно. Это число и три слова, например 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» нет среди слов кода. Проверьте написание.
core-transfer-account-no-key-device = У этого аккаунта на этом устройстве нет ключа для переноса
core-transfer-newer-transfer-replaced-one = Более новый перенос заменил этот
core-transfer-no-transfer-running = Перенос не выполняется
core-transfer-codes-match-check-code = Коды не совпали. Проверьте код и повторите.
core-transfer-another-device-tried-use = Другое устройство попыталось использовать этот код, поэтому перенос остановлен. Начните заново с новым кодом.
core-transfer-both-devices-signed-new = На обоих устройствах выполнен вход. На новом устройстве выберите на экране входа «Войти с другого устройства».
core-transfer-neither-device-signed-signed = Ни на одном устройстве не выполнен вход. На устройстве, где вы вошли, откройте Настройки и выберите «Войти на другом устройстве».
core-transfer-other-device-running-different = На другом устройстве другая версия Vector. Обновите обе и повторите.
core-transfer-declined-other-device = Перенос отклонён на другом устройстве.
core-transfer-account-arrive-intact-nothing = Аккаунт пришёл не целым, поэтому ничего не сохранено. Повторите попытку.
core-transfer-number-entered-wrong-too = Число введено неверно слишком много раз. Начните заново.
core-transfer-something-went-wrong-between = Что-то пошло не так между устройствами. Повторите попытку.
core-transfer-both-devices-same-side = Оба устройства на одной стороне переноса. Одно должно быть с выполненным входом, другое — новым.
core-transfer-the-number-was-entered-wrong-too = Число было введено неверно слишком много раз на другом устройстве. Начните заново.
core-transfer-other-device-stopped-waiting = Другое устройство перестало ждать. Начните заново.
core-transfer-cancelled-other-device = Перенос отменён на другом устройстве.
core-transfer-lost-connection-relays-check = Соединение с релеями потеряно. Проверьте подключение и правильность часов на устройстве.
core-transfer-nothing-happened-while-transfer = Долгое время ничего не происходило, поэтому перенос остановлен. Начните заново, когда будете готовы.
core-transfer-code-expired-start-again = Срок действия кода истёк. Начните заново, чтобы получить новый.
core-transfer-reach-relays-check-connection = Не удалось связаться с релеями. Проверьте подключение и повторите попытку.

core-network-valid-server-address = Недопустимый адрес сервера.
core-network-enter-b32-i2p-address = Введите адрес .b32.i2p.
core-network-enter-onion-address = Введите адрес .onion.
core-network-addresses-supported-yet = Адреса { $kind } пока не поддерживаются.
core-network-already-running = Сеть уже запущена.
core-network-add-up-8-outproxies = Можно добавить до 8 аутпрокси.
core-network-enter-name-up-32 = Введите имя длиной до 32 символов.
core-network-enter-b32-i2p-i2p = Введите адрес .b32.i2p или .i2p.
core-network-outproxy-already-list = Этот аутпрокси уже в списке.
core-network-keep-one-outproxy-turn = Оставьте включённым один аутпрокси или включите «Только I2P».
core-network-save-applies-until-vector = Не удалось сохранить. Действует до перезапуска Vector.
core-network-i2p-address = Адрес I2P
core-network-vector-still-connecting = Vector всё ещё подключается.
core-network-still-connecting = { $network } всё ещё подключается.
core-network-cant-reach-tor = Не удаётся связаться с Tor по адресу 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Этого имени I2P нет в адресной книге вашего маршрутизатора. Используйте его адрес .b32.i2p.
core-network-i2p-address-online-right = Этот адрес I2P сейчас не в сети.
core-network-outproxy-reach-server = Аутпрокси «{ $name }» не смог связаться с этим сервером.
core-network-no-outproxy-here-allows = Ни один аутпрокси здесь не разрешает порт { $port }.
core-network-timed-out = Время ожидания истекло.
core-network-use-wss-ws-i2p = Используйте wss:// или ws:// для адреса .i2p или .onion.
core-network-relay-url-must-include = В адресе релея должен быть указан хост
core-network-server-only-reachable-over = Этот сервер доступен только через { $network }.
core-network-vector-reach-addresses-yet = Vector пока не может связаться с адресами { $network }.
core-network-i2p-only-server-off = Включён режим «Только I2P», поэтому этот сервер отключён.
core-network-i2p-reach-bare-ip = I2P не может подключиться к «голому» IP-адресу.
core-network-local-addresses-reachable-over = Локальные адреса недоступны через I2P.
core-network-blocked = Заблокировано: { $detail }
core-network-inside = Внутри { $network }
core-network-through = Через его { $address }
core-network-through-tor = Через Tor
core-network-through-outproxy = Через аутпрокси «{ $name }»
core-network-through-an-outproxy = Через аутпрокси
core-network-build-include = Эта сборка не включает { $network }.
core-network-look-up-i2p-only = Невозможно найти в режиме «Только I2P».
core-network-relay-list = Этот релей не указывает { $noun }.
core-network-relay-lists = Этот релей указывает { $noun }.
core-network-checked-serves = Проверено. Он обслуживает { $host }.
core-network-address-serve-vector-use = Этот адрес не обслуживает { $host }. Vector не будет его использовать.
core-network-connect-check-address = Подключитесь к { $network }, чтобы проверить этот адрес.
core-network-server-no-yet = У этого сервера пока нет { $address }.
core-network-cancelled = Отменено.

core-wallpaper-image-too-large-mb = Изображение слишком большое ({ $size } МБ). Обои — не более { $max } МБ.
core-wallpaper-wallpapers-must-image-files = Обои должны быть файлами изображений.
core-wallpaper-svg-too-complex-use = Этот SVG слишком сложен для использования в качестве обоев.
core-wallpaper-no-wallpaper-preview-publish = Нет предпросмотра обоев для публикации. Сначала выберите изображение.
core-wallpaper-upload-failed = Не удалось загрузить обои: { $error }
core-wallpaper-send-wallpaper-check-relays = Не удалось отправить обои. Проверьте, что релеи, общие у вас и вашего собеседника, доступны, и повторите попытку. ({ $error })
core-wallpaper-download-failed = Не удалось скачать обои: { $error }
core-wallpaper-remove-wallpaper-check-relays = Не удалось убрать обои. Проверьте, что релеи, общие у вас и вашего собеседника, доступны, и повторите попытку. ({ $error })

core-permission-read-clipboard = Чтение буфера обмена
core-permission-write-clipboard = Запись в буфер обмена
core-permission-autoplay-media = Автовоспроизведение медиа
core-permission-screen-capture = Захват экрана
core-permission-midi-devices = Устройства MIDI
core-permission-keep-screen = Не гасить экран
core-permission-speaker-selection = Выбор динамика
core-permission-light-sensor = Датчик освещённости
core-permission-access-microphone-voice-chat = Доступ к микрофону для голосового чата или записи
core-permission-access-camera-video-calls = Доступ к камере для видеозвонков или фото
core-permission-access-device-location = Доступ к местоположению устройства
core-permission-read-text-from-clipboard = Чтение текста из буфера обмена
core-permission-copy-text-clipboard = Копирование текста в буфер обмена
core-permission-enter-fullscreen-mode = Переход в полноэкранный режим
core-permission-automatically-play-audio-video = Автоматическое воспроизведение аудио и видео
core-permission-capture-screen-window = Захват экрана или окна
core-permission-connect-midi-instruments-controllers = Подключение к инструментам и контроллерам MIDI
core-permission-play-video-floating-window = Воспроизведение видео в плавающем окне
core-permission-prevent-screen-from-sleeping = Запрет гашения экрана
core-permission-choose-which-speaker-use = Выбор динамика для вывода звука
core-permission-detect-device-acceleration-movement = Определение ускорения и движения устройства
core-permission-detect-device-rotation-orientation = Определение поворота и ориентации устройства
core-permission-access-compass-magnetic-field = Доступ к данным компаса и магнитного поля
core-permission-detect-ambient-light-levels = Определение уровня освещённости
core-permission-connect-bluetooth-devices = Подключение к устройствам Bluetooth
core-permission-camera = Камера
core-permission-location = Местоположение
core-permission-fullscreen = Полный экран
core-permission-accelerometer = Акселерометр
core-permission-gyroscope = Гироскоп
core-permission-magnetometer = Магнитометр
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = У записи каталога сохраняется её App ID
core-miniapp-only-publisher-edit-listing = Редактировать эту запись может только её издатель
core-miniapp-realtime-unavailable = Режим реального времени недоступен: { $error }
core-miniapp-not-community-channel = Это не канал сообщества
core-miniapp-invalid-mini-app = Недопустимое мини-приложение: { $error }
core-miniapp-invalid-manifest-too-large = Недопустимый манифест: слишком большой
core-miniapp-invalid-manifest = Недопустимый манифест: { $error }
core-search-prepare-failed = Не удалось подготовить поисковый запрос: { $error }
core-search-query-failed = Не удалось выполнить поисковый запрос: { $error }
