### sr: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Отпремање је запело: { $server } већ { $seconds } сек не прима ништа (послато { $sent } од { $total } бајтова)

core-upload-stalled-received-all-bytes = Отпремање је запело: на { $server } је стигао цео фајл (бајтова: { $total }), али одговора нема већ { $seconds } сек

core-upload-request-failed = Захтев за отпремање није успео: { $error }

core-upload-no-upload-attempts-were = Није било ниједног покушаја отпремања

core-upload-accepted-upload-but-blob = Сервер { $server } је прихватио фајл, али не може да се преузме са њега

core-upload-no-media-server-configured = Није подешен ниједан медијски сервер.

core-upload-accept-files = Сервер { $host } не прима фајлове типа { $kind }.

core-upload-refused-files-before = Сервер { $host } је већ одбијао фајлове од { $size }.

core-upload-today-upload-allowance-used = Данашњи лимит за отпремање на { $host } је потрошен ({ $used } од { $limit }). Обнавља се у поноћ по UTC времену.

core-upload-today-s-upload-allowance-on-is = Данашњи лимит за отпремање на { $host } је потрошен. Обнавља се у поноћ по UTC времену.

core-upload-storage-full-delete-some = Твој простор на { $host } је пун ({ $used } од { $limit }). Обриши неке фајлове тамо или користи други сервер.

core-upload-storage-full = Твој простор на { $host } је пун.

core-upload-allows-files-up-account = Сервер { $host } за твој налог прима фајлове до { $limit }.

core-upload-accept-file-large = Сервер { $host } не прима овако велике фајлове.

core-upload-accept-kind-file = Сервер { $host } не прима ову врсту фајла.

core-upload-only-takes-uploads-from = Сервер { $host } прима фајлове само од Vector налога које препознаје. { $detail }

core-upload-rate-limiting-try-again = Превише захтева за сервер { $host }. Покушај поново за { $seconds } сек.

core-upload-is-rate-limiting-you-try-again = Превише захтева за сервер { $host }. Покушај поново мало касније.

core-upload-out-space = На серверу { $host } нема више места.

core-upload-blocked-file = Сервер { $host } је блокирао овај фајл.

core-upload-vector-checking-time-relays = Vector проверава време преко твојих релеја. Покушај поново за који тренутак.

core-upload-turn-decentralised-clock-settings = Укључи Децентрализовани сат у Подешавањима или подеси да се сат на овом уређају ажурира аутоматски.

core-upload-rejected-upload-signature-timestamp = Сервер { $host } је одбио отпремање због времена у потпису. Можда сат на овом уређају није тачан.

core-upload-rejected-upload-authorization = Сервер { $host } није одобрио отпремање ({ $detail }).

core-upload-hit-internal-error = Интерна грешка на серверу { $host }.

core-upload-refused-vector-upload-signature = Сервер { $host } је одбио потпис за отпремање ({ $detail }).

core-upload-having-trouble-http = Сервер { $host } тренутно има проблема (HTTP { $status }).

core-upload-request-failed-short = Захтев за отпремање није успео

core-upload-cancelled = Отпремање је отказано

core-upload-stalled = Отпремање је запело

core-upload-stopped-accepting-file-mid = Сервер { $host } је на пола пута престао да прима фајл.

core-upload-could-not-reached = Сервер { $host } није доступан.

core-upload-altered-file-instead-storing = Сервер { $host } је изменио фајл уместо да га сачува.

core-upload-no-media-server-is-configured-add = Није подешен ниједан медијски сервер. Додај га у Подешавања → Мрежа.

core-upload-no-media-server-accepted = Ниједан медијски сервер није прихватио фајл:

core-upload-i2p-only-media-servers = Укључена је опција „Само I2P”, па су твоји медијски сервери искључени.

core-upload-take-uploads-from-account = Сервер { $host } не прима фајлове са овог налога.

core-upload-allows-files-up = Сервер { $host } прима фајлове до { $bytes }.

core-upload-invalid-server-url = Неисправан URL сервера: { $error }

core-upload-clock-slow = Према серверу { $host }, сат на овом уређају касни око { $span }. { $hint }

core-upload-clock-fast = Према серверу { $host }, сат на овом уређају жури око { $span }. { $hint }

core-span-seconds = { $count ->
    [one] { $count } секунду
    [few] { $count } секунде
   *[other] { $count } секунди
}

core-span-minutes = { $count ->
    [one] { $count } минут
    [few] { $count } минута
   *[other] { $count } минута
}

core-span-hours = { $count ->
    [one] { $count } сат
    [few] { $count } сата
   *[other] { $count } сати
}

core-span-days = { $count ->
    [one] { $count } дан
    [few] { $count } дана
   *[other] { $count } дана
}

core-media-server-url-cannot-empty = Унеси URL

core-media-server-url-must-use-https = URL мора да почиње са https:// или http://

core-media-server-url-must-include-host = URL мора да садржи адресу сервера

core-media-server-invalid-url = Неисправан URL: { $error }

core-reaction-message-reached-reaction-limit = Ова порука већ има највећи дозвољени број реакција

core-reaction-used-all-new-reactions = Немаш више нових реакција за ову поруку

core-call-calls-not-available = Позиви нису доступни

core-call-voice-available-platform-yet = Гласовни позиви још нису доступни на овој платформи

core-call-not-available-platform = Није доступно на овој платформи

core-call-not-valid-npub = Неисправан npub

core-call-leave-voice-channel-first = Прво изађи из гласовног канала

core-call-already-call = Позив је већ у току

core-call-no-incoming-call-accept = Нема долазног позива

core-call-no-call = Нема позива

core-call-they-cannot-receive-video = Саговорник не може да прима видео

core-call-their-vector-cannot-play = Саговорникова верзија апликације Vector не може да прикаже твој видео. Новија може.

core-call-screen-recording-off-vector = Снимање екрана за Vector је искључено у подешавањима система

core-voice-not-call = Ниси у овом позиву

core-voice-unavailable = Гласовни позив није доступан: { $error }

core-voice-end-call-first = Прво заврши позив

core-voice-channel = То није гласовни канал

core-voice-channel-key-hasn-arrived = Кључ за овај канал још није стигао

core-voice-connect-channel = Не можеш да уђеш у овај канал

core-voice-share-video-channel = Не можеш да делиш видео у овом каналу

core-voice-not-in-that-call = Та особа није у том позиву

core-voice-moderator-muted-call = Модератор ти је искључио микрофон у овом позиву

core-voice-moderator-deafened-call = Модератор ти је искључио звук у овом позиву

core-voice-video-ready-call-yet = Видео у овом позиву још није спреман

core-voice-they-share-video-here = Та особа овде не може да дели видео

core-voice-no-such-channel = Тај канал не постоји

core-preset-one-message = { $count ->
    [one] { $count } погодак у једној поруци
    [few] { $count } поготка у једној поруци
   *[other] { $count } погодака у једној поруци
}

core-preset-window = { $count ->
    [one] { $count } погодак у задатом периоду
    [few] { $count } поготка у задатом периоду
   *[other] { $count } погодака у задатом периоду
}

core-preset-trips = Активира се на: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } реч на листи
    [few] { $count } речи на листи
   *[other] { $count } речи на листи
}. Траже се само целе речи, осим ако их ставиш између *.

core-preset-link-domains = Домени у линковима

core-preset-blocked-subdomains-included = { $count ->
    [one] Блокиран је { $count } домен
    [few] Блокирана су { $count } домена
   *[other] Блокирано је { $count } домена
}, укључујући поддомене.

core-preset-same-message-repeated = Понављање исте поруке

core-preset-one-account-posting-same = Један налог стално шаље исту поруку у року од { $minutes ->
    [one] { $minutes } минута
    [few] { $minutes } минута
   *[other] { $minutes } минута
}. Велика и мала слова, интерпункција и цифре се не гледају, па њихова измена не помаже.

core-preset-one-account-posting-the-same-thing = Један налог стално шаље исту поруку. Велика и мала слова, интерпункција и цифре се не гледају, па њихова измена не помаже.

core-preset-posting-too-fast = Пребрзо слање порука

core-preset-one-account-messages-counted = Број порука са једног налога у року од { $seconds ->
    [one] { $seconds } секунде
    [few] { $seconds } секунде
   *[other] { $seconds } секунди
}, шта год у њима писало.

core-preset-mass-tagging = Масовно помињање

core-preset-how-many-distinct-people = Колико РАЗЛИЧИТИХ људи помиње једна порука. Иста особа се рачуна једном, колико год пута да је поменута.

core-preset-many-accounts-one-line = Много налога, иста порука

core-preset-more-separate-accounts-posting = { $count } или више различитих налога у исто време шаље исти текст. Тако изгледа рејд.

core-preset-join-flood = Навала нових чланова

core-preset-more-joins-within-minutes = { $count } или више нових чланова у року од { $minutes ->
    [one] { $minutes } минута
    [few] { $minutes } минута
   *[other] { $minutes } минута
}.

core-preset-new-account = Нов налог

core-preset-joined-less-than-hours = У заједници мање од { $hours ->
    [one] { $hours } сата
    [few] { $hours } сата
   *[other] { $hours } сати
}.

core-preset-barely-posted = Скоро без порука

core-preset-posted-most = { $count ->
    [one] Највише { $count } послата порука.
    [few] Највише { $count } послате поруке.
   *[other] Највише { $count } послатих порука.
}

core-preset-someone-posts-word-from = Неко напише реч са твоје листе.

core-preset-words-catch = Речи које се траже

core-preset-one-per-line-use = По једна у реду. Напиши *реч* да се пронађе и унутар дужих речи.

core-preset-someone-posts-link-domain = Неко пошаље линк ка домену са твоје листе.

core-preset-domains-block = Домени за блокирање

core-preset-one-per-line-matches = По један у реду. Важи за домен и његове поддомене.

core-preset-one-account-posting-same-thing-over-over = Један налог стално шаље исту поруку у року од пола сата. Велика и мала слова, интерпункција и цифре се не гледају, па њихова измена не помаже.

core-preset-one-message-naming-crowd = Једна порука помиње гомилу људи. Броје се различите особе, па је двадесет помињања исте особе и даље једна особа: напорно, али није рејд.

core-preset-one-account-posting-faster = Један налог шаље поруке брже него што човек стиже да куца, шта год у њима писало. Хвата спамере који текст мењају таман толико да сваки пут изгледа другачије.

core-preset-over-how-many-seconds = У колико секунди

core-preset-span-counts-within-10 = Период у ком се броји. 10 хвата кратак налет, а 60 дуже засипање порукама.

core-preset-separate-accounts-posting-same = Различити налози у исто време шаљу исти текст. Тако изгледа рејд.

core-preset-vector-defaults = Подразумевана заштита

core-preset-raid-detection-running-here = Откривање рејдова које овде већ ради. Отвори да видиш све услове или да сачуваш своју верзију.

core-preset-swarm-fresh-accounts-posting = Рој нових налога шаље исти текст

core-preset-built-anti-raid-policy = Уграђена заштита од рејдова: сама их открива и шаље ти листу сумњивих налога да брзо реагујеш.

core-preset-what-these-rules-do = Шта ови услови раде

core-preset-every-rule-runs-here = Сви услови који се овде проверавају, редом.

core-preset-how-much-takes-trip = Колико је потребно да се правило активира и колико је резултат поуздан.

core-preset-scam-links = Преварантски линкови

core-preset-blocks-link-shorteners-redirectors = Блокира скраћене и преусмерене линкове иза којих се крију преваре.

core-preset-claim-airdrop-bit-ly = Преузми бесплатне токене на bit.ly/…

core-preset-only-catches-shorteners-bundled = Хвата само скраћиваче са уграђене листе и домене које додаш.

core-preset-also-block-these-domains = Блокирај и ове домене

core-preset-one-per-line-bundled = По један у реду. Уграђена листа скраћивача је увек укључена.

core-preset-never-flag-these-domains = Никад не означавај ове домене

core-preset-own-links-docs-anything = Твоји линкови, документација, све у шта имаш поверења.

core-preset-no-spam = Без спама

core-preset-same-message-over-over = Иста порука изнова и изнова, са једног налога или са више њих.

core-preset-same-pitch-twelve-times = Иста реклама, дванаест пута

core-preset-counts-shapes-not-words = Гледа облик, а не речи: спамеру не помаже да промени велика и мала слова, интерпункцију или цифре.

core-preset-word-filter = Филтер речи

core-preset-any-list-words-choose = Било која листа речи, уз изузетке по каналима.

core-preset-spoilers-slurs-scam-phrase = Спојлери, увреде или фраза из неке преваре

core-preset-whole-words-default-filtering = Подразумевано се траже целе речи, па филтер за „рат” не дира реч „брат”.

core-preset-allowed-these-channels = Дозвољено у овим каналима

core-preset-filter-ignores-these-channels = Филтер потпуно прескаче ове канале.

core-preset-mass-tagging-name = Масовно помињање

core-preset-one-message-names-crowd = Једна порука која помиње гомилу људи, а не једну особу.

core-preset-post-tagging-twelve-people = Објава која помиње дванаест људи одједном

core-preset-counts-distinct-people-per = Броји различите људе у поруци: кад неко двадесет пута помене исту особу, то је и даље једна особа.

core-preset-announcement-channels-where-tagging = Канали за најаве, где и јесте поента да се помену сви.

core-preset-rate-limit = Ограничење брзине

core-preset-too-many-messages-too = Превише порука за кратко време са једног налога, шта год у њима писало.

core-preset-twelve-messages-ten-seconds = Дванаест порука за десет секунди

core-preset-counts-messages-not-content = Броји поруке, а не садржај: у живом каналу може да га активира и неко ко само брзо куца, па пре укључивања баци поглед на преглед.

core-preset-start-from-scratch = Крени од нуле

core-preset-empty-policy-name-add = Празно правило. Дај му назив, додај услове и погледај преглед пре него што га укључиш.

core-preset-whatever-community-actually-needs = Оно што овој заједници заиста треба

core-preset-policy-no-rules-catches = Правило без услова не хвата ништа, а то ће ти показати и преглед.

core-preset-policy-name = Назив правила

core-preset-what-will-see-list = Овако ће писати на листи.

core-preset-add-many-like-any = Додај их колико желиш. Сваки је довољан сам за себе.

core-preset-these-channels-ignored-entirely = Ови канали се потпуно прескачу.

core-preset-new-policy = Ново правило

core-preset-words = Речи

core-preset-patterns = Обрасци

core-preset-rules = Услови

core-preset-expressions = { $count ->
    [one] { $count } израз се пореди са сваком поруком.
    [few] { $count } израза се пореде са сваком поруком.
   *[other] { $count } израза се пореди са сваком поруком.
}

core-preset-hits = { $count ->
    [one] { $count } погодак
    [few] { $count } поготка
   *[other] { $count } погодака
}

core-preset-then = { $first }, затим { $next }

core-policy-posted-same-message-other = { $count ->
    [one] Иста порука као код још { $count } члана
    [few] Иста порука као код још { $count } члана
   *[other] Иста порука као код још { $count } чланова
}: „{ $quoted }”

core-policy-joined-burst = Део навале нових чланова (укупно { $count })

core-policy-barely-posted = Скоро без порука

core-policy-repeated-one-message-times = { $count ->
    [1] Иста порука поновљена једном
    [one] Иста порука поновљена { $count } пут
    [few] Иста порука поновљена { $count } пута
   *[other] Иста порука поновљена { $count } пута
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } сумњив линк
    [few] { $count } сумњива линка
   *[other] { $count } сумњивих линкова
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } сумњив линк
    [few] { $count } сумњива линка
   *[other] { $count } сумњивих линкова
}: { $domains }

core-policy-used-time = Употребљено: { $name } { $count ->
    [1] (једном)
    [one] ({ $count } пут)
    [few] ({ $count } пута)
   *[other] ({ $count } пута)
}

core-policy-matched-rule = Испуњен услов: { $rule }

core-policy-long-standing-member = Дуго у заједници

core-policy-sent-messages = { $count ->
    [one] { $count } порука
    [few] { $count } поруке
   *[other] { $count } порука
} за { $seconds } сек

core-raid-community-owner = Власник заједнице

core-raid-holds-role = Има улогу

core-raid-posted-same-message-other = { $count ->
    [one] Иста порука као код још { $count } члана
    [few] Иста порука као код још { $count } члана
   *[other] Иста порука као код још { $count } чланова
}

core-raid-joined-last-24h = У заједници мање од 24 сата

core-raid-never-posted = Ниједна порука до сада

core-raid-only-message = Само { $count ->
    [one] { $count } порука
    [few] { $count } поруке
   *[other] { $count } порука
}

core-raid-repeats-one-message = Понавља исту поруку

core-raid-long-standing-active-member = Дуго у заједници, активно учествује

core-raid-varied-conversation-history = Разноврсне поруке у историји

core-community-svg-supported-community-icons = SVG није подржан за иконице и банере заједница

core-community-relay-stopped-answering = Релеј је престао да одговара

core-community-still-connecting-wait-moment = { $network } се још повезује. Сачекај мало и покушај поново.

core-community-none-community-relays-reachable = Ниједан релеј ове заједнице није доступан преко мреже { $network }.

core-community-no-relay-accepted-event = Ниједан релеј није прихватио догађај

core-community-no-relay-accepted-the-event-within = Ниједан релеј није прихватио догађај за { $seconds } сек

core-community-only-community-staff-hold = Кључ за писање у овој заједници има само њено особље. Замоли админа да те поново унапреди

core-community-already-invite-link-labeled = Већ имаш линк позивнице са ознаком „{ $label }”. Изабери другу ознаку.

core-community-needs-permission = Потребна је дозвола „{ $permission }” ({ $action })

core-community-category-needs-name = Унеси назив категорије

core-community-holds-most-categories = Заједница може да има највише { $max } категорија

core-community-no-room-another-category = Нема места за још једну категорију

core-community-no-room-between-those = Нема места између тих категорија

core-community-no-room-between-those-channels = Нема места између тих канала

core-community-category-sets-own-permissions = Ова категорија има своје дозволе, па ти за канал у њој треба дозвола „Управљање улогама”

core-community-duplicate-private-channel-read = Не можеш да дуплираш приватни канал који не можеш да читаш

core-community-channel-permissions-set-above = Овај канал има дозволе постављене изнад твојих улога, па може да га дуплира само неко изнад тебе

core-community-channel-made-but-not = Канал је направљен, али није све копирано: { $error }

core-community-no-room-order-these = Нема места за овај редослед

core-community-making-channel-private-needs = Да би канал могао да буде приватан, заједница мора да користи нове улоге

core-community-only-edit-private-channel = Можеш да мењаш само приватне канале које можеш да читаш
core-community-turn-view-channel-back = Поново укључи „Преглед канала“ за све пре него што овај канал учиниш јавним

core-community-channel-public-every-member = Канал је јаван: сви чланови га већ читају

core-community-channel-is-public-every-member-already = Канал је јаван: сви чланови га већ читају

core-community-not-authorized-manage-channel = Немаш дозволу да управљаш приступом овом каналу

core-community-channel-no-permission-less = Канал нема улогу само за приступ, без других дозвола, која би могла да се додели

core-community-channel-public-there-no = Канал је јаван, па нема приступа који би могао да се одузме

core-community-owner-supreme-cannot-removed = Власник је изнад свих и не може да се уклони

core-community-channel-access-role-not = Улога за приступ овом каналу још није учитана. Покушај поново кад контролни подаци стигну са релеја

core-community-we-hold-no-key = На овом уређају нема кључа за овај канал, па не може ни да се замени

core-community-roster-read-whole-no = Списак чланова није учитан до краја, па још ниједан канал није добио нови кључ

core-community-the-roster-couldn-t-be-read = Списак чланова није учитан до краја, па још ниједан канал није добио нови кључ. Нови покушај следи при наредном освежавању

core-community-too-many-invite-links = Превише је линкова позивница за синхронизацију. Прво опозови неке или сачекај да истекну

core-community-private-channel-key-not = Кључ за овај приватни канал још није стигао

core-community-copy-invite-list-read = Једна копија твоје листе позивница не може да се прочита, па није ни замењена: { $error }

core-community-channel-pins-sealed-under = Закачене поруке у овом каналу су закључане кључем који немаш. Ново качење би их обрисало

core-community-channel-already-holds-pins = Овај канал већ има { $max } закачених порука. Прво откачи неку

core-community-message-not-found-device = Порука није пронађена у историји на овом уређају

core-community-message-wrap-no-longer = Релеји ове заједнице више немају оригинал те поруке

core-community-message-from-key-epoch = Та порука је из епохе чији кључ овај уређај више нема

core-community-message-seal-form-cannot = Порука запечаћена на овај начин не може да се закачи

core-community-message-proof-did-not = Провера аутентичности ове поруке није успела

core-community-message-from-root-epoch = Та порука је из основне епохе коју овај уређај више нема

core-community-no-invite-list-found = Није пронађена листа позивница из које би нешто могло да се опозове

core-community-control-plane-read-whole = Контролни подаци нису учитани до краја

core-community-invite-expired = Ова позивница је истекла

core-community-invite-link-been-revoked = Овај линк позивнице је опозван

core-community-invite-bundle-not-found = Подаци позивнице нису пронађени на релејима

core-community-timed-out-here-until = Не можеш да пишеш овде до { $time }

core-community-not-authorized-kick-member = Немаш дозволу да избациш овог члана

core-community-only-time-out-members = Можеш да ућуткаш само чланове испод себе, уз дозволу „Ућуткавање чланова”

core-community-nickname-hold-line-breaks = Надимак не може да садржи прелом реда ни контролне знакове

core-community-nickname-most-characters = Надимак може да има највише { $max } знакова

core-community-change-nickname-here = Овде не можеш да промениш свој надимак

core-community-only-change-nicknames-members = Можеш да мењаш надимке само члановима испод себе, уз дозволу „Управљање надимцима”

core-community-do-not-outrank-member = Твоја улога није изнад улоге овог члана

core-community-rescuing-stranded-members-requires = Одсечене чланове може да врати само власник или неко са дозволом „Бановање чланова”

core-community-rescue-requires-split-community = Враћање одсечених чланова ради само у подељеној заједници (нема контролног кључа)

core-community-dissolved-accepts-no-new = Ова заједница је распуштена и више не прима модераторске радње

core-community-hide-message-channel = Не можеш да сакријеш ту поруку у овом каналу

core-community-hide-system-channel = Не можеш да сакријеш системске поруке у овом каналу

core-community-only-owner-dissolve-community = Само власник може да распусти заједницу

core-community-been-dissolved-cannot-founded = Ова заједница је распуштена и не може поново да се оснује

core-community-founding-requires-ban-permission = За поновно оснивање потребна је дозвола „Бановање чланова” и улога изнад свих уклоњених чланова

core-community-control-plane-too-deep = Контролни подаци заједнице су тренутно преобимни да се учитају до краја. Поновно оснивање је заустављено да нико не би био изостављен.

core-community-do-member = То не можеш да урадиш овом члану

core-community-move-them-voice-channel = Премести члана у гласовни канал

core-community-banned-from-community = Имаш бан у овој заједници

core-community-fragment-would-not-open = Један део не може да се отвори, а можда је баш он најновији, па ништа није уписано

core-community-no-relay-we-write = Ниједан релеј на који се уписује није одговорио на читање

core-community-hold-fragments-refusing-rewrite = Доступни делови: { $count } од { $total }. Ништа се не мења док се не учитају сви

core-community-tombstone-published-but-relays = Ознака брисања је објављена, али је нема на релејима

core-community-admin-rights-synced-device = Твоја админ права још нису синхронизована на овом уређају. Поново отвори заједницу и покушај опет

core-community-founded-mid-action-epoch = Заједница је у међувремену поново основана (епоха { $old } -> { $new }). Покушај поново

core-community-hold-community-staff-write = Немаш кључ за писање који користи особље ове заједнице, па још не можеш никог да унапредиш у особље

core-community-held-staff-write-key = Сачувани кључ за писање који користи особље ове заједнице је оштећен. Поново синхронизуј, па онда унапређуј чланове

core-community-only-community-owner-grant = @admin може да додели само власник заједнице

core-community-only-community-owner-revoke = @admin може да одузме само власник заједнице

core-community-managing-roles-needs-manage = За управљање улогама потребна је дозвола „Управљање улогама”

core-community-role-current-state-could = Тренутно стање ове улоге није доступно. Покушај поново кад контролни подаци стигну са релеја

core-community-holds-most-roles = Заједница може да има највише { $max } улога

core-community-there-no-room-beneath = Испод твоје улоге нема места за нову. Прво промени редослед улога

core-community-give-role-permissions-hold = Не можеш улози да даш дозволе које немаш

core-community-only-edit-roles-beneath = Можеш да мењаш само улоге испод своје

core-community-role-channel-changed-once = Канал улоге не може да се промени кад је улога већ направљена

core-community-move-permissions-hold = Не можеш да преместиш улогу „{ $role }”: има дозволе које ти немаш

core-community-still-uses-legacy-roster = Ова заједница још користи стари списак чланова

core-community-roles-read-try-again = Улоге заједнице нису учитане. Покушај поново

core-community-no-room-left-bottom = На дну више нема места. Прво промени редослед улога

core-community-only-move-roles-beneath = Можеш да премешташ само улоге испод своје, и то на место испод своје

core-community-no-room-between-those-roles-move = Нема места између тих улога. Прво помери суседну

core-community-moving-there-would-take = Ако преместиш улогу „{ $role }” тамо, изгубиће је чланови којима не можеш да је доделиш

core-community-only-delete-roles-beneath = Можеш да бришеш само улоге испод своје

core-community-give-everyone-permissions-hold = Не можеш свима да даш дозволе које немаш

core-community-only-channel-permissions-set = За поједини канал могу да се подесе само дозволе за канале

core-community-no-such-channel-category = Тај канал или категорија не постоји

core-community-owner-holds-every-permission = Власник свуда има све дозволе

core-community-only-set-permissions-hold = Можеш да подешаваш само дозволе које имаш, и то за улоге и чланове испод себе

core-community-syncing-swaps-permissions-set = Синхронизација би променила дозволе које не можеш да подешаваш. Замоли неког ко може

core-community-change-who-see-private = Не можеш да мењаш ко види овај приватни канал јер му ни ти немаш приступ.

core-community-device-hold-channel-key = Овај уређај нема кључ за тај канал

core-community-active-signer-account = Активни потписник не припада овом налогу

core-community-roster-read-whole-no-key-delivered = Списак чланова није учитан до краја. Ниједан кључ није испоручен

core-community-only-owner-moves-community = Само власник може да пребаци заједницу на нове улоге

core-community-already-uses-new-roles = Ова заједница већ користи нове улоге

core-community-moves-new-roles-most = На нове улоге може да пређе заједница са највише { $max } канала

core-community-too-many-roles-carry = Превише је улога за пренос

core-community-the-control-plane-couldn-t-be = Контролни подаци нису учитани до краја. Ништа није промењено

core-community-member-holds-permissions-their = Овај члан има дозволе које ти немаш, па његове одлуке не могу да се задрже. Замоли неког ко их има

core-community-member-decided-more-than = Овај члан има више одлука него што стаје у један запис. Ништа није промењено

core-community-member-earlier-record-being = Ранији запис овог члана тренутно није доступан. Ништа није промењено, покушај поново мало касније

core-community-only-owner-sets-owner = Улоге власника може да одреди само власник

core-community-owner-holds-roles-only = Власник може да има улоге само ако заједница користи нове улоге

core-community-only-change-roles-members = Можеш да мењаш улоге само члановима испод себе

core-community-grant-beneath-own-role = Не можеш да доделиш улогу „{ $role }”: није испод твоје

core-community-remove-beneath-own-role = Не можеш да уклониш улогу „{ $role }”: није испод твоје

core-community-member-holds-most-roles = Члан може да има највише { $max } улога

core-community-give-opens-access-someone = Не можеш да доделиш { $what }: тиме се отварају канали којима немаш приступ ({ $channels }). То мора да уради неко ко има приступ, или га прво затражи за себе.

core-community-member-current-grant-could = Тренутне улоге овог члана нису доступне. Покушај поново кад контролни подаци стигну са релеја

core-community-editing-banlist-needs-ban = За измену листе банованих потребна је дозвола „Бановање чланова”

core-community-you-do-not-outrank-a-member = Твоја улога није изнад улоге члана на кога се овај бан односи

core-community-private-channel-details-sealed = Детаљи овог приватног канала су закључани кључем који овај уређај нема

core-community-history-read-full-try = Историја ове заједнице није учитана до краја. Покушај поново за који тренутак

core-move-relay-address = { $address } није адреса релеја

core-move-community-needs-least-one = Заједници треба бар један релеј

core-move-community-lists-most-relays = Заједница може да има највише { $max } релеја

core-move-answer = Релеј { $relay } не одговара

core-move-account-changed-during-move = Налог је промењен током премештања

core-move-accept-which-concord-community = Релеј { $relay } не прихвата { $what }, а то је потребно свакој Concord заједници, па ништа није промењено. Одговор релеја: { $error }

core-move-rate-limiting-check-relay = Релеј је ограничавао број захтева током провере. Ако под оптерећењем одбацује оно што је већ прихватио, губиле би се објаве ове заједнице кад је гужва.

core-move-said-saved-test-but = Релеј { $relay } тврди да је сачувао пробни запис ({ $what }), али га не враћа, па ништа није промењено.{ $load }

core-move-only-reached-over-device = Релеј { $relay } је доступан само преко мреже { $kind }, а овај уређај је тренутно не користи. Провера зато није могућа и ништа није промењено.

core-move-checking = Провера: { $relay }

core-move-checking-relays = { $count ->
    [one] Провера { $count } релеја
    [few] Провера { $count } релеја
   *[other] Провера { $count } релеја
}

core-move-copying-message-history-far = Копирање историје порука (до сада { $count })

core-move-refused-some-message-history = Релеј { $relay } је одбио део историје порука ({ $error })

core-move-catching-up-anything-posted = Преузимање онога што је објављено у међувремену

core-move-channel-histories-read-whole = { $count ->
    [one] Историја { $count } канала није учитана до краја са старих релеја, па на новим можда неће бити неких старих објава
    [few] Историја { $count } канала није учитана до краја са старих релеја, па на новим можда неће бити неких старих објава
   *[other] Историја { $count } канала није учитана до краја са старих релеја, па на новим можда неће бити неких старих објава
}

core-move-reading-community-from-relays = Учитавање заједнице са њених релеја

core-move-none-relays-could-read = Ниједан релеј заједнице није могао да се прочита

core-move-read-end = Подаци са релеја { $relay } нису учитани до краја

core-move-read-whole = Није учитано до краја

core-move-community-rules-read-full = Правила ове заједнице нису учитана до краја ({ $error }), па ништа није промењено.

core-move-parts-community-history-read = { $count ->
    [one] { $count } део историје заједнице није учитан до краја са старих релеја
    [few] { $count } дела историје заједнице нису учитана до краја са старих релеја
   *[other] { $count } делова историје заједнице није учитано до краја са старих релеја
}

core-move-copying-community-structure = Копирање структуре заједнице

core-move-accept-all-community-events = Релеј { $relay } није прихватио све догађаје заједнице, па ништа није промењено. Одговор релеја: { $error }

core-move-confirming-holds = Провера да ли је све стигло на { $relay }

core-move-accepted-community-events-but = Релеј { $relay } је прихватио догађаје заједнице, али их не враћа све, па ништа није промењено.

core-move-announcing-move = Објављивање премештања

core-move-community-no-longer-held = Ове заједнице више нема на уређају

core-move-community-relays-changed-while = Релеји заједнице су промењени током премештања, па ништа није објављено. Покушај поново

core-move-none-current-relays-took = Ниједан од тренутних релеја није прихватио обавештење о премештању. Чланови не би сазнали за њега, па ништа није промењено ({ $error })

core-move-take-announcement = Релеј { $relay } није прихватио обавештење о премештању ({ $error })

core-move-updating-community-list = Ажурирање твоје листе заједница

core-channel-join-calls-channel = Не можеш да улазиш у позиве у овом каналу

core-channel-only-channel-writers-post = Овде могу да пишу само чланови који имају дозволу за писање у овом каналу

core-crypto-account-changed-before-write = Налог је промењен пре овог уписа и његов кључ више није откључан

core-crypto-decryption-failed-wrong-key = Дешифровање није успело (погрешан кључ или оштећени подаци)

core-crypto-account-key-derivation-from = Овај налог је заштићен у новијој верзији апликације Vector. Ажурирај је да га откључаш

core-crypto-account-key-derivation-record = Подаци за откључавање овог налога су оштећени

core-crypto-account-encryption-changed-while = Шифровање овог налога се променило током откључавања. Унеси PIN поново

core-crypto-incorrect-password = Погрешна лозинка

core-crypto-encryption-failed = Шифровање није успело: { $error }

core-crypto-file-too-large-encrypt = Фајл је превелик да се шифрује као један прилог (више од 64 GiB)

core-crypto-refusing-download-name-outside = Преузимање је одбијено јер назив фајла води ван фолдера за преузимања

core-crypto-file-changed-while-being = Фајл се променио током слања. Приложи га поново да га пошаљеш.

core-delete-account-changed-before-deletion = Налог је промењен пре него што је брисање потписано

core-emoji-pack-not-found-any = Пакет није пронађен ни на једном релеју

core-emoji-equip-most-packs-remove = Можеш да користиш највише { $max } пакета. Уклони неки да додаш други.

core-emoji-pack-hold-most-emojis = Пакет може да има највише { $max } емоџија.

core-emoji-cannot-delete-pack-own = Не можеш да обришеш пакет који није твој

core-emoji-account-swapped-during-reorder = Налог је промењен током промене редоследа, па је радња прекинута

core-send-too-large-send-once = Превелико за слање: { $size } после шифровања, а релеји примају највише 64 KB

core-send-read-file = Фајл не може да се прочита: { $error }

core-send-upload-failed = Отпремање није успело:

core-send-upload-failed-error = Отпремање није успело: { $error }

core-send-no-relay-accepted-message = Ниједан релеј није прихватио поруку.

core-send-failed-send-dm-after = Приватна порука није послата (број покушаја: { $max }). Ниједан релеј је није прихватио

core-send-invalid-npub = Неисправан npub: { $error }

core-i2p-service-port-i2p-sam = Сервис на порту { $port } није I2P SAM мост.

core-i2p-sam-port = SAM { $version } на порту { $port }

core-i2p-not-answering = Не одговара

core-i2p-building = Повезивање… { $seconds } сек

core-i2p-off-i2p-only = Искључено (само I2P)

core-i2p-no-outproxy-answering = Ниједан излазни прокси не одговара

core-i2p-through = Преко: { $name }

core-i2p-not-used-yet = Још није коришћено

core-i2p-reach-i2p-router-127 = Твој I2P рутер није доступан на 127.0.0.1:{ $port }.

core-i2p-router-open-session = Рутер није успео да отвори сесију: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P сесија је прекинута. Поново се повезујемо.

core-i2p-refused-port = Порт { $port } је одбијен ({ $code })

core-i2p-busy = Заузето ({ $code })

core-i2p-router-closed-session = Рутер је затворио сесију

core-i2p-router-closed-connection = Рутер је прекинуо везу

core-i2p-no-router-answered-port = Ниједан рутер не одговара на порту { $port }

core-i2p-found-router-sam = Рутер је пронађен. SAM { $version }.

core-i2p-no-router-answered-on-this-port = Ниједан рутер не одговара на овом порту.

core-i2p-port-sam-bridge = На овом порту није SAM мост.

core-i2p-router-asks-sam-username = Рутер тражи SAM корисничко име и лозинку.

core-i2p-router-turned-down-sam = Рутер је одбио SAM корисничко име или лозинку.

core-i2p-router-sam-too-old = SAM на твом рутеру је престар. За Vector је потребан 3.2 или новији.

core-i2p-router-speaks-sam-vector = Твој рутер користи SAM { $version }. За Vector је потребан 3.2 или новији.

core-i2p-looking = Тражење…

core-i2p-tunnels = Тунели

core-i2p-ready = Спремно

core-i2p-waiting = Чекање…

core-image-svg-images-supported-use = SVG слике нису подржане. Користи PNG, JPEG, GIF или WebP

core-image-not-image-vector-read = Vector не може да отвори ову слику (подржани су PNG, JPEG, GIF и WebP)

core-image-read-strip-metadata = Овај { $format } не може да се прочита да би му се уклонили метаподаци

core-image-x-too-many-pixels = Ова слика је { $width }x{ $height }: превише пиксела за поновно кодирање

core-image-brought-under-kb = Ова слика не може да се смањи испод { $size } KB

core-image-gif-declares-x-canvas = Овај GIF је { $width }x{ $height }, а дозвољено је највише 4096x4096

core-inbox-i2p-only-their-inbox = Укључена је опција „Само I2P”, па релеји на које ова особа прима поруке нису доступни.

core-inbox-their-inbox-relays-only = Релеји на које ова особа прима поруке доступни су само преко мреже { $network }.

core-inbox-none-their-inbox-relays = Ниједан релеј на који ова особа прима поруке није доступан на овој мрежи.

core-inbox-i2p-only-vector-find = Укључена је опција „Само I2P”, па Vector не може да пронађе релеје на које ова особа прима поруке.

core-inbox-vector-find-their-inbox = Vector на овој мрежи не може да пронађе релеје на које ова особа прима поруке.

core-app-dms-no-per-message = У приватним порукама рок трајања не може да се зада за сваку поруку посебно

core-app-only-own-author-withdraw = Реакцију може да повуче само онај ко ју је додао

core-app-empty-image-file = Фајл слике је празан

core-app-no-blossom-servers-configured = Није подешен ниједан Blossom сервер

core-app-not-vector-invite-link = Ово није Vector линк позивнице

core-app-community-been-dissolved-invite = Ова заједница је распуштена, па је позивница уклоњена

core-app-npub-hex-pubkey = { $bot } није npub ни hex јавни кључ

core-app-empty-file = Празан фајл

core-app-community-been-dissolved = Ова заједница је распуштена

core-app-reacted-message-not-found = Порука на коју се односи реакција није пронађена

core-app-message-not-found-already = Порука није пронађена (можда је већ обрисана)

core-app-no-such-channel-community = Тај канал не постоји у овој заједници

core-app-private-channel-no-key = Овај приватни канал још нема кључ (чека се испорука новог)

core-app-moderation-tools-require-concord = Алати за модерацију раде само у Concord v2 заједницама

core-app-policies-require-concord-v2 = Правила модерације раде само у Concord v2 заједницама

core-app-policy-exceeds-maximum-document = Правило модерације прелази највећу дозвољену величину документа

core-app-none-relays-answered = Ниједан од твојих релеја није одговорио

core-app-founding-requires-concord-v2 = Поновно оснивање ради само у Concord v2 заједницама

core-app-kicking-requires-concord-v2 = Избацивање ради само у Concord v2 заједницама

core-app-pins-only-available-concord = Закачене поруке постоје само у Concord v2 заједницама

core-app-message-not-pinned = Та порука није закачена

core-app-pin-carries-no-attachment = Ова закачена порука нема прилог

core-app-roles-need-concord-v2 = Улоге раде само у Concord v2 заједницама

core-app-new-roles-channel-access = Уз нове улоге, приступ каналу се подешава на самом каналу

core-app-needs-concord-v2-community = За ово је потребна Concord v2 заједница

core-app-rescuing-requires-concord-v2 = Враћање одсечених чланова ради само у Concord v2 заједницама

core-app-community-image-url-refused = URL слике заједнице је одбијен: { $error }

core-app-community-image-too-large = Слика заједнице је превелика

core-app-community-image-failed-integrity = Слика заједнице није прошла проверу исправности

core-app-relay-address = { $relay } није адреса релеја

core-app-voice-relay-https-address = { $relay }: адреса гласовног релеја мора да почиње са https://

core-app-most-voice-relays = Највише гласовних релеја: { $max }

core-app-join-leave-messages-go = Поруке о доласку и одласку иду у текстуални канал

core-app-new-members-start-public = Нови чланови почињу у јавном текстуалном каналу или форуму

core-app-send-uncompressed-share = { $error }. Пошаљи без компресије да остане како јесте

core-app-invalid-nsec = Неисправан nsec: { $error }

core-media-file-changed-while-being = Фајл се променио током премештања

core-media-keep-file = Фајл није сачуван: { $error }

core-net-only-http-urls-allowed = Дозвољени су само HTTP(S) линкови

core-net-private-internal-ip-addresses = Приватне и интерне IP адресе нису дозвољене

core-net-local-hostnames-not-allowed = Локални називи хостова нису дозвољени

core-net-vector-open-local-proxy = Vector није успео да отвори свој локални прокси.

core-net-network-changed = Мрежа се променила.

core-embed-not-post-article-video = Ово не води ни на објаву, ни на чланак, ни на видео

core-embed-not-found-any-relay = Није пронађено ни на једном релеју

core-embed-repost-say-what-reposted = У овом репосту не пише шта је репостовано

core-embed-reposted-post-wasn-found = Репостована објава није пронађена

core-embed-unsupported-nostr-event-kind = Неподржан Nostr догађај (врста { $kind })

core-notify-sent-message = Нова порука

core-notify-sent-you-a-message = Имаш нову поруку

core-notify-new-message = Нова порука

core-notify-received-message = Стигла ти је порука

core-pins-pin-up-chats-unpin = Можеш да закачиш највише { $max } ћаскања. Прво откачи неко

core-pins-chat-not-pinned = То ћаскање није закачено

core-profile-relays-one-vector-read = Vector не може да прочита твој профил са релеја, па га није мењао

core-profile-find-profile-relays = Твој профил није пронађен на твојим релејима

core-profile-read-profile-from-relays = Твој профил није учитан са твојих релеја

core-rail-arranged-newer-version-vector = Ову траку је уредила новија верзија апликације Vector

core-rail-holds-most-folders = Трака може да има највише { $max } фолдера

core-rail-no-such-folder = Тај фолдер не постоји

core-rail-no-such-row = Тај ред не постоји

core-rail-no-such-community = Та заједница не постоји

core-download-file-exceeds-maximum-download = Фајл прелази највећу дозвољену величину за преузимање

core-download-cancelled = Преузимање је отказано

core-download-failed-prepare-download = Припрема преузимања није успела

core-download-failed-save-download = Преузети фајл није сачуван

core-expiry-message-already-expired = Та порука је већ истекла

core-signer-network-changed-try-again = Мрежа се променила. Покушај поново.

core-signer-connected-yet = Твој потписник још није повезан.

core-signer-invalid-bunker-url = Неисправан bunker URL: { $error }

core-start-pinned = Ово не може да се закачи

core-start-pins-were-arranged-newer = Твоје закачене ставке су распоређене у новијој верзији апликације Vector. Ажурирај је да их мењаш

core-start-holds-up-pins = У Главни мени стаје највише { $max } закачених ставки

core-sync-archive-full-chats = Архива је пуна (број ћаскања: { $max })

core-sync-still-syncing-settings-try = Твоја подешавања се још синхронизују. Покушај поново за који тренутак

core-sync-list-full-would-no = Ова листа је пуна: више не би стала у један догађај

core-tor-exit-timed-out-reaching = Излазни чвор мреже Tor није на време добио одговор овог сервера.

core-tor-timed-out-building-path = Tor није на време успоставио путању. Покушај поново.

core-tor-server-refused-connection-from = Овај сервер је одбио везу преко мреже Tor.

core-tor-no-tor-exit-allows = Ниједан излазни чвор мреже Tor не дозвољава овај порт.

core-tor-exit-find-server = Излазни чвор мреже Tor не може да пронађе овај сервер.

core-tor-exit-reach-server = Овај сервер није доступан преко излазног чвора мреже Tor.

core-tor-server-closed-connection = Овај сервер је прекинуо везу.

core-tor-relays-busy-try-again = Tor релеји су заузети. Покушај поново.

core-tor-onion-service-found = Овај onion сервис не може да се пронађе.

core-tor-onion-service-online-right = Овај onion сервис тренутно није на мрежи.

core-tor-reach-onion-service = Овај onion сервис није доступан.

core-tor-onion-service-answered-incorrectly = Овај onion сервис је неисправно одговорио.

core-tor-onion-service-needs-key = За овај onion сервис је потребан кључ који Vector нема.

core-tor-onion-address-valid = Та onion адреса није исправна.

core-tor-reach-server = Овај сервер није доступан преко мреже Tor.

core-tor-needs-data-directories = За Tor су потребни његови фолдери са подацима.

core-tor-timed-out-after = Tor није одговорио ни после { $seconds } сек.

core-tor-closed-connection = Tor је прекинуо везу.

core-tor-program-port-tor = Програм на овом порту није Tor.

core-tor-refused-vector-connection = Tor је одбио везу из апликације Vector.

core-tor-answered-incorrectly = Tor је неисправно одговорио.

core-tor-exit-policy-refused-connection = Правила излазног чвора мреже Tor не дозвољавају ову везу.

core-tor-exit-reach-server-network = Мрежа овог сервера није доступна преко излазног чвора мреже Tor.

core-tor-onion-service-descriptor-invalid = Дескриптор овог onion сервиса није исправан.

core-tor-waiting-tor-port-open = Чекамо Tor на порту { $port }. Отвори Tor Browser или покрени tor.

core-tor-waiting-tor-open-tor = Чекамо Tor. Отвори Tor Browser или покрени tor.

core-tor-vector-built-without-tor = Ова верзија апликације Vector је направљена без функције `tor`.

core-tor-install-via-brew-install = Инсталирај помоћу `brew install obfs4proxy`.

core-tor-install-via-apt-install = Инсталирај помоћу `apt install obfs4proxy` (или менаџера пакета своје дистрибуције).

core-tor-download-obfs4proxy-exe-from = Преузми `obfs4proxy.exe` са torproject.org и додај га у PATH.

core-tor-obfs4-supported-android-yet = Obfs4 још није подржан на Android-у.

core-tor-install-obfs4proxy-platform-add = Инсталирај `obfs4proxy` за своју платформу и додај га у PATH.

core-tor-obfs4-bridges-configured-but = Obfs4 мостови су подешени, али `obfs4proxy` (или `lyrebird`) није пронађен. { $hint }

core-tor-not-running = Tor није покренут

core-transfer-code-look-right-number = Код није исправан. Састоји се од броја и три речи, нпр. 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }” није међу речима које се користе у коду. Провери како је написано.

core-transfer-account-no-key-device = Овај налог на овом уређају нема кључ који би могао да се пренесе

core-transfer-newer-transfer-replaced-one = Овај пренос је замењен новијим

core-transfer-no-transfer-running = Ниједан пренос није у току

core-transfer-codes-match-check-code = Кодови се не поклапају. Провери код и покушај поново.

core-transfer-another-device-tried-use = Други уређај је покушао да искористи овај код, па је пренос заустављен. Почни испочетка са новим кодом.

core-transfer-both-devices-signed-new = Оба уређаја су већ пријављена. На новом уређају, на екрану за пријаву, изабери „Пријави се помоћу другог уређаја”.

core-transfer-neither-device-signed-signed = Ниједан уређај није пријављен. На уређају на ком користиш налог отвори Подешавања и изабери „Пријави се на другом уређају”.

core-transfer-other-device-running-different = На другом уређају је другачија верзија апликације Vector. Ажурирај је на оба и покушај поново.

core-transfer-declined-other-device = Пренос је одбијен на твом другом уређају.

core-transfer-account-arrive-intact-nothing = Налог није стигао читав, па ништа није сачувано. Покушај поново.

core-transfer-number-entered-wrong-too = Превише пута је унет погрешан број. Почни испочетка.

core-transfer-something-went-wrong-between = Дошло је до грешке између уређаја. Покушај поново.

core-transfer-both-devices-same-side = Оба уређаја су на истој страни преноса. Један мора да буде пријављен, а други нов.

core-transfer-the-number-was-entered-wrong-too = На твом другом уређају је превише пута унет погрешан број. Почни испочетка.

core-transfer-other-device-stopped-waiting = Други уређај је престао да чека. Почни испочетка.

core-transfer-cancelled-other-device = Пренос је отказан на твом другом уређају.

core-transfer-lost-connection-relays-check = Веза са релејима је прекинута. Провери интернет везу и да ли је сат на уређају тачан.

core-transfer-nothing-happened-while-transfer = Неко време се ништа није дешавало, па је пренос заустављен. Почни испочетка кад ти одговара.

core-transfer-code-expired-start-again = Код је истекао. Почни испочетка да добијеш нови.

core-transfer-reach-relays-check-connection = Релеји нису доступни. Провери интернет везу и покушај поново.

core-network-valid-server-address = То није исправна адреса сервера.

core-network-enter-b32-i2p-address = Унеси .b32.i2p адресу.

core-network-enter-onion-address = Унеси .onion адресу.

core-network-addresses-supported-yet = { $kind } адресе још нису подржане.

core-network-already-running = Мрежа је већ покренута.

core-network-add-up-8-outproxies = Можеш да додаш највише 8 излазних проксија.

core-network-enter-name-up-32 = Унеси назив до 32 знака.

core-network-enter-b32-i2p-i2p = Унеси .b32.i2p или .i2p адресу.

core-network-outproxy-already-list = Овај излазни прокси је већ на листи.

core-network-keep-one-outproxy-turn = Остави укључен бар један излазни прокси или укључи „Само I2P”.

core-network-save-applies-until-vector = Ово није сачувано. Важи док се Vector поново не покрене.


core-network-vector-still-connecting = Vector се још повезује.

core-network-still-connecting = { $network } се још повезује.

core-network-cant-reach-tor = Tor није доступан на 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Овај I2P назив није у адресару твог рутера. Користи његову .b32.i2p адресу.

core-network-i2p-address-online-right = Ова I2P адреса тренутно није на мрежи.

core-network-outproxy-reach-server = Овај сервер није доступан преко излазног проксија { $name }.

core-network-no-outproxy-here-allows = Ниједан излазни прокси овде не дозвољава порт { $port }.

core-network-timed-out = Време је истекло.

core-network-use-wss-ws-i2p = Користи wss://, а за .i2p или .onion адресе ws://.

core-network-relay-url-must-include = URL релеја мора да садржи адресу сервера

core-network-server-only-reachable-over = Овај сервер је доступан само преко мреже { $network }.

core-network-vector-reach-addresses-yet = Vector још не може да приступи { $network } адресама.

core-network-i2p-only-server-off = Укључена је опција „Само I2P”, па је овај сервер искључен.

core-network-i2p-reach-bare-ip = I2P не може да приступи обичној IP адреси.

core-network-local-addresses-reachable-over = Локалне адресе нису доступне преко мреже I2P.

core-network-blocked = Блокирано: { $detail }

core-network-inside = Унутар мреже { $network }

core-network-through-onion-address = Преко своје onion адресе
core-network-through-i2p-address = Преко своје I2P адресе

core-network-through-tor = Преко мреже Tor

core-network-through-outproxy = Преко излазног проксија { $name }

core-network-through-an-outproxy = Преко излазног проксија

core-network-build-include = Ова верзија не подржава { $network }.

core-network-look-up-i2p-only = Провера није могућа у режиму „Само I2P”.

core-network-relay-no-onion-address = За овај релеј није наведена onion адреса.
core-network-relay-no-i2p-address = За овај релеј није наведена I2P адреса.

core-network-relay-onion-address = За овај релеј је наведена onion адреса.
core-network-relay-i2p-address = За овај релеј је наведена I2P адреса.

core-network-checked-serves = Проверено. Води на { $host }.

core-network-address-serve-vector-use = Ова адреса не води на { $host }. Vector је неће користити.

core-network-connect-check-address = Повежи се на мрежу { $network } да провериш ову адресу.

core-network-server-no-onion-address = Овај сервер још нема onion адресу.
core-network-server-no-i2p-address = Овај сервер још нема I2P адресу.

core-network-cancelled = Отказано.

core-wallpaper-image-too-large-mb = Слика је превелика ({ $size } MB). Позадина може да има највише { $max } MB.

core-wallpaper-wallpapers-must-image-files = Позадина мора да буде слика.

core-wallpaper-svg-too-complex-use = Тај SVG је превише сложен за позадину.

core-wallpaper-no-wallpaper-preview-publish = Нема прегледа позадине за објављивање. Прво изабери слику.

core-wallpaper-upload-failed = Отпремање позадине није успело: { $error }

core-wallpaper-send-wallpaper-check-relays = Позадина није послата. Провери да ли су доступни релеји које делиш са овим контактом, па покушај поново. ({ $error })

core-wallpaper-download-failed = Преузимање позадине није успело: { $error }

core-wallpaper-remove-wallpaper-check-relays = Позадина није уклоњена. Провери да ли су доступни релеји које делиш са овим контактом, па покушај поново. ({ $error })

core-permission-read-clipboard = Читање клипборда

core-permission-write-clipboard = Копирање у клипборд

core-permission-autoplay-media = Аутоматско пуштање медија

core-permission-screen-capture = Снимање екрана

core-permission-midi-devices = MIDI уређаји

core-permission-keep-screen = Екран стално укључен

core-permission-speaker-selection = Избор звучника

core-permission-light-sensor = Сензор светла

core-permission-access-microphone-voice-chat = Приступ микрофону за гласовно ћаскање или снимање

core-permission-access-camera-video-calls = Приступ камери за видео-позиве или фотографије

core-permission-access-device-location = Приступ локацији уређаја

core-permission-read-text-from-clipboard = Читање текста из клипборда

core-permission-copy-text-clipboard = Копирање текста у клипборд

core-permission-enter-fullscreen-mode = Прелазак на цео екран

core-permission-automatically-play-audio-video = Аутоматско пуштање звука и видеа

core-permission-capture-screen-window = Снимање екрана или прозора

core-permission-connect-midi-instruments-controllers = Повезивање са MIDI инструментима и контролерима

core-permission-play-video-floating-window = Пуштање видеа у плутајућем прозору

core-permission-prevent-screen-from-sleeping = Спречавање гашења екрана

core-permission-choose-which-speaker-use = Избор звучника за репродукцију звука

core-permission-detect-device-acceleration-movement = Праћење убрзања и кретања уређаја

core-permission-detect-device-rotation-orientation = Праћење ротације и положаја уређаја

core-permission-access-compass-magnetic-field = Приступ подацима компаса и магнетног поља

core-permission-detect-ambient-light-levels = Мерење осветљења околине

core-permission-connect-bluetooth-devices = Повезивање са Bluetooth уређајима

core-permission-camera = Камера

core-permission-location = Локација

core-permission-fullscreen = Цео екран

core-permission-accelerometer = Акцелерометар

core-permission-gyroscope = Жироскоп

core-permission-magnetometer = Магнетометар

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Ставка задржава свој ID апликације

core-miniapp-only-publisher-edit-listing = Ову ставку може да мења само онај ко ју је објавио

core-miniapp-realtime-unavailable = Веза у реалном времену није доступна: { $error }

core-miniapp-not-community-channel = Ово није канал заједнице

core-miniapp-invalid-mini-app = Неисправна мини-апликација: { $error }

core-miniapp-invalid-manifest-too-large = Неисправан манифест: превелик је

core-miniapp-invalid-manifest = Неисправан манифест: { $error }

core-search-prepare-failed = Припрема претраге није успела: { $error }

core-search-query-failed = Претрага није успела: { $error }
core-signer-not-answering = Потписник не одговара. Провери да ли је отворен и на мрежи.
core-signer-undecided = Потписник није на време добио одговор. Одобри захтев у њему, па покушај поново.
core-signer-relays-unreachable = Ниједан релеј потписника није доступан. Провери везу.
core-signer-declined = Потписник је одбио захтев.
core-signer-dismissed = Потписник је затворен пре него што је одговорио.
core-signer-needs-foreground = Потписнику треба твоје одобрење. Отвори Vector и покушај поново.
core-signer-missing = Апликација потписника више није инсталирана. Инсталирај је поново, па покушај опет.

core-dm-already-holds-pins = Ово ћаскање већ има { $max } закачених порука. Прво откачи неку.
