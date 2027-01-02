### be: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Запампоўванне спынілася: { $server } нічога не прымае ўжо { $seconds } с (адпраўлена { $sent } з { $total } байтаў)

core-upload-stalled-received-all-bytes = Запампоўванне спынілася: { $server } атрымаў усе байты ({ $total }), але не адказаў за { $seconds } с

core-upload-request-failed = Не ўдалося выканаць запыт на запампоўванне: { $error }

core-upload-no-upload-attempts-were = Спроб запампоўвання не было

core-upload-accepted-upload-but-blob = { $server } прыняў файл, але атрымаць яго адтуль не ўдаецца

core-upload-no-media-server-configured = Не наладжаны ніводны медыясервер.

core-upload-accept-files = { $host } не прымае файлы { $kind }.

core-upload-refused-files-before = { $host } ужо адмаўляўся прымаць файлы памерам { $size }.

core-upload-today-upload-allowance-used = Сённяшні ліміт запампоўвання на { $host } ({ $limit }) вычарпаны: ужо запампавана { $used }. Ён абнуліцца апоўначы па UTC.

core-upload-today-s-upload-allowance-on-is = Сённяшні ліміт запампоўвання на { $host } вычарпаны. Ён абнуліцца апоўначы па UTC.

core-upload-storage-full-delete-some = Ваша сховішча на { $host } запоўнена ({ $used } з { $limit }). Выдаліце там частку файлаў або выберыце іншы сервер.

core-upload-storage-full = Ваша сховішча на { $host } запоўнена.

core-upload-allows-files-up-account = { $host } прымае ад вашага ўліковага запісу файлы памерам да { $limit }.

core-upload-accept-file-large = { $host } не прымае такія вялікія файлы.

core-upload-accept-kind-file = { $host } не прымае файлы гэтага тыпу.

core-upload-only-takes-uploads-from = { $host } прымае файлы толькі ад вядомых яму ўліковых запісаў Vector. { $detail }

core-upload-rate-limiting-try-again = { $host } часова абмяжоўвае вашы запыты. Паўтарыце праз { $seconds } с.

core-upload-is-rate-limiting-you-try-again = { $host } часова абмяжоўвае вашы запыты. Паўтарыце крыху пазней.

core-upload-out-space = На { $host } скончылася месца.

core-upload-blocked-file = { $host } заблакіраваў гэты файл.

core-upload-vector-checking-time-relays = Vector звярае час з вашымі рэлеямі. Паўтарыце праз хвіліну.

core-upload-turn-decentralised-clock-settings = Уключыце «Дэцэнтралізаваны гадзіннік» у наладах або аўтаматычную ўстаноўку часу на гэтай прыладзе.

core-upload-rejected-upload-signature-timestamp = { $host } адхіліў подпіс запампоўвання з-за пазнакі часу. Магчыма, на гэтай прыладзе няправільна ідзе гадзіннік.

core-upload-rejected-upload-authorization = { $host } адхіліў аўтарызацыю запампоўвання ({ $detail }).

core-upload-hit-internal-error = На { $host } адбылася ўнутраная памылка.

core-upload-refused-vector-upload-signature = { $host } не прыняў подпіс запампоўвання Vector ({ $detail }).

core-upload-having-trouble-http = { $host } працуе са збоямі (HTTP { $status }).

core-upload-request-failed-short = Не ўдалося выканаць запыт на запампоўванне

core-upload-cancelled = Запампоўванне скасавана

core-upload-stalled = Запампоўванне спынілася

core-upload-stopped-accepting-file-mid = { $host } перастаў прымаць файл на паўдарозе.

core-upload-could-not-reached = Не ўдалося звязацца з { $host }.

core-upload-altered-file-instead-storing = { $host } змяніў файл, замест таго каб проста захаваць яго.

core-upload-no-media-server-is-configured-add = Не наладжаны ніводны медыясервер. Дадайце яго ў раздзеле «Налады → Сетка».

core-upload-no-media-server-accepted = Ніводны медыясервер не прыняў файл:

core-upload-i2p-only-media-servers = Уключаны рэжым «Толькі I2P», таму вашы медыясерверы адключаны.

core-upload-take-uploads-from-account = { $host } не прымае файлы ад гэтага ўліковага запісу.

core-upload-allows-files-up = { $host } прымае файлы памерам да { $bytes }.

core-upload-invalid-server-url = Няправільны URL сервера: { $error }

core-upload-clock-slow = Паводле { $host }, гадзіннік гэтай прылады адстае прыкладна на { $span }. { $hint }

core-upload-clock-fast = Паводле { $host }, гадзіннік гэтай прылады спяшаецца прыкладна на { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } секунду
    [few] { $count } секунды
    [many] { $count } секунд
   *[other] { $count } секунды
}

core-span-minutes = { $count ->
    [one] { $count } хвіліну
    [few] { $count } хвіліны
    [many] { $count } хвілін
   *[other] { $count } хвіліны
}

core-span-hours = { $count ->
    [one] { $count } гадзіну
    [few] { $count } гадзіны
    [many] { $count } гадзін
   *[other] { $count } гадзіны
}

core-span-days = { $count ->
    [one] { $count } дзень
    [few] { $count } дні
    [many] { $count } дзён
   *[other] { $count } дня
}

core-media-server-url-cannot-empty = Увядзіце URL

core-media-server-url-must-use-https = URL павінен пачынацца з https:// або http://

core-media-server-url-must-include-host = У URL павінен быць указаны хост

core-media-server-invalid-url = Няправільны URL: { $error }

core-reaction-message-reached-reaction-limit = Пад гэтым паведамленнем ужо максімум рэакцый

core-reaction-used-all-new-reactions = Вы ўжо выкарысталі ўсе свае новыя рэакцыі на гэта паведамленне

core-call-calls-not-available = Званкі недаступныя

core-call-voice-available-platform-yet = Галасавая сувязь на гэтай платформе пакуль недаступная

core-call-not-available-platform = Недаступна на гэтай платформе

core-call-not-valid-npub = Гэта не сапраўдны npub

core-call-leave-voice-channel-first = Спачатку выйдзіце з галасавога канала

core-call-already-call = Вы ўжо ў званку

core-call-no-incoming-call-accept = Няма ўваходнага званка

core-call-no-call = Званка няма

core-call-they-cannot-receive-video = Суразмоўца не можа прымаць відэа

core-call-their-vector-cannot-play = Vector суразмоўцы не можа прайграць ваша відэа. Патрэбна навейшая версія.

core-call-screen-recording-off-vector = У сістэмных наладах для Vector выключаны запіс экрана

core-voice-not-call = Вы не ў гэтым званку

core-voice-unavailable = Галасавая сувязь недаступная: { $error }

core-voice-end-call-first = Спачатку завяршыце свой званок

core-voice-channel = Гэта не галасавы канал

core-voice-channel-key-hasn-arrived = Ключ гэтага канала яшчэ не атрыманы

core-voice-connect-channel = Вы не можаце падключыцца да гэтага канала

core-voice-share-video-channel = Вы не можаце ўключаць відэа ў гэтым канале

core-voice-not-in-that-call = Вы не ў тым званку

core-voice-moderator-muted-call = Ваш мікрафон у гэтым званку выключаны мадэратарам

core-voice-moderator-deafened-call = Гук у гэтым званку выключаны для вас мадэратарам

core-voice-video-ready-call-yet = Відэа ў гэтым званку яшчэ не гатова

core-voice-they-share-video-here = Удзельнік не можа ўключаць тут відэа

core-voice-no-such-channel = Такога канала няма

core-preset-one-message = { $count ->
    [one] { $count } супадзенне
    [few] { $count } супадзенні
    [many] { $count } супадзенняў
   *[other] { $count } супадзення
} у адным паведамленні

core-preset-window = { $count ->
    [one] { $count } супадзенне
    [few] { $count } супадзенні
    [many] { $count } супадзенняў
   *[other] { $count } супадзення
} за перыяд

core-preset-trips = Спрацоўвае, калі ёсць { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } слова
    [few] { $count } словы
    [many] { $count } слоў
   *[other] { $count } слова
} у спісе. Улічваюцца толькі цэлыя словы, калі не паставіць * з абодвух бакоў.

core-preset-link-domains = Дамены спасылак

core-preset-blocked-subdomains-included = { $count ->
    [one] Заблакіраваны { $count } дамен
    [few] Заблакіравана { $count } дамены
    [many] Заблакіравана { $count } даменаў
   *[other] Заблакіравана { $count } дамена
} разам з паддаменамі.

core-preset-same-message-repeated = Паўтор аднаго паведамлення

core-preset-one-account-posting-same = Адзін уліковы запіс раз за разам публікуе тое самае на працягу { $minutes ->
    [one] { $minutes } хвіліны
    [few] { $minutes } хвілін
    [many] { $minutes } хвілін
   *[other] { $minutes } хвіліны
}. Рэгістр, знакі прыпынку і лічбы не ўлічваюцца, таму мяняць іх бескарысна.

core-preset-one-account-posting-the-same-thing = Адзін уліковы запіс раз за разам публікуе тое самае. Рэгістр, знакі прыпынку і лічбы не ўлічваюцца, таму мяняць іх бескарысна.

core-preset-posting-too-fast = Занадта частыя паведамленні

core-preset-one-account-messages-counted = Колькі паведамленняў адпраўляе адзін уліковы запіс за { $seconds ->
    [one] { $seconds } секунду
    [few] { $seconds } секунды
    [many] { $seconds } секунд
   *[other] { $seconds } секунды
}, незалежна ад іх зместу.

core-preset-mass-tagging = Масавыя згадкі

core-preset-how-many-distinct-people = Колькі РОЗНЫХ людзей згадана ў адным паведамленні. Паўторныя згадкі аднаго чалавека лічацца за адну.

core-preset-many-accounts-one-line = Шмат уліковых запісаў, адзін тэкст

core-preset-more-separate-accounts-posting = Адзін і той жа тэкст адначасова публікуюць розныя ўліковыя запісы: { $count } або больш. Так выглядае рэйд.

core-preset-join-flood = Наплыў новых удзельнікаў

core-preset-more-joins-within-minutes = { $count } або больш далучэнняў за { $minutes ->
    [one] { $minutes } хвіліну
    [few] { $minutes } хвіліны
    [many] { $minutes } хвілін
   *[other] { $minutes } хвіліны
}.

core-preset-new-account = Новы ўліковы запіс

core-preset-joined-less-than-hours = З моманту далучэння прайшло менш за { $hours ->
    [one] { $hours } гадзіну
    [few] { $hours } гадзіны
    [many] { $hours } гадзін
   *[other] { $hours } гадзіны
}.

core-preset-barely-posted = Амаль няма паведамленняў

core-preset-posted-most = Апублікавана не больш за { $count ->
    [one] { $count } паведамленне
    [few] { $count } паведамленні
    [many] { $count } паведамленняў
   *[other] { $count } паведамлення
}.

core-preset-someone-posts-word-from = Нехта піша слова з вашага спіса.

core-preset-words-catch = Якія словы лавіць

core-preset-one-per-line-use = Па адным у радку. Напішыце *слова*, каб знаходзіць яго і ўнутры даўжэйшых слоў.

core-preset-someone-posts-link-domain = Нехта публікуе спасылку на дамен з вашага спіса.

core-preset-domains-block = Якія дамены блакіраваць

core-preset-one-per-line-matches = Па адным у радку. Улічваецца сам дамен і ўсе яго паддамены.

core-preset-one-account-posting-same-thing-over-over = Адзін уліковы запіс раз за разам публікуе тое самае на працягу паўгадзіны. Рэгістр, знакі прыпынку і лічбы не ўлічваюцца, таму мяняць іх бескарысна.

core-preset-one-message-naming-crowd = Адно паведамленне, у якім згаданы цэлы натоўп. Лічацца розныя людзі, таму дваццаць згадак аднаго чалавека — гэта адзін чалавек: назаляе, але не рэйд.

core-preset-one-account-posting-faster = Адзін уліковы запіс піша хутчэй, чым чалавек можа друкаваць, пра што б ні ішла гаворка. Ловіць спамераў, якія крыху мяняюць тэкст, каб ён кожны раз выглядаў інакш.

core-preset-over-how-many-seconds = За колькі секунд

core-preset-span-counts-within-10 = Перыяд, за які вядзецца падлік. 10 ловіць раптоўны ўсплёск, 60 — працяглы паток.

core-preset-separate-accounts-posting-same = Розныя ўліковыя запісы адначасова публікуюць адзін і той жа тэкст. Так выглядае рэйд.

core-preset-vector-defaults = Стандартная абарона Vector

core-preset-raid-detection-running-here = Выяўленне рэйдаў, якое тут ужо працуе. Адкрыйце, каб прачытаць усе ўмовы або захаваць уласную версію.

core-preset-swarm-fresh-accounts-posting = Процьма свежых уліковых запісаў публікуе адзін і той жа тэкст

core-preset-built-anti-raid-policy = Убудаванае правіла супраць рэйдаў: само заўважае рэйд і папярэджвае вас, адразу са спісам падазроных, каб вы маглі хутка адрэагаваць.

core-preset-what-these-rules-do = Што робяць гэтыя ўмовы

core-preset-every-rule-runs-here = Усе ўмовы, якія тут дзейнічаюць, па чарзе.

core-preset-how-much-takes-trip = Што павінна адбыцца, каб умова спрацавала, і наколькі надзейны вынік.

core-preset-scam-links = Махлярскія спасылкі

core-preset-blocks-link-shorteners-redirectors = Блакіруе скарачальнікі спасылак і перанакіраванні, за якімі хаваюцца махляры.

core-preset-claim-airdrop-bit-ly = Забяры свой airdrop на bit.ly/…

core-preset-only-catches-shorteners-bundled = Ловіць толькі скарачальнікі з убудаванага спіса і дамены, якія вы дадалі.

core-preset-also-block-these-domains = Блакіраваць таксама гэтыя дамены

core-preset-one-per-line-bundled = Па адным у радку. Убудаваны спіс скарачальнікаў дзейнічае заўсёды.

core-preset-never-flag-these-domains = Ніколі не рэагаваць на гэтыя дамены

core-preset-own-links-docs-anything = Вашы ўласныя спасылкі, дакументацыя, усё, чаму вы давяраеце.

core-preset-no-spam = Без спаму

core-preset-same-message-over-over = Адно і тое ж паведамленне зноў і зноў, з аднаго ўліковага запісу або са многіх.

core-preset-same-pitch-twelve-times = Адна і тая ж рэклама дванаццаць разоў

core-preset-counts-shapes-not-words = Параўноўвае агульны выгляд тэксту, а не словы: спамеру не дапаможа змена рэгістра, знакаў прыпынку ці лічбаў.

core-preset-word-filter = Фільтр слоў

core-preset-any-list-words-choose = Любы спіс слоў на ваш выбар, з выключэннямі для асобных каналаў.

core-preset-spoilers-slurs-scam-phrase = Спойлеры, абразы або махлярская фраза

core-preset-whole-words-default-filtering = Прадвызначана ўлічваюцца толькі цэлыя словы: фільтр «рак» не зачэпіць «ракету».

core-preset-allowed-these-channels = Дазволена ў гэтых каналах

core-preset-filter-ignores-these-channels = У гэтых каналах фільтр не дзейнічае зусім.

core-preset-mass-tagging-name = Масавыя згадкі

core-preset-one-message-names-crowd = Адно паведамленне, у якім згаданы цэлы натоўп, а не адзін чалавек.

core-preset-post-tagging-twelve-people = Допіс, дзе згаданы адразу дванаццаць чалавек

core-preset-counts-distinct-people-per = Лічыць розных людзей у паведамленні: калі згадаць аднаго чалавека дваццаць разоў, гэта ўсё адно адзін чалавек.

core-preset-announcement-channels-where-tagging = Каналы аб’яў, дзе згадваць усіх — звычайная справа.

core-preset-rate-limit = Абмежаванне частаты

core-preset-too-many-messages-too = Занадта шмат паведамленняў за кароткі час з аднаго ўліковага запісу, незалежна ад зместу.

core-preset-twelve-messages-ten-seconds = Дванаццаць паведамленняў за дзесяць секунд

core-preset-counts-messages-not-content = Лічыць паведамленні, а не змест. У ажыўленым канале можа спрацаваць і на таго, хто проста хутка друкуе, таму перад уключэннем зазірніце ў перадпрагляд.

core-preset-start-from-scratch = Пачаць з нуля

core-preset-empty-policy-name-add = Пустое правіла. Дайце яму назву, дадайце патрэбныя ўмовы і праверце вынік, перш чым нешта запусціцца.

core-preset-whatever-community-actually-needs = Тое, што сапраўды патрэбна гэтай супольнасці

core-preset-policy-no-rules-catches = Правіла без умоў нічога не ловіць, і ў перадпраглядзе гэта адразу відаць.

core-preset-policy-name = Назва правіла

core-preset-what-will-see-list = Так яно будзе называцца ў спісе.

core-preset-add-many-like-any = Дадавайце колькі заўгодна. Каб правіла спрацавала, хопіць любой адной.

core-preset-these-channels-ignored-entirely = Гэтыя каналы не правяраюцца зусім.

core-preset-new-policy = Новае правіла

core-preset-words = Словы

core-preset-patterns = Шаблоны

core-preset-rules = Умовы

core-preset-expressions = Кожнае паведамленне правяраецца паводле { $count ->
    [one] { $count } выразу
    [few] { $count } выразаў
    [many] { $count } выразаў
   *[other] { $count } выразу
}.

core-preset-hits = { $count ->
    [one] { $count } супадзенне
    [few] { $count } супадзенні
    [many] { $count } супадзенняў
   *[other] { $count } супадзення
}

core-preset-then = { $first }, потым { $next }

core-policy-posted-same-message-other = Такое ж паведамленне, як у { $count ->
    [one] { $count } іншага ўдзельніка
    [few] { $count } іншых удзельнікаў
    [many] { $count } іншых удзельнікаў
   *[other] { $count } іншага ўдзельніка
}: «{ $quoted }»

core-policy-joined-burst = Далучэнне ў масавым наплыве, усяго: { $count }

core-policy-barely-posted = Амаль нічога не піша

core-policy-repeated-one-message-times = Адно паведамленне паўторана { $count ->
    [one] { $count } раз
    [few] { $count } разы
    [many] { $count } разоў
   *[other] { $count } раза
}

core-policy-posted-flagged-link = { $count ->
    [one] Апублікавана { $count } падазроная спасылка
    [few] Апублікаваны { $count } падазроныя спасылкі
    [many] Апублікавана { $count } падазроных спасылак
   *[other] Апублікавана { $count } падазронай спасылкі
}

core-policy-posted-flagged-link-s = { $count ->
    [one] Апублікавана { $count } падазроная спасылка
    [few] Апублікаваны { $count } падазроныя спасылкі
    [many] Апублікавана { $count } падазроных спасылак
   *[other] Апублікавана { $count } падазронай спасылкі
}: { $domains }

core-policy-used-time = Напісана: { $name } ({ $count ->
    [one] { $count } раз
    [few] { $count } разы
    [many] { $count } разоў
   *[other] { $count } раза
})

core-policy-matched-rule = Спрацавала ўмова: { $rule }

core-policy-long-standing-member = Даўні ўдзельнік

core-policy-sent-messages = { $count ->
    [one] { $count } паведамленне
    [few] { $count } паведамленні
    [many] { $count } паведамленняў
   *[other] { $count } паведамлення
} за { $seconds } с

core-raid-community-owner = Уладальнік супольнасці

core-raid-holds-role = Мае ролю

core-raid-posted-same-message-other = Такое ж паведамленне, як у { $count ->
    [one] { $count } іншага ўдзельніка
    [few] { $count } іншых удзельнікаў
    [many] { $count } іншых удзельнікаў
   *[other] { $count } іншага ўдзельніка
}

core-raid-joined-last-24h = Далучэнне за апошнія 24 гадзіны

core-raid-never-posted = Ніводнага паведамлення

core-raid-only-message = Усяго { $count ->
    [one] { $count } паведамленне
    [few] { $count } паведамленні
    [many] { $count } паведамленняў
   *[other] { $count } паведамлення
}

core-raid-repeats-one-message = Паўтарае адно паведамленне

core-raid-long-standing-active-member = Даўні актыўны ўдзельнік

core-raid-varied-conversation-history = Разнастайная гісторыя размоў

core-community-svg-supported-community-icons = SVG не падтрымліваецца для значкоў і банераў супольнасцяў

core-community-relay-stopped-answering = Рэлей перастаў адказваць

core-community-still-connecting-wait-moment = { $network } яшчэ падключаецца. Пачакайце крыху і паўтарыце спробу.

core-community-none-community-relays-reachable = Праз { $network } не ўдаецца звязацца ні з адным рэлеем гэтай супольнасці.

core-community-no-relay-accepted-event = Ніводны рэлей не прыняў падзею

core-community-no-relay-accepted-the-event-within = Ніводны рэлей не прыняў падзею за { $seconds } с

core-community-only-community-staff-hold = Ключ запісу гэтай супольнасці ёсць толькі ў яе каманды. Папрасіце адміністратара прызначыць вас яшчэ раз

core-community-already-invite-link-labeled = У вас ужо ёсць спасылка-запрашэнне з назвай «{ $label }». Выберыце іншую назву.

core-community-needs-permission = { $action }: патрэбны дазвол «{ $permission }»

core-community-category-needs-name = Дайце катэгорыі назву

core-community-holds-most-categories = Катэгорый у супольнасці можа быць не больш за { $max }

core-community-no-room-another-category = Для яшчэ адной катэгорыі няма месца

core-community-no-room-between-those = Паміж гэтымі катэгорыямі няма месца

core-community-no-room-between-those-channels = Паміж гэтымі каналамі няма месца

core-community-category-sets-own-permissions = Гэта катэгорыя мае ўласныя дазволы для роляў, таму для канала ў ёй патрэбны дазвол «Кіраваць ролямі» адносна гэтых роляў

core-community-duplicate-private-channel-read = Нельга дубляваць прыватны канал, які вы не можаце чытаць

core-community-channel-permissions-set-above = Дазволы гэтага канала зададзены вышэй за вашы ролі, таму дубляваць яго можа толькі нехта з вышэйшай роляй

core-community-channel-made-but-not = Канал створаны, але скапіявана ў яго не ўсё: { $error }

core-community-no-room-order-these = Не хапае месца, каб размясціць іх у такім парадку

core-community-making-channel-private-needs = Каб зрабіць канал прыватным, супольнасць павінна перайсці на новыя ролі

core-community-only-edit-private-channel = Змяняць можна толькі той прыватны канал, які вы можаце чытаць
core-community-turn-view-channel-back = Зноў уключыце «Праглядаць канал» для ўсіх, перш чым рабіць гэты канал публічным

core-community-channel-public-every-member = Канал публічны: яго і так чытаюць усе ўдзельнікі

core-community-channel-is-public-every-member-already = Канал публічны, яго і так чытаюць усе ўдзельнікі

core-community-not-authorized-manage-channel = У вас няма права кіраваць доступам да гэтага канала

core-community-channel-no-permission-less = У канала няма ролі, якая дае толькі доступ, без іншых дазволаў

core-community-channel-public-there-no = Канал публічны, таму забіраць доступ няма ў каго

core-community-owner-supreme-cannot-removed = Уладальнік вышэйшы за ўсіх, выдаліць яго нельга

core-community-channel-access-role-not = Роля доступу да гэтага канала яшчэ не загрузілася. Паўтарыце, калі рэлеі перададуць даныя кіравання

core-community-we-hold-no-key = На гэтай прыладзе няма ключа гэтага канала, таму абнавіць яго нельга

core-community-roster-read-whole-no = Не ўдалося цалкам прачытаць спіс удзельнікаў і роляў, таму ключы каналаў пакуль не абноўлены

core-community-the-roster-couldn-t-be-read = Не ўдалося цалкам прачытаць спіс удзельнікаў і роляў, таму ключы каналаў пакуль не абноўлены. Новая спроба будзе пры наступнай сінхранізацыі

core-community-too-many-invite-links = Занадта шмат спасылак-запрашэнняў для сінхранізацыі: спачатку адклічце частку або дачакайцеся, пакуль скончыцца іх тэрмін

core-community-private-channel-key-not = Ключ гэтага прыватнага канала яшчэ не атрыманы

core-community-copy-invite-list-read = Адну з копій вашага спіса запрашэнняў не ўдалося прачытаць, таму яна не перазапісана: { $error }

core-community-channel-pins-sealed-under = Замацаваныя паведамленні гэтага канала зашыфраваны ключом, якога ў вас няма. Калі замацаваць новае, яны знікнуць

core-community-channel-already-holds-pins = Замацаваных паведамленняў у гэтым канале ўжо { $max }, больш нельга. Спачатку адмацуйце адно
core-dm-already-holds-pins = Замацаваных паведамленняў у гэтым чаце ўжо { $max }, больш нельга. Спачатку адмацуйце адно.

core-community-message-not-found-device = Паведамлення няма ў гісторыі на гэтай прыладзе

core-community-message-wrap-no-longer = На рэлеях гэтай супольнасці больш няма арыгінала паведамлення

core-community-message-from-key-epoch = Паведамленне зашыфравана старым ключом, якога на гэтай прыладзе ўжо няма

core-community-message-seal-form-cannot = Паведамленне падпісана ў фармаце, які нельга замацаваць

core-community-message-proof-did-not = Не ўдалося пацвердзіць сапраўднасць гэтага паведамлення

core-community-message-from-root-epoch = Паведамленне зашыфравана старым асноўным ключом супольнасці, якога на гэтай прыладзе ўжо няма

core-community-no-invite-list-found = Не знойдзены спіс запрашэнняў, з якога можна нешта адклікаць

core-community-control-plane-read-whole = Не ўдалося цалкам прачытаць даныя кіравання супольнасцю

core-community-invite-expired = Тэрмін дзеяння гэтага запрашэння скончыўся

core-community-invite-link-been-revoked = Гэта спасылка-запрашэнне адклікана

core-community-invite-bundle-not-found = Даныя запрашэння не знойдзены на рэлеях

core-community-timed-out-here-until = У вас тут тайм-аўт да { $time }

core-community-not-authorized-kick-member = У вас няма права выгнаць гэтага ўдзельніка

core-community-only-time-out-members = Даваць тайм-аўт можна толькі ўдзельнікам, ніжэйшым за вас. Для гэтага патрэбны дазвол «Даваць тайм-аўт удзельнікам»

core-community-nickname-hold-line-breaks = У ніку не можа быць разрываў радка і службовых сімвалаў

core-community-nickname-most-characters = Сімвалаў у ніку можа быць не больш за { $max }

core-community-change-nickname-here = Тут вы не можаце змяніць свой нік

core-community-only-change-nicknames-members = Змяняць можна толькі нікі ўдзельнікаў, ніжэйшых за вас. Для гэтага патрэбны дазвол «Кіраваць нікамі»

core-community-do-not-outrank-member = Ваша роля не вышэйшая за ролю гэтага ўдзельніка

core-community-rescuing-stranded-members-requires = Каб вярнуць удзельнікаў, якія страцілі сувязь з супольнасцю, трэба мець права абнаўляць ключы: быць уладальнікам або мець дазвол «Баніць удзельнікаў»

core-community-rescue-requires-split-community = Вяртаць удзельнікаў можна толькі ў падзеленай супольнасці (няма ключа кіравання)

core-community-dissolved-accepts-no-new = Гэта супольнасць распушчана і больш не прымае дзеянняў мадэрацыі

core-community-hide-message-channel = У гэтым канале нельга схаваць такое паведамленне

core-community-hide-system-channel = У гэтым канале нельга хаваць сістэмныя паведамленні

core-community-only-owner-dissolve-community = Распусціць супольнасць можа толькі ўладальнік

core-community-been-dissolved-cannot-founded = Гэта супольнасць распушчана, стварыць яе нанава нельга

core-community-founding-requires-ban-permission = Каб стварыць супольнасць нанава, патрэбны дазвол «Баніць удзельнікаў» і роля, вышэйшая за ролі ўсіх, каго выдаляюць

core-community-control-plane-too-deep = Даных кіравання супольнасцю зараз занадта шмат, каб прачытаць іх цалкам. Стварэнне нанава спынена, каб нікога не згубіць.

core-community-do-member = Да гэтага ўдзельніка такое дзеянне прымяніць нельга

core-community-move-them-voice-channel = Перамясціце ўдзельніка ў галасавы канал

core-community-banned-from-community = Вы забанены ў гэтай супольнасці

core-community-fragment-would-not-open = Адзін з фрагментаў не адкрыўся, а ён можа быць самым новым, таму запіс спынены

core-community-no-relay-we-write = Ніводны рэлей для запісу не адказаў на запыт

core-community-hold-fragments-refusing-rewrite = Атрымана фрагментаў: { $count } з { $total }. Набор не прачытаны цалкам, таму ён не перазапісаны

core-community-tombstone-published-but-relays = Адзнака пра выдаленне апублікавана, але на рэлеях яе няма

core-community-admin-rights-synced-device = Вашы правы адміністратара яшчэ не сінхранізаваны на гэтай прыладзе. Адкрыйце супольнасць нанава і паўтарыце спробу

core-community-founded-mid-action-epoch = Падчас дзеяння супольнасць была створана нанава (эпоха { $old } -> { $new }). Паўтарыце спробу

core-community-hold-community-staff-write = У вас няма ключа запісу каманды гэтай супольнасці, таму вы пакуль не можаце прызначаць у каманду

core-community-held-staff-write-key = Захаваны ключ запісу каманды гэтай супольнасці пашкоджаны. Спачатку сінхранізуйце яго нанава

core-community-only-community-owner-grant = Выдаць @admin можа толькі ўладальнік супольнасці

core-community-only-community-owner-revoke = Забраць @admin можа толькі ўладальнік супольнасці

core-community-managing-roles-needs-manage = Каб кіраваць ролямі, патрэбны дазвол «Кіраваць ролямі»

core-community-role-current-state-could = Не ўдалося атрымаць бягучы стан гэтай ролі. Паўтарыце, калі рэлеі перададуць даныя кіравання

core-community-holds-most-roles = Роляў у супольнасці можа быць не больш за { $max }

core-community-there-no-room-beneath = Пад вашай роляй няма месца для новай. Спачатку змяніце парадак роляў

core-community-give-role-permissions-hold = Нельга даць ролі дазволы, якіх няма ў вас

core-community-only-edit-roles-beneath = Змяняць можна толькі ролі, ніжэйшыя за вашу

core-community-role-channel-changed-once = Канал ролі нельга змяніць пасля яе стварэння

core-community-move-permissions-hold = Нельга перамясціць «{ $role }»: у гэтай ролі ёсць дазволы, якіх няма ў вас

core-community-still-uses-legacy-roster = Гэта супольнасць яшчэ карыстаецца старой сістэмай роляў

core-community-roles-read-try-again = Не ўдалося прачытаць ролі супольнасці. Паўтарыце спробу

core-community-no-room-left-bottom = Унізе не засталося месца. Спачатку змяніце парадак роляў

core-community-only-move-roles-beneath = Перамяшчаць можна толькі ролі, ніжэйшыя за вашу, і толькі на месца, ніжэйшае за вашу

core-community-no-room-between-those-roles-move = Паміж гэтымі ролямі няма месца. Спачатку перамясціце суседнюю

core-community-moving-there-would-take = Калі перамясціць туды «{ $role }», яе страцяць удзельнікі, якім вы не можаце яе выдаць

core-community-only-delete-roles-beneath = Выдаляць можна толькі ролі, ніжэйшыя за вашу

core-community-give-everyone-permissions-hold = Нельга даць усім дазволы, якіх няма ў вас

core-community-only-channel-permissions-set = Для асобнага канала можна задаваць толькі дазволы канала

core-community-no-such-channel-category = Такога канала або катэгорыі няма

core-community-owner-holds-every-permission = Уладальнік усюды мае ўсе дазволы

core-community-only-set-permissions-hold = Задаваць можна толькі дазволы, якія ёсць у вас, і толькі для роляў і ўдзельнікаў, ніжэйшых за вас

core-community-syncing-swaps-permissions-set = Сінхранізацыя зменіць дазволы, якія вы не можаце задаваць. Папрасіце таго, хто можа

core-community-change-who-see-private = Вы не можаце змяніць, хто бачыць гэты прыватны канал: вы самі не маеце да яго доступу.

core-community-device-hold-channel-key = На гэтай прыладзе няма ключа таго канала

core-community-active-signer-account = Актыўны падпісант належыць іншаму ўліковаму запісу

core-community-roster-read-whole-no-key-delivered = Не ўдалося цалкам прачытаць спіс удзельнікаў і роляў. Ключы не перададзены

core-community-only-owner-moves-community = Перавесці супольнасць на новыя ролі можа толькі ўладальнік

core-community-already-uses-new-roles = Гэта супольнасць ужо карыстаецца новымі ролямі

core-community-moves-new-roles-most = Перайсці на новыя ролі можа супольнасць, у якой каналаў не больш за { $max }

core-community-too-many-roles-carry = Занадта шмат роляў для пераносу

core-community-the-control-plane-couldn-t-be = Не ўдалося цалкам прачытаць даныя кіравання. Нічога не зменена

core-community-member-holds-permissions-their = Гэты ўдзельнік мае дазволы, якіх няма ў вас, таму захаваць яго рашэнні не атрымаецца. Папрасіце таго, хто іх мае

core-community-member-decided-more-than = Рашэнняў гэтага ўдзельніка больш, чым змяшчае адзін запіс. Нічога не зменена

core-community-member-earlier-record-being = Рэлеі не аддаюць ранейшы запіс гэтага ўдзельніка. Нічога не зменена, паўтарыце крыху пазней

core-community-only-owner-sets-owner = Ролі ўладальніка задае толькі сам уладальнік

core-community-owner-holds-roles-only = Уладальнік можа мець ролі толькі ў новай сістэме роляў

core-community-only-change-roles-members = Змяняць можна толькі ролі ўдзельнікаў, ніжэйшых за вас

core-community-grant-beneath-own-role = Нельга выдаць «{ $role }»: гэта роля не ніжэйшая за вашу

core-community-remove-beneath-own-role = Нельга забраць «{ $role }»: гэта роля не ніжэйшая за вашу

core-community-member-holds-most-roles = Роляў у аднаго ўдзельніка можа быць не больш за { $max }

core-community-give-opens-access-someone = Вы не можаце выдаць: { $what }. Гэта адкрывае каналы, да якіх у вас няма доступу ({ $channels }). Папрасіце таго, у каго доступ ёсць, або спачатку атрымайце яго.

core-community-member-current-grant-could = Не ўдалося атрымаць бягучыя ролі гэтага ўдзельніка. Паўтарыце, калі рэлеі перададуць даныя кіравання

core-community-editing-banlist-needs-ban = Каб змяняць спіс забаненых, патрэбны дазвол «Баніць удзельнікаў»

core-community-you-do-not-outrank-a-member = Сярод тых, каго закранае гэты бан, ёсць удзельнік, не ніжэйшы за вас

core-community-private-channel-details-sealed = Звесткі пра гэты прыватны канал зашыфраваны ключом, якога няма на гэтай прыладзе

core-community-history-read-full-try = Не ўдалося цалкам прачытаць гісторыю гэтай супольнасці. Паўтарыце праз хвіліну

core-move-relay-address = { $address } — гэта не адрас рэлея

core-move-community-needs-least-one = Супольнасці патрэбны хаця б адзін рэлей

core-move-community-lists-most-relays = Рэлеяў у спісе супольнасці можа быць не больш за { $max }

core-move-answer = { $relay } не адказаў

core-move-account-changed-during-move = Падчас пераносу змяніўся ўліковы запіс

core-move-accept-which-concord-community = { $relay } не прымае тое, што патрэбна супольнасці Concord ({ $what }), таму нічога не зменена. Адказ рэлея: { $error }

core-move-rate-limiting-check-relay = Рэлей абмяжоўваў запыты падчас праверкі. Калі пад нагрузкай ён губляе тое, што прыняў, паведамленні супольнасці будуць знікаць у ажыўлены час.

core-move-said-saved-test-but = { $relay } паведаміў, што захаваў пробны запіс ({ $what }), але не аддае яго назад, таму нічога не зменена.{ $load }

core-move-only-reached-over-device = { $relay } даступны толькі праз { $kind }, а гэта прылада зараз не выкарыстоўвае { $kind }, таму праверыць рэлей не ўдалося і нічога не зменена.

core-move-checking = Праверка: { $relay }

core-move-checking-relays = Праверка { $count ->
    [one] { $count } рэлея
    [few] { $count } рэлеяў
    [many] { $count } рэлеяў
   *[other] { $count } рэлея
}

core-move-copying-message-history-far = Капіраванне гісторыі паведамленняў (ужо { $count })

core-move-refused-some-message-history = { $relay } не прыняў частку гісторыі паведамленняў ({ $error })

core-move-catching-up-anything-posted = Капіраванне таго, што з’явілася за гэты час

core-move-channel-histories-read-whole = Не ўдалося цалкам прачытаць гісторыю { $count ->
    [one] { $count } канала
    [few] { $count } каналаў
    [many] { $count } каналаў
   *[other] { $count } канала
} са старых рэлеяў, таму на новых можа не быць часткі старых паведамленняў

core-move-reading-community-from-relays = Чытанне супольнасці з яе рэлеяў

core-move-none-relays-could-read = Не ўдалося прачытаць ніводны з яе рэлеяў

core-move-read-end = Не ўдалося дачытаць { $relay } да канца

core-move-read-whole = Не ўдалося прачытаць цалкам

core-move-community-rules-read-full = Не ўдалося цалкам прачытаць правілы гэтай супольнасці ({ $error }), таму нічога не зменена.

core-move-parts-community-history-read = Не ўдалося цалкам прачытаць са старых рэлеяў { $count ->
    [one] { $count } частку
    [few] { $count } часткі
    [many] { $count } частак
   *[other] { $count } часткі
} гісторыі супольнасці

core-move-copying-community-structure = Капіраванне структуры супольнасці

core-move-accept-all-community-events = { $relay } прыняў не ўсе падзеі супольнасці, таму нічога не зменена. Адказ рэлея: { $error }

core-move-confirming-holds = Праверка, ці ўсё захавана на { $relay }

core-move-accepted-community-events-but = { $relay } прыняў падзеі супольнасці, але аддае назад не ўсе, таму нічога не зменена.

core-move-announcing-move = Паведамленне ўдзельнікам пра перанос

core-move-community-no-longer-held = Гэтай супольнасці ў вас больш няма

core-move-community-relays-changed-while = Падчас пераносу змяніліся рэлеі супольнасці, таму аб’ява не адпраўлена. Паўтарыце спробу

core-move-none-current-relays-took = Ніводны з цяперашніх рэлеяў не прыняў аб’яву. Удзельнікі не даведаліся б пра перанос, таму нічога не зменена ({ $error })

core-move-take-announcement = { $relay } не прыняў аб’яву ({ $error })

core-move-updating-community-list = Абнаўленне вашага спіса супольнасцяў

core-channel-join-calls-channel = Вы не можаце далучацца да званкоў у гэтым канале

core-channel-only-channel-writers-post = Пісаць тут могуць толькі тыя, каму гэта дазволена ў канале

core-crypto-account-changed-before-write = Уліковы запіс змяніўся перад гэтым запісам, і яго ключ ужо не разблакіраваны

core-crypto-decryption-failed-wrong-key = Не ўдалося расшыфраваць (няправільны ключ або пашкоджаныя даныя)

core-crypto-account-key-derivation-from = Ключ гэтага ўліковага запісу створаны ў навейшай версіі Vector. Абнавіце праграму, каб разблакіраваць яго

core-crypto-account-key-derivation-record = Даныя для стварэння ключа гэтага ўліковага запісу пашкоджаны

core-crypto-account-encryption-changed-while = Падчас разблакіроўкі змянілася шыфраванне ўліковага запісу. Увядзіце PIN-код яшчэ раз

core-crypto-incorrect-password = Няправільны пароль

core-crypto-encryption-failed = Не ўдалося зашыфраваць: { $error }

core-crypto-file-too-large-encrypt = Файл завялікі, каб зашыфраваць яго адным укладаннем (больш за 64 ГіБ)

core-crypto-refusing-download-name-outside = Спампоўванне адхілена: імя файла вядзе за межы папкі спампоўвання

core-crypto-file-changed-while-being = Падчас адпраўкі файл змяніўся. Далучыце яго яшчэ раз, каб адправіць.

core-delete-account-changed-before-deletion = Уліковы запіс змяніўся, перш чым выдаленне было падпісана

core-emoji-pack-not-found-any = Набор не знойдзены на рэлеях

core-emoji-equip-most-packs-remove = Набораў можа быць не больш за { $max }. Прыбярыце адзін, каб дадаць іншы.

core-emoji-pack-hold-most-emojis = Эмодзі ў наборы можа быць не больш за { $max }.

core-emoji-cannot-delete-pack-own = Нельга выдаліць чужы набор

core-emoji-account-swapped-during-reorder = Падчас змены парадку змяніўся ўліковы запіс, дзеянне спынена

core-send-too-large-send-once = Занадта вялікае паведамленне: пасля шыфравання { $size }, а рэлеі прымаюць не больш за 64 КБ

core-send-read-file = Не ўдалося прачытаць файл: { $error }

core-send-upload-failed = Не ўдалося запампаваць:

core-send-upload-failed-error = Не ўдалося запампаваць: { $error }

core-send-no-relay-accepted-message = Ніводны рэлей не прыняў паведамленне.

core-send-failed-send-dm-after = Не ўдалося адправіць асабістае паведамленне, спроб: { $max } (ніводны рэлей яго не прыняў)

core-send-invalid-npub = Няправільны npub: { $error }

core-i2p-service-port-i2p-sam = Служба на порце { $port } — гэта не мост I2P SAM.

core-i2p-sam-port = SAM { $version } на порце { $port }

core-i2p-not-answering = Не адказвае

core-i2p-building = Пабудова тунэляў… { $seconds } с

core-i2p-off-i2p-only = Выключана (Толькі I2P)

core-i2p-no-outproxy-answering = Ніводны выхадны проксі не адказвае

core-i2p-through = Праз { $name }

core-i2p-not-used-yet = Яшчэ не выкарыстоўвалася

core-i2p-reach-i2p-router-127 = Не ўдаецца звязацца з вашым маршрутызатарам I2P на 127.0.0.1:{ $port }.

core-i2p-router-open-session = Ваш маршрутызатар не змог адкрыць сеанс: { $error }

core-i2p-lost-i2p-session-reconnecting = Сеанс I2P страчаны. Злучэнне аднаўляецца.

core-i2p-refused-port = Адмова на порце { $port } ({ $code })

core-i2p-busy = Заняты ({ $code })

core-i2p-router-closed-session = Маршрутызатар закрыў сеанс

core-i2p-router-closed-connection = Маршрутызатар закрыў злучэнне

core-i2p-no-router-answered-port = На порце { $port } ніводны маршрутызатар не адказаў

core-i2p-found-router-sam = Маршрутызатар знойдзены. SAM { $version }.

core-i2p-no-router-answered-on-this-port = На гэтым порце ніводны маршрутызатар не адказаў.

core-i2p-port-sam-bridge = На гэтым порце не мост SAM.

core-i2p-router-asks-sam-username = Ваш маршрутызатар патрабуе імя карыстальніка і пароль SAM.

core-i2p-router-turned-down-sam = Ваш маршрутызатар не прыняў імя карыстальніка або пароль SAM.

core-i2p-router-sam-too-old = Версія SAM у вашым маршрутызатары занадта старая. Для Vector патрэбна 3.2 або навейшая.

core-i2p-router-speaks-sam-vector = Версія SAM у вашым маршрутызатары — { $version }. Для Vector патрэбна 3.2 або навейшая.

core-i2p-looking = Пошук…

core-i2p-tunnels = Тунэлі

core-i2p-ready = Гатова

core-i2p-waiting = Чаканне…

core-image-svg-images-supported-use = Выявы SVG не падтрымліваюцца. Выкарыстайце PNG, JPEG, GIF або WebP

core-image-not-image-vector-read = Vector не можа прачытаць гэта як выяву (патрэбны PNG, JPEG, GIF або WebP)

core-image-read-strip-metadata = Не ўдалося прачытаць файл { $format }, каб выдаліць з яго метаданыя

core-image-x-too-many-pixels = Памер выявы { $width }×{ $height }: занадта шмат пікселяў, каб перакадзіраваць

core-image-brought-under-kb = Не ўдаецца сціснуць гэту выяву да { $size } КБ

core-image-gif-declares-x-canvas = Памер палатна гэтага GIF — { $width }×{ $height }, а дазволена не больш за 4096×4096

core-inbox-i2p-only-their-inbox = Уключаны рэжым «Толькі I2P», таму рэлеі, на якія атрымальнік прымае паведамленні, адключаны.

core-inbox-their-inbox-relays-only = Рэлеі, на якія атрымальнік прымае паведамленні, даступныя толькі праз { $network }.

core-inbox-none-their-inbox-relays = У гэтай сетцы няма доступу да рэлеяў, на якія атрымальнік прымае паведамленні.

core-inbox-i2p-only-vector-find = Уключаны рэжым «Толькі I2P», таму Vector не можа знайсці рэлеі, на якія атрымальнік прымае паведамленні.

core-inbox-vector-find-their-inbox = Vector не можа знайсці ў гэтай сетцы рэлеі, на якія атрымальнік прымае паведамленні.

core-app-dms-no-per-message = У асабістых чатах нельга задаць тэрмін дзеяння асобнаму паведамленню

core-app-only-own-author-withdraw = Прыбраць рэакцыю можа толькі той, хто яе паставіў

core-app-empty-image-file = Файл выявы пусты

core-app-no-blossom-servers-configured = Не наладжаны ніводны сервер Blossom

core-app-not-vector-invite-link = Гэта не спасылка-запрашэнне Vector

core-app-community-been-dissolved-invite = Гэта супольнасць распушчана, запрашэнне выдалена

core-app-npub-hex-pubkey = { $bot } — гэта не npub і не адкрыты ключ у фармаце hex

core-app-empty-file = Файл пусты

core-app-community-been-dissolved = Гэта супольнасць распушчана

core-app-reacted-message-not-found = Паведамленне, да якога адносіцца рэакцыя, не знойдзена

core-app-message-not-found-already = Паведамленне не знойдзена (магчыма, ужо выдалена)

core-app-no-such-channel-community = У гэтай супольнасці няма такога канала

core-app-private-channel-no-key = У гэтага прыватнага канала яшчэ няма ключа (чакаецца новы)

core-app-moderation-tools-require-concord = Інструменты мадэрацыі даступныя толькі ў супольнасцях Concord v2

core-app-policies-require-concord-v2 = Правілы даступныя толькі ў супольнасцях Concord v2

core-app-policy-exceeds-maximum-document = Правіла перавышае дапушчальны памер дакумента

core-app-none-relays-answered = Ніводны з вашых рэлеяў не адказаў

core-app-founding-requires-concord-v2 = Стварыць нанава можна толькі супольнасць Concord v2

core-app-kicking-requires-concord-v2 = Выганяць удзельнікаў можна толькі ў супольнасцях Concord v2

core-app-pins-only-available-concord = Замацоўваць паведамленні можна толькі ў супольнасцях Concord v2

core-app-message-not-pinned = Гэта паведамленне не замацавана

core-app-pin-carries-no-attachment = У гэтым замацаваным паведамленні няма ўкладання

core-app-roles-need-concord-v2 = Ролі даступныя толькі ў супольнасцях Concord v2

core-app-new-roles-channel-access = З новымі ролямі доступ да канала задаецца ў самім канале

core-app-needs-concord-v2-community = Для гэтага патрэбна супольнасць Concord v2

core-app-rescuing-requires-concord-v2 = Вяртаць удзельнікаў можна толькі ў супольнасцях Concord v2

core-app-community-image-url-refused = URL выявы супольнасці адхілены: { $error }

core-app-community-image-too-large = Выява супольнасці занадта вялікая

core-app-community-image-failed-integrity = Выява супольнасці не прайшла праверку цэласнасці

core-app-relay-address = { $relay } — гэта не адрас рэлея

core-app-voice-relay-https-address = { $relay }: адрас галасавога рэлея павінен пачынацца з https://

core-app-most-voice-relays = Галасавых рэлеяў можа быць не больш за { $max }

core-app-join-leave-messages-go = Паведамленні пра далучэнне і выхад можна адпраўляць толькі ў канал чата

core-app-new-members-start-public = Першым каналам для новых удзельнікаў можа быць толькі публічны тэкставы канал або форум

core-app-send-uncompressed-share = { $error }. Адпраўце без сціскання, каб падзяліцца арыгіналам

core-app-invalid-nsec = Няправільны nsec: { $error }

core-media-file-changed-while-being = Файл змяніўся падчас перамяшчэння

core-media-keep-file = Не ўдалося захаваць файл: { $error }

core-net-only-http-urls-allowed = Дазволены толькі адрасы HTTP(S)

core-net-private-internal-ip-addresses = Прыватныя і ўнутраныя IP-адрасы не дазволены

core-net-local-hostnames-not-allowed = Лакальныя імёны хостаў не дазволены

core-net-vector-open-local-proxy = Vector не ўдалося адкрыць свой лакальны проксі.

core-net-network-changed = Сетка змянілася.

core-embed-not-post-article-video = Гэта не спасылка на допіс, артыкул або відэа

core-embed-not-found-any-relay = Не знойдзена ні на адным рэлеі

core-embed-repost-say-what-reposted = У гэтым рэпосце не ўказаны арыгінал

core-embed-reposted-post-wasn-found = Арыгінал гэтага рэпоста не знойдзены

core-embed-unsupported-nostr-event-kind = Падзея Nostr не падтрымліваецца (тып { $kind })

core-notify-sent-message = Новае паведамленне ў чаце

core-notify-sent-you-a-message = Новае паведамленне для вас

core-notify-new-message = Новае паведамленне

core-notify-received-message = Вы атрымалі паведамленне

core-pins-pin-up-chats-unpin = Замацаваных чатаў можа быць не больш за { $max }. Спачатку адмацуйце адзін

core-pins-chat-not-pinned = Гэты чат не замацаваны

core-profile-relays-one-vector-read = Vector не можа прачытаць ваш профіль на рэлеях, таму ён пакінуты без змен

core-profile-find-profile-relays = Не ўдалося знайсці ваш профіль на вашых рэлеях

core-profile-read-profile-from-relays = Не ўдалося прачытаць ваш профіль з вашых рэлеяў

core-rail-arranged-newer-version-vector = Гэту панэль упарадкавала навейшая версія Vector

core-rail-holds-most-folders = Папак на панэлі можа быць не больш за { $max }

core-rail-no-such-folder = Такой папкі няма

core-rail-no-such-row = Такога радка няма

core-rail-no-such-community = Такой супольнасці няма

core-download-file-exceeds-maximum-download = Файл перавышае дапушчальны памер спампоўвання

core-download-cancelled = Спампоўванне скасавана

core-download-failed-prepare-download = Не ўдалося падрыхтаваць спампоўванне

core-download-failed-save-download = Не ўдалося захаваць спампаваны файл

core-expiry-message-already-expired = Тэрмін дзеяння гэтага паведамлення ўжо скончыўся

core-signer-network-changed-try-again = Сетка змянілася. Паўтарыце спробу.

core-signer-connected-yet = Ваш падпісант яшчэ не падключаны.

core-signer-invalid-bunker-url = Няправільны bunker URL: { $error }

core-start-pinned = Гэта нельга замацаваць

core-start-pins-were-arranged-newer = Замацаваныя элементы ўпарадкавала навейшая версія Vector. Абнавіце праграму, каб іх змяняць

core-start-holds-up-pins = Замацаваных элементаў можа быць не больш за { $max }

core-sync-archive-full-chats = Архіў запоўнены (чатаў: { $max })

core-sync-still-syncing-settings-try = Налады яшчэ сінхранізуюцца. Паўтарыце праз хвіліну

core-sync-list-full-would-no = Спіс запоўнены: больш у адну падзею не змесціцца

core-tor-exit-timed-out-reaching = Выхадны вузел Tor не дачакаўся адказу гэтага сервера.

core-tor-timed-out-building-path = Tor не паспеў пабудаваць ланцуг. Паўтарыце спробу.

core-tor-server-refused-connection-from = Гэты сервер адхіліў злучэнне праз Tor.

core-tor-no-tor-exit-allows = Ніводны выхадны вузел Tor не дазваляе гэты порт.

core-tor-exit-find-server = Выхадны вузел Tor не змог знайсці гэты сервер.

core-tor-exit-reach-server = Выхадны вузел Tor не змог звязацца з гэтым серверам.

core-tor-server-closed-connection = Гэты сервер закрыў злучэнне.

core-tor-relays-busy-try-again = Вузлы Tor перагружаны. Паўтарыце спробу.

core-tor-onion-service-found = Не ўдаецца знайсці гэты onion-сэрвіс.

core-tor-onion-service-online-right = Гэты onion-сэрвіс зараз не ў сетцы.

core-tor-reach-onion-service = Не ўдалося звязацца з гэтым onion-сэрвісам.

core-tor-onion-service-answered-incorrectly = Гэты onion-сэрвіс адказаў няправільна.

core-tor-onion-service-needs-key = Гэтаму onion-сэрвісу патрэбны ключ, якога ў Vector няма.

core-tor-onion-address-valid = Гэты onion-адрас няправільны.

core-tor-reach-server = Tor не змог звязацца з гэтым серверам.

core-tor-needs-data-directories = Для Tor патрэбны яго папкі з данымі.

core-tor-timed-out-after = Tor не адказаў за { $seconds } с.

core-tor-closed-connection = Tor закрыў злучэнне.

core-tor-program-port-tor = Праграма на гэтым порце — не Tor.

core-tor-refused-vector-connection = Tor адхіліў злучэнне Vector.

core-tor-answered-incorrectly = Tor адказаў няправільна.

core-tor-exit-policy-refused-connection = Гэта злучэнне забаронена палітыкай выхадных вузлоў Tor.

core-tor-exit-reach-server-network = Выхадны вузел Tor не змог звязацца з сеткай гэтага сервера.

core-tor-onion-service-descriptor-invalid = Дэскрыптар гэтага onion-сэрвіса няправільны.

core-tor-waiting-tor-port-open = Чаканне Tor на порце { $port }. Адкрыйце Tor Browser або запусціце tor.

core-tor-waiting-tor-open-tor = Чаканне Tor. Адкрыйце Tor Browser або запусціце tor.

core-tor-vector-built-without-tor = У гэтай зборцы Vector няма функцыі `tor`.

core-tor-install-via-brew-install = Усталюйце камандай `brew install obfs4proxy`.

core-tor-install-via-apt-install = Усталюйце камандай `apt install obfs4proxy` (або праз менеджар пакетаў вашага дыстрыбутыва).

core-tor-download-obfs4proxy-exe-from = Спампуйце `obfs4proxy.exe` з torproject.org і дадайце яго ў PATH.

core-tor-obfs4-supported-android-yet = Obfs4 пакуль не падтрымліваецца на Android.

core-tor-install-obfs4proxy-platform-add = Усталюйце `obfs4proxy` для сваёй платформы і дадайце яго ў PATH.

core-tor-obfs4-bridges-configured-but = Масты obfs4 наладжаны, але `obfs4proxy` (або `lyrebird`) не знойдзены. { $hint }

core-tor-not-running = Tor не запушчаны

core-transfer-code-look-right-number = Код не падобны на правільны. Гэта лік і тры словы, напрыклад 7-orbit-lemon-stage.

core-transfer-one-code-words-check = У кодах няма слова «{ $word }». Праверце, ці правільна яно напісана.

core-transfer-account-no-key-device = На гэтай прыладзе няма ключа гэтага ўліковага запісу, таму пераносіць няма чаго

core-transfer-newer-transfer-replaced-one = Гэту перадачу замяніла навейшая

core-transfer-no-transfer-running = Перадача не ідзе

core-transfer-codes-match-check-code = Коды не супалі. Праверце код і паўтарыце спробу.

core-transfer-another-device-tried-use = Гэты код паспрабавала выкарыстаць яшчэ адна прылада, таму перадача спынена. Пачніце нанава з новым кодам.

core-transfer-both-devices-signed-new = На абедзвюх прыладах ужо выкананы ўваход. На новай прыладзе выберыце «Увайсці праз іншую прыладу» на экране ўваходу.

core-transfer-neither-device-signed-signed = Ні на адной з прылад не выкананы ўваход. На прыладзе, дзе вы ўжо ўвайшлі, адкрыйце налады і выберыце «Увайсці на іншай прыладзе».

core-transfer-other-device-running-different = На другой прыладзе іншая версія Vector. Абнавіце абедзве і паўтарыце спробу.

core-transfer-declined-other-device = Перадача адхілена на другой прыладзе.

core-transfer-account-arrive-intact-nothing = Уліковы запіс перадаўся з памылкамі, таму нічога не захавана. Паўтарыце спробу.

core-transfer-number-entered-wrong-too = Лік занадта шмат разоў уведзены няправільна. Пачніце нанава.

core-transfer-something-went-wrong-between = Адбыўся збой сувязі паміж прыладамі. Паўтарыце спробу.

core-transfer-both-devices-same-side = Абедзве прылады выконваюць адну і тую ж ролю ў перадачы. На адной павінен быць выкананы ўваход, а другая павінна быць новай.

core-transfer-the-number-was-entered-wrong-too = На другой прыладзе лік занадта шмат разоў уведзены няправільна. Пачніце нанава.

core-transfer-other-device-stopped-waiting = Другая прылада перастала чакаць. Пачніце нанава.

core-transfer-cancelled-other-device = Перадача скасавана на другой прыладзе.

core-transfer-lost-connection-relays-check = Злучэнне з рэлеямі страчана. Праверце падключэнне да інтэрнэту і час на прыладзе.

core-transfer-nothing-happened-while-transfer = Доўга нічога не адбывалася, таму перадача спынілася. Пачніце нанава, калі будзеце гатовыя.

core-transfer-code-expired-start-again = Тэрмін дзеяння кода скончыўся. Пачніце нанава, каб атрымаць новы.

core-transfer-reach-relays-check-connection = Не ўдалося звязацца з рэлеямі. Праверце падключэнне і паўтарыце спробу.

core-network-valid-server-address = Гэта няправільны адрас сервера.

core-network-enter-b32-i2p-address = Увядзіце адрас .b32.i2p.

core-network-enter-onion-address = Увядзіце адрас .onion.

core-network-addresses-supported-yet = Адрасы { $kind } пакуль не падтрымліваюцца.

core-network-already-running = Сетка ўжо працуе.

core-network-add-up-8-outproxies = Выхадных проксі можа быць не больш за 8.

core-network-enter-name-up-32 = Увядзіце назву даўжынёй да 32 сімвалаў.

core-network-enter-b32-i2p-i2p = Увядзіце адрас .b32.i2p або .i2p.

core-network-outproxy-already-list = Гэты выхадны проксі ўжо ёсць у спісе.

core-network-keep-one-outproxy-turn = Пакіньце ўключаным хаця б адзін выхадны проксі або ўключыце рэжым «Толькі I2P».

core-network-save-applies-until-vector = Не ўдалося захаваць. Змена будзе дзейнічаць да перазапуску Vector.


core-network-vector-still-connecting = Vector яшчэ падключаецца.

core-network-still-connecting = { $network } яшчэ падключаецца.

core-network-cant-reach-tor = Не ўдаецца звязацца з Tor на 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Гэтага імя I2P няма ў адраснай кнізе вашага маршрутызатара. Выкарыстайце адрас .b32.i2p.

core-network-i2p-address-online-right = Гэты адрас I2P зараз не ў сетцы.

core-network-outproxy-reach-server = Выхадны проксі { $name } не змог звязацца з гэтым серверам.

core-network-no-outproxy-here-allows = Ніводны выхадны проксі тут не дазваляе порт { $port }.

core-network-timed-out = Час чакання скончыўся.

core-network-use-wss-ws-i2p = Выкарыстоўвайце wss://, а для адрасоў .i2p і .onion — ws://.

core-network-relay-url-must-include = У URL рэлея павінен быць указаны хост

core-network-server-only-reachable-over = Гэты сервер даступны толькі праз { $network }.

core-network-vector-reach-addresses-yet = Vector пакуль не можа адкрываць адрасы { $network }.

core-network-i2p-only-server-off = Уключаны рэжым «Толькі I2P», таму гэты сервер адключаны.

core-network-i2p-reach-bare-ip = Праз I2P нельга звязацца з простым IP-адрасам.

core-network-local-addresses-reachable-over = Лакальныя адрасы недаступныя праз I2P.

core-network-blocked = Заблакіравана: { $detail }

core-network-inside = Унутры { $network }

core-network-through-onion-address = Праз яго onion-адрас
core-network-through-i2p-address = Праз яго адрас I2P

core-network-through-tor = Праз Tor

core-network-through-outproxy = Праз выхадны проксі { $name }

core-network-through-an-outproxy = Праз выхадны проксі

core-network-build-include = У гэтай зборцы няма { $network }.

core-network-look-up-i2p-only = У рэжыме «Толькі I2P» гэта праверыць нельга.

core-network-relay-no-onion-address = Гэты рэлей не паведамляе пра onion-адрас.
core-network-relay-no-i2p-address = Гэты рэлей не паведамляе пра адрас I2P.

core-network-relay-onion-address = Гэты рэлей паведамляе, што мае onion-адрас.
core-network-relay-i2p-address = Гэты рэлей паведамляе, што мае адрас I2P.

core-network-checked-serves = Праверана. Гэта адрас { $host }.

core-network-address-serve-vector-use = Гэты адрас не вядзе на { $host }. Vector не будзе яго выкарыстоўваць.

core-network-connect-check-address = Падключыцеся да { $network }, каб праверыць гэты адрас.

core-network-server-no-onion-address = У гэтага сервера яшчэ няма onion-адраса.
core-network-server-no-i2p-address = У гэтага сервера яшчэ няма адраса I2P.

core-network-cancelled = Скасавана.

core-wallpaper-image-too-large-mb = Выява занадта вялікая ({ $size } МБ). Для шпалер дапускаецца не больш за { $max } МБ.

core-wallpaper-wallpapers-must-image-files = Для шпалер падыходзяць толькі файлы выяў.

core-wallpaper-svg-too-complex-use = Гэты SVG занадта складаны для шпалер.

core-wallpaper-no-wallpaper-preview-publish = Няма шпалер для публікацыі. Спачатку выберыце выяву.

core-wallpaper-upload-failed = Не ўдалося запампаваць шпалеры: { $error }

core-wallpaper-send-wallpaper-check-relays = Не ўдалося адправіць шпалеры. Праверце, ці даступныя рэлеі, агульныя для вас і кантакта, і паўтарыце спробу. ({ $error })

core-wallpaper-download-failed = Не ўдалося спампаваць шпалеры: { $error }

core-wallpaper-remove-wallpaper-check-relays = Не ўдалося прыбраць шпалеры. Праверце, ці даступныя рэлеі, агульныя для вас і кантакта, і паўтарыце спробу. ({ $error })

core-permission-read-clipboard = Чытанне буфера абмену

core-permission-write-clipboard = Запіс у буфер абмену

core-permission-autoplay-media = Аўтапрайграванне медыя

core-permission-screen-capture = Захоп экрана

core-permission-midi-devices = MIDI-прылады

core-permission-keep-screen = Не выключаць экран

core-permission-speaker-selection = Выбар дынаміка

core-permission-light-sensor = Датчык асвятлення

core-permission-access-microphone-voice-chat = Доступ да мікрафона для галасавой сувязі або запісу

core-permission-access-camera-video-calls = Доступ да камеры для відэазванкоў або фота

core-permission-access-device-location = Доступ да месцазнаходжання прылады

core-permission-read-text-from-clipboard = Чытанне тэксту з буфера абмену

core-permission-copy-text-clipboard = Капіраванне тэксту ў буфер абмену

core-permission-enter-fullscreen-mode = Пераход у поўнаэкранны рэжым

core-permission-automatically-play-audio-video = Аўтаматычнае прайграванне аўдыя і відэа

core-permission-capture-screen-window = Захоп экрана або акна

core-permission-connect-midi-instruments-controllers = Падключэнне да MIDI-інструментаў і кантролераў

core-permission-play-video-floating-window = Прайграванне відэа ў асобным акне паверх іншых

core-permission-prevent-screen-from-sleeping = Экран не гасне, пакуль праграма працуе

core-permission-choose-which-speaker-use = Выбар дынаміка для прайгравання гуку

core-permission-detect-device-acceleration-movement = Вызначэнне паскарэння і руху прылады

core-permission-detect-device-rotation-orientation = Вызначэнне павароту і арыентацыі прылады

core-permission-access-compass-magnetic-field = Доступ да компаса і даных магнітнага поля

core-permission-detect-ambient-light-levels = Вызначэнне ўзроўню асвятлення

core-permission-connect-bluetooth-devices = Падключэнне да прылад Bluetooth

core-permission-camera = Камера

core-permission-location = Месцазнаходжанне

core-permission-fullscreen = Поўнаэкранны рэжым

core-permission-accelerometer = Акселерометр

core-permission-gyroscope = Гіраскоп

core-permission-magnetometer = Магнітометр

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = App ID апублікаванай праграмы змяніць нельга

core-miniapp-only-publisher-edit-listing = Змяняць гэту публікацыю можа толькі яе аўтар

core-miniapp-realtime-unavailable = Абмен данымі ў рэальным часе недаступны: { $error }

core-miniapp-not-community-channel = Гэта не канал супольнасці

core-miniapp-invalid-mini-app = Няправільная міні-праграма: { $error }

core-miniapp-invalid-manifest-too-large = Няправільны маніфест: занадта вялікі

core-miniapp-invalid-manifest = Няправільны маніфест: { $error }

core-search-prepare-failed = Не ўдалося падрыхтаваць пошукавы запыт: { $error }

core-search-query-failed = Не ўдалося выканаць пошукавы запыт: { $error }
core-signer-not-answering = Падпісант не адказвае. Праверце, ці ён адкрыты і падключаны да сеткі.
core-signer-undecided = Падпісант не дачакаўся адказу. Ухваліце запыт у ім і паспрабуйце зноў.
core-signer-relays-unreachable = Не ўдалося звязацца ні з адным рэлеем падпісанта. Праверце злучэнне.
core-signer-declined = Падпісант адхіліў запыт.
core-signer-dismissed = Падпісанта закрылі раней, чым ён адказаў.
core-signer-needs-foreground = Падпісанту патрэбна ваша ўхваленне. Адкрыйце Vector і паспрабуйце зноў.
core-signer-missing = Праграма-падпісант больш не ўсталяваная. Усталюйце яе зноў і паспрабуйце яшчэ раз.
