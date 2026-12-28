### uk: machine-drafted, awaiting review by native speakers.
### Text Vector's engine writes for people: errors, network status, moderation policies.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Завантаження зависло: { $server } нічого не приймає вже { $seconds } с (надіслано { $sent } із { $total } байтів)
core-upload-stalled-received-all-bytes = Завантаження зависло: { $server } отримав усі { $total } байтів, але не відповів протягом { $seconds } с
core-upload-request-failed = Не вдалося виконати запит на завантаження: { $error }
core-upload-no-upload-attempts-were = Спроб завантаження не було
core-upload-accepted-upload-but-blob = { $server } прийняв завантаження, але файл неможливо отримати назад
core-upload-no-media-server-configured = Медіасервер не налаштовано.
core-upload-accept-files = { $host } не приймає файли типу { $kind }.
core-upload-refused-files-before = { $host } раніше відхиляв файли розміром { $size }.
core-upload-today-upload-allowance-used = Сьогоднішній ліміт завантажень ({ $limit }) на { $host } вичерпано (завантажено { $used }). Він скидається опівночі за UTC.
core-upload-today-s-upload-allowance-on-is = Сьогоднішній ліміт завантажень на { $host } вичерпано. Він скидається опівночі за UTC.
core-upload-storage-full-delete-some = Ваше сховище на { $host } заповнене ({ $used } із { $limit }). Видаліть там кілька файлів або скористайтеся іншим сервером.
core-upload-storage-full = Ваше сховище на { $host } заповнене.
core-upload-allows-files-up-account = { $host } дозволяє вашому обліковому запису файли до { $limit }.
core-upload-accept-file-large = { $host } не приймає такий великий файл.
core-upload-accept-kind-file = { $host } не приймає цей тип файлів.
core-upload-only-takes-uploads-from = { $host } приймає завантаження лише від облікових записів Vector, які він розпізнає. { $detail }
core-upload-rate-limiting-try-again = { $host } обмежує частоту запитів; спробуйте через { $seconds } с.
core-upload-is-rate-limiting-you-try-again = { $host } обмежує частоту запитів; спробуйте трохи згодом.
core-upload-out-space = На { $host } закінчилося місце.
core-upload-blocked-file = { $host } заблокував цей файл.
core-upload-vector-checking-time-relays = Vector перевіряє час через ваші реле; спробуйте за мить.
core-upload-turn-decentralised-clock-settings = Увімкніть децентралізований годинник у налаштуваннях або налаштуйте автоматичне оновлення часу на цьому пристрої.
core-upload-rejected-upload-signature-timestamp = { $host } відхилив позначку часу підпису завантаження — годинник цього пристрою може йти неправильно.
core-upload-rejected-upload-authorization = { $host } відхилив авторизацію завантаження ({ $detail }).
core-upload-hit-internal-error = На { $host } сталася внутрішня помилка.
core-upload-refused-vector-upload-signature = { $host } відхилив підпис завантаження Vector ({ $detail }).
core-upload-having-trouble-http = { $host } має проблеми (HTTP { $status }).
core-upload-request-failed-short = Не вдалося виконати запит на завантаження
core-upload-cancelled = Завантаження скасовано
core-upload-stalled = Завантаження зависло
core-upload-stopped-accepting-file-mid = { $host } припинив приймати файл посеред завантаження.
core-upload-could-not-reached = Не вдалося зв’язатися з { $host }.
core-upload-altered-file-instead-storing = { $host } змінив файл замість того, щоб зберегти його.
core-upload-no-media-server-is-configured-add = Медіасервер не налаштовано. Додайте його в Налаштування → Мережа.
core-upload-no-media-server-accepted = Жоден медіасервер не прийняв файл:
core-upload-i2p-only-media-servers = Увімкнено режим лише I2P, тому ваші медіасервери вимкнено.
core-upload-take-uploads-from-account = { $host } не приймає завантажень від цього облікового запису.
core-upload-allows-files-up = { $host } дозволяє файли до { $bytes }.
core-upload-invalid-server-url = Недійсна адреса сервера: { $error }
core-upload-clock-slow = За даними { $host }, годинник цього пристрою відстає приблизно на { $span }. { $hint }
core-upload-clock-fast = За даними { $host }, годинник цього пристрою поспішає приблизно на { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } секунду
    [few] { $count } секунди
    [many] { $count } секунд
   *[other] { $count } секунди
}
core-span-minutes = { $count ->
    [one] { $count } хвилину
    [few] { $count } хвилини
    [many] { $count } хвилин
   *[other] { $count } хвилини
}
core-span-hours = { $count ->
    [one] { $count } годину
    [few] { $count } години
    [many] { $count } годин
   *[other] { $count } години
}
core-span-days = { $count ->
    [one] { $count } день
    [few] { $count } дні
    [many] { $count } днів
   *[other] { $count } дня
}

## Adding a media server.

core-media-server-url-cannot-empty = Адреса не може бути порожньою
core-media-server-url-must-use-https = Адреса має починатися з https:// або http://
core-media-server-url-must-include-host = Адреса має містити хост
core-media-server-invalid-url = Недійсна адреса: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Це повідомлення досягло ліміту реакцій
core-reaction-used-all-new-reactions = Ви використали всі нові реакції на це повідомлення

## One-to-one calls.

core-call-calls-not-available = Дзвінки недоступні
core-call-voice-available-platform-yet = Голос поки недоступний на цій платформі
core-call-not-available-platform = Недоступно на цій платформі
core-call-not-valid-npub = Недійсний npub
core-call-leave-voice-channel-first = Спершу вийдіть із голосового каналу
core-call-already-call = Ви вже в розмові
core-call-no-incoming-call-accept = Немає вхідного дзвінка для прийняття
core-call-no-call = Немає дзвінка
core-call-they-cannot-receive-video = Співрозмовник не може отримувати відео
core-call-their-vector-cannot-play = Vector співрозмовника не може відтворити ваше відео. Новіша версія зможе.
core-call-screen-recording-off-vector = Запис екрана вимкнено для Vector у системних налаштуваннях

## Voice channels in a community.

core-voice-not-call = Ви не в цьому дзвінку
core-voice-unavailable = Голос недоступний: { $error }
core-voice-end-call-first = Спершу завершіть свій дзвінок
core-voice-channel = Це не голосовий канал
core-voice-channel-key-hasn-arrived = Ключ цього каналу ще не надійшов
core-voice-connect-channel = Ви не можете підключитися до цього каналу
core-voice-share-video-channel = Ви не можете транслювати відео в цьому каналі
core-voice-not-in-that-call = Ви не в цьому дзвінку
core-voice-moderator-muted-call = Модератор вимкнув вам мікрофон у цьому дзвінку
core-voice-moderator-deafened-call = Модератор вимкнув вам прослуховування в цьому дзвінку
core-voice-video-ready-call-yet = Відео в цьому дзвінку ще не готове
core-voice-they-share-video-here = Тут не можна транслювати відео
core-voice-no-such-channel = Такого каналу немає

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
} в одному повідомленні
core-preset-window = { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
} у вікні
core-preset-trips = Спрацьовує за: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } слово
    [few] { $count } слова
    [many] { $count } слів
   *[other] { $count } слова
} у списку, збіг лише з цілими словами, якщо не обгорнути їх у *.
core-preset-link-domains = Домени посилань
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } домен
    [few] { $count } домени
    [many] { $count } доменів
   *[other] { $count } домену
} заблоковано, разом із піддоменами.
core-preset-same-message-repeated = Повторюване повідомлення
core-preset-one-account-posting-same = Один обліковий запис знову і знову публікує те саме протягом { $minutes ->
    [one] { $minutes } хвилини
    [few] { $minutes } хвилин
    [many] { $minutes } хвилин
   *[other] { $minutes } хвилини
}. Регістр, розділові знаки та цифри не враховуються, тож їх зміна не допоможе.
core-preset-one-account-posting-the-same-thing = Один обліковий запис знову і знову публікує те саме. Регістр, розділові знаки та цифри не враховуються, тож їх зміна не допоможе.
core-preset-posting-too-fast = Надто швидкі публікації
core-preset-one-account-messages-counted = Повідомлення одного облікового запису, підраховані протягом { $seconds ->
    [one] { $seconds } секунди
    [few] { $seconds } секунд
    [many] { $seconds } секунд
   *[other] { $seconds } секунди
}, що б у них не було.
core-preset-mass-tagging = Масові згадки
core-preset-how-many-distinct-people = Скількох РІЗНИХ людей називає одне повідомлення. Повторні згадки однієї людини враховуються раз.
core-preset-many-accounts-one-line = Багато облікових записів, один рядок
core-preset-more-separate-accounts-posting = { $count } або більше окремих облікових записів публікують той самий рядок одночасно. Типова ознака рейду.
core-preset-join-flood = Наплив приєднань
core-preset-more-joins-within-minutes = { $count } або більше приєднань протягом { $minutes ->
    [one] { $minutes } хвилини
    [few] { $minutes } хвилин
    [many] { $minutes } хвилин
   *[other] { $minutes } хвилини
}.
core-preset-new-account = Новий обліковий запис
core-preset-joined-less-than-hours = Приєднання менш ніж { $hours ->
    [one] { $hours } годину
    [few] { $hours } години
    [many] { $hours } годин
   *[other] { $hours } години
} тому.
core-preset-barely-posted = Майже без повідомлень
core-preset-posted-most = Написано не більше { $count ->
    [one] { $count } повідомлення
    [few] { $count } повідомлень
    [many] { $count } повідомлень
   *[other] { $count } повідомлення
}.
core-preset-someone-posts-word-from = Хтось пише слово з вашого списку.
core-preset-words-catch = Слова для відлову
core-preset-one-per-line-use = По одному в рядку. Використовуйте *слово*, щоб шукати всередині довших слів.
core-preset-someone-posts-link-domain = Хтось публікує посилання на домен із вашого списку.
core-preset-domains-block = Домени для блокування
core-preset-one-per-line-matches = По одному в рядку. Збігається з доменом і його піддоменами.
core-preset-one-account-posting-same-thing-over-over = Один обліковий запис знову і знову публікує те саме протягом пів години. Регістр, розділові знаки та цифри не враховуються, тож їх зміна не допоможе.
core-preset-one-message-naming-crowd = Одне повідомлення, що називає натовп. Враховуються різні люди, тож двадцять згадок однієї людини — це одна людина: набридливо, але не рейд.
core-preset-one-account-posting-faster = Один обліковий запис пише швидше, ніж людина здатна друкувати, що б він не писав. Ловить спамера, який змінює текст рівно настільки, щоб щоразу виглядати інакше.
core-preset-over-how-many-seconds = За скільки секунд
core-preset-span-counts-within-10 = Проміжок, у межах якого ведеться підрахунок. 10 ловить сплеск, 60 — тривалий потік.
core-preset-separate-accounts-posting-same = Окремі облікові записи публікують той самий рядок одночасно. Типова ознака рейду.
core-preset-vector-defaults = Типові правила Vector
core-preset-raid-detection-running-here = Виявлення рейдів, яке вже працює тут. Відкрийте, щоб прочитати всі правила, або збережіть власну версію.
core-preset-swarm-fresh-accounts-posting = Зграя нових облікових записів публікує один і той самий рядок
core-preset-built-anti-raid-policy = Вбудована політика проти рейдів: завчасно виявляє рейди й сповіщає вас списком підозрюваних для швидкого реагування.
core-preset-what-these-rules-do = Що роблять ці правила
core-preset-every-rule-runs-here = Усі правила, що діють тут, по черзі.
core-preset-how-much-takes-trip = Скільки потрібно, щоб правило спрацювало, і наскільки надійний результат.
core-preset-scam-links = Шахрайські посилання
core-preset-blocks-link-shorteners-redirectors = Блокує скорочувачі посилань і переспрямування, за якими ховаються шахраї.
core-preset-claim-airdrop-bit-ly = Отримайте свій airdrop на bit.ly/…
core-preset-only-catches-shorteners-bundled = Ловить лише скорочувачі зі вбудованого списку та домени, які ви додасте.
core-preset-also-block-these-domains = Також блокувати ці домени
core-preset-one-per-line-bundled = По одному в рядку. Вбудований список скорочувачів завжди враховується.
core-preset-never-flag-these-domains = Ніколи не позначати ці домени
core-preset-own-links-docs-anything = Ваші власні посилання, документи, усе, чому ви довіряєте.
core-preset-no-spam = Без спаму
core-preset-same-message-over-over = Те саме повідомлення знову і знову, від одного облікового запису чи від багатьох.
core-preset-same-pitch-twelve-times = Та сама пропозиція дванадцять разів
core-preset-counts-shapes-not-words = Рахує форму, а не слова: зміна регістру, розділових знаків чи цифр не допоможе спамеру.
core-preset-word-filter = Фільтр слів
core-preset-any-list-words-choose = Будь-який список слів на ваш вибір, із винятками для окремих каналів.
core-preset-spoilers-slurs-scam-phrase = Спойлери, образи або шахрайська фраза
core-preset-whole-words-default-filtering = Типово цілі слова, тож фільтр «art» не чіпає «start».
core-preset-allowed-these-channels = Дозволено в цих каналах
core-preset-filter-ignores-these-channels = Фільтр повністю ігнорує ці канали.
core-preset-mass-tagging-name = Масові згадки
core-preset-one-message-names-crowd = Одне повідомлення, що називає натовп, а не окрему людину.
core-preset-post-tagging-twelve-people = Допис, що згадує дванадцять людей одразу
core-preset-counts-distinct-people-per = Рахує різних людей у повідомленні: двадцять згадок однієї людини — це одна людина, бо так і є.
core-preset-announcement-channels-where-tagging = Канали оголошень, де згадати всіх — це і є мета.
core-preset-rate-limit = Обмеження частоти
core-preset-too-many-messages-too = Надто багато повідомлень надто швидко від одного облікового запису, що б вони не містили.
core-preset-twelve-messages-ten-seconds = Дванадцять повідомлень за десять секунд
core-preset-counts-messages-not-content = Рахує повідомлення, а не вміст: швидкий друкар у жвавому каналі може його спровокувати, тож перегляньте перед увімкненням.
core-preset-start-from-scratch = Почати з нуля
core-preset-empty-policy-name-add = Порожня політика. Назвіть її, додайте потрібні правила й перегляньте, перш ніж щось запуститься.
core-preset-whatever-community-actually-needs = Усе, що справді потрібно цій спільноті
core-preset-policy-no-rules-catches = Політика без правил нічого не ловить, і попередній перегляд про це скаже.
core-preset-policy-name = Назва політики
core-preset-what-will-see-list = Те, що ви бачитимете в списку.
core-preset-add-many-like-any = Додавайте скільки завгодно. Кожне з них може самостійно визнати порушення.
core-preset-these-channels-ignored-entirely = Ці канали повністю ігноруються.
core-preset-new-policy = Нова політика
core-preset-words = Слова
core-preset-patterns = Шаблони
core-preset-rules = Правила
core-preset-expressions = { $count ->
    [one] { $count } вираз
    [few] { $count } вирази
    [many] { $count } виразів
   *[other] { $count } виразу
} зіставляється з кожним повідомленням.
core-preset-hits = { $count ->
    [one] { $count } збіг
    [few] { $count } збіги
    [many] { $count } збігів
   *[other] { $count } збігу
}
core-preset-then = { $first }, потім { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Те саме повідомлення, що й у { $count ->
    [one] { $count } іншого учасника
    [few] { $count } інших учасників
    [many] { $count } інших учасників
   *[other] { $count } іншого учасника
} — «{ $quoted }»
core-policy-joined-burst = Приєднання у сплеску з { $count }
core-policy-barely-posted = Майже без повідомлень
core-policy-repeated-one-message-times = Повторено одне повідомлення { $count ->
    [one] { $count } раз
    [few] { $count } рази
    [many] { $count } разів
   *[other] { $count } раза
}
core-policy-posted-flagged-link = Опубліковано { $count ->
    [one] { $count } позначене посилання
    [few] { $count } позначені посилання
    [many] { $count } позначених посилань
   *[other] { $count } позначеного посилання
}
core-policy-posted-flagged-link-s = Опубліковано { $count ->
    [one] { $count } позначене посилання
    [few] { $count } позначені посилання
    [many] { $count } позначених посилань
   *[other] { $count } позначеного посилання
}: { $domains }
core-policy-used-time = Використано { $name } { $count ->
    [one] ({ $count } раз)
    [few] ({ $count } рази)
    [many] ({ $count } разів)
   *[other] ({ $count } раза)
}
core-policy-matched-rule = Збіг із правилом { $rule }
core-policy-long-standing-member = Давній учасник
core-policy-sent-messages = Надіслано { $count ->
    [one] { $count } повідомлення
    [few] { $count } повідомлення
    [many] { $count } повідомлень
   *[other] { $count } повідомлення
} за { $seconds } с

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Власник спільноти
core-raid-holds-role = Має роль
core-raid-posted-same-message-other = Те саме повідомлення, що й у { $count ->
    [one] { $count } іншого учасника
    [few] { $count } інших учасників
    [many] { $count } інших учасників
   *[other] { $count } іншого учасника
}
core-raid-joined-last-24h = Приєднання за останні 24 год
core-raid-never-posted = Жодних повідомлень
core-raid-only-message = Лише { $count ->
    [one] { $count } повідомлення
    [few] { $count } повідомлення
    [many] { $count } повідомлень
   *[other] { $count } повідомлення
}
core-raid-repeats-one-message = Повторює одне повідомлення
core-raid-long-standing-active-member = Давній активний учасник
core-raid-varied-conversation-history = Різноманітна історія спілкування

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = SVG не підтримується для значків і банерів спільнот
core-community-relay-stopped-answering = Реле перестало відповідати
core-community-still-connecting-wait-moment = { $network } ще підключається. Зачекайте мить і спробуйте знову.
core-community-none-community-relays-reachable = Жодне з реле цієї спільноти недоступне через { $network }.
core-community-no-relay-accepted-event = Жодне реле не прийняло подію
core-community-no-relay-accepted-the-event-within = Жодне реле не прийняло подію за { $seconds } с
core-community-only-community-staff-hold = Ключ запису цієї спільноти є лише в її персоналу; попросіть адміністратора повторно надіслати ваше підвищення
core-community-already-invite-link-labeled = У вас уже є посилання-запрошення з позначкою «{ $label }». Виберіть іншу позначку.
core-community-needs-permission = Для «{ $action }» потрібен дозвіл «{ $permission }»
core-community-category-needs-name = Категорії потрібна назва
core-community-holds-most-categories = Спільнота може мати щонайбільше { $max } категорій
core-community-no-room-another-category = Немає місця для ще однієї категорії
core-community-no-room-between-those = Немає місця між цими категоріями
core-community-no-room-between-those-channels = Немає місця між цими каналами
core-community-category-sets-own-permissions = Ця категорія має власні дозволи, тому для каналу в ній їх змінюють за допомогою дозволу «Керувати ролями»
core-community-duplicate-private-channel-read = Не можна дублювати приватний канал, який ви не можете читати
core-community-channel-permissions-set-above = Дозволи цього каналу задано вище за ваші ролі, тож дублювати його може лише хтось вищий за вас
core-community-channel-made-but-not = Канал створено, але не все на нього скопійовано: { $error }
core-community-no-room-order-these = Немає місця, щоб упорядкувати їх
core-community-making-channel-private-needs = Щоб зробити канал приватним, спільнота має перейти на нові ролі
core-community-only-edit-private-channel = Редагувати можна лише той приватний канал, який ви можете читати
core-community-turn-view-channel-back = Знову ввімкніть «Переглядати канал» для всіх, перш ніж робити цей канал публічним
core-community-channel-public-every-member = Канал публічний: кожен учасник його вже читає
core-community-channel-is-public-every-member-already = Канал публічний — кожен учасник його вже читає
core-community-not-authorized-manage-channel = Немає прав керувати доступом до цього каналу
core-community-channel-no-permission-less = У каналу немає ролі доступу без дозволів, яку можна надати
core-community-channel-public-there-no = Канал публічний — немає доступу, який можна скасувати
core-community-owner-supreme-cannot-removed = Власник має найвищі права, його не можна вилучити
core-community-channel-access-role-not = Роль доступу до цього каналу ще не застосувалася — спробуйте знову, коли площина керування її надасть
core-community-we-hold-no-key = У нас немає ключа цього каналу, тож ми не можемо його замінити
core-community-roster-read-whole-no = Список учасників не вдалося прочитати повністю, тому жоден канал ще не замінено
core-community-the-roster-couldn-t-be-read = Список учасників не вдалося прочитати повністю, тому жоден канал ще не замінено; повторна спроба при наступному оновленні
core-community-too-many-invite-links = Забагато посилань-запрошень для синхронізації: спершу відкличте деякі або дайте їм завершитися
core-community-private-channel-key-not = Ключ цього приватного каналу ще не надійшов
core-community-copy-invite-list-read = Копію вашого списку запрошень не вдалося прочитати, тому її не перезаписано: { $error }
core-community-channel-pins-sealed-under = Закріплення цього каналу запечатано ключем, якого у вас немає; закріплення їх знищить
core-community-channel-already-holds-pins = У цьому каналі вже закріплено { $max }; спершу відкріпіть одне
core-dm-already-holds-pins = У цьому чаті вже максимум закріплених повідомлень ({ $max }). Спочатку відкріпіть одне.
core-community-message-not-found-device = Повідомлення не знайдено в історії цього пристрою
core-community-message-wrap-no-longer = Обгортку повідомлення більше не надають реле цієї спільноти
core-community-message-from-key-epoch = Це повідомлення з епохи ключа, якої цей пристрій більше не має
core-community-message-seal-form-cannot = Повідомлення в такій запечатаній формі не можна закріпити
core-community-message-proof-did-not = Підтвердження цього повідомлення не пройшло перевірку
core-community-message-from-root-epoch = Це повідомлення з кореневої епохи, якої цей пристрій більше не має
core-community-no-invite-list-found = Не знайдено списку запрошень для відкликання
core-community-control-plane-read-whole = Площину керування не вдалося прочитати повністю
core-community-invite-expired = Термін дії цього запрошення минув
core-community-invite-link-been-revoked = Це посилання-запрошення відкликано
core-community-invite-bundle-not-found = Пакет запрошення не знайдено на реле
core-community-timed-out-here-until = Тут у вас тайм-аут до { $time }
core-community-not-authorized-kick-member = Немає прав вилучити цього учасника
core-community-only-time-out-members = Тайм-аут можна давати лише учасникам нижче за вас, маючи дозвіл «Тайм-аут для учасників»
core-community-nickname-hold-line-breaks = Псевдонім не може містити розривів рядка чи керівних символів
core-community-nickname-most-characters = Псевдонім може мати щонайбільше { $max } символів
core-community-change-nickname-here = Тут ви не можете змінити свій псевдонім
core-community-only-change-nicknames-members = Змінювати псевдоніми можна лише учасникам нижче за вас, маючи дозвіл «Керувати псевдонімами»
core-community-do-not-outrank-member = Ви не вищі за цього учасника
core-community-rescuing-stranded-members-requires = Порятунок осиротілих учасників потребує права ротації (власник або дозвіл «Блокувати учасників»)
core-community-rescue-requires-split-community = Порятунок потребує розділеної спільноти (без ключа керування)
core-community-dissolved-accepts-no-new = Цю спільноту розпущено — нові дії модерації вона не приймає
core-community-hide-message-channel = Ви не можете сховати це повідомлення в цьому каналі
core-community-hide-system-channel = У цьому каналі не можна приховувати системні повідомлення
core-community-only-owner-dissolve-community = Лише власник може розпустити спільноту
core-community-been-dissolved-cannot-founded = Цю спільноту розпущено; її не можна заснувати наново
core-community-founding-requires-ban-permission = Повторне заснування потребує дозволу «Блокувати учасників» і вищого рангу за кожного вилученого учасника
core-community-control-plane-too-deep = Площина керування спільноти зараз надто глибока, щоб прочитати її повністю; повторне заснування зупинено, щоб нікого не залишити позаду.
core-community-do-member = Ви не можете зробити це з цим учасником
core-community-move-them-voice-channel = Перемістіть його в голосовий канал
core-community-banned-from-community = Вас заблоковано в цій спільноті
core-community-fragment-would-not-open = Фрагмент не відкрився, і це може бути найновіша копія — запис відхилено
core-community-no-relay-we-write = Жодне реле, на яке ми пишемо, не відповіло на читання
core-community-hold-fragments-refusing-rewrite = Є { $count } із { $total } фрагментів — відмова від перезапису набору, який ми не прочитали повністю
core-community-tombstone-published-but-relays = Надгробок опубліковано, але його немає на реле
core-community-admin-rights-synced-device = Ваші права адміністратора ще не синхронізовано на цьому пристрої — відкрийте спільноту знову й повторіть
core-community-founded-mid-action-epoch = Спільноту заснували наново під час дії (епоха { $old } -> { $new }); повторіть
core-community-hold-community-staff-write = У вас немає ключа запису персоналу цієї спільноти, тож підвищити до персоналу поки не можна
core-community-held-staff-write-key = Збережений ключ запису персоналу цієї спільноти пошкоджено; синхронізуйте знову перед підвищенням
core-community-only-community-owner-grant = Лише власник спільноти може надати @admin
core-community-only-community-owner-revoke = Лише власник спільноти може відкликати @admin
core-community-managing-roles-needs-manage = Керування ролями потребує дозволу «Керувати ролями»
core-community-role-current-state-could = Поточний стан цієї ролі не вдалося отримати; спробуйте знову, коли реле нададуть площину керування
core-community-holds-most-roles = Спільнота може мати щонайбільше { $max } ролей
core-community-there-no-room-beneath = Під вашою роллю немає місця для нової; спершу змініть порядок ролей
core-community-give-role-permissions-hold = Не можна дати ролі дозволи, яких у вас немає
core-community-only-edit-roles-beneath = Редагувати можна лише ролі нижче за вашу
core-community-role-channel-changed-once = Канал ролі не можна змінити після створення
core-community-move-permissions-hold = Не можна перемістити «{ $role }»: вона має дозволи, яких у вас немає
core-community-still-uses-legacy-roster = Ця спільнота все ще використовує старий список
core-community-roles-read-try-again = Ролі спільноти не вдалося прочитати; спробуйте знову
core-community-no-room-left-bottom = Унизу не лишилося місця; спершу змініть порядок ролей
core-community-only-move-roles-beneath = Переміщувати можна лише ролі нижче за вашу, на місце нижче за вашу
core-community-no-room-between-those-roles-move = Немає місця між цими ролями; спершу перемістіть сусідню
core-community-moving-there-would-take = Переміщення «{ $role }» туди забере її в учасників, яким ви не можете її дати
core-community-only-delete-roles-beneath = Видаляти можна лише ролі нижче за вашу
core-community-give-everyone-permissions-hold = Не можна дати всім дозволи, яких у вас немає
core-community-only-channel-permissions-set = Для окремого каналу можна задати лише дозволи каналу
core-community-no-such-channel-category = Немає такого каналу чи категорії
core-community-owner-holds-every-permission = Власник має всі дозволи всюди
core-community-only-set-permissions-hold = Задавати можна лише ті дозволи, які ви маєте, для ролей і учасників нижче за вас
core-community-syncing-swaps-permissions-set = Синхронізація замінить дозволи, які ви не можете задати; попросіть того, хто може
core-community-change-who-see-private = Ви не можете змінити, хто бачить цей приватний канал: ви самі не маєте до нього доступу.
core-community-device-hold-channel-key = Цей пристрій не має ключа цього каналу
core-community-active-signer-account = Активний застосунок підпису не належить цьому обліковому запису
core-community-roster-read-whole-no-key-delivered = Список учасників не вдалося прочитати повністю; ключ не доставлено
core-community-only-owner-moves-community = Лише власник може перевести спільноту на нові ролі
core-community-already-uses-new-roles = Ця спільнота вже використовує нові ролі
core-community-moves-new-roles-most = Спільнота переходить на нові ролі, маючи щонайбільше { $max } каналів
core-community-too-many-roles-carry = Забагато ролей для перенесення
core-community-the-control-plane-couldn-t-be = Площину керування не вдалося прочитати повністю; нічого не змінено
core-community-member-holds-permissions-their = Цей учасник має дозволи, яких немає у вас, тож його рішення не можна зберегти; попросіть того, хто їх має
core-community-member-decided-more-than = Цей учасник ухвалив більше рішень, ніж вміщає один запис; нічого не змінено
core-community-member-earlier-record-being = Попередній запис цього учасника не надається; нічого не змінено, спробуйте трохи згодом
core-community-only-owner-sets-owner = Ролі власника задає лише власник
core-community-owner-holds-roles-only = Власник має ролі лише в новій системі ролей
core-community-only-change-roles-members = Змінювати ролі можна лише учасникам нижче за вас
core-community-grant-beneath-own-role = Не можна надати «{ $role }»: вона не нижча за вашу роль
core-community-remove-beneath-own-role = Не можна зняти «{ $role }»: вона не нижча за вашу роль
core-community-member-holds-most-roles = Учасник може мати щонайбільше { $max } ролей
core-community-give-opens-access-someone = Ви не можете надати { $what }: це відкриває доступ до { $channels }, до яких у вас немає доступу. Це має зробити той, хто має доступ, або спершу отримайте його.
core-community-member-current-grant-could = Поточний дозвіл цього учасника не вдалося отримати; спробуйте знову, коли реле нададуть площину керування
core-community-editing-banlist-needs-ban = Редагування списку блокувань потребує дозволу «Блокувати учасників»
core-community-you-do-not-outrank-a-member = Ви не вищі за учасника, якого стосується це блокування
core-community-private-channel-details-sealed = Дані цього приватного каналу запечатано ключем, якого немає на цьому пристрої
core-community-history-read-full-try = Історію цієї спільноти не вдалося прочитати повністю; спробуйте за мить

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } не є адресою реле
core-move-community-needs-least-one = Спільноті потрібне щонайменше одне реле
core-move-community-lists-most-relays = Спільнота може вказати щонайбільше { $max } реле
core-move-answer = { $relay } не відповіло
core-move-account-changed-during-move = Обліковий запис змінився під час переміщення
core-move-accept-which-concord-community = { $relay } не приймає { $what }, що потрібно спільноті Concord, тож нічого не змінено. Відповідь: { $error }
core-move-rate-limiting-check-relay = Воно обмежувало частоту перевірки, а реле, що губить прийняте під навантаженням, втрачатиме дописи цієї спільноти, коли буде зайняте.
core-move-said-saved-test-but = { $relay } повідомило, що зберегло тестове { $what }, але не віддає його назад, тож нічого не змінено.{ $load }
core-move-only-reached-over-device = З { $relay } можна зв’язатися лише через { $kind }, а цей пристрій зараз не використовує { $kind }, тож перевірити не вдалося й нічого не змінено.
core-move-checking = Перевірка { $relay }
core-move-checking-relays = Перевірка { $count ->
    [one] { $count } реле
    [few] { $count } реле
    [many] { $count } реле
   *[other] { $count } реле
}
core-move-copying-message-history-far = Копіювання історії повідомлень (досі { $count })
core-move-refused-some-message-history = { $relay } відхилило частину історії повідомлень ({ $error })
core-move-catching-up-anything-posted = Наздоганяємо все, що опубліковано за цей час
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } історію каналу
    [few] { $count } історії каналів
    [many] { $count } історій каналів
   *[other] { $count } історії каналів
} не вдалося прочитати повністю зі старих реле, тож на нових можуть бракувати деяких старих дописів
core-move-reading-community-from-relays = Читання спільноти з її реле
core-move-none-relays-could-read = Жодне з її реле не вдалося прочитати
core-move-read-end = { $relay } не вдалося прочитати до кінця
core-move-read-whole = Не вдалося прочитати повністю
core-move-community-rules-read-full = Правила цієї спільноти не вдалося прочитати повністю ({ $error }), тож нічого не змінено.
core-move-parts-community-history-read = { $count ->
    [one] { $count } частину
    [few] { $count } частини
    [many] { $count } частин
   *[other] { $count } частини
} історії спільноти не вдалося прочитати повністю зі старих реле
core-move-copying-community-structure = Копіювання структури спільноти
core-move-accept-all-community-events = { $relay } не прийняло всіх подій спільноти, тож нічого не змінено. Відповідь: { $error }
core-move-confirming-holds = Перевірка, що { $relay } має це
core-move-accepted-community-events-but = { $relay } прийняло події спільноти, але не віддає їх усі назад, тож нічого не змінено.
core-move-announcing-move = Оголошення про переміщення
core-move-community-no-longer-held = Ця спільнота більше не збережена
core-move-community-relays-changed-while = Реле спільноти змінилися, поки тривало переміщення, тож нічого не оголошено; спробуйте знову
core-move-none-current-relays-took = Жодне з поточних реле не прийняло оголошення, тож учасники не дізнаються про переміщення й нічого не змінено ({ $error })
core-move-take-announcement = { $relay } не прийняло оголошення ({ $error })
core-move-updating-community-list = Оновлення вашого списку спільнот

## Posting in a community channel.

core-channel-join-calls-channel = Ви не можете приєднуватися до дзвінків у цьому каналі
core-channel-only-channel-writers-post = Тут можуть писати лише автори цього каналу

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Обліковий запис змінився до цього запису; його ключ більше не розблоковано
core-crypto-decryption-failed-wrong-key = Не вдалося розшифрувати (неправильний ключ або пошкоджені дані)
core-crypto-account-key-derivation-from = Отримання ключа цього облікового запису походить від новішої версії Vector; оновіть, щоб розблокувати
core-crypto-account-key-derivation-record = Запис отримання ключа цього облікового запису пошкоджено
core-crypto-account-encryption-changed-while = Шифрування цього облікового запису змінилося під час розблокування; введіть PIN-код знову
core-crypto-incorrect-password = Неправильний пароль
core-crypto-encryption-failed = Не вдалося зашифрувати: { $error }
core-crypto-file-too-large-encrypt = Файл надто великий, щоб зашифрувати його як одне вкладення (понад 64 ГіБ)
core-crypto-refusing-download-name-outside = Відхилено назву завантаження за межами папки завантажень
core-crypto-file-changed-while-being = Файл змінився під час надсилання. Прикріпіть його знову, щоб надіслати.

## Deleting messages.

core-delete-account-changed-before-deletion = Обліковий запис змінився до підпису видалення

## Emoji packs.

core-emoji-pack-not-found-any = Набір не знайдено на жодному реле
core-emoji-equip-most-packs-remove = Можна підключити щонайбільше { $max } наборів. Видаліть один, щоб додати інший.
core-emoji-pack-hold-most-emojis = Набір може містити щонайбільше { $max } емодзі.
core-emoji-cannot-delete-pack-own = Не можна видалити набір, який вам не належить
core-emoji-account-swapped-during-reorder = Обліковий запис змінився під час перевпорядкування — скасовано

## Sending messages and files.

core-send-too-large-send-once = Надто великий для надсилання: { $size } після шифрування, реле приймають щонайбільше 64 КБ
core-send-read-file = Не вдалося прочитати файл: { $error }
core-send-upload-failed = Не вдалося завантажити:
core-send-upload-failed-error = Не вдалося завантажити: { $error }
core-send-no-relay-accepted-message = Жодне реле не прийняло повідомлення.
core-send-failed-send-dm-after = Не вдалося надіслати особисте повідомлення після { $max } спроб (жодне реле не прийняло подарункову обгортку)
core-send-invalid-npub = Недійсний npub: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = Служба на порту { $port } не є мостом I2P SAM.
core-i2p-sam-port = SAM { $version } на порту { $port }
core-i2p-not-answering = Не відповідає
core-i2p-building = Побудова… { $seconds } с
core-i2p-off-i2p-only = Вимкнено (лише I2P)
core-i2p-no-outproxy-answering = Жоден аутпроксі не відповідає
core-i2p-through = Через { $name }
core-i2p-not-used-yet = Ще не використовується
core-i2p-reach-i2p-router-127 = Не вдається зв’язатися з вашим маршрутизатором I2P за адресою 127.0.0.1:{ $port }.
core-i2p-router-open-session = Ваш маршрутизатор не зміг відкрити сеанс: { $error }
core-i2p-lost-i2p-session-reconnecting = Сеанс I2P втрачено. Перепідключення.
core-i2p-refused-port = Порт { $port } відхилено ({ $code })
core-i2p-busy = Зайнято ({ $code })
core-i2p-router-closed-session = Маршрутизатор закрив сеанс
core-i2p-router-closed-connection = Маршрутизатор закрив з’єднання
core-i2p-no-router-answered-port = Жоден маршрутизатор не відповів на порту { $port }
core-i2p-found-router-sam = Знайдено маршрутизатор. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Жоден маршрутизатор не відповів на цьому порту.
core-i2p-port-sam-bridge = Цей порт не є мостом SAM.
core-i2p-router-asks-sam-username = Ваш маршрутизатор запитує ім’я користувача й пароль SAM.
core-i2p-router-turned-down-sam = Ваш маршрутизатор відхилив ім’я користувача або пароль SAM.
core-i2p-router-sam-too-old = SAM вашого маршрутизатора застарий. Vector потребує версії 3.2 або новішої.
core-i2p-router-speaks-sam-vector = Ваш маршрутизатор працює з SAM { $version }. Vector потребує версії 3.2 або новішої.
core-i2p-looking = Пошук…
core-i2p-tunnels = Тунелі
core-i2p-ready = Готово
core-i2p-waiting = Очікування…

## Preparing an image to send.

core-image-svg-images-supported-use = Зображення SVG не підтримуються; використовуйте PNG, JPEG, GIF або WebP
core-image-not-image-vector-read = Це не зображення, яке Vector може прочитати (PNG, JPEG, GIF або WebP)
core-image-read-strip-metadata = Цей { $format } не вдалося прочитати, щоб вилучити метадані
core-image-x-too-many-pixels = Це зображення { $width }x{ $height }: забагато пікселів для повторного кодування
core-image-brought-under-kb = Це зображення не можна стиснути до { $size } КБ
core-image-gif-declares-x-canvas = Цей GIF заявляє полотно { $width }x{ $height }; щонайбільше 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = Увімкнено режим лише I2P, тому їхні реле для вхідних вимкнено.
core-inbox-their-inbox-relays-only = Їхні реле для вхідних доступні лише через { $network }.
core-inbox-none-their-inbox-relays = Жодне з їхніх реле для вхідних недоступне в цій мережі.
core-inbox-i2p-only-vector-find = Увімкнено режим лише I2P, тож Vector не може знайти їхні реле для вхідних.
core-inbox-vector-find-their-inbox = Vector не може знайти їхні реле для вхідних у цій мережі.

## Communities, files and messages.

core-app-dms-no-per-message = Особисті повідомлення не мають терміну дії окремих повідомлень
core-app-only-own-author-withdraw = Реакцію може відкликати лише її автор
core-app-empty-image-file = Порожній файл зображення
core-app-no-blossom-servers-configured = Серверів Blossom не налаштовано
core-app-not-vector-invite-link = Це не посилання-запрошення Vector
core-app-community-been-dissolved-invite = Цю спільноту розпущено — запрошення видалено
core-app-npub-hex-pubkey = { $bot } не є npub чи публічним ключем у hex
core-app-empty-file = Порожній файл
core-app-community-been-dissolved = Цю спільноту розпущено
core-app-reacted-message-not-found = Повідомлення, на яке є реакція, не знайдено
core-app-message-not-found-already = Повідомлення не знайдено (вже видалено?)
core-app-no-such-channel-community = У цій спільноті немає такого каналу
core-app-private-channel-no-key = У цього приватного каналу ще немає ключа (очікується доставка нового ключа)
core-app-moderation-tools-require-concord = Інструменти модерації потребують спільноти Concord v2
core-app-policies-require-concord-v2 = Політики потребують спільноти Concord v2
core-app-policy-exceeds-maximum-document = Політика перевищує максимальний розмір документа
core-app-none-relays-answered = Жодне з ваших реле не відповіло
core-app-founding-requires-concord-v2 = Повторне заснування потребує спільноти Concord v2
core-app-kicking-requires-concord-v2 = Вилучення потребує спільноти Concord v2
core-app-pins-only-available-concord = Закріплення доступні лише в спільнотах Concord v2
core-app-message-not-pinned = Це повідомлення не закріплено
core-app-pin-carries-no-attachment = Це закріплення не містить вкладення
core-app-roles-need-concord-v2 = Ролі потребують спільноти Concord v2
core-app-new-roles-channel-access = У новій системі ролей доступ до каналу задається в самому каналі
core-app-needs-concord-v2-community = Для цього потрібна спільнота Concord v2
core-app-rescuing-requires-concord-v2 = Порятунок потребує спільноти Concord v2
core-app-community-image-url-refused = Адресу зображення спільноти відхилено: { $error }
core-app-community-image-too-large = Зображення спільноти надто велике
core-app-community-image-failed-integrity = Зображення спільноти не пройшло перевірку цілісності
core-app-relay-address = { $relay } не є адресою реле
core-app-voice-relay-https-address = { $relay }: голосове реле — це адреса https://
core-app-most-voice-relays = Щонайбільше { $max } голосових реле
core-app-join-leave-messages-go = Повідомлення про приєднання й вихід надходять до чат-каналу
core-app-new-members-start-public = Нові учасники починають у публічному текстовому каналі або каналі-форумі
core-app-send-uncompressed-share = { $error }; надішліть без стиснення, щоб поділитися як є
core-app-invalid-nsec = Недійсний nsec: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Файл змінився під час перенесення
core-media-keep-file = Не вдалося зберегти файл: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Дозволені лише адреси HTTP(S)
core-net-private-internal-ip-addresses = Приватні/внутрішні IP-адреси не дозволені
core-net-local-hostnames-not-allowed = Локальні імена хостів не дозволені
core-net-vector-open-local-proxy = Vector не зміг відкрити свій локальний проксі.
core-net-network-changed = Мережа змінилася.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = Це не посилання на допис, статтю чи відео
core-embed-not-found-any-relay = Не знайдено на жодному реле
core-embed-repost-say-what-reposted = Цей репост не вказує, що саме поширено
core-embed-reposted-post-wasn-found = Поширений допис не знайдено
core-embed-unsupported-nostr-event-kind = Непідтримувана подія Nostr (тип { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Надіслано повідомлення
core-notify-sent-you-a-message = Вам надіслано повідомлення
core-notify-new-message = Нове повідомлення
core-notify-received-message = Ви отримали повідомлення

## Pinned chats.

core-pins-pin-up-chats-unpin = Можна закріпити до { $max } чатів — спершу відкріпіть один
core-pins-chat-not-pinned = Цей чат не закріплено

## Your profile.

core-profile-relays-one-vector-read = Ваш профіль на реле має формат, який Vector не може прочитати, тож його залишено без змін
core-profile-find-profile-relays = Не вдалося знайти ваш профіль на ваших реле
core-profile-read-profile-from-relays = Не вдалося прочитати ваш профіль із ваших реле

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Цю панель упорядковано новішою версією Vector
core-rail-holds-most-folders = Панель може мати щонайбільше { $max } тек
core-rail-no-such-folder = Немає такої теки
core-rail-no-such-row = Немає такого рядка
core-rail-no-such-community = Немає такої спільноти

## Downloading files.

core-download-file-exceeds-maximum-download = Файл перевищує максимальний розмір завантаження
core-download-cancelled = Завантаження скасовано
core-download-failed-prepare-download = Не вдалося підготувати завантаження
core-download-failed-save-download = Не вдалося зберегти завантаження

## Disappearing messages.

core-expiry-message-already-expired = Термін дії цього повідомлення вже минув

## Remote signers.

core-signer-network-changed-try-again = Мережа змінилася. Спробуйте ще раз.
core-signer-connected-yet = Ваш застосунок підпису ще не підключено.
core-signer-invalid-bunker-url = Недійсна адреса bunker: { $error }

## Start menu pins.

core-start-pinned = Це не можна закріпити
core-start-pins-were-arranged-newer = Ваші закріплення впорядковано новішою версією Vector; оновіть, щоб їх змінити
core-start-holds-up-pins = У меню «Пуск» може бути до { $max } закріплень

## Settings synced between your devices.

core-sync-archive-full-chats = Архів заповнений ({ $max } чатів)
core-sync-still-syncing-settings-try = Налаштування ще синхронізуються, спробуйте за мить
core-sync-list-full-would-no = Цей список заповнений: він більше не поміститься в одну подію

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Вихідний вузол Tor не дочекався відповіді цього сервера.
core-tor-timed-out-building-path = Tor не встиг побудувати шлях. Спробуйте ще раз.
core-tor-server-refused-connection-from = Цей сервер відхилив з’єднання з Tor.
core-tor-no-tor-exit-allows = Жоден вихідний вузол Tor не дозволяє цей порт.
core-tor-exit-find-server = Вихідний вузол Tor не зміг знайти цей сервер.
core-tor-exit-reach-server = Вихідний вузол Tor не зміг зв’язатися з цим сервером.
core-tor-server-closed-connection = Цей сервер закрив з’єднання.
core-tor-relays-busy-try-again = Реле Tor зайняті. Спробуйте ще раз.
core-tor-onion-service-found = Цю onion-службу не знайдено.
core-tor-onion-service-online-right = Ця onion-служба зараз не в мережі.
core-tor-reach-onion-service = Не вдалося зв’язатися з цією onion-службою.
core-tor-onion-service-answered-incorrectly = Ця onion-служба відповіла некоректно.
core-tor-onion-service-needs-key = Цій onion-службі потрібен ключ, якого Vector не має.
core-tor-onion-address-valid = Ця onion-адреса недійсна.
core-tor-reach-server = Tor не зміг зв’язатися з цим сервером.
core-tor-needs-data-directories = Tor потребує свої каталоги даних.
core-tor-timed-out-after = Tor не відповів за { $seconds } с.
core-tor-closed-connection = Tor закрив з’єднання.
core-tor-program-port-tor = Програма на цьому порту не є Tor.
core-tor-refused-vector-connection = Tor відхилив з’єднання Vector.
core-tor-answered-incorrectly = Tor відповів некоректно.
core-tor-exit-policy-refused-connection = Політика виходу Tor відхилила це з’єднання.
core-tor-exit-reach-server-network = Вихідний вузол Tor не зміг зв’язатися з мережею цього сервера.
core-tor-onion-service-descriptor-invalid = Дескриптор цієї onion-служби недійсний.
core-tor-waiting-tor-port-open = Очікування Tor на порту { $port }. Відкрийте Tor Browser або запустіть tor.
core-tor-waiting-tor-open-tor = Очікування Tor. Відкрийте Tor Browser або запустіть tor.
core-tor-vector-built-without-tor = Vector зібрано без функції `tor`.
core-tor-install-via-brew-install = Встановіть через `brew install obfs4proxy`.
core-tor-install-via-apt-install = Встановіть через `apt install obfs4proxy` (або менеджер пакетів вашого дистрибутива).
core-tor-download-obfs4proxy-exe-from = Завантажте `obfs4proxy.exe` з torproject.org і додайте до PATH.
core-tor-obfs4-supported-android-yet = Obfs4 поки не підтримується на Android.
core-tor-install-obfs4proxy-platform-add = Встановіть `obfs4proxy` для вашої платформи й додайте до PATH.
core-tor-obfs4-bridges-configured-but = Мости Obfs4 налаштовано, але `obfs4proxy` (або `lyrebird`) не знайдено. { $hint }
core-tor-not-running = Tor не запущено

## Moving your account to another device.

core-transfer-code-look-right-number = Цей код виглядає неправильно. Це число й три слова, наприклад 7-orbit-lemon-stage.
core-transfer-one-code-words-check = «{ $word }» не є одним зі слів коду. Перевірте написання.
core-transfer-account-no-key-device = Цей обліковий запис не має ключа на цьому пристрої для перенесення
core-transfer-newer-transfer-replaced-one = Новіше перенесення замінило це
core-transfer-no-transfer-running = Жодне перенесення не триває
core-transfer-codes-match-check-code = Коди не збіглися. Перевірте код і спробуйте знову.
core-transfer-another-device-tried-use = Інший пристрій спробував використати цей код, тому перенесення зупинено. Почніть знову з новим кодом.
core-transfer-both-devices-signed-new = На обох пристроях виконано вхід. На новому пристрої виберіть «Увійти за допомогою іншого пристрою» на екрані входу.
core-transfer-neither-device-signed-signed = Жоден пристрій не виконав вхід. На пристрої, де вхід виконано, відкрийте Налаштування й виберіть «Увійти на іншому пристрої».
core-transfer-other-device-running-different = На іншому пристрої інша версія Vector. Оновіть обидва й спробуйте знову.
core-transfer-declined-other-device = Перенесення відхилено на вашому іншому пристрої.
core-transfer-account-arrive-intact-nothing = Обліковий запис надійшов пошкодженим, тож нічого не збережено. Спробуйте знову.
core-transfer-number-entered-wrong-too = Число введено неправильно забагато разів. Почніть знову.
core-transfer-something-went-wrong-between = Між пристроями щось пішло не так. Спробуйте знову.
core-transfer-both-devices-same-side = Обидва пристрої на одному боці перенесення. Один має бути з виконаним входом, а інший — новим.
core-transfer-the-number-was-entered-wrong-too = Число введено неправильно забагато разів на вашому іншому пристрої. Почніть знову.
core-transfer-other-device-stopped-waiting = Ваш інший пристрій перестав чекати. Почніть знову.
core-transfer-cancelled-other-device = Перенесення скасовано на вашому іншому пристрої.
core-transfer-lost-connection-relays-check = З’єднання з реле втрачено. Перевірте з’єднання та правильність годинника пристрою.
core-transfer-nothing-happened-while-transfer = Певний час нічого не відбувалося, тому перенесення зупинено. Почніть знову, коли будете готові.
core-transfer-code-expired-start-again = Термін дії коду минув. Почніть знову, щоб отримати новий.
core-transfer-reach-relays-check-connection = Не вдалося зв’язатися з реле. Перевірте з’єднання й спробуйте знову.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = Це недійсна адреса сервера.
core-network-enter-b32-i2p-address = Введіть адресу .b32.i2p.
core-network-enter-onion-address = Введіть адресу .onion.
core-network-addresses-supported-yet = Адреси { $kind } поки не підтримуються.
core-network-already-running = Мережа вже працює.
core-network-add-up-8-outproxies = Можна додати до 8 аутпроксі.
core-network-enter-name-up-32 = Введіть назву до 32 символів.
core-network-enter-b32-i2p-i2p = Введіть адресу .b32.i2p або .i2p.
core-network-outproxy-already-list = Цей аутпроксі вже є в списку.
core-network-keep-one-outproxy-turn = Залиште увімкненим один аутпроксі або ввімкніть режим лише I2P.
core-network-save-applies-until-vector = Не вдалося зберегти. Діє до перезапуску Vector.
core-network-vector-still-connecting = Vector ще підключається.
core-network-still-connecting = { $network } ще підключається.
core-network-cant-reach-tor = Не вдається зв’язатися з Tor за адресою 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Цього імені I2P немає в адресній книзі вашого маршрутизатора. Використайте його адресу .b32.i2p.
core-network-i2p-address-online-right = Ця адреса I2P зараз не в мережі.
core-network-outproxy-reach-server = Аутпроксі { $name } не зміг зв’язатися з цим сервером.
core-network-no-outproxy-here-allows = Жоден аутпроксі тут не дозволяє порт { $port }.
core-network-timed-out = Час очікування вичерпано.
core-network-use-wss-ws-i2p = Використовуйте wss:// або ws:// для адреси .i2p чи .onion.
core-network-relay-url-must-include = Адреса реле має містити хост
core-network-server-only-reachable-over = Цей сервер доступний лише через { $network }.
core-network-vector-reach-addresses-yet = Vector поки не може зв’язуватися з адресами { $network }.
core-network-i2p-only-server-off = Увімкнено режим лише I2P, тому цей сервер вимкнено.
core-network-i2p-reach-bare-ip = I2P не може зв’язатися з голою IP-адресою.
core-network-local-addresses-reachable-over = Локальні адреси недоступні через I2P.
core-network-blocked = Заблоковано: { $detail }
core-network-inside = Усередині { $network }
core-network-through-onion-address = Через його onion-адресу
core-network-through-i2p-address = Через його адресу I2P
core-network-through-tor = Через Tor
core-network-through-outproxy = Через аутпроксі { $name }
core-network-through-an-outproxy = Через аутпроксі
core-network-build-include = Ця збірка не містить { $network }.
core-network-look-up-i2p-only = Не можна знайти в режимі лише I2P.
core-network-relay-no-onion-address = Це реле не вказує onion-адреси.
core-network-relay-no-i2p-address = Це реле не вказує адреси I2P.
core-network-relay-onion-address = Це реле вказує onion-адресу.
core-network-relay-i2p-address = Це реле вказує адресу I2P.
core-network-checked-serves = Перевірено. Воно обслуговує { $host }.
core-network-address-serve-vector-use = Ця адреса не обслуговує { $host }. Vector її не використовуватиме.
core-network-connect-check-address = Підключіться до { $network }, щоб перевірити цю адресу.
core-network-server-no-onion-address = Цей сервер ще не має onion-адреси.
core-network-server-no-i2p-address = Цей сервер ще не має адреси I2P.
core-network-cancelled = Скасовано.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = Зображення надто велике ({ $size } МБ). Шпалери — щонайбільше { $max } МБ.
core-wallpaper-wallpapers-must-image-files = Шпалери мають бути файлами зображень.
core-wallpaper-svg-too-complex-use = Цей SVG надто складний для шпалер.
core-wallpaper-no-wallpaper-preview-publish = Немає попереднього перегляду шпалер для публікації. Спершу виберіть зображення.
core-wallpaper-upload-failed = Не вдалося завантажити шпалери: { $error }
core-wallpaper-send-wallpaper-check-relays = Не вдалося надіслати шпалери. Перевірте, чи доступні реле, спільні для вас і вашого контакту, і спробуйте знову. ({ $error })
core-wallpaper-download-failed = Не вдалося отримати шпалери: { $error }
core-wallpaper-remove-wallpaper-check-relays = Не вдалося прибрати шпалери. Перевірте, чи доступні реле, спільні для вас і вашого контакту, і спробуйте знову. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Читання буфера обміну
core-permission-write-clipboard = Запис у буфер обміну
core-permission-autoplay-media = Автовідтворення медіа
core-permission-screen-capture = Захоплення екрана
core-permission-midi-devices = Пристрої MIDI
core-permission-keep-screen = Не вимикати екран
core-permission-speaker-selection = Вибір динаміка
core-permission-light-sensor = Датчик освітлення
core-permission-access-microphone-voice-chat = Доступ до мікрофона для голосового чату або запису
core-permission-access-camera-video-calls = Доступ до камери для відеодзвінків або фото
core-permission-access-device-location = Доступ до місцеперебування пристрою
core-permission-read-text-from-clipboard = Читання тексту з буфера обміну
core-permission-copy-text-clipboard = Копіювання тексту в буфер обміну
core-permission-enter-fullscreen-mode = Перехід у повноекранний режим
core-permission-automatically-play-audio-video = Автоматичне відтворення аудіо й відео
core-permission-capture-screen-window = Захоплення екрана або вікна
core-permission-connect-midi-instruments-controllers = Підключення до інструментів і контролерів MIDI
core-permission-play-video-floating-window = Відтворення відео в плаваючому вікні
core-permission-prevent-screen-from-sleeping = Запобігання вимкненню екрана
core-permission-choose-which-speaker-use = Вибір динаміка для звуку
core-permission-detect-device-acceleration-movement = Визначення прискорення й руху пристрою
core-permission-detect-device-rotation-orientation = Визначення обертання й орієнтації пристрою
core-permission-access-compass-magnetic-field = Доступ до даних компаса й магнітного поля
core-permission-detect-ambient-light-levels = Визначення рівня навколишнього освітлення
core-permission-connect-bluetooth-devices = Підключення до пристроїв Bluetooth
core-permission-camera = Камера
core-permission-location = Місцеперебування
core-permission-fullscreen = Повний екран
core-permission-accelerometer = Акселерометр
core-permission-gyroscope = Гіроскоп
core-permission-magnetometer = Магнітометр
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Запис зберігає свій ідентифікатор застосунку
core-miniapp-only-publisher-edit-listing = Редагувати цей запис може лише його видавець
core-miniapp-realtime-unavailable = Реальний час недоступний: { $error }
core-miniapp-not-community-channel = Це не канал спільноти
core-miniapp-invalid-mini-app = Недійсний міні-застосунок: { $error }
core-miniapp-invalid-manifest-too-large = Недійсний маніфест: надто великий
core-miniapp-invalid-manifest = Недійсний маніфест: { $error }
core-search-prepare-failed = Не вдалося підготувати пошуковий запит: { $error }
core-search-query-failed = Не вдалося виконати пошуковий запит: { $error }
core-signer-not-answering = Застосунок підпису не відповідає. Перевірте, що він відкритий і в мережі.
core-signer-undecided = Застосунок підпису не отримав відповіді вчасно. Підтвердьте запит там і спробуйте ще раз.
core-signer-relays-unreachable = Не вдалося зв’язатися з жодним реле застосунку підпису. Перевірте з’єднання.
core-signer-declined = Застосунок підпису відхилив запит.
core-signer-dismissed = Застосунок підпису закрили, перш ніж він відповів.
core-signer-needs-foreground = Застосунку підпису потрібне ваше підтвердження. Відкрийте Vector і спробуйте ще раз.
core-signer-missing = Вашого застосунку підпису вже не встановлено. Встановіть його знову й спробуйте ще раз.
