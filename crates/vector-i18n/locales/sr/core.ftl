core-upload-stalled-accepted-nothing-bytes = Отпремање је застало: { $server } није прихватио ништа { $seconds }s (послато { $sent } од { $total } бајтова)
core-upload-stalled-received-all-bytes = Отпремање је застало: { $server } је примио свих { $total } бајтова, али није одговорио за { $seconds }s
core-upload-request-failed = Захтев за отпремање није успео: { $error }
core-upload-no-upload-attempts-were = Није било покушаја отпремања
core-upload-accepted-upload-but-blob = { $server } је прихватио отпремање, али се blob не може преузети
core-upload-no-media-server-configured = Медијски сервер није подешен.
core-upload-accept-files = { $host } не прихвата датотеке типа { $kind }.
core-upload-refused-files-before = { $host } је раније одбио датотеке од { $size }.
core-upload-today-upload-allowance-used = Данашња квота отпремања од { $limit } на { $host } је искоришћена (отпремљено до сада: { $used }). Ресетује се у поноћ по UTC.
core-upload-today-s-upload-allowance-on-is = Данашња квота отпремања на { $host } је искоришћена. Ресетује се у поноћ по UTC.
core-upload-storage-full-delete-some = Твој простор на { $host } је пун ({ $used } од { $limit }). Обриши неке датотеке тамо или користи други сервер.
core-upload-storage-full = Твој простор на { $host } је пун.
core-upload-allows-files-up-account = { $host } дозвољава датотеке до { $limit } за твој налог.
core-upload-accept-file-large = { $host } неће прихватити овако велику датотеку.
core-upload-accept-kind-file = { $host } не прихвата ову врсту датотеке.
core-upload-only-takes-uploads-from = { $host } прихвата отпремања само од Vector налога које препознаје. { $detail }
core-upload-rate-limiting-try-again = { $host } те ограничава; покушај поново за { $seconds }s.
core-upload-is-rate-limiting-you-try-again = { $host } те ограничава; покушај поново ускоро.
core-upload-out-space = { $host } нема више простора.
core-upload-blocked-file = { $host } је блокирао ову датотеку.
core-upload-vector-checking-time-relays = Vector проверава време са твојим релејима; покушај поново за тренутак.
core-upload-turn-decentralised-clock-settings = Укључи „Децентрализован сат“ у подешавањима или подеси да се сат овог уређаја сам ажурира.
core-upload-rejected-upload-signature-timestamp = { $host } је одбио временску ознаку потписа отпремања — сат овог уређаја можда није тачан.
core-upload-rejected-upload-authorization = { $host } је одбио овлашћење за отпремање ({ $detail }).
core-upload-hit-internal-error = { $host } је наишао на интерну грешку.
core-upload-refused-vector-upload-signature = { $host } је одбио Vector-ов потпис отпремања ({ $detail }).
core-upload-having-trouble-http = { $host } има проблема (HTTP { $status }).
core-upload-request-failed-short = Захтев за отпремање није успео
core-upload-cancelled = Отпремање је отказано
core-upload-stalled = Отпремање је застало
core-upload-stopped-accepting-file-mid = { $host } је престао да прихвата датотеку усред отпремања.
core-upload-could-not-reached = До { $host } није могуће доћи.
core-upload-altered-file-instead-storing = { $host } је изменио датотеку уместо да је сачува.
core-upload-no-media-server-is-configured-add = Медијски сервер није подешен. Додај један у Подешавања → Мрежа.
core-upload-no-media-server-accepted = Ниједан медијски сервер није прихватио датотеку:
core-upload-i2p-only-media-servers = Укључено је „Само I2P“, па су твоји медијски сервери искључени.
core-upload-take-uploads-from-account = { $host } неће прихватати отпремања са овог налога.
core-upload-allows-files-up = { $host } дозвољава датотеке до { $bytes }.
core-upload-invalid-server-url = Неисправан URL сервера: { $error }
core-upload-clock-slow = { $host } каже да сат овог уређаја касни око { $span }. { $hint }
core-upload-clock-fast = { $host } каже да сат овог уређаја жури око { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } секунда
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

core-media-server-url-cannot-empty = URL не може бити празан
core-media-server-url-must-use-https = URL мора да користи https:// или http://
core-media-server-url-must-include-host = URL мора да садржи хост
core-media-server-invalid-url = Неисправан URL: { $error }

core-reaction-message-reached-reaction-limit = Ова порука је достигла ограничење реакција
core-reaction-used-all-new-reactions = Искористио(ла) си све нове реакције на овој поруци

core-call-calls-not-available = Позиви нису доступни
core-call-voice-available-platform-yet = Глас још није доступан на овој платформи
core-call-not-available-platform = Није доступно на овој платформи
core-call-not-valid-npub = Није исправан npub
core-call-leave-voice-channel-first = Прво напусти гласовни канал
core-call-already-call = Већ си у позиву
core-call-no-incoming-call-accept = Нема долазног позива за прихватање
core-call-no-call = Нема позива
core-call-they-cannot-receive-video = Не могу да приме видео
core-call-screen-recording-off-vector = Снимање екрана је искључено за Vector у системским подешавањима

core-voice-not-call = Није у овом позиву
core-voice-unavailable = Глас није доступан: { $error }
core-voice-end-call-first = Прво прекини свој позив
core-voice-channel = Ово није гласовни канал
core-voice-channel-key-hasn-arrived = Кључ овог канала још није стигао
core-voice-connect-channel = Не можеш да се повежеш на овај канал
core-voice-share-video-channel = Не можеш да делиш видео у овом каналу
core-voice-not-in-that-call = Није у том позиву
core-voice-moderator-muted-call = Модератор те је утишао у овом позиву
core-voice-moderator-deafened-call = Модератор те је заглушио у овом позиву
core-voice-video-ready-call-yet = Видео још није спреман у овом позиву
core-voice-they-share-video-here = Не могу овде да деле видео
core-voice-no-such-channel = Нема таквог канала

core-preset-one-message = { $count ->
    [one] { $count } поготак
    [few] { $count } погодака
   *[other] { $count } погодака
} у једној поруци
core-preset-window = { $count ->
    [one] { $count } поготак
    [few] { $count } погодака
   *[other] { $count } погодака
} у интервалу
core-preset-trips = Активира се на { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } реч
    [few] { $count } речи
   *[other] { $count } речи
} на листи, поклапају се као целе речи осим ако их не обавијеш знаком *.
core-preset-link-domains = Домени веза
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } домен
    [few] { $count } домена
   *[other] { $count } домена
} блокирано, укључујући поддомене.
core-preset-same-message-repeated = Иста порука се понавља
core-preset-one-account-posting-same = Један налог објављује исто изнова и изнова у року од { $minutes ->
    [one] { $minutes } минута
    [few] { $minutes } минута
   *[other] { $minutes } минута
}. Велика и мала слова, интерпункција и цифре се занемарују, па њихова промена не помаже.
core-preset-one-account-posting-the-same-thing = Један налог објављује исто изнова и изнова. Велика и мала слова, интерпункција и цифре се занемарују, па њихова промена не помаже.
core-preset-posting-too-fast = Пребрзо објављивање
core-preset-one-account-messages-counted = Поруке једног налога се броје у било којих { $seconds ->
    [one] { $seconds } секунди
    [few] { $seconds } секунди
   *[other] { $seconds } секунди
}, шта год да кажу.
core-preset-mass-tagging = Масовно означавање
core-preset-how-many-distinct-people = Колико РАЗЛИЧИТИХ људи једна порука помиње. Означавање исте особе више пута броји се једном.
core-preset-many-accounts-one-line = Много налога, један ред
core-preset-more-separate-accounts-posting = { $count } или више одвојених налога објављује исти ред у исто време. Облик рејда.
core-preset-join-flood = Поплава придруживања
core-preset-more-joins-within-minutes = { $count } или више придруживања у року од { $minutes ->
    [one] { $minutes } минута
    [few] { $minutes } минута
   *[other] { $minutes } минута
}.
core-preset-new-account = Нов налог
core-preset-joined-less-than-hours = Придружио(ла) се пре мање од { $hours ->
    [one] { $hours } сата
    [few] { $hours } сата
   *[other] { $hours } сати
}.
core-preset-barely-posted = Једва да је објављивао(ла)
core-preset-posted-most = Објавио(ла) је највише { $count ->
    [one] { $count } поруку
    [few] { $count } поруке
   *[other] { $count } порука
}.
core-preset-someone-posts-word-from = Неко објави реч са твоје листе.
core-preset-words-catch = Речи за хватање
core-preset-one-per-line-use = По једна у реду. Користи *реч* да се поклапа унутар дужих речи.
core-preset-someone-posts-link-domain = Неко објави везу ка домену са твоје листе.
core-preset-domains-block = Домени за блокирање
core-preset-one-per-line-matches = По један у реду. Поклапа домен и његове поддомене.
core-preset-one-account-posting-same-thing-over-over = Један налог објављује исто изнова и изнова у року од пола сата. Велика и мала слова, интерпункција и цифре се занемарују, па њихова промена не помаже.
core-preset-one-message-naming-crowd = Једна порука која помиње гомилу. Броји различите људе, па двадесет позива једној особи значи једна особа — досадно, али није рејд.
core-preset-one-account-posting-faster = Један налог објављује брже него што човек разумно куца, шта год да говори. Хвата спамера који мења текст тачно толико да сваки пут изгледа другачије.
core-preset-over-how-many-seconds = У колико секунди
core-preset-span-counts-within-10 = Интервал у којем се броји. 10 хвата налет; 60 хвата дуготрајну поплаву.
core-preset-separate-accounts-posting-same = Одвојени налози који објављују исти ред у исто време. Облик рејда.
core-preset-vector-defaults = Vector-ове подразумеване
core-preset-raid-detection-running-here = Откривање рејдова, које овде већ ради. Отвори да прочиташ свако правило или сачувај своју верзију.
core-preset-swarm-fresh-accounts-posting = Рој нових налога објављује један ред
core-preset-built-anti-raid-policy = Уграђена политика против рејдова: проактивно открива рејдове и упозорава те листом осумњичених за брзо поступање.
core-preset-what-these-rules-do = Шта ова правила раде
core-preset-every-rule-runs-here = Свако правило које овде ради, по редоследу.
core-preset-how-much-takes-trip = Колико је потребно да се правило активира и колико је резултат поуздан.
core-preset-scam-links = Преварантске везе
core-preset-blocks-link-shorteners-redirectors = Блокира скраћиваче веза и преусмериваче иза којих се скривају преваре.
core-preset-claim-airdrop-bit-ly = Преузми свој airdrop на bit.ly/…
core-preset-only-catches-shorteners-bundled = Хвата само скраћиваче са уграђене листе, плус сваки домен који додаш.
core-preset-also-block-these-domains = Блокирај и ове домене
core-preset-one-per-line-bundled = По један у реду. Уграђена листа скраћивача је увек укључена.
core-preset-never-flag-these-domains = Никад не означавај ове домене
core-preset-own-links-docs-anything = Твоје везе, документација, све чему верујеш.
core-preset-no-spam = Без спама
core-preset-same-message-over-over = Иста порука изнова и изнова, са једног или више налога.
core-preset-same-pitch-twelve-times = Иста понуда, дванаест пута
core-preset-counts-shapes-not-words = Броји облике, а не речи: промена великих и малих слова, интерпункције или цифара не помаже спамеру.
core-preset-word-filter = Филтер речи
core-preset-any-list-words-choose = Било која листа речи по твом избору, са изузецима по каналу.
core-preset-spoilers-slurs-scam-phrase = Спојлери, погрдне речи или фраза из преваре
core-preset-whole-words-default-filtering = Подразумевано целе речи, па филтрирање речи „art“ не дира „start“.
core-preset-allowed-these-channels = Дозвољено у овим каналима
core-preset-filter-ignores-these-channels = Филтер потпуно игнорише ове канале.
core-preset-mass-tagging-name = Масовно означавање
core-preset-one-message-names-crowd = Једна порука која помиње гомилу, а не особу.
core-preset-post-tagging-twelve-people = Објава која означава дванаест људи одједном
core-preset-counts-distinct-people-per = Броји различите људе по поруци: двадесет позива једној особи рачуна се као један, јер то и јесте.
core-preset-announcement-channels-where-tagging = Канали за објаве где је означавање свих сврха.
core-preset-rate-limit = Ограничење брзине
core-preset-too-many-messages-too = Превише порука пребрзо са једног налога, шта год да кажу.
core-preset-twelve-messages-ten-seconds = Дванаест порука за десет секунди
core-preset-counts-messages-not-content = Броји поруке, а не садржај: брз куцач у живом каналу може да га активира, па прегледај пре укључивања.
core-preset-start-from-scratch = Почни од нуле
core-preset-empty-policy-name-add = Празна политика. Дај јој име, додај правила која желиш и прегледај пре него што било шта почне да ради.
core-preset-whatever-community-actually-needs = Шта год овој заједници стварно треба
core-preset-policy-no-rules-catches = Политика без правила не хвата ништа, а преглед ће ти то рећи.
core-preset-policy-name = Назив политике
core-preset-what-will-see-list = Оно што ћеш видети на листи.
core-preset-add-many-like-any = Додај колико хоћеш. Свако од њих може самостално да осуди.
core-preset-these-channels-ignored-entirely = Ови канали су потпуно игнорисани.
core-preset-new-policy = Нова политика
core-preset-words = Речи
core-preset-patterns = Обрасци
core-preset-rules = Правила
core-preset-expressions = { $count ->
    [one] { $count } израз
    [few] { $count } израза
   *[other] { $count } израза
} се упоређује са сваком поруком.
core-preset-hits = { $count ->
    [one] { $count } поготак
    [few] { $count } погодака
   *[other] { $count } погодака
}
core-preset-then = { $first }, затим { $next }

core-policy-posted-same-message-other = Објавио(ла) исту поруку као још { $count ->
    [one] { $count } члан
    [few] { $count } члана
   *[other] { $count } чланова
} — „{ $quoted }“
core-policy-joined-burst = Придружио(ла) се у налету од { $count }
core-policy-barely-posted = Једва да је објављивао(ла)
core-policy-repeated-one-message-times = Поновио(ла) једну поруку { $count ->
    [one] једном
    [few] { $count } пута
   *[other] { $count } пута
}
core-policy-posted-flagged-link = Објавио(ла) { $count ->
    [one] { $count } означену везу
    [few] { $count } означене везе
   *[other] { $count } означених веза
}
core-policy-posted-flagged-link-s = Објавио(ла) { $count ->
    [one] { $count } означену везу
    [few] { $count } означене везе
   *[other] { $count } означених веза
}: { $domains }
core-policy-used-time = Користио(ла) { $name } { $count ->
    [one] (једном)
    [few] ({ $count } пута)
   *[other] ({ $count } пута)
}
core-policy-matched-rule = Поклопило се правило { $rule }
core-policy-long-standing-member = Дугогодишњи члан
core-policy-sent-messages = Послао(ла) { $count ->
    [one] { $count } поруку
    [few] { $count } поруке
   *[other] { $count } порука
} за { $seconds }s

core-raid-community-owner = Власник заједнице
core-raid-holds-role = Има улогу
core-raid-posted-same-message-other = Објавио(ла) исту поруку као још { $count ->
    [one] { $count } члан
    [few] { $count } члана
   *[other] { $count } чланова
}
core-raid-joined-last-24h = Придружио(ла) се у последња 24 сата
core-raid-never-posted = Никад није објављивао(ла)
core-raid-only-message = Само { $count ->
    [one] { $count } порука
    [few] { $count } поруке
   *[other] { $count } порука
}
core-raid-repeats-one-message = Понавља једну поруку
core-raid-long-standing-active-member = Дугогодишњи, активан члан
core-raid-varied-conversation-history = Разнолика историја разговора

core-community-svg-supported-community-icons = SVG није подржан за иконе или банере заједнице
core-community-relay-stopped-answering = Релеј је престао да одговара
core-community-still-connecting-wait-moment = { $network } се још повезује. Сачекај тренутак и покушај поново.
core-community-none-community-relays-reachable = Ниједан релеј ове заједнице није доступан преко: { $network }.
core-community-no-relay-accepted-event = Ниједан релеј није прихватио догађај
core-community-no-relay-accepted-the-event-within = Ниједан релеј није прихватио догађај у року од { $seconds }s
core-community-only-community-staff-hold = Само особље заједнице држи кључ за писање ове заједнице; замоли администратора да поново пошаље твоје унапређење
core-community-already-invite-link-labeled = Већ имаш везу позивнице са ознаком „{ $label }“. Изабери другу ознаку.
core-community-needs-permission = „{ $action }“ захтева дозволу „{ $permission }“
core-community-category-needs-name = Категорија мора да има назив
core-community-holds-most-categories = Заједница може да има највише { $max } категорија
core-community-no-room-another-category = Нема места за још једну категорију
core-community-no-room-between-those = Нема места између тих категорија
core-community-no-room-between-those-channels = Нема места између тих канала
core-community-category-sets-own-permissions = Ова категорија поставља сопствене дозволе, па канал у њој преко њих захтева „Управљање улогама“
core-community-duplicate-private-channel-read = Не можеш да дуплираш приватни канал који не можеш да читаш
core-community-channel-permissions-set-above = Овај канал има дозволе постављене изнад твојих улога, па га може дуплирати само неко изнад тебе
core-community-channel-made-but-not = Канал је направљен, али није све копирано на њега: { $error }
core-community-no-room-order-these = Нема места да се ови поређају
core-community-making-channel-private-needs = Да би канал постао приватан, заједница мора бити на новим улогама
core-community-only-edit-private-channel = Можеш да уређујеш само приватни канал који можеш да читаш
core-community-channel-public-every-member = Канал је јаван: сваки члан га већ чита
core-community-channel-is-public-every-member-already = Канал је јаван — сваки члан га већ чита
core-community-not-authorized-manage-channel = Немаш овлашћење да управљаш приступом овом каналу
core-community-channel-no-permission-less = Канал нема улогу приступа без дозвола коју може да додели
core-community-channel-public-there-no = Канал је јаван — нема приступа који би се опозвао
core-community-owner-supreme-cannot-removed = Власник је највиши и не може бити уклоњен
core-community-channel-access-role-not = Улога приступа овог канала још није примењена — покушај поново када је контролна раван послужи
core-community-we-hold-no-key = Немамо кључ за овај канал, па не можемо да га заменимо
core-community-roster-read-whole-no = Списак чланова није могао да се прочита у целини, па још ниједан канал није замењен
core-community-the-roster-couldn-t-be-read = Списак чланова није могао да се прочита у целини, па још ниједан канал није замењен; покушавам поново при следећем праћењу
core-community-too-many-invite-links = Превише веза позивница за синхронизацију: прво опозови неке или их пусти да истекну
core-community-private-channel-key-not = Кључ овог приватног канала још није стигао
core-community-copy-invite-list-read = Копија твоје листе позивница није могла да се прочита, па није преписана: { $error }
core-community-channel-pins-sealed-under = Закачене поруке овог канала су запечаћене кључем који не држиш; закачивање би их обрисало
core-community-channel-already-holds-pins = Овај канал већ има { $max } закачених порука; прво откачи једну
core-community-message-not-found-device = Порука није пронађена у историји овог уређаја
core-community-message-wrap-no-longer = Омотач поруке више не служе релеји ове заједнице
core-community-message-from-key-epoch = Та порука је из епохе кључа коју овај уређај више не држи
core-community-message-seal-form-cannot = Овај облик печата поруке не може да се закачи
core-community-message-proof-did-not = Доказ ове поруке није прошао верификацију
core-community-message-from-root-epoch = Та порука је из коренске епохе коју овај уређај више не држи
core-community-no-invite-list-found = Није пронађена листа позивница из које би се опозвало
core-community-control-plane-read-whole = Контролна раван није могла да се прочита у целини
core-community-invite-expired = Ова позивница је истекла
core-community-invite-link-been-revoked = Ова веза позивнице је опозвана
core-community-invite-bundle-not-found = Пакет позивнице није пронађен на релејима
core-community-timed-out-here-until = Ућуткан(а) си овде до { $time }
core-community-not-authorized-kick-member = Немаш овлашћење да избациш овог члана
core-community-only-time-out-members = Можеш да ућуткаш само чланове испод тебе, уз „Ућуткавање чланова“
core-community-nickname-hold-line-breaks = Надимак не може да садржи прелом реда или контролне знакове
core-community-nickname-most-characters = Надимак може имати највише { $max } знакова
core-community-change-nickname-here = Не можеш овде да промениш свој надимак
core-community-only-change-nicknames-members = Можеш да мењаш надимке само чланова испод тебе, уз „Управљање надимцима“
core-community-do-not-outrank-member = Ниси виши рангом од овог члана
core-community-rescuing-stranded-members-requires = Спасавање заглављених чланова захтева овлашћење за замену кључева (власник или BAN)
core-community-rescue-requires-split-community = Спасавање захтева подељену заједницу (не држи се контролни јавни кључ)
core-community-dissolved-accepts-no-new = Ова заједница је распуштена — не прихвата нове акције модерације
core-community-hide-message-channel = Не можеш да сакријеш ту поруку у овом каналу
core-community-only-owner-dissolve-community = Само власник може да распусти заједницу
core-community-been-dissolved-cannot-founded = Ова заједница је распуштена; не може поново да се оснује
core-community-founding-requires-ban-permission = Поновно оснивање захтева дозволу BAN и виши ранг од сваког уклоњеног члана
core-community-control-plane-too-deep = Контролна раван заједнице је сада предубока да би се прочитала у целини; поновно оснивање је заустављено да ниједан члан не остане иза.
core-community-do-member = Не можеш то да урадиш овом члану
core-community-move-them-voice-channel = Премести га у гласовни канал
core-community-banned-from-community = Забрањен ти је приступ овој заједници
core-community-fragment-would-not-open = Један фрагмент није хтео да се отвори и можда је најновија копија — одбијам да пишем
core-community-no-relay-we-write = Ниједан релеј на који пишемо није одговорио на читање
core-community-hold-fragments-refusing-rewrite = Држим { $count } од { $total } фрагмената — одбијам да препишем скуп који нисмо у потпуности прочитали
core-community-tombstone-published-but-relays = Надгробни запис је објављен, али није на релејима
core-community-admin-rights-synced-device = Твоја администраторска права још нису синхронизована на овом уређају — поново отвори заједницу и покушај опет
core-community-founded-mid-action-epoch = Заједница је поново основана усред акције (епоха { $old } -> { $new }); покушај поново
core-community-hold-community-staff-write = Не држиш кључ за писање особља ове заједнице, па још не можеш да унапређујеш у особље
core-community-held-staff-write-key = Кључ за писање особља ове заједнице је оштећен; поново синхронизуј пре унапређења
core-community-only-community-owner-grant = Само власник заједнице може да додели @admin
core-community-only-community-owner-revoke = Само власник заједнице може да опозове @admin
core-community-managing-roles-needs-manage = Управљање улогама захтева дозволу „Управљање улогама“
core-community-role-current-state-could = Тренутно стање ове улоге није могло да се преузме; покушај поново када релеји послуже контролну раван
core-community-holds-most-roles = Заједница може да има највише { $max } улога
core-community-there-no-room-beneath = Нема места испод твоје улоге за нову; прво преуреди улоге
core-community-give-role-permissions-hold = Не можеш да даш улози дозволе које немаш
core-community-only-edit-roles-beneath = Можеш да уређујеш само улоге испод своје
core-community-role-channel-changed-once = Канал улоге не може да се промени након што је направљена
core-community-move-permissions-hold = Не можеш да преместиш „{ $role }“: има дозволе које немаш
core-community-still-uses-legacy-roster = Ова заједница и даље користи стари списак чланова
core-community-roles-read-try-again = Улоге заједнице нису могле да се прочитају; покушај поново
core-community-no-room-left-bottom = Нема више места на дну; прво преуреди улоге
core-community-only-move-roles-beneath = Можеш да премешташ само улоге испод своје, на место испод своје
core-community-no-room-between-those-roles-move = Нема места између тих улога; прво помери суседну
core-community-moving-there-would-take = Премештањем „{ $role }“ тамо одузело би се члановима којима не можеш да је даш
core-community-only-delete-roles-beneath = Можеш да бришеш само улоге испод своје
core-community-give-everyone-permissions-hold = Не можеш да даш свима дозволе које немаш
core-community-only-channel-permissions-set = По каналу могу да се постављају само дозволе канала
core-community-no-such-channel-category = Нема таквог канала или категорије
core-community-owner-holds-every-permission = Власник има сваку дозволу свуда
core-community-only-set-permissions-hold = Можеш да постављаш само дозволе које имаш, за улоге и чланове испод себе
core-community-syncing-swaps-permissions-set = Синхронизација мења дозволе које не можеш да поставиш; замоли некога ко може
core-community-change-who-see-private = Не можеш да мењаш ко може да види овај приватни канал: ни ти немаш приступ њему.
core-community-device-hold-channel-key = Овај уређај не држи кључ тог канала
core-community-active-signer-account = Активни потписник није овај налог
core-community-roster-read-whole-no-key-delivered = Списак чланова није могао да се прочита у целини; ниједан кључ није испоручен
core-community-only-owner-moves-community = Само власник преводи заједницу на нове улоге
core-community-already-uses-new-roles = Ова заједница већ користи нове улоге
core-community-moves-new-roles-most = Заједница прелази на нове улоге са највише { $max } канала
core-community-too-many-roles-carry = Превише улога за пренос
core-community-the-control-plane-couldn-t-be = Контролна раван није могла да се прочита у целини; ништа није промењено
core-community-member-holds-permissions-their = Овај члан има дозволе које ти немаш, па његове одлуке не могу да се задрже; замоли некога ко их има
core-community-member-decided-more-than = Овај члан је одлучио више него што један запис може да задржи; ништа није промењено
core-community-member-earlier-record-being = Ранији запис овог члана се не служи; ништа није промењено, покушај ускоро поново
core-community-only-owner-sets-owner = Само власник поставља улоге власника
core-community-owner-holds-roles-only = Власник има улоге само на новим улогама
core-community-only-change-roles-members = Можеш да мењаш улоге само чланова испод себе
core-community-grant-beneath-own-role = Не можеш да доделиш „{ $role }“: није испод твоје улоге
core-community-remove-beneath-own-role = Не можеш да уклониш „{ $role }“: није испод твоје улоге
core-community-member-holds-most-roles = Члан може да има највише { $max } улога
core-community-give-opens-access-someone = Не можеш да даш „{ $what }“: отвара { $channels } којима немаш приступ. Неко са приступом то мора да уради, или прво набави приступ.
core-community-member-current-grant-could = Тренутна додела овог члана није могла да се преузме; покушај поново када релеји послуже контролну раван
core-community-editing-banlist-needs-ban = Уређивање листе забрана захтева дозволу BAN
core-community-you-do-not-outrank-a-member = Ниси виши рангом од члана на кога се ова забрана односи
core-community-private-channel-details-sealed = Детаљи овог приватног канала су запечаћени кључем који овом уређају недостаје
core-community-history-read-full-try = Историја ове заједнице није могла да се прочита у целини; покушај поново за тренутак

core-move-relay-address = { $address } није адреса релеја
core-move-community-needs-least-one = Заједница мора да има бар један релеј
core-move-community-lists-most-relays = Заједница може да наведе највише { $max } релеја
core-move-answer = { $relay } није одговорио
core-move-account-changed-during-move = Налог је промењен током премештања
core-move-accept-which-concord-community = { $relay } не прихвата „{ $what }“, што Concord заједница захтева, па ништа није промењено. Одговор: { $error }
core-move-rate-limiting-check-relay = Ограничавао је проверу, а релеј који одбацује оно што прихвати под оптерећењем изгубио би објаве ове заједнице када је заузет.
core-move-said-saved-test-but = { $relay } је рекао да је сачувао пробни „{ $what }“, али га не враћа, па ништа није промењено.{ $load }
core-move-only-reached-over-device = До { $relay } може да се дође само преко: { $kind }, а овај уређај тренутно не користи { $kind }, па није могао да се провери и ништа није промењено.
core-move-checking = Проверавам { $relay }
core-move-checking-relays = Проверавам { $count ->
    [one] { $count } релеј
    [few] { $count } релеја
   *[other] { $count } релеја
}
core-move-copying-message-history-far = Копирам историју порука (до сада: { $count })
core-move-refused-some-message-history = { $relay } је одбио део историје порука ({ $error })
core-move-catching-up-anything-posted = Ажурирам све што је у међувремену објављено
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } историја канала није могла
    [few] { $count } историје канала нису могле
   *[other] { $count } историја канала није могло
} да се прочита у целини са старих релеја, па неке старе објаве можда недостају на новим
core-move-reading-community-from-relays = Читам заједницу са њених релеја
core-move-none-relays-could-read = Ниједан њен релеј није могао да се прочита
core-move-read-end = { $relay } није могао да се прочита до краја
core-move-read-whole = Није могло да се прочита у целини
core-move-community-rules-read-full = Правила ове заједнице нису могла да се прочитају у целини ({ $error }), па ништа није промењено.
core-move-parts-community-history-read = { $count ->
    [one] { $count } део историје заједнице није могао
    [few] { $count } дела историје заједнице нису могла
   *[other] { $count } делова историје заједнице није могло
} да се прочита у целини са њених старих релеја
core-move-copying-community-structure = Копирам структуру заједнице
core-move-accept-all-community-events = { $relay } није прихватио све догађаје заједнице, па ништа није промењено. Одговор: { $error }
core-move-confirming-holds = Потврђујем да { $relay } то држи
core-move-accepted-community-events-but = { $relay } је прихватио догађаје заједнице, али их све не враћа, па ништа није промењено.
core-move-announcing-move = Објављујем премештање
core-move-community-no-longer-held = Ова заједница се више не држи
core-move-community-relays-changed-while = Релеји заједнице су се променили док је ово премештање трајало, па ништа није објављено; покушај поново
core-move-none-current-relays-took = Ниједан тренутни релеј није примио објаву, па чланови не би сазнали за премештање и ништа није промењено ({ $error })
core-move-take-announcement = { $relay } није примио објаву ({ $error })
core-move-updating-community-list = Ажурирам твоју листу заједница

core-channel-join-calls-channel = Не можеш да се придружиш позивима у овом каналу
core-channel-only-channel-writers-post = Овде могу да објављују само они који могу да пишу у овом каналу

core-crypto-account-changed-before-write = Налог је промењен пре овог уписа; његов кључ више није откључан
core-crypto-decryption-failed-wrong-key = Дешифровање није успело (погрешан кључ или оштећени подаци)
core-crypto-account-key-derivation-from = Извођење кључа овог налога потиче из новијег Vector-а; ажурирај да га откључаш
core-crypto-account-key-derivation-record = Запис извођења кључа овог налога је оштећен
core-crypto-account-encryption-changed-while = Шифровање овог налога се променило током откључавања; поново унеси свој PIN
core-crypto-incorrect-password = Нетачна лозинка
core-crypto-encryption-failed = Шифровање није успело: { $error }
core-crypto-file-too-large-encrypt = Датотека је превелика за шифровање као један прилог (преко 64 GiB)
core-crypto-refusing-download-name-outside = Одбијам назив преузимања изван фолдера за преузимање
core-crypto-file-changed-while-being = Датотека је промењена док је слата. Приложи је поново да је пошаљеш.

core-delete-account-changed-before-deletion = Налог је промењен пре него што је брисање потписано

core-emoji-pack-not-found-any = Пакет није пронађен ни на једном релеју
core-emoji-equip-most-packs-remove = Можеш да користиш највише { $max } пакета. Уклони један да додаш други.
core-emoji-pack-hold-most-emojis = Пакет може да садржи највише { $max } емоџија.
core-emoji-cannot-delete-pack-own = Не можеш да обришеш пакет који није твој
core-emoji-account-swapped-during-reorder = Налог је замењен током преуређивања — прекинуто

core-send-too-large-send-once = Превелико за слање: { $size } када је шифровано, релеји примају највише 64 KB
core-send-read-file = Датотека није могла да се прочита: { $error }
core-send-upload-failed = Отпремање није успело:
core-send-upload-failed-error = Отпремање није успело: { $error }
core-send-no-relay-accepted-message = Ниједан релеј није прихватио поруку.
core-send-failed-send-dm-after = Слање директне поруке није успело након { $max } покушаја (ниједан релеј није прихватио gift-wrap)
core-send-invalid-npub = Неисправан npub: { $error }

core-i2p-service-port-i2p-sam = Услуга на порту { $port } није I2P SAM мост.
core-i2p-sam-port = SAM { $version } на порту { $port }
core-i2p-not-answering = Не одговара
core-i2p-building = Градим… { $seconds }s
core-i2p-off-i2p-only = Искључено (само I2P)
core-i2p-no-outproxy-answering = Ниједан излазни прокси не одговара
core-i2p-through = Преко: { $name }
core-i2p-not-used-yet = Још није коришћен
core-i2p-reach-i2p-router-127 = Не могу да досегнем твој I2P рутер на 127.0.0.1:{ $port }.
core-i2p-router-open-session = Твој рутер није могао да отвори сесију: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P сесија је изгубљена. Поново се повезујем.
core-i2p-refused-port = Порт { $port } одбијен ({ $code })
core-i2p-busy = Заузето ({ $code })
core-i2p-router-closed-session = Рутер је затворио сесију
core-i2p-router-closed-connection = Рутер је затворио везу
core-i2p-no-router-answered-port = Ниједан рутер није одговорио на порту { $port }
core-i2p-found-router-sam = Пронађен рутер. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Ниједан рутер није одговорио на овом порту.
core-i2p-port-sam-bridge = Овај порт није SAM мост.
core-i2p-router-asks-sam-username = Твој рутер тражи SAM корисничко име и лозинку.
core-i2p-router-turned-down-sam = Твој рутер је одбио SAM корисничко име или лозинку.
core-i2p-router-sam-too-old = SAM твог рутера је превише стар. Vector захтева 3.2 или новији.
core-i2p-router-speaks-sam-vector = Твој рутер користи SAM { $version }. Vector захтева 3.2 или новији.
core-i2p-looking = Тражим…
core-i2p-tunnels = Тунели
core-i2p-ready = Спремно
core-i2p-waiting = Чекам…

core-image-svg-images-supported-use = SVG слике нису подржане; користи PNG, JPEG, GIF или WebP
core-image-not-image-vector-read = Није слика коју Vector може да прочита (PNG, JPEG, GIF или WebP)
core-image-read-strip-metadata = Овај { $format } није могао да се прочита да би се уклонили метаподаци
core-image-x-too-many-pixels = Ова слика је { $width }x{ $height }: превише пиксела за поновно кодирање
core-image-brought-under-kb = Ова слика не може да се сведе испод { $size } KB
core-image-gif-declares-x-canvas = Овај GIF декларише платно од { $width }x{ $height }; највише 4096x4096

core-inbox-i2p-only-their-inbox = Укључено је „Само I2P“, па су њихови релеји пријемног сандучета искључени.
core-inbox-their-inbox-relays-only = До њихових релеја пријемног сандучета може да се дође само преко: { $network }.
core-inbox-none-their-inbox-relays = Ниједан њихов релеј пријемног сандучета није доступан на овој мрежи.
core-inbox-i2p-only-vector-find = Укључено је „Само I2P“, па Vector не може да пронађе њихове релеје пријемног сандучета.
core-inbox-vector-find-their-inbox = Vector не може да пронађе њихове релеје пријемног сандучета на овој мрежи.

core-app-dms-no-per-message = Директне поруке немају рок трајања по поруци
core-app-only-own-author-withdraw = Реакцију може да повуче само њен аутор
core-app-empty-image-file = Празна датотека слике
core-app-no-blossom-servers-configured = Ниједан Blossom сервер није подешен
core-app-not-vector-invite-link = Није Vector веза позивнице
core-app-community-been-dissolved-invite = Ова заједница је распуштена — позивница је уклоњена
core-app-npub-hex-pubkey = { $bot } није npub нити hex јавни кључ
core-app-empty-file = Празна датотека
core-app-community-been-dissolved = Ова заједница је распуштена
core-app-reacted-message-not-found = Порука на коју је реаговано није пронађена
core-app-message-not-found-already = Порука није пронађена (можда је већ обрисана?)
core-app-no-such-channel-community = У овој заједници нема таквог канала
core-app-private-channel-no-key = Овај приватни канал још нема кључ (чека се испорука новог кључа)
core-app-moderation-tools-require-concord = Алатке за модерацију захтевају Concord v2 заједницу
core-app-policies-require-concord-v2 = Политике захтевају Concord v2 заједницу
core-app-policy-exceeds-maximum-document = Политика премашује максималну величину документа
core-app-none-relays-answered = Ниједан твој релеј није одговорио
core-app-founding-requires-concord-v2 = Поновно оснивање захтева Concord v2 заједницу
core-app-kicking-requires-concord-v2 = Избацивање захтева Concord v2 заједницу
core-app-pins-only-available-concord = Закачене поруке су доступне само у Concord v2 заједницама
core-app-message-not-pinned = Та порука није закачена
core-app-pin-carries-no-attachment = Ова закачена порука нема прилог
core-app-roles-need-concord-v2 = Улоге захтевају Concord v2 заједницу
core-app-new-roles-channel-access = Код нових улога приступ каналу се поставља на каналу
core-app-needs-concord-v2-community = Ово захтева Concord v2 заједницу
core-app-rescuing-requires-concord-v2 = Спасавање захтева Concord v2 заједницу
core-app-community-image-url-refused = URL слике заједнице је одбијен: { $error }
core-app-community-image-too-large = Слика заједнице је превелика
core-app-community-image-failed-integrity = Слика заједнице није прошла проверу интегритета
core-app-relay-address = { $relay } није адреса релеја
core-app-voice-relay-https-address = { $relay }: гласовни релеј је https:// адреса
core-app-most-voice-relays = Највише { $max } гласовних релеја
core-app-join-leave-messages-go = Поруке о придруживању и одласку иду у канал за ћаскање
core-app-new-members-start-public = Нови чланови почињу у јавном текстуалном каналу или форуму
core-app-send-uncompressed-share = { $error }; пошаљи је некомпримовану да је поделиш какву јесте
core-app-invalid-nsec = Неисправан nsec: { $error }

core-media-file-changed-while-being = Датотека је промењена док је премештана
core-media-keep-file = Датотека није могла да се сачува: { $error }

core-net-only-http-urls-allowed = Дозвољени су само HTTP(S) URL-ови
core-net-private-internal-ip-addresses = Приватне/интерне IP адресе нису дозвољене
core-net-local-hostnames-not-allowed = Локални називи хоста нису дозвољени
core-net-vector-open-local-proxy = Vector није могао да отвори свој локални прокси.
core-net-network-changed = Мрежа се променила.

core-embed-not-post-article-video = Није референца на објаву, чланак или видео
core-embed-not-found-any-relay = Није пронађено ни на једном релеју
core-embed-repost-say-what-reposted = Ово дељење не каже шта је подељено
core-embed-reposted-post-wasn-found = Подељена објава није пронађена
core-embed-unsupported-nostr-event-kind = Неподржан Nostr догађај (врста { $kind })

core-notify-sent-message = Послао(ла) је поруку
core-notify-sent-you-a-message = Послао(ла) ти је поруку
core-notify-new-message = Нова порука
core-notify-received-message = Примио(ла) си поруку

core-pins-pin-up-chats-unpin = Можеш да закачиш до { $max } ћаскања — прво откачи једно
core-pins-chat-not-pinned = То ћаскање није закачено

core-profile-relays-one-vector-read = Твој профил на релејима није у облику који Vector може да прочита, па је остављен какав јесте
core-profile-find-profile-relays = Није могао да се пронађе твој профил на твојим релејима
core-profile-read-profile-from-relays = Није могао да се прочита твој профил са твојих релеја

core-rail-arranged-newer-version-vector = Ову траку је уредила новија верзија Vector-а
core-rail-holds-most-folders = Трака може да има највише { $max } фолдера
core-rail-no-such-folder = Нема таквог фолдера
core-rail-no-such-row = Нема таквог реда
core-rail-no-such-community = Нема такве заједнице

core-download-file-exceeds-maximum-download = Датотека премашује максималну величину преузимања
core-download-cancelled = Преузимање је отказано
core-download-failed-prepare-download = Припрема преузимања није успела
core-download-failed-save-download = Чување преузимања није успело

core-expiry-message-already-expired = Та порука је већ истекла

core-signer-network-changed-try-again = Мрежа се променила. Покушај поново.
core-signer-connected-yet = Твој потписник још није повезан.
core-signer-invalid-bunker-url = Неисправан bunker URL: { $error }

core-start-pinned = То не може да се закачи
core-start-pins-were-arranged-newer = Твоје закачене ставке је уредила новија верзија Vector-а; ажурирај да их мењаш
core-start-holds-up-pins = Почетни мени држи до { $max } закачених ставки

core-sync-archive-full-chats = Архива је пуна ({ $max } ћаскања)
core-sync-still-syncing-settings-try = Још синхронизујем твоја подешавања, покушај за тренутак
core-sync-list-full-would-no = Ова листа је пуна: више не би стала у један догађај

core-tor-exit-timed-out-reaching = Tor излаз је истекао при досезању овог сервера.
core-tor-timed-out-building-path = Tor је истекао при грађењу путање. Покушај поново.
core-tor-server-refused-connection-from = Овај сервер је одбио везу са Tor-а.
core-tor-no-tor-exit-allows = Ниједан Tor излаз не дозвољава овај порт.
core-tor-exit-find-server = Tor излаз није могао да пронађе овај сервер.
core-tor-exit-reach-server = Tor излаз није могао да досегне овај сервер.
core-tor-server-closed-connection = Овај сервер је затворио везу.
core-tor-relays-busy-try-again = Tor релеји су заузети. Покушај поново.
core-tor-onion-service-found = Ова onion услуга не може да се пронађе.
core-tor-onion-service-online-right = Ова onion услуга тренутно није на мрежи.
core-tor-reach-onion-service = До ове onion услуге није могуће доћи.
core-tor-onion-service-answered-incorrectly = Ова onion услуга је одговорила неисправно.
core-tor-onion-service-needs-key = Ова onion услуга захтева кључ који Vector нема.
core-tor-onion-address-valid = Та onion адреса није исправна.
core-tor-reach-server = Tor није могао да досегне овај сервер.
core-tor-needs-data-directories = Tor-у требају његови директоријуми са подацима.
core-tor-timed-out-after = Tor је истекао након { $seconds }s.
core-tor-closed-connection = Tor је затворио везу.
core-tor-program-port-tor = Програм на овом порту није Tor.
core-tor-refused-vector-connection = Tor је одбио Vector-ову везу.
core-tor-answered-incorrectly = Tor је одговорио неисправно.
core-tor-exit-policy-refused-connection = Политика излаза Tor-а је одбила ову везу.
core-tor-exit-reach-server-network = Tor излаз није могао да досегне мрежу овог сервера.
core-tor-onion-service-descriptor-invalid = Дескриптор ове onion услуге је неисправан.
core-tor-waiting-tor-port-open = Чекам Tor на порту { $port }. Отвори Tor Browser или покрени tor.
core-tor-waiting-tor-open-tor = Чекам Tor. Отвори Tor Browser или покрени tor.
core-tor-vector-built-without-tor = Vector је изграђен без функције `tor`.
core-tor-install-via-brew-install = Инсталирај преко `brew install obfs4proxy`.
core-tor-install-via-apt-install = Инсталирај преко `apt install obfs4proxy` (или менаџера пакета твоје дистрибуције).
core-tor-download-obfs4proxy-exe-from = Преузми `obfs4proxy.exe` са torproject.org и додај га у PATH.
core-tor-obfs4-supported-android-yet = Obfs4 још није подржан на Android-у.
core-tor-install-obfs4proxy-platform-add = Инсталирај `obfs4proxy` за своју платформу и додај га у PATH.
core-tor-obfs4-bridges-configured-but = Obfs4 мостови су подешени, али `obfs4proxy` (или `lyrebird`) није пронађен. { $hint }
core-tor-not-running = Tor није покренут

core-transfer-code-look-right-number = Тај кôд не изгледа исправно. То је број и три речи, као 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }“ није једна од речи кода. Провери правопис.
core-transfer-account-no-key-device = Овај налог нема кључ на овом уређају за пренос
core-transfer-newer-transfer-replaced-one = Новији пренос је заменио овај
core-transfer-no-transfer-running = Ниједан пренос није у току
core-transfer-codes-match-check-code = Кодови се нису поклопили. Провери кôд и покушај поново.
core-transfer-another-device-tried-use = Други уређај је покушао да користи овај кôд, па је пренос заустављен. Почни изнова са новим кодом.
core-transfer-both-devices-signed-new = Оба уређаја су пријављена. На новом уређају на екрану за пријаву изабери „Пријави се другим уређајем“.
core-transfer-neither-device-signed-signed = Ниједан уређај није пријављен. На уређају на којем си пријављен(а) отвори Подешавања и изабери „Пријави се на другом уређају“.
core-transfer-other-device-running-different = Други уређај користи другачију верзију Vector-а. Ажурирај оба и покушај поново.
core-transfer-declined-other-device = Пренос је одбијен на твом другом уређају.
core-transfer-account-arrive-intact-nothing = Налог није стигао неоштећен, па ништа није сачувано. Покушај поново.
core-transfer-number-entered-wrong-too = Број је погрешно унет превише пута. Почни изнова.
core-transfer-something-went-wrong-between = Нешто је пошло наопако између уређаја. Покушај поново.
core-transfer-both-devices-same-side = Оба уређаја су на истој страни преноса. Један мора бити пријављен, а други нов.
core-transfer-the-number-was-entered-wrong-too = Број је погрешно унет превише пута на твом другом уређају. Почни изнова.
core-transfer-other-device-stopped-waiting = Твој други уређај је престао да чека. Почни изнова.
core-transfer-cancelled-other-device = Пренос је отказан на твом другом уређају.
core-transfer-lost-connection-relays-check = Веза са релејима је изгубљена. Провери везу и да ли је сат уређаја тачан.
core-transfer-nothing-happened-while-transfer = Неко време се ништа није дешавало, па је пренос заустављен. Почни изнова када будеш спреман(а).
core-transfer-code-expired-start-again = Кôд је истекао. Почни изнова за нови.
core-transfer-reach-relays-check-connection = Релеји нису могли да се досегну. Провери везу и покушај поново.

core-network-valid-server-address = То није исправна адреса сервера.
core-network-enter-b32-i2p-address = Унеси .b32.i2p адресу.
core-network-enter-onion-address = Унеси .onion адресу.
core-network-addresses-supported-yet = { $kind } адресе још нису подржане.
core-network-already-running = Мрежа је већ покренута.
core-network-add-up-8-outproxies = Можеш да додаш до 8 излазних проксија.
core-network-enter-name-up-32 = Унеси назив до 32 знака.
core-network-enter-b32-i2p-i2p = Унеси .b32.i2p или .i2p адресу.
core-network-outproxy-already-list = Овај излазни прокси је већ на листи.
core-network-keep-one-outproxy-turn = Остави укључен један излазни прокси или укључи „Само I2P“.
core-network-save-applies-until-vector = Није могло да се сачува. Важи док се Vector поново не покрене.
core-network-i2p-address = I2P адреса
core-network-vector-still-connecting = Vector се још повезује.
core-network-still-connecting = { $network } се још повезује.
core-network-cant-reach-tor = Не могу да досегнем Tor на 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Овог I2P имена нема у адресару твог рутера. Користи његову .b32.i2p адресу.
core-network-i2p-address-online-right = Ова I2P адреса тренутно није на мрежи.
core-network-outproxy-reach-server = Излазни прокси „{ $name }“ није могао да досегне овај сервер.
core-network-no-outproxy-here-allows = Ниједан излазни прокси овде не дозвољава порт { $port }.
core-network-timed-out = Време је истекло.
core-network-use-wss-ws-i2p = Користи wss://, или ws:// за .i2p или .onion адресу.
core-network-relay-url-must-include = URL релеја мора да садржи хост
core-network-server-only-reachable-over = До овог сервера може да се дође само преко: { $network }.
core-network-vector-reach-addresses-yet = Vector још не може да досегне адресе на мрежи { $network }.
core-network-i2p-only-server-off = Укључено је „Само I2P“, па је овај сервер искључен.
core-network-i2p-reach-bare-ip = I2P не може да досегне чисту IP адресу.
core-network-local-addresses-reachable-over = Локалне адресе нису доступне преко I2P-а.
core-network-blocked = Блокирано: { $detail }
core-network-inside = Унутар мреже { $network }
core-network-through = Преко његове адресе { $address }
core-network-through-tor = Преко Tor-а
core-network-through-outproxy = Преко излазног проксија „{ $name }“
core-network-through-an-outproxy = Преко излазног проксија
core-network-build-include = Ова верзија не укључује { $network }.
core-network-look-up-i2p-only = Не може да се потражи у режиму „Само I2P“.
core-network-relay-list = Овај релеј не наводи: { $noun }.
core-network-relay-lists = Овај релеј наводи: { $noun }.
core-network-checked-serves = Проверено. Служи { $host }.
core-network-address-serve-vector-use = Ова адреса не служи { $host }. Vector је неће користити.
core-network-connect-check-address = Повежи се на { $network } да провериш ову адресу.
core-network-server-no-yet = Овај сервер још нема: { $address }.
core-network-cancelled = Отказано.

core-wallpaper-image-too-large-mb = Слика је превелика ({ $size } MB). Тапете могу имати највише { $max } MB.
core-wallpaper-wallpapers-must-image-files = Тапете морају бити датотеке слика.
core-wallpaper-svg-too-complex-use = Тај SVG је превише сложен да би се користио као тапета.
core-wallpaper-no-wallpaper-preview-publish = Нема прегледа тапете за објаву. Прво изабери слику.
core-wallpaper-upload-failed = Отпремање тапете није успело: { $error }
core-wallpaper-send-wallpaper-check-relays = Тапета није могла да се пошаље. Провери да ли су релеји које дели са контактом доступни, па покушај поново. ({ $error })
core-wallpaper-download-failed = Преузимање тапете није успело: { $error }
core-wallpaper-remove-wallpaper-check-relays = Тапета није могла да се уклони. Провери да ли су релеји које дели са контактом доступни, па покушај поново. ({ $error })

core-permission-read-clipboard = Читање клипборда
core-permission-write-clipboard = Писање у клипборд
core-permission-autoplay-media = Аутоматско пуштање медија
core-permission-screen-capture = Снимање екрана
core-permission-midi-devices = MIDI уређаји
core-permission-keep-screen = Држање екрана укљученим
core-permission-speaker-selection = Избор звучника
core-permission-light-sensor = Сензор светлости
core-permission-access-microphone-voice-chat = Приступ твом микрофону за гласовно ћаскање или снимање
core-permission-access-camera-video-calls = Приступ твојој камери за видео позиве или фотографије
core-permission-access-device-location = Приступ локацији твог уређаја
core-permission-read-text-from-clipboard = Читање текста из твог клипборда
core-permission-copy-text-clipboard = Копирање текста у твој клипборд
core-permission-enter-fullscreen-mode = Улазак у режим целог екрана
core-permission-automatically-play-audio-video = Аутоматско пуштање звука и видеа
core-permission-capture-screen-window = Снимање твог екрана или прозора
core-permission-connect-midi-instruments-controllers = Повезивање са MIDI инструментима и контролерима
core-permission-play-video-floating-window = Пуштање видеа у плутајућем прозору
core-permission-prevent-screen-from-sleeping = Спречавање успављивања екрана
core-permission-choose-which-speaker-use = Избор звучника који се користи за звук
core-permission-detect-device-acceleration-movement = Откривање убрзања и кретања уређаја
core-permission-detect-device-rotation-orientation = Откривање ротације и оријентације уређаја
core-permission-access-compass-magnetic-field = Приступ подацима компаса и магнетног поља
core-permission-detect-ambient-light-levels = Откривање нивоа амбијенталног светла
core-permission-connect-bluetooth-devices = Повезивање са Bluetooth уређајима
core-permission-camera = Камера
core-permission-location = Локација
core-permission-fullscreen = Цео екран
core-permission-accelerometer = Акцелерометар
core-permission-gyroscope = Жироскоп
core-permission-magnetometer = Магнетометар
core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = Објава задржава свој App ID
core-miniapp-only-publisher-edit-listing = Само њен издавач може да уређује ову објаву
core-miniapp-realtime-unavailable = Реално време није доступно: { $error }
core-miniapp-not-community-channel = Није канал заједнице
core-miniapp-invalid-mini-app = Неисправна mini app: { $error }
core-miniapp-invalid-manifest-too-large = Неисправан манифест: превелик
core-miniapp-invalid-manifest = Неисправан манифест: { $error }
core-search-prepare-failed = Припрема упита за претрагу није успела: { $error }
core-search-query-failed = Извршавање упита за претрагу није успело: { $error }
