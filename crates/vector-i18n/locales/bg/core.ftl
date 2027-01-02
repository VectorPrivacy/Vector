core-upload-stalled-accepted-nothing-bytes = Качването е блокирало: { $server } не е приел нищо в продължение на { $seconds } сек. (изпратени са { $sent } от { $total } байта)
core-upload-stalled-received-all-bytes = Качването е блокирало: { $server } е получил и всичките { $total } байта, но не е отговорил в рамките на { $seconds } сек.
core-upload-request-failed = Заявката за качване не успя: { $error }
core-upload-no-upload-attempts-were = Не е правен опит за качване
core-upload-accepted-upload-but-blob = { $server } прие качването, но файлът не може да бъде извлечен
core-upload-no-media-server-configured = Не е настроен медиен сървър.
core-upload-accept-files = { $host } не приема файлове от тип { $kind }.
core-upload-refused-files-before = { $host } вече е отказвал файлове от { $size }.
core-upload-today-upload-allowance-used = Днешната ти квота за качване от { $limit } на { $host } е изчерпана ({ $used } са качени досега). Нулира се в полунощ UTC.
core-upload-today-s-upload-allowance-on-is = Днешната ти квота за качване на { $host } е изчерпана. Нулира се в полунощ UTC.
core-upload-storage-full-delete-some = Хранилището ти на { $host } е пълно ({ $used } от { $limit }). Изтрий някои файлове там или използвай друг сървър.
core-upload-storage-full = Хранилището ти на { $host } е пълно.
core-upload-allows-files-up-account = { $host } позволява файлове до { $limit } за твоя акаунт.
core-upload-accept-file-large = { $host } няма да приеме толкова голям файл.
core-upload-accept-kind-file = { $host } не приема този вид файл.
core-upload-only-takes-uploads-from = { $host } приема качвания само от Vector акаунти, които разпознава. { $detail }
core-upload-rate-limiting-try-again = { $host } те ограничава; опитай пак след { $seconds } сек.
core-upload-is-rate-limiting-you-try-again = { $host } те ограничава; опитай пак след малко.
core-upload-out-space = На { $host } няма свободно място.
core-upload-blocked-file = { $host } е блокирал този файл.
core-upload-vector-checking-time-relays = Vector проверява часа през релеите ти; опитай пак след малко.
core-upload-turn-decentralised-clock-settings = Включи „Децентрализиран часовник“ в Настройки или задай часовникът на устройството да се обновява автоматично.
core-upload-rejected-upload-signature-timestamp = { $host } отхвърли времевия печат на подписа за качване — часовникът на устройството може да е грешен.
core-upload-rejected-upload-authorization = { $host } отхвърли оторизацията за качване ({ $detail }).
core-upload-hit-internal-error = { $host } отчете вътрешна грешка.
core-upload-refused-vector-upload-signature = { $host } отказа подписа за качване на Vector ({ $detail }).
core-upload-having-trouble-http = { $host } има проблем (HTTP { $status }).
core-upload-request-failed-short = Заявката за качване не успя
core-upload-cancelled = Качването е отказано
core-upload-stalled = Качването е блокирало
core-upload-stopped-accepting-file-mid = { $host } спря да приема файла по средата.
core-upload-could-not-reached = { $host } не може да бъде достигнат.
core-upload-altered-file-instead-storing = { $host } промени файла, вместо да го съхрани.
core-upload-no-media-server-is-configured-add = Не е настроен медиен сървър. Добави такъв в Настройки → Мрежа.
core-upload-no-media-server-accepted = Никой медиен сървър не прие файла:
core-upload-i2p-only-media-servers = Включен е режимът „Само I2P“, затова медийните ти сървъри са изключени.
core-upload-take-uploads-from-account = { $host } няма да приема качвания от този акаунт.
core-upload-allows-files-up = { $host } позволява файлове до { $bytes }.
core-upload-invalid-server-url = Невалиден URL на сървъра: { $error }
core-upload-clock-slow = { $host } казва, че часовникът на устройството изостава с около { $span }. { $hint }
core-upload-clock-fast = { $host } казва, че часовникът на устройството избързва с около { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } секунда
   *[other] { $count } секунди
}
core-span-minutes = { $count ->
    [one] { $count } минута
   *[other] { $count } минути
}
core-span-hours = { $count ->
    [one] { $count } час
   *[other] { $count } часа
}
core-span-days = { $count ->
    [one] { $count } ден
   *[other] { $count } дни
}

core-media-server-url-cannot-empty = URL не може да е празен
core-media-server-url-must-use-https = URL трябва да започва с https:// или http://
core-media-server-url-must-include-host = URL трябва да съдържа хост
core-media-server-invalid-url = Невалиден URL: { $error }

core-reaction-message-reached-reaction-limit = Това съобщение е достигнало лимита на реакции
core-reaction-used-all-new-reactions = Използва всичките си нови реакции за това съобщение

core-call-calls-not-available = Обажданията не са налични
core-call-voice-available-platform-yet = Гласът още не е наличен на тази платформа
core-call-not-available-platform = Не е налично на тази платформа
core-call-not-valid-npub = Невалиден npub
core-call-leave-voice-channel-first = Първо напусни гласовия канал
core-call-already-call = Вече си в обаждане
core-call-no-incoming-call-accept = Няма входящо обаждане за приемане
core-call-no-call = Няма обаждане
core-call-they-cannot-receive-video = Не могат да получават видео
core-call-their-vector-cannot-play = Vector отсреща не може да възпроизведе видеото ти. По-нова версия може.
core-call-screen-recording-off-vector = Записът на екрана е изключен за Vector в системните настройки

core-voice-not-call = Не си в това обаждане
core-voice-unavailable = Гласът не е наличен: { $error }
core-voice-end-call-first = Първо приключи обаждането си
core-voice-channel = Това не е гласов канал
core-voice-channel-key-hasn-arrived = Ключът на този канал още не е пристигнал
core-voice-connect-channel = Не можеш да се свържеш с този канал
core-voice-share-video-channel = Не можеш да споделяш видео в този канал
core-voice-not-in-that-call = Не си в това обаждане
core-voice-moderator-muted-call = Модератор те заглуши в това обаждане
core-voice-moderator-deafened-call = Модератор ти изключи звука в това обаждане
core-voice-video-ready-call-yet = Видеото още не е готово в това обаждане
core-voice-they-share-video-here = Не могат да споделят видео тук
core-voice-no-such-channel = Няма такъв канал

core-preset-one-message = { $count ->
    [one] { $count } съвпадение
   *[other] { $count } съвпадения
} в едно съобщение
core-preset-window = { $count ->
    [one] { $count } съвпадение
   *[other] { $count } съвпадения
} в периода
core-preset-trips = Сработва при { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } дума
   *[other] { $count } думи
} в списъка, търсени като цели думи, освен ако не ги оградиш със *.
core-preset-link-domains = Домейни на връзки
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } блокиран домейн
   *[other] { $count } блокирани домейна
}, включително поддомейните.
core-preset-same-message-repeated = Повтаряне на едно и също съобщение
core-preset-one-account-posting-same = Един акаунт публикува едно и също отново и отново в рамките на { $minutes ->
    [one] { $minutes } минута
   *[other] { $minutes } минути
}. Главните букви, пунктуацията и цифрите се игнорират, така че промяната им не помага.
core-preset-one-account-posting-the-same-thing = Един акаунт публикува едно и също отново и отново. Главните букви, пунктуацията и цифрите се игнорират, така че промяната им не помага.
core-preset-posting-too-fast = Твърде бързо писане
core-preset-one-account-messages-counted = Съобщенията на един акаунт, броени за всеки период от { $seconds ->
    [one] { $seconds } секунда
   *[other] { $seconds } секунди
}, каквото и да пише в тях.
core-preset-mass-tagging = Масово тагване
core-preset-how-many-distinct-people = Колко РАЗЛИЧНИ хора са споменати в едно съобщение. Многократното тагване на един и същ човек се брои веднъж.
core-preset-many-accounts-one-line = Много акаунти, един и същ ред
core-preset-more-separate-accounts-posting = { $count } или повече отделни акаунта публикуват един и същ ред едновременно. Типичният облик на рейд.
core-preset-join-flood = Наплив от присъединявания
core-preset-more-joins-within-minutes = { $count } или повече присъединявания в рамките на { $minutes ->
    [one] { $minutes } минута
   *[other] { $minutes } минути
}.
core-preset-new-account = Нов акаунт
core-preset-joined-less-than-hours = Присъединил се преди по-малко от { $hours ->
    [one] { $hours } час
   *[other] { $hours } часа
}.
core-preset-barely-posted = Почти не е писал
core-preset-posted-most = Е публикувал най-много { $count ->
    [one] { $count } съобщение
   *[other] { $count } съобщения
}.
core-preset-someone-posts-word-from = Някой публикува дума от списъка ти.
core-preset-words-catch = Думи за улавяне
core-preset-one-per-line-use = По една на ред. Използвай *дума*, за да съвпада и вътре в по-дълги думи.
core-preset-someone-posts-link-domain = Някой публикува връзка към домейн от списъка ти.
core-preset-domains-block = Домейни за блокиране
core-preset-one-per-line-matches = По един на ред. Съвпада с домейна и поддомейните му.
core-preset-one-account-posting-same-thing-over-over = Един акаунт публикува едно и също отново и отново в рамките на половин час. Главните букви, пунктуацията и цифрите се игнорират, така че промяната им не помага.
core-preset-one-message-naming-crowd = Едно съобщение, което назовава цяла тълпа. Брои различните хора, така че двайсет споменавания на един човек са един човек — досадно, но не е рейд.
core-preset-one-account-posting-faster = Един акаунт пише по-бързо, отколкото човек може разумно да пише, каквото и да казва. Хваща спамър, който променя текста си тъкмо толкова, че всеки път да изглежда различен.
core-preset-over-how-many-seconds = В рамките на колко секунди
core-preset-span-counts-within-10 = Периодът, в който се брои. 10 улавя внезапен прилив; 60 улавя продължителен наплив.
core-preset-separate-accounts-posting-same = Отделни акаунти публикуват един и същ ред едновременно. Типичният облик на рейд.
core-preset-vector-defaults = Настройки по подразбиране на Vector
core-preset-raid-detection-running-here = Откриване на рейдове, което вече работи тук. Отвори го, за да прочетеш всяко правило, или запази своя версия.
core-preset-swarm-fresh-accounts-posting = Рояк нови акаунти публикува един и същ ред
core-preset-built-anti-raid-policy = Вградена политика срещу рейдове: открива рейдове навреме и те предупреждава със списък на заподозрените за бързо действие.
core-preset-what-these-rules-do = Какво правят тези правила
core-preset-every-rule-runs-here = Всяко правило, което работи тук, по ред.
core-preset-how-much-takes-trip = Колко е нужно, за да сработи правило, и колко сигурен е резултатът.
core-preset-scam-links = Измамни връзки
core-preset-blocks-link-shorteners-redirectors = Блокира скъсители на връзки и пренасочвания, зад които се крият измамите.
core-preset-claim-airdrop-bit-ly = Вземи своя airdrop на bit.ly/…
core-preset-only-catches-shorteners-bundled = Улавя само скъсителите от вградения списък плюс всеки домейн, който добавиш.
core-preset-also-block-these-domains = Блокирай и тези домейни
core-preset-one-per-line-bundled = По един на ред. Вграденият списък със скъсители винаги е включен.
core-preset-never-flag-these-domains = Никога не отбелязвай тези домейни
core-preset-own-links-docs-anything = Твоите връзки, документи, всичко, на което имаш доверие.
core-preset-no-spam = Без спам
core-preset-same-message-over-over = Едно и също съобщение отново и отново, от един акаунт или от много.
core-preset-same-pitch-twelve-times = Една и съща реклама, дванайсет пъти
core-preset-counts-shapes-not-words = Брои формата, а не думите: промяната на главни букви, пунктуация или цифри не помага на спамъра.
core-preset-word-filter = Филтър за думи
core-preset-any-list-words-choose = Всеки списък с думи по твой избор, с изключения за отделни канали.
core-preset-spoilers-slurs-scam-phrase = Спойлери, обиди или измамна фраза
core-preset-whole-words-default-filtering = По подразбиране цели думи, така че филтрирането на „art“ не засяга „start“.
core-preset-allowed-these-channels = Позволено в тези канали
core-preset-filter-ignores-these-channels = Филтърът изцяло пренебрегва тези канали.
core-preset-mass-tagging-name = Масово тагване
core-preset-one-message-names-crowd = Едно съобщение, което назовава тълпа, а не човек.
core-preset-post-tagging-twelve-people = Публикация, която тагва дванайсет души наведнъж
core-preset-counts-distinct-people-per = Брои различните хора във всяко съобщение: двайсет споменавания на един човек се броят за един, защото е един.
core-preset-announcement-channels-where-tagging = Канали за обяви, където тагването на всички е целта.
core-preset-rate-limit = Ограничение на скоростта
core-preset-too-many-messages-too = Твърде много съобщения твърде бързо от един акаунт, каквото и да пише.
core-preset-twelve-messages-ten-seconds = Дванайсет съобщения за десет секунди
core-preset-counts-messages-not-content = Брои съобщения, а не съдържание: бърз писач в оживен канал може да го задейства, така че прегледай, преди да го включиш.
core-preset-start-from-scratch = Започни от нулата
core-preset-empty-policy-name-add = Празна политика. Дай ѝ име, добави правилата, които искаш, и прегледай, преди нещо да заработи.
core-preset-whatever-community-actually-needs = Каквото всъщност е нужно на тази общност
core-preset-policy-no-rules-catches = Политика без правила не улавя нищо и прегледът ще ти го покаже.
core-preset-policy-name = Име на политиката
core-preset-what-will-see-list = Какво ще виждаш в списъка.
core-preset-add-many-like-any = Добави колкото искаш. Всяко от тях може да осъди самостоятелно.
core-preset-these-channels-ignored-entirely = Тези канали се пренебрегват изцяло.
core-preset-new-policy = Нова политика
core-preset-words = Думи
core-preset-patterns = Шаблони
core-preset-rules = Правила
core-preset-expressions = { $count ->
    [one] { $count } израз
   *[other] { $count } израза
} се сравняват с всяко съобщение.
core-preset-hits = { $count ->
    [one] { $count } съвпадение
   *[other] { $count } съвпадения
}
core-preset-then = { $first }, след това { $next }

core-policy-posted-same-message-other = Публикувал е същото съобщение като { $count } { $count ->
    [one] друг член
   *[other] други членове
} — „{ $quoted }“
core-policy-joined-burst = Присъединил се в наплив от { $count }
core-policy-barely-posted = Почти не е писал
core-policy-repeated-one-message-times = Повторил е едно съобщение { $count ->
    [one] веднъж
   *[other] { $count } пъти
}
core-policy-posted-flagged-link = Публикувал е { $count ->
    [one] { $count } отбелязана връзка
   *[other] { $count } отбелязани връзки
}
core-policy-posted-flagged-link-s = Публикувал е { $count ->
    [one] { $count } отбелязана връзка
   *[other] { $count } отбелязани връзки
}: { $domains }
core-policy-used-time = Използвал е { $name } { $count ->
    [one] (веднъж)
   *[other] ({ $count } пъти)
}
core-policy-matched-rule = Съвпада с правилото { $rule }
core-policy-long-standing-member = Отдавнашен член
core-policy-sent-messages = Изпратил е { $count ->
    [one] { $count } съобщение
   *[other] { $count } съобщения
} за { $seconds } сек.

core-raid-community-owner = Собственик на общността
core-raid-holds-role = Има роля
core-raid-posted-same-message-other = Публикувал е същото съобщение като { $count } { $count ->
    [one] друг член
   *[other] други членове
}
core-raid-joined-last-24h = Присъединил се през последните 24 ч
core-raid-never-posted = Никога не е писал
core-raid-only-message = Само { $count ->
    [one] { $count } съобщение
   *[other] { $count } съобщения
}
core-raid-repeats-one-message = Повтаря едно съобщение
core-raid-long-standing-active-member = Отдавнашен, активен член
core-raid-varied-conversation-history = Разнообразна история на разговорите

core-community-svg-supported-community-icons = SVG не се поддържа за икони или банери на общности
core-community-relay-stopped-answering = Релеят спря да отговаря
core-community-still-connecting-wait-moment = { $network } още се свързва. Изчакай малко и опитай пак.
core-community-none-community-relays-reachable = Нито един от релеите на тази общност не е достъпен през { $network }.
core-community-no-relay-accepted-event = Никой релей не прие събитието
core-community-no-relay-accepted-the-event-within = Никой релей не прие събитието в рамките на { $seconds } сек.
core-community-only-community-staff-hold = Само екипът на общността притежава ключа за писане на тази общност; помоли администратор да изпрати отново повишението ти
core-community-already-invite-link-labeled = Вече имаш връзка за покана с етикет „{ $label }“. Избери друг етикет.
core-community-needs-permission = „{ $action }“ изисква правото „{ $permission }“
core-community-category-needs-name = Категорията се нуждае от име
core-community-holds-most-categories = Една общност може да има най-много { $max } категории
core-community-no-room-another-category = Няма място за още една категория
core-community-no-room-between-those = Няма място между тези категории
core-community-no-room-between-those-channels = Няма място между тези канали
core-community-category-sets-own-permissions = Тази категория задава собствени права, така че канал в нея изисква „Управление на роли“ над тях
core-community-duplicate-private-channel-read = Не можеш да дублираш личен канал, който не можеш да четеш
core-community-channel-permissions-set-above = Този канал има права, зададени над твоите роли, така че само някой над теб може да го дублира
core-community-channel-made-but-not = Каналът е създаден, но не всичко е копирано в него: { $error }
core-community-no-room-order-these = Няма място за подреждането им
core-community-making-channel-private-needs = За да направиш канал личен, общността трябва да е на новите роли
core-community-only-edit-private-channel = Можеш да редактираш само личен канал, който можеш да четеш
core-community-turn-view-channel-back = Включи отново „Преглед на канала“ за всички, преди да направиш този канал публичен
core-community-channel-public-every-member = Каналът е публичен: всеки член вече го чете
core-community-channel-is-public-every-member-already = Каналът е публичен — всеки член вече го чете
core-community-not-authorized-manage-channel = Нямаш право да управляваш достъпа до този канал
core-community-channel-no-permission-less = Каналът няма роля за достъп без права, която да се даде
core-community-channel-public-there-no = Каналът е публичен — няма достъп за отнемане
core-community-owner-supreme-cannot-removed = Собственикът е върховен и не може да бъде премахнат
core-community-channel-access-role-not = Ролята за достъп до този канал още не е обработена — опитай пак, когато контролният слой я предостави
core-community-we-hold-no-key = Нямаме ключ за този канал, затова не можем да го сменим
core-community-roster-read-whole-no = Списъкът с членове не можа да се прочете цял, затова още не е сменен ключът на нито един канал
core-community-the-roster-couldn-t-be-read = Списъкът с членове не можа да се прочете цял, затова още не е сменен ключът на нито един канал; опит отново при следващото проследяване
core-community-too-many-invite-links = Твърде много връзки за покани за синхронизиране: първо отмени някои или ги остави да изтекат
core-community-private-channel-key-not = Ключът на този личен канал още не е пристигнал
core-community-copy-invite-list-read = Копие на списъка ти с покани не можа да се прочете, затова не се презаписва: { $error }
core-community-channel-pins-sealed-under = Закачените в този канал са запечатани с ключ, който нямаш; закачането би ги изтрило
core-community-channel-already-holds-pins = Този канал вече има { $max } закачени; първо откачи някое
core-dm-already-holds-pins = В този чат вече има { $max } закачени съобщения. Първо откачи някое.
core-community-message-not-found-device = Съобщението не е намерено в историята на това устройство
core-community-message-wrap-no-longer = Обвивката на съобщението вече не се предоставя от релеите на тази общност
core-community-message-from-key-epoch = Това съобщение е от ключова епоха, която това устройство вече няма
core-community-message-seal-form-cannot = Печатната форма на това съобщение не може да се закачи
core-community-message-proof-did-not = Доказателството на това съобщение не бе потвърдено
core-community-message-from-root-epoch = Това съобщение е от коренна епоха, която това устройство вече няма
core-community-no-invite-list-found = Не е намерен списък с покани, от който да се отмени
core-community-control-plane-read-whole = Контролният слой не можа да се прочете цял
core-community-invite-expired = Поканата е изтекла
core-community-invite-link-been-revoked = Тази връзка за покана е отменена
core-community-invite-bundle-not-found = Пакетът с поканата не е намерен в релеите
core-community-timed-out-here-until = Ограничен си тук до { $time }
core-community-not-authorized-kick-member = Нямаш право да изгониш този член
core-community-only-time-out-members = Можеш да ограничаваш само членове под теб, с правото „Ограничаване на членове“
core-community-nickname-hold-line-breaks = Прякорът не може да съдържа нови редове или контролни символи
core-community-nickname-most-characters = Прякорът е най-много { $max } знака
core-community-change-nickname-here = Не можеш да променяш прякора си тук
core-community-only-change-nicknames-members = Можеш да променяш прякорите само на членове под теб, с правото „Управление на прякори“
core-community-do-not-outrank-member = Не стоиш над този член
core-community-rescuing-stranded-members-requires = Спасяването на заседнали членове изисква право за смяна на ключове (собственик или „Бан на членове“)
core-community-rescue-requires-split-community = Спасяването изисква разделена общност (без държан контролен публичен ключ)
core-community-dissolved-accepts-no-new = Тази общност е закрита — не приема нови действия за модериране
core-community-hide-message-channel = Не можеш да скриеш това съобщение в този канал
core-community-hide-system-channel = Не можеш да скриваш системни съобщения в този канал
core-community-only-owner-dissolve-community = Само собственикът може да закрие общност
core-community-been-dissolved-cannot-founded = Тази общност е закрита; не може да бъде основана отново
core-community-founding-requires-ban-permission = Повторното основаване изисква правото „Бан на членове“ и да стоиш над всеки премахнат член
core-community-control-plane-too-deep = Контролният слой на общността е твърде дълбок, за да се прочете цял в момента; повторното основаване е спряно, за да не остане никой член зад гърба ти.
core-community-do-member = Не можеш да направиш това на този член
core-community-move-them-voice-channel = Премести го в гласов канал
core-community-banned-from-community = Получил си бан в тази общност
core-community-fragment-would-not-open = Един фрагмент не се отвори и може да е най-новото копие — отказвам да пиша
core-community-no-relay-we-write = Никой релей, в който пишем, не отговори на четенето
core-community-hold-fragments-refusing-rewrite = Притежаваме { $count } от { $total } фрагмента — отказвам да презапиша набор, който не сме прочели изцяло
core-community-tombstone-published-but-relays = Надгробният запис е публикуван, но не е в релеите
core-community-admin-rights-synced-device = Администраторските ти права още не са синхронизирани на това устройство — отвори общността отново и опитай пак
core-community-founded-mid-action-epoch = Общността беше основана отново по средата на действието (епоха { $old } -> { $new }); опитай пак
core-community-hold-community-staff-write = Нямаш ключа за писане на екипа на тази общност, затова още не можеш да повишаваш в екипа
core-community-held-staff-write-key = Държаният ключ за писане на екипа на тази общност е повреден; синхронизирай отново, преди да повишаваш
core-community-only-community-owner-grant = Само собственикът на общността може да дава @admin
core-community-only-community-owner-revoke = Само собственикът на общността може да отнема @admin
core-community-managing-roles-needs-manage = Управлението на роли изисква правото „Управление на роли“
core-community-role-current-state-could = Текущото състояние на тази роля не можа да се извлече; опитай пак, когато релеите предоставят контролния слой
core-community-holds-most-roles = Една общност може да има най-много { $max } роли
core-community-there-no-room-beneath = Няма място под твоята роля за нова; първо пренареди ролите
core-community-give-role-permissions-hold = Не можеш да даваш на роля права, които нямаш
core-community-only-edit-roles-beneath = Можеш да редактираш само роли под твоята
core-community-role-channel-changed-once = Каналът на една роля не може да се променя, след като е създадена
core-community-move-permissions-hold = Не можеш да преместиш „{ $role }“: има права, които нямаш
core-community-still-uses-legacy-roster = Тази общност все още ползва стария списък
core-community-roles-read-try-again = Ролите на общността не можаха да се прочетат; опитай пак
core-community-no-room-left-bottom = Няма място долу; първо пренареди ролите
core-community-only-move-roles-beneath = Можеш да местиш само роли под твоята, на място под твоята
core-community-no-room-between-those-roles-move = Няма място между тези роли; първо премести съседна
core-community-moving-there-would-take = Преместването на „{ $role }“ там би я отнело от членове, на които не можеш да я дадеш
core-community-only-delete-roles-beneath = Можеш да изтриваш само роли под твоята
core-community-give-everyone-permissions-hold = Не можеш да даваш на всички права, които нямаш
core-community-only-channel-permissions-set = Само правата за канали могат да се задават за отделен канал
core-community-no-such-channel-category = Няма такъв канал или категория
core-community-owner-holds-every-permission = Собственикът има всички права навсякъде
core-community-only-set-permissions-hold = Можеш да задаваш само права, които имаш, за роли и членове под теб
core-community-syncing-swaps-permissions-set = Синхронизирането подменя права, които не можеш да задаваш; помоли някой, който може
core-community-change-who-see-private = Не можеш да променяш кой вижда този личен канал: самият ти нямаш достъп до него.
core-community-device-hold-channel-key = Това устройство няма ключа на този канал
core-community-active-signer-account = Активният подписващ не е този акаунт
core-community-roster-read-whole-no-key-delivered = Списъкът с членове не можа да се прочете цял; не е доставен ключ
core-community-only-owner-moves-community = Само собственикът може да премести общност към новите роли
core-community-already-uses-new-roles = Тази общност вече ползва новите роли
core-community-moves-new-roles-most = Общност се премества към новите роли с най-много { $max } канала
core-community-too-many-roles-carry = Твърде много роли за пренасяне
core-community-the-control-plane-couldn-t-be = Контролният слой не можа да се прочете цял; нищо не е променено
core-community-member-holds-permissions-their = Този член има права, които ти нямаш, така че решенията му не могат да се запазят; помоли някой, който ги има
core-community-member-decided-more-than = Този член е решавал повече, отколкото един запис може да побере; нищо не е променено
core-community-member-earlier-record-being = По-ранният запис на този член не се предоставя; нищо не е променено, опитай пак скоро
core-community-only-owner-sets-owner = Само собственикът задава ролите на собственика
core-community-owner-holds-roles-only = Собственикът има роли само при новите роли
core-community-only-change-roles-members = Можеш да променяш ролите само на членове под теб
core-community-grant-beneath-own-role = Не можеш да дадеш „{ $role }“: не е под твоята роля
core-community-remove-beneath-own-role = Не можеш да премахнеш „{ $role }“: не е под твоята роля
core-community-member-holds-most-roles = Един член може да има най-много { $max } роли
core-community-give-opens-access-someone = Не можеш да дадеш { $what }: отваря достъп до { $channels }, до които нямаш достъп. Трябва някой с достъп да го направи, или първо вземи достъп.
core-community-member-current-grant-could = Текущото предоставяне за този член не можа да се извлече; опитай пак, когато релеите предоставят контролния слой
core-community-editing-banlist-needs-ban = Редактирането на списъка с банове изисква правото „Бан на членове“
core-community-you-do-not-outrank-a-member = Не стоиш над член, към когото е насочен този бан
core-community-private-channel-details-sealed = Подробностите на този личен канал са запечатани с ключ, който това устройство няма
core-community-history-read-full-try = Историята на тази общност не можа да се прочете цялата; опитай пак след малко

core-move-relay-address = { $address } не е адрес на релей
core-move-community-needs-least-one = Общността се нуждае от поне един релей
core-move-community-lists-most-relays = Една общност може да има най-много { $max } релея
core-move-answer = { $relay } не отговори
core-move-account-changed-during-move = Акаунтът се смени по време на преместването
core-move-accept-which-concord-community = { $relay } не приема { $what }, което една общност на Concord изисква, затова нищо не е променено. Отговорът: { $error }
core-move-rate-limiting-check-relay = Ограничаваше проверката, а релей, който губи приетото при натоварване, би загубил публикациите на тази общност, когато е зает.
core-move-said-saved-test-but = { $relay } каза, че е запазил тестов { $what }, но не го връща обратно, затова нищо не е променено.{ $load }
core-move-only-reached-over-device = До { $relay } се стига само през { $kind }, а това устройство в момента не ползва { $kind }, затова не можа да се провери и нищо не е променено.
core-move-checking = Проверка на { $relay }
core-move-checking-relays = Проверка на { $count ->
    [one] { $count } релей
   *[other] { $count } релея
}
core-move-copying-message-history-far = Копиране на историята на съобщенията (досега { $count })
core-move-refused-some-message-history = { $relay } отказа част от историята на съобщенията ({ $error })
core-move-catching-up-anything-posted = Наваксване на всичко, публикувано междувременно
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } история на канал не можа
   *[other] { $count } истории на канали не можаха
} да се прочете цяла от старите релеи, така че в новите може да липсват някои стари публикации
core-move-reading-community-from-relays = Четене на общността от нейните релеи
core-move-none-relays-could-read = Нито един от релеите ѝ не можа да се прочете
core-move-read-end = { $relay } не можа да се прочете докрай
core-move-read-whole = Не можа да се прочете цял
core-move-community-rules-read-full = Правилата на тази общност не можаха да се прочетат изцяло ({ $error }), затова нищо не е променено.
core-move-parts-community-history-read = { $count ->
    [one] { $count } част
   *[other] { $count } части
} от историята на общността не можаха да се прочетат цели от старите ѝ релеи
core-move-copying-community-structure = Копиране на структурата на общността
core-move-accept-all-community-events = { $relay } не прие всички събития на общността, затова нищо не е променено. Отговорът: { $error }
core-move-confirming-holds = Потвърждаване, че { $relay } я съдържа
core-move-accepted-community-events-but = { $relay } прие събитията на общността, но не ги връща всичките обратно, затова нищо не е променено.
core-move-announcing-move = Обявяване на преместването
core-move-community-no-longer-held = Тази общност вече не се държи
core-move-community-relays-changed-while = Релеите на общността се промениха по време на преместването, затова нищо не е обявено; опитай пак
core-move-none-current-relays-took = Нито един от текущите релеи не прие обявлението, така че членовете не биха разбрали за преместването и нищо не е променено ({ $error })
core-move-take-announcement = { $relay } не прие обявлението ({ $error })
core-move-updating-community-list = Обновяване на списъка ти с общности

core-channel-join-calls-channel = Не можеш да се включваш в обаждания в този канал
core-channel-only-channel-writers-post = Само пишещите в този канал могат да публикуват тук

core-crypto-account-changed-before-write = Акаунтът се смени преди този запис; ключът му вече не е отключен
core-crypto-decryption-failed-wrong-key = Декриптирането не успя (грешен ключ или повредени данни)
core-crypto-account-key-derivation-from = Извличането на ключ за този акаунт е от по-нов Vector; обнови, за да го отключиш
core-crypto-account-key-derivation-record = Записът за извличане на ключ на този акаунт е повреден
core-crypto-account-encryption-changed-while = Криптирането на този акаунт се промени по време на отключването; въведи ПИН отново
core-crypto-incorrect-password = Грешна парола
core-crypto-encryption-failed = Криптирането не успя: { $error }
core-crypto-file-too-large-encrypt = Файлът е твърде голям, за да се криптира като едно прикачване (над 64 GiB)
core-crypto-refusing-download-name-outside = Отказвам име за изтегляне извън папката за изтегляния
core-crypto-file-changed-while-being = Файлът се промени, докато се изпращаше. Прикачи го отново, за да го изпратиш.

core-delete-account-changed-before-deletion = Акаунтът се смени, преди изтриването да бъде подписано

core-emoji-pack-not-found-any = Пакетът не е намерен в нито един релей
core-emoji-equip-most-packs-remove = Можеш да ползваш най-много { $max } пакета. Премахни един, за да добавиш друг.
core-emoji-pack-hold-most-emojis = Един пакет може да съдържа най-много { $max } емоджита.
core-emoji-cannot-delete-pack-own = Не можеш да изтриеш пакет, който не е твой
core-emoji-account-swapped-during-reorder = Акаунтът се смени по време на пренареждането — прекратено

core-send-too-large-send-once = Твърде голям за изпращане: { $size } след криптиране, релеите приемат най-много 64 KB
core-send-read-file = Файлът не можа да се прочете: { $error }
core-send-upload-failed = Качването не успя:
core-send-upload-failed-error = Качването не успя: { $error }
core-send-no-relay-accepted-message = Никой релей не прие съобщението.
core-send-failed-send-dm-after = Личното съобщение не бе изпратено след { $max } опита (никой релей не прие gift-wrap)
core-send-invalid-npub = Невалиден npub: { $error }

core-i2p-service-port-i2p-sam = Услугата на порт { $port } не е I2P SAM мост.
core-i2p-sam-port = SAM { $version } на порт { $port }
core-i2p-not-answering = Не отговаря
core-i2p-building = Изграждане… { $seconds } сек.
core-i2p-off-i2p-only = Изключено (само I2P)
core-i2p-no-outproxy-answering = Няма отговарящ outproxy
core-i2p-through = През { $name }
core-i2p-not-used-yet = Още не е използвано
core-i2p-reach-i2p-router-127 = Не може да се достигне твоят I2P рутер на 127.0.0.1:{ $port }.
core-i2p-router-open-session = Рутерът ти не можа да отвори сесия: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P сесията се изгуби. Свързване отново.
core-i2p-refused-port = Отказан порт { $port } ({ $code })
core-i2p-busy = Зает ({ $code })
core-i2p-router-closed-session = Рутерът затвори сесията
core-i2p-router-closed-connection = Рутерът затвори връзката
core-i2p-no-router-answered-port = Никой рутер не отговори на порт { $port }
core-i2p-found-router-sam = Намерен рутер. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Никой рутер не отговори на този порт.
core-i2p-port-sam-bridge = Този порт не е SAM мост.
core-i2p-router-asks-sam-username = Рутерът ти иска потребителско име и парола за SAM.
core-i2p-router-turned-down-sam = Рутерът ти отхвърли потребителското име или паролата за SAM.
core-i2p-router-sam-too-old = SAM на рутера ти е твърде стар. Vector изисква 3.2 или по-нов.
core-i2p-router-speaks-sam-vector = Рутерът ти говори SAM { $version }. Vector изисква 3.2 или по-нов.
core-i2p-looking = Търсене…
core-i2p-tunnels = Тунели
core-i2p-ready = Готово
core-i2p-waiting = Изчакване…

core-image-svg-images-supported-use = SVG изображенията не се поддържат; използвай PNG, JPEG, GIF или WebP
core-image-not-image-vector-read = Не е изображение, което Vector може да чете (PNG, JPEG, GIF или WebP)
core-image-read-strip-metadata = Този { $format } не можа да се прочете, за да се премахнат метаданните му
core-image-x-too-many-pixels = Това изображение е { $width }x{ $height }: твърде много пиксели за прекодиране
core-image-brought-under-kb = Това изображение не може да се смали под { $size } KB
core-image-gif-declares-x-canvas = Този GIF декларира платно { $width }x{ $height }; най-много 4096x4096

core-inbox-i2p-only-their-inbox = Включен е режимът „Само I2P“, затова релеите на входящата им кутия са изключени.
core-inbox-their-inbox-relays-only = Релеите на входящата им кутия са достъпни само през { $network }.
core-inbox-none-their-inbox-relays = Нито един от релеите на входящата им кутия не е достъпен в тази мрежа.
core-inbox-i2p-only-vector-find = Включен е режимът „Само I2P“, затова Vector не може да намери релеите на входящата им кутия.
core-inbox-vector-find-their-inbox = Vector не може да намери релеите на входящата им кутия в тази мрежа.

core-app-dms-no-per-message = Личните съобщения нямат срок на валидност за отделно съобщение
core-app-only-own-author-withdraw = Само авторът може да оттегли реакция
core-app-empty-image-file = Празен файл с изображение
core-app-no-blossom-servers-configured = Не са настроени Blossom сървъри
core-app-not-vector-invite-link = Не е връзка за покана към Vector
core-app-community-been-dissolved-invite = Тази общност е закрита — поканата е премахната
core-app-npub-hex-pubkey = { $bot } не е npub или hex публичен ключ
core-app-empty-file = Празен файл
core-app-community-been-dissolved = Тази общност е закрита
core-app-reacted-message-not-found = Съобщението, на което е реагирано, не е намерено
core-app-message-not-found-already = Съобщението не е намерено (може би вече е изтрито?)
core-app-no-such-channel-community = Няма такъв канал в тази общност
core-app-private-channel-no-key = Този личен канал още няма ключ (чака се доставка на нов ключ)
core-app-moderation-tools-require-concord = Инструментите за модериране изискват общност на Concord v2
core-app-policies-require-concord-v2 = Политиките изискват общност на Concord v2
core-app-policy-exceeds-maximum-document = Политиката надвишава максималния размер на документ
core-app-none-relays-answered = Нито един от релеите ти не отговори
core-app-founding-requires-concord-v2 = Повторното основаване изисква общност на Concord v2
core-app-kicking-requires-concord-v2 = Изгонването изисква общност на Concord v2
core-app-pins-only-available-concord = Закачените са налични само в общности на Concord v2
core-app-message-not-pinned = Това съобщение не е закачено
core-app-pin-carries-no-attachment = Това закачено няма прикачен файл
core-app-roles-need-concord-v2 = Ролите изискват общност на Concord v2
core-app-new-roles-channel-access = При новите роли достъпът до канал се задава в самия канал
core-app-needs-concord-v2-community = Това изисква общност на Concord v2
core-app-rescuing-requires-concord-v2 = Спасяването изисква общност на Concord v2
core-app-community-image-url-refused = URL на изображението на общността е отказан: { $error }
core-app-community-image-too-large = Изображението на общността е твърде голямо
core-app-community-image-failed-integrity = Изображението на общността не издържа проверката за цялост
core-app-relay-address = { $relay } не е адрес на релей
core-app-voice-relay-https-address = { $relay }: гласовият релей е адрес с https://
core-app-most-voice-relays = Най-много { $max } гласови релея
core-app-join-leave-messages-go = Съобщенията за присъединяване и напускане отиват в чат канал
core-app-new-members-start-public = Новите членове започват в публичен текстов или форумен канал
core-app-send-uncompressed-share = { $error }; изпрати го некомпресиран, за да го споделиш такъв, какъвто е
core-app-invalid-nsec = Невалиден nsec: { $error }

core-media-file-changed-while-being = Файлът се промени, докато се прехвърляше
core-media-keep-file = Файлът не можа да се запази: { $error }

core-net-only-http-urls-allowed = Разрешени са само HTTP(S) URL адреси
core-net-private-internal-ip-addresses = Частни/вътрешни IP адреси не са разрешени
core-net-local-hostnames-not-allowed = Локални имена на хостове не са разрешени
core-net-vector-open-local-proxy = Vector не успя да отвори локалния си прокси.
core-net-network-changed = Мрежата се промени.

core-embed-not-post-article-video = Не е препратка към публикация, статия или видео
core-embed-not-found-any-relay = Не е намерено в нито един релей
core-embed-repost-say-what-reposted = Това препубликуване не казва какво е препубликувано
core-embed-reposted-post-wasn-found = Препубликуваната публикация не е намерена
core-embed-unsupported-nostr-event-kind = Неподдържано събитие на Nostr (вид { $kind })

core-notify-sent-message = Изпрати съобщение
core-notify-sent-you-a-message = Ти изпрати съобщение
core-notify-new-message = Ново съобщение
core-notify-received-message = Получи съобщение

core-pins-pin-up-chats-unpin = Можеш да закачиш до { $max } чата — първо откачи един
core-pins-chat-not-pinned = Този чат не е закачен

core-profile-relays-one-vector-read = Профилът ти в релеите не е във формат, който Vector може да чете, затова е оставен както е
core-profile-find-profile-relays = Профилът ти не беше намерен в релеите ти
core-profile-read-profile-from-relays = Профилът ти не можа да се прочете от релеите ти

core-rail-arranged-newer-version-vector = Тази лента е подредена от по-нова версия на Vector
core-rail-holds-most-folders = Една лента може да съдържа най-много { $max } папки
core-rail-no-such-folder = Няма такава папка
core-rail-no-such-row = Няма такъв ред
core-rail-no-such-community = Няма такава общност

core-download-file-exceeds-maximum-download = Файлът надвишава максималния размер за изтегляне
core-download-cancelled = Изтеглянето е отказано
core-download-failed-prepare-download = Изтеглянето не можа да се подготви
core-download-failed-save-download = Изтегленото не можа да се запази

core-expiry-message-already-expired = Това съобщение вече е изтекло

core-signer-network-changed-try-again = Мрежата се промени. Опитай пак.
core-signer-connected-yet = Подписващото ти приложение още не е свързано.
core-signer-invalid-bunker-url = Невалиден bunker URL: { $error }

core-start-pinned = Това не може да се закачи
core-start-pins-were-arranged-newer = Закачените ти са подредени от по-нов Vector; обнови, за да ги променяш
core-start-holds-up-pins = Началото побира до { $max } закачени

core-sync-archive-full-chats = Архивът е пълен ({ $max } чата)
core-sync-still-syncing-settings-try = Настройките ти още се синхронизират, опитай пак след малко
core-sync-list-full-would-no = Този списък е пълен: вече не би се побрал в едно събитие

core-tor-exit-timed-out-reaching = Изходният възел на Tor изтече при опита да достигне този сървър.
core-tor-timed-out-building-path = Tor изтече, докато изграждаше път. Опитай пак.
core-tor-server-refused-connection-from = Този сървър отказа връзката от Tor.
core-tor-no-tor-exit-allows = Никой изходен възел на Tor не позволява този порт.
core-tor-exit-find-server = Изходният възел на Tor не можа да намери този сървър.
core-tor-exit-reach-server = Изходният възел на Tor не можа да достигне този сървър.
core-tor-server-closed-connection = Този сървър затвори връзката.
core-tor-relays-busy-try-again = Релеите на Tor са заети. Опитай пак.
core-tor-onion-service-found = Тази onion услуга не може да бъде намерена.
core-tor-onion-service-online-right = Тази onion услуга не е онлайн в момента.
core-tor-reach-onion-service = Тази onion услуга не можа да бъде достигната.
core-tor-onion-service-answered-incorrectly = Тази onion услуга отговори неправилно.
core-tor-onion-service-needs-key = Тази onion услуга изисква ключ, който Vector няма.
core-tor-onion-address-valid = Този onion адрес не е валиден.
core-tor-reach-server = Tor не можа да достигне този сървър.
core-tor-needs-data-directories = Tor се нуждае от своите папки с данни.
core-tor-timed-out-after = Tor изтече след { $seconds } сек.
core-tor-closed-connection = Tor затвори връзката.
core-tor-program-port-tor = Програмата на този порт не е Tor.
core-tor-refused-vector-connection = Tor отказа връзката на Vector.
core-tor-answered-incorrectly = Tor отговори неправилно.
core-tor-exit-policy-refused-connection = Политиката за изход на Tor отказа тази връзка.
core-tor-exit-reach-server-network = Изходният възел на Tor не можа да достигне мрежата на този сървър.
core-tor-onion-service-descriptor-invalid = Дескрипторът на тази onion услуга е невалиден.
core-tor-waiting-tor-port-open = Изчакване на Tor на порт { $port }. Отвори Tor Browser или стартирай tor.
core-tor-waiting-tor-open-tor = Изчакване на Tor. Отвори Tor Browser или стартирай tor.
core-tor-vector-built-without-tor = Vector е компилиран без функцията `tor`.
core-tor-install-via-brew-install = Инсталирай с `brew install obfs4proxy`.
core-tor-install-via-apt-install = Инсталирай с `apt install obfs4proxy` (или с пакетния мениджър на твоята дистрибуция).
core-tor-download-obfs4proxy-exe-from = Изтегли `obfs4proxy.exe` от torproject.org и го добави към PATH.
core-tor-obfs4-supported-android-yet = Obfs4 още не се поддържа на Android.
core-tor-install-obfs4proxy-platform-add = Инсталирай `obfs4proxy` за твоята платформа и го добави към PATH.
core-tor-obfs4-bridges-configured-but = Настроени са obfs4 мостове, но `obfs4proxy` (или `lyrebird`) не е намерен. { $hint }
core-tor-not-running = Tor не работи

core-transfer-code-look-right-number = Този код не изглежда правилен. Той е число и три думи, например 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }“ не е една от думите на кода. Провери правописа.
core-transfer-account-no-key-device = Този акаунт няма ключ на това устройство, който да се прехвърли
core-transfer-newer-transfer-replaced-one = По-ново прехвърляне замени това
core-transfer-no-transfer-running = Няма активно прехвърляне
core-transfer-codes-match-check-code = Кодовете не съвпаднаха. Провери кода и опитай пак.
core-transfer-another-device-tried-use = Друго устройство опита да използва този код, затова прехвърлянето спря. Започни отначало с нов код.
core-transfer-both-devices-signed-new = И двете устройства са влезли в акаунта. На новото устройство избери „Вход с друго устройство“ на екрана за вход.
core-transfer-neither-device-signed-signed = Нито едно устройство не е влязло в акаунта. На устройството, на което си влязъл, отвори Настройки и избери „Вход на друго устройство“.
core-transfer-other-device-running-different = Другото устройство работи с различна версия на Vector. Обнови и двете и опитай пак.
core-transfer-declined-other-device = Прехвърлянето беше отказано на другото ти устройство.
core-transfer-account-arrive-intact-nothing = Акаунтът не пристигна непокътнат, затова нищо не е запазено. Опитай пак.
core-transfer-number-entered-wrong-too = Числото е въведено грешно твърде много пъти. Започни отначало.
core-transfer-something-went-wrong-between = Нещо се обърка между устройствата. Опитай пак.
core-transfer-both-devices-same-side = И двете устройства са от една и съща страна на прехвърлянето. Едното трябва да е влязло в акаунта, а другото да е ново.
core-transfer-the-number-was-entered-wrong-too = Числото е въведено грешно твърде много пъти на другото ти устройство. Започни отначало.
core-transfer-other-device-stopped-waiting = Другото ти устройство спря да чака. Започни отначало.
core-transfer-cancelled-other-device = Прехвърлянето беше отказано на другото ти устройство.
core-transfer-lost-connection-relays-check = Връзката с релеите е изгубена. Провери връзката си и дали часовникът на устройството е верен.
core-transfer-nothing-happened-while-transfer = Известно време нищо не се случи, затова прехвърлянето спря. Започни отново, когато си готов.
core-transfer-code-expired-start-again = Кодът изтече. Започни отначало за нов.
core-transfer-reach-relays-check-connection = Релеите не можаха да се достигнат. Провери връзката си и опитай пак.

core-network-valid-server-address = Това не е валиден адрес на сървър.
core-network-enter-b32-i2p-address = Въведи .b32.i2p адрес.
core-network-enter-onion-address = Въведи .onion адрес.
core-network-addresses-supported-yet = Адресите от тип { $kind } още не се поддържат.
core-network-already-running = Вече работи мрежа.
core-network-add-up-8-outproxies = Можеш да добавиш до 8 outproxy.
core-network-enter-name-up-32 = Въведи име до 32 знака.
core-network-enter-b32-i2p-i2p = Въведи .b32.i2p или .i2p адрес.
core-network-outproxy-already-list = Този outproxy вече е в списъка.
core-network-keep-one-outproxy-turn = Остави включен поне един outproxy или включи „Само I2P“.
core-network-save-applies-until-vector = Това не можа да се запази. Важи, докато Vector не се рестартира.
core-network-vector-still-connecting = Vector още се свързва.
core-network-still-connecting = { $network } още се свързва.
core-network-cant-reach-tor = Tor не може да се достигне на 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Това I2P име не е в адресната книга на рутера ти. Използвай адреса му .b32.i2p.
core-network-i2p-address-online-right = Този I2P адрес не е онлайн в момента.
core-network-outproxy-reach-server = Outproxy { $name } не можа да достигне този сървър.
core-network-no-outproxy-here-allows = Никой outproxy тук не позволява порт { $port }.
core-network-timed-out = Времето изтече.
core-network-use-wss-ws-i2p = Използвай wss:// или ws:// за .i2p или .onion адрес.
core-network-relay-url-must-include = URL на релея трябва да съдържа хост
core-network-server-only-reachable-over = Този сървър е достъпен само през { $network }.
core-network-vector-reach-addresses-yet = Vector още не може да достига адреси на { $network }.
core-network-i2p-only-server-off = Включен е режимът „Само I2P“, затова този сървър е изключен.
core-network-i2p-reach-bare-ip = I2P не може да достигне гол IP адрес.
core-network-local-addresses-reachable-over = Локалните адреси не са достъпни през I2P.
core-network-blocked = Блокирано: { $detail }
core-network-inside = Вътре в { $network }
core-network-through-onion-address = През неговия onion адрес
core-network-through-i2p-address = През неговия I2P адрес
core-network-through-tor = През Tor
core-network-through-outproxy = През outproxy { $name }
core-network-through-an-outproxy = През outproxy
core-network-build-include = Тази версия не включва { $network }.
core-network-look-up-i2p-only = Не може да се провери в режим „Само I2P“.
core-network-relay-no-onion-address = Този релей не посочва onion адрес.
core-network-relay-no-i2p-address = Този релей не посочва I2P адрес.
core-network-relay-onion-address = Този релей посочва onion адрес.
core-network-relay-i2p-address = Този релей посочва I2P адрес.
core-network-checked-serves = Проверено. Обслужва { $host }.
core-network-address-serve-vector-use = Този адрес не обслужва { $host }. Vector няма да го използва.
core-network-connect-check-address = Свържи се с { $network }, за да провериш този адрес.
core-network-server-no-onion-address = Този сървър още няма onion адрес.
core-network-server-no-i2p-address = Този сървър още няма I2P адрес.
core-network-cancelled = Отказано.

core-wallpaper-image-too-large-mb = Изображението е твърде голямо ({ $size } MB). Тапетите са най-много { $max } MB.
core-wallpaper-wallpapers-must-image-files = Тапетите трябва да са файлове с изображения.
core-wallpaper-svg-too-complex-use = Този SVG е твърде сложен, за да се ползва като тапет.
core-wallpaper-no-wallpaper-preview-publish = Няма преглед на тапет за публикуване. Първо избери изображение.
core-wallpaper-upload-failed = Тапетът не се качи: { $error }
core-wallpaper-send-wallpaper-check-relays = Тапетът не можа да се изпрати. Провери дали релеите, които двамата с контакта ти споделяте, са достъпни, и опитай пак. ({ $error })
core-wallpaper-download-failed = Тапетът не се изтегли: { $error }
core-wallpaper-remove-wallpaper-check-relays = Тапетът не можа да се премахне. Провери дали релеите, които двамата с контакта ти споделяте, са достъпни, и опитай пак. ({ $error })

core-permission-read-clipboard = Четене на клипборда
core-permission-write-clipboard = Запис в клипборда
core-permission-autoplay-media = Автоматично възпроизвеждане на медия
core-permission-screen-capture = Заснемане на екрана
core-permission-midi-devices = MIDI устройства
core-permission-keep-screen = Екранът да остава включен
core-permission-speaker-selection = Избор на говорител
core-permission-light-sensor = Светлинен сензор
core-permission-access-microphone-voice-chat = Достъп до микрофона ти за гласов чат или запис
core-permission-access-camera-video-calls = Достъп до камерата ти за видеообаждания или снимки
core-permission-access-device-location = Достъп до местоположението на устройството ти
core-permission-read-text-from-clipboard = Четене на текст от клипборда ти
core-permission-copy-text-clipboard = Копиране на текст в клипборда ти
core-permission-enter-fullscreen-mode = Влизане в режим на цял екран
core-permission-automatically-play-audio-video = Автоматично възпроизвеждане на аудио и видео
core-permission-capture-screen-window = Заснемане на екрана или прозореца ти
core-permission-connect-midi-instruments-controllers = Свързване с MIDI инструменти и контролери
core-permission-play-video-floating-window = Възпроизвеждане на видео в плаващ прозорец
core-permission-prevent-screen-from-sleeping = Предотвратяване на заспиването на екрана
core-permission-choose-which-speaker-use = Избор на високоговорител за аудиото
core-permission-detect-device-acceleration-movement = Засичане на ускорението и движението на устройството
core-permission-detect-device-rotation-orientation = Засичане на завъртането и ориентацията на устройството
core-permission-access-compass-magnetic-field = Достъп до данни от компаса и магнитното поле
core-permission-detect-ambient-light-levels = Засичане на нивото на околната светлина
core-permission-connect-bluetooth-devices = Свързване с Bluetooth устройства
core-permission-camera = Камера
core-permission-location = Местоположение
core-permission-fullscreen = Цял екран
core-permission-accelerometer = Акселерометър
core-permission-gyroscope = Жироскоп
core-permission-magnetometer = Магнитометър
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Обявата запазва своето ID на приложение
core-miniapp-only-publisher-edit-listing = Само публикуващият може да редактира тази обява
core-miniapp-realtime-unavailable = Реалното време не е налично: { $error }
core-miniapp-not-community-channel = Не е канал на общност
core-miniapp-invalid-mini-app = Невалидно Mini App: { $error }
core-miniapp-invalid-manifest-too-large = Невалиден манифест: твърде голям
core-miniapp-invalid-manifest = Невалиден манифест: { $error }
core-search-prepare-failed = Заявката за търсене не можа да се подготви: { $error }
core-search-query-failed = Заявката за търсене не можа да се изпълни: { $error }
core-signer-not-answering = Подписващият не отговаря. Провери дали е отворен и дали е на линия.
core-signer-undecided = Подписващият не получи отговор навреме. Одобри заявката там и опитай пак.
core-signer-relays-unreachable = Не можа да се достигне нито един релей на подписващия. Провери връзката си.
core-signer-declined = Подписващият отказа това.
core-signer-dismissed = Подписващият беше затворен, преди да даде отговор.
core-signer-needs-foreground = Подписващият чака твоето одобрение. Отвори Vector и опитай пак.
core-signer-missing = Приложението за подписване вече не е инсталирано. Инсталирай го отново и опитай пак.
