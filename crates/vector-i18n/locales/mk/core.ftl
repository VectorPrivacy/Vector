### mk: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = Прикачувањето запре: { $server } не прифати ништо { $seconds } сек. (испратени { $sent } од { $total } бајти)

core-upload-stalled-received-all-bytes = Прикачувањето запре: { $server } ги прими сите { $total } бајти, но не одговори { $seconds } сек.

core-upload-request-failed = Барањето за прикачување не успеа: { $error }

core-upload-no-upload-attempts-were = Немаше обиди за прикачување

core-upload-accepted-upload-but-blob = { $server } ја прифати датотеката, но таа не може да се преземе

core-upload-no-media-server-configured = Нема поставено медиумски сервер.

core-upload-accept-files = { $host } не прифаќа датотеки од типот { $kind }.

core-upload-refused-files-before = { $host } веќе одби датотеки од { $size }.

core-upload-today-upload-allowance-used = Денешниот лимит за прикачување од { $limit } на { $host } е потрошен (досега прикачено { $used }). Се обновува на полноќ по UTC.

core-upload-today-s-upload-allowance-on-is = Денешниот лимит за прикачување на { $host } е потрошен. Се обновува на полноќ по UTC.

core-upload-storage-full-delete-some = Твојот простор на { $host } е полн ({ $used } од { $limit }). Избриши некои датотеки таму или користи друг сервер.

core-upload-storage-full = Твојот простор на { $host } е полн.

core-upload-allows-files-up-account = { $host } дозволува датотеки до { $limit } за твојата сметка.

core-upload-accept-file-large = { $host } не прифаќа толку голема датотека.

core-upload-accept-kind-file = { $host } не прифаќа ваков тип датотека.

core-upload-only-takes-uploads-from = { $host } прифаќа датотеки само од сметки на Vector што ги препознава. { $detail }

core-upload-rate-limiting-try-again = { $host } ти го ограничува бројот на барања; обиди се повторно за { $seconds } сек.

core-upload-is-rate-limiting-you-try-again = { $host } ти го ограничува бројот на барања; обиди се повторно за кратко.

core-upload-out-space = { $host } нема повеќе простор.

core-upload-blocked-file = { $host } ја блокира датотекава.

core-upload-vector-checking-time-relays = Vector го проверува времето со твоите релеи; обиди се повторно за момент.

core-upload-turn-decentralised-clock-settings = Вклучи „Децентрализиран часовник“ во поставките или намести часовникот на уредот да се ажурира автоматски.

core-upload-rejected-upload-signature-timestamp = { $host } го одби времето во потписот за прикачување — часовникот на уредот можеби не е точен.

core-upload-rejected-upload-authorization = { $host } го одби овластувањето за прикачување ({ $detail }).

core-upload-hit-internal-error = { $host } пријави внатрешна грешка.

core-upload-refused-vector-upload-signature = { $host } го одби потписот на Vector за прикачување ({ $detail }).

core-upload-having-trouble-http = { $host } има проблеми (HTTP { $status }).

core-upload-request-failed-short = Барањето за прикачување не успеа

core-upload-cancelled = Прикачувањето е откажано

core-upload-stalled = Прикачувањето запре

core-upload-stopped-accepting-file-mid = { $host } престана да ја прима датотеката на половина пат.

core-upload-could-not-reached = { $host } не е достапен.

core-upload-altered-file-instead-storing = { $host } ја измени датотеката наместо да ја зачува.

core-upload-no-media-server-is-configured-add = Нема поставено медиумски сервер. Додај го во Поставки → Мрежа.

core-upload-no-media-server-accepted = Ниту еден медиумски сервер не ја прифати датотеката:

core-upload-i2p-only-media-servers = „Само I2P“ е вклучено, па твоите медиумски сервери се исклучени.

core-upload-take-uploads-from-account = { $host } не прифаќа датотеки од оваа сметка.

core-upload-allows-files-up = { $host } дозволува датотеки до { $bytes }.

core-upload-invalid-server-url = Неважечка адреса на сервер: { $error }

core-upload-clock-slow = Според { $host }, часовникот на уредот доцни околу { $span }. { $hint }

core-upload-clock-fast = Според { $host }, часовникот на уредот брза околу { $span }. { $hint }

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
   *[other] { $count } дена
}

core-media-server-url-cannot-empty = Адресата не може да биде празна

core-media-server-url-must-use-https = Адресата мора да почнува со https:// или http://

core-media-server-url-must-include-host = Во адресата мора да има име на сервер

core-media-server-invalid-url = Неважечка адреса: { $error }

core-reaction-message-reached-reaction-limit = Пораката го достигна лимитот на реакции

core-reaction-used-all-new-reactions = Ги потроши сите нови реакции на оваа порака

core-call-calls-not-available = Повиците не се достапни

core-call-voice-available-platform-yet = Гласот сè уште не е достапен на оваа платформа

core-call-not-available-platform = Не е достапно на оваа платформа

core-call-not-valid-npub = Ова не е важечки npub

core-call-leave-voice-channel-first = Прво напушти го гласовниот канал

core-call-already-call = Веќе има повик во тек

core-call-no-incoming-call-accept = Нема дојдовен повик за прифаќање

core-call-no-call = Нема повик

core-call-they-cannot-receive-video = Другата страна не може да прима видео

core-call-their-vector-cannot-play = Верзијата на Vector од другата страна не може да го пушти твоето видео. Понова верзија може.

core-call-screen-recording-off-vector = Снимањето екран е исклучено за Vector во System Settings

core-voice-not-call = Не си во овој повик

core-voice-unavailable = Гласот не е достапен: { $error }

core-voice-end-call-first = Прво заврши го својот повик

core-voice-channel = Тоа не е гласовен канал

core-voice-channel-key-hasn-arrived = Клучот за овој канал сè уште не е пристигнат

core-voice-connect-channel = Не можеш да се поврзеш на овој канал

core-voice-share-video-channel = Не можеш да споделуваш видео во овој канал

core-voice-not-in-that-call = Не си во тој повик

core-voice-moderator-muted-call = Модератор ти го исклучи микрофонот во повикот

core-voice-moderator-deafened-call = Модератор ти го исклучи звукот во повикот

core-voice-video-ready-call-yet = Видеото сè уште не е подготвено во овој повик

core-voice-they-share-video-here = Другата страна не може да споделува видео овде

core-voice-no-such-channel = Нема таков канал

core-preset-one-message = { $count ->
    [one] { $count } совпаѓање
   *[other] { $count } совпаѓања
} во една порака

core-preset-window = { $count ->
    [one] { $count } совпаѓање
   *[other] { $count } совпаѓања
} во периодот

core-preset-trips = Се активира на: { $thresholds }.

core-preset-list-matched-whole-words = { $count ->
    [one] { $count } збор
   *[other] { $count } збора
} во листата. Се бараат цели зборови, освен ако ги ставиш меѓу *.

core-preset-link-domains = Домени во линкови

core-preset-blocked-subdomains-included = { $count ->
    [one] Блокиран е { $count } домен
   *[other] Блокирани се { $count } домени
}, заедно со поддомените.

core-preset-same-message-repeated = Повторена иста порака

core-preset-one-account-posting-same = Една сметка објавува исто одново и одново во рок од { $minutes ->
    [one] { $minutes } минута
   *[other] { $minutes } минути
}. Големите букви, интерпункцијата и цифрите не се земаат предвид, па не помага да се менуваат.

core-preset-one-account-posting-the-same-thing = Една сметка објавува исто одново и одново. Големите букви, интерпункцијата и цифрите не се земаат предвид, па не помага да се менуваат.

core-preset-posting-too-fast = Пребрзо објавување

core-preset-one-account-messages-counted = Пораките од една сметка во кои било { $seconds ->
    [one] { $seconds } секунда
   *[other] { $seconds } секунди
}, без оглед што пишува во нив.

core-preset-mass-tagging = Масовно споменување

core-preset-how-many-distinct-people = Колку различни луѓе спомнува една порака. Повеќе споменувања на ист човек се бројат како едно.

core-preset-many-accounts-one-line = Многу сметки, иста порака

core-preset-more-separate-accounts-posting = { $count } или повеќе различни сметки објавуваат иста порака во исто време. Така изгледа рејд.

core-preset-join-flood = Бран приклучувања

core-preset-more-joins-within-minutes = { $count } или повеќе приклучувања за { $minutes ->
    [one] { $minutes } минута
   *[other] { $minutes } минути
}.

core-preset-new-account = Нова сметка

core-preset-joined-less-than-hours = Приклучување пред помалку од { $hours ->
    [one] { $hours } час
   *[other] { $hours } часа
}.

core-preset-barely-posted = Речиси без објави

core-preset-posted-most = Најмногу { $count ->
    [one] { $count } објавена порака
   *[other] { $count } објавени пораки
}.

core-preset-someone-posts-word-from = Некој објавува збор од твојата листа.

core-preset-words-catch = Зборови што се бараат

core-preset-one-per-line-use = По еден во ред. Со *збор* се бара и во подолги зборови.

core-preset-someone-posts-link-domain = Некој објавува линк до домен од твојата листа.

core-preset-domains-block = Домени за блокирање

core-preset-one-per-line-matches = По еден во ред. Важи за доменот и за поддомените.

core-preset-one-account-posting-same-thing-over-over = Една сметка објавува исто одново и одново во рок од половина час. Големите букви, интерпункцијата и цифрите не се земаат предвид, па не помага да се менуваат.

core-preset-one-message-naming-crowd = Една порака спомнува цела толпа. Се бројат различни луѓе, па дваесет споменувања на ист човек се само еден човек — досадно, но не е рејд.

core-preset-one-account-posting-faster = Една сметка објавува побрзо отколку што човек може разумно да пишува, без оглед што пишува. Фаќа спамер што го менува текстот само колку да изгледа поинаку.

core-preset-over-how-many-seconds = За колку секунди

core-preset-span-counts-within-10 = Периодот во кој се брои. 10 фаќа краток налет, 60 фаќа подолг бран.

core-preset-separate-accounts-posting-same = Различни сметки објавуваат иста порака во исто време. Така изгледа рејд.

core-preset-vector-defaults = Стандардни правила на Vector

core-preset-raid-detection-running-here = Откривање рејдови, веќе работи овде. Отвори за да го прочиташ секое правило или зачувај своја верзија.

core-preset-swarm-fresh-accounts-posting = Рој нови сметки со иста порака

core-preset-built-anti-raid-policy = Вградена политика против рејдови: ги открива навреме и ти дава листа на сомнителни сметки за брза реакција.

core-preset-what-these-rules-do = Што прават овие правила

core-preset-every-rule-runs-here = Сите правила што важат овде, по ред.

core-preset-how-much-takes-trip = Колку е потребно за да се активира правило и колку е сигурен резултатот.

core-preset-scam-links = Измамнички линкови

core-preset-blocks-link-shorteners-redirectors = Ги блокира скратувачите на линкови и пренасочувањата зад кои се кријат измами.

core-preset-claim-airdrop-bit-ly = Земи си го airdrop-от на bit.ly/…

core-preset-only-catches-shorteners-bundled = Ги фаќа само скратувачите од вградената листа и домените што ќе ги додадеш.

core-preset-also-block-these-domains = Блокирај ги и овие домени

core-preset-one-per-line-bundled = По еден во ред. Вградената листа со скратувачи секогаш важи.

core-preset-never-flag-these-domains = Никогаш не ги означувај овие домени

core-preset-own-links-docs-anything = Твои линкови, документација, сè на што му веруваш.

core-preset-no-spam = Без спам

core-preset-same-message-over-over = Иста порака одново и одново, од една сметка или од многу.

core-preset-same-pitch-twelve-times = Иста понуда, дванаесет пати

core-preset-counts-shapes-not-words = Гледа облик, а не зборови: на спамерот не му помага да менува букви, интерпункција или цифри.

core-preset-word-filter = Филтер за зборови

core-preset-any-list-words-choose = Листа на зборови по твој избор, со исклучоци по канал.

core-preset-spoilers-slurs-scam-phrase = Спојлери, навреди или измамничка фраза

core-preset-whole-words-default-filtering = Стандардно бара цели зборови, па филтерот за „рок“ не го допира „урок“.

core-preset-allowed-these-channels = Дозволено во овие канали

core-preset-filter-ignores-these-channels = Филтерот целосно ги прескокнува овие канали.

core-preset-mass-tagging-name = Масовно споменување

core-preset-one-message-names-crowd = Една порака што спомнува цела толпа, а не еден човек.

core-preset-post-tagging-twelve-people = Објава што спомнува дванаесет луѓе одеднаш

core-preset-counts-distinct-people-per = Брои различни луѓе во порака: ако некој е спомнат дваесет пати, сепак е само еден.

core-preset-announcement-channels-where-tagging = На пример, канали за соопштенија каде што се спомнуваат сите.

core-preset-rate-limit = Ограничување на брзината

core-preset-too-many-messages-too = Премногу пораки пребрзо од една сметка, без оглед што пишува во нив.

core-preset-twelve-messages-ten-seconds = Дванаесет пораки за десет секунди

core-preset-counts-messages-not-content = Брои пораки, а не содржина: некој што брзо пишува во жив канал може да го активира, па погледни го прегледот пред да го вклучиш.

core-preset-start-from-scratch = Почни од нула

core-preset-empty-policy-name-add = Празна политика. Дај ѝ име, додај ги правилата што ги сакаш и провери ги во преглед пред да почнат да важат.

core-preset-whatever-community-actually-needs = Што и да ѝ треба на оваа заедница

core-preset-policy-no-rules-catches = Политика без правила не фаќа ништо, и тоа ќе го покаже прегледот.

core-preset-policy-name = Име на политиката

core-preset-what-will-see-list = Името што ќе го гледаш во листата.

core-preset-add-many-like-any = Додај колку што сакаш. Секое само по себе е доволно за да означи некого.

core-preset-these-channels-ignored-entirely = Овие канали целосно се прескокнуваат.

core-preset-new-policy = Нова политика

core-preset-words = Зборови

core-preset-patterns = Шаблони

core-preset-rules = Правила

core-preset-expressions = { $count ->
    [one] { $count } израз се споредува
   *[other] { $count } изрази се споредуваат
} со секоја порака.

core-preset-hits = { $count ->
    [one] { $count } совпаѓање
   *[other] { $count } совпаѓања
}

core-preset-then = { $first }, па { $next }

core-policy-posted-same-message-other = Иста порака како кај уште { $count } { $count ->
    [one] член
   *[other] членови
} — „{ $quoted }“

core-policy-joined-burst = Приклучување во бран од { $count }

core-policy-barely-posted = Речиси без објави

core-policy-repeated-one-message-times = Иста порака повторена { $count ->
    [1] еднаш
    [one] { $count } пат
   *[other] { $count } пати
}

core-policy-posted-flagged-link = { $count ->
    [one] { $count } објавен сомнителен линк
   *[other] { $count } објавени сомнителни линкови
}

core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } објавен сомнителен линк
   *[other] { $count } објавени сомнителни линкови
}: { $domains }

core-policy-used-time = Употребено { $name } { $count ->
    [1] (еднаш)
    [one] ({ $count } пат)
   *[other] ({ $count } пати)
}

core-policy-matched-rule = Активирано правило: { $rule }

core-policy-long-standing-member = Долгогодишен член

core-policy-sent-messages = { $count ->
    [one] { $count } порака
   *[other] { $count } пораки
} за { $seconds } сек.

core-raid-community-owner = Сопственик на заедницата

core-raid-holds-role = Има улога

core-raid-posted-same-message-other = Иста порака како кај уште { $count } { $count ->
    [one] член
   *[other] членови
}

core-raid-joined-last-24h = Приклучување во последните 24 часа

core-raid-never-posted = Без ниту една објава

core-raid-only-message = Само { $count ->
    [one] { $count } порака
   *[other] { $count } пораки
}

core-raid-repeats-one-message = Повторува една порака

core-raid-long-standing-active-member = Долгогодишен, активен член

core-raid-varied-conversation-history = Разновидна историја на разговори

core-community-svg-supported-community-icons = SVG не е поддржан за икони и банери на заедници

core-community-relay-stopped-answering = Релејот престана да одговара

core-community-still-connecting-wait-moment = { $network } сè уште се поврзува. Почекај малку и обиди се повторно.

core-community-none-community-relays-reachable = Ниту еден релеј на заедницата не е достапен преку { $network }.

core-community-no-relay-accepted-event = Ниту еден релеј не го прифати настанот

core-community-no-relay-accepted-the-event-within = Ниту еден релеј не го прифати настанот за { $seconds } сек.

core-community-only-community-staff-hold = Само тимот на заедницата го има клучот за пишување; побарај од администратор повторно да ти ја испрати новата улога

core-community-already-invite-link-labeled = Веќе имаш линк за покана со ознака „{ $label }“. Избери друга.

core-community-needs-permission = За { $action } е потребна дозволата { $permission }

core-community-category-needs-name = Категоријата мора да има име

core-community-holds-most-categories = Заедницата може да има најмногу { $max } категории

core-community-no-room-another-category = Нема место за уште една категорија

core-community-no-room-between-those = Нема место меѓу тие категории

core-community-no-room-between-those-channels = Нема место меѓу тие канали

core-community-category-sets-own-permissions = Категоријата има свои дозволи, па за канал во неа треба да ја имаш дозволата „Управување со улоги“

core-community-duplicate-private-channel-read = Не можеш да дуплираш приватен канал што не можеш да го читаш

core-community-channel-permissions-set-above = Дозволите на каналот се поставени над твоите улоги, па може да го дуплира само некој над тебе

core-community-channel-made-but-not = Каналот е создаден, но не е прекопирано сè: { $error }

core-community-no-room-order-these = Нема место за вакво подредување

core-community-making-channel-private-needs = За да направиш приватен канал, заедницата мора да ги користи новите улоги

core-community-only-edit-private-channel = Можеш да уредуваш само приватни канали што можеш да ги читаш
core-community-turn-view-channel-back = Повторно вклучи „Гледање на каналот“ за сите пред да го направиш овој канал јавен

core-community-channel-public-every-member = Каналот е јавен: веќе го читаат сите членови

core-community-channel-is-public-every-member-already = Каналот е јавен — веќе го читаат сите членови

core-community-not-authorized-manage-channel = Немаш дозвола да управуваш со пристапот до каналот

core-community-channel-no-permission-less = Каналот нема улога само за пристап што може да се додели

core-community-channel-public-there-no = Каналот е јавен — нема пристап што може да се одземе

core-community-owner-supreme-cannot-removed = Сопственикот е над сите и не може да се отстрани

core-community-channel-access-role-not = Улогата за пристап до каналот сè уште не е вчитана — обиди се повторно кога релеите ќе ги достават управувачките податоци

core-community-we-hold-no-key = Немаме клуч за овој канал, па не можеме да го смениме

core-community-roster-read-whole-no = Списокот на улоги не се прочита целосно, па ниту еден клуч на канал не е сменет

core-community-the-roster-couldn-t-be-read = Списокот на улоги не се прочита целосно, па ниту еден клуч на канал не е сменет; ќе се проба пак при следното читање

core-community-too-many-invite-links = Премногу линкови за покана за синхронизација: прво поништи некои или почекај да истечат

core-community-private-channel-key-not = Клучот за приватниот канал сè уште не е пристигнат

core-community-copy-invite-list-read = Една копија од твојата листа на покани не може да се прочита, па не се презапишува: { $error }

core-community-channel-pins-sealed-under = Закачените пораки во каналот се заклучени со клуч што го немаш; ако закачиш нешто, ќе се избришат

core-community-channel-already-holds-pins = Каналот веќе има { $max } закачени пораки; прво откачи некоја

core-community-message-not-found-device = Пораката не е пронајдена во историјата на уредов

core-community-message-wrap-no-longer = Релеите на заедницата веќе ја немаат обвивката на пораката

core-community-message-from-key-epoch = Пораката е од период на клучот што овој уред веќе го нема

core-community-message-seal-form-cannot = Порака запечатена на овој начин не може да се закачи

core-community-message-proof-did-not = Доказот на пораката не е потврден

core-community-message-from-root-epoch = Пораката е од период на главниот клуч што овој уред веќе го нема

core-community-no-invite-list-found = Не е пронајдена листа на покани од која може да се поништи

core-community-control-plane-read-whole = Управувачките податоци не може да се прочитаат целосно

core-community-invite-expired = Поканата е истечена

core-community-invite-link-been-revoked = Линкот за покана е поништен

core-community-invite-bundle-not-found = Поканата не е пронајдена на релеите

core-community-timed-out-here-until = Имаш тајм-аут овде до { $time }

core-community-not-authorized-kick-member = Немаш дозвола да го исфрлиш членот

core-community-only-time-out-members = Тајм-аут можеш да дадеш само на членови под тебе, и тоа со дозволата „Тајм-аут на членови“

core-community-nickname-hold-line-breaks = Прекарот не може да содржи нови редови или контролни знаци

core-community-nickname-most-characters = Прекарот може да има најмногу { $max } знаци

core-community-change-nickname-here = Не можеш да го смениш својот прекар овде

core-community-only-change-nicknames-members = Можеш да менуваш прекари само на членови под тебе, и тоа со дозволата „Управување со прекари“

core-community-do-not-outrank-member = Твојата улога не е над улогата на членот

core-community-rescuing-stranded-members-requires = За враќање на изгубени членови е потребно право за смена на клучевите (сопственик или банирање)

core-community-rescue-requires-split-community = Враќањето е можно само кај поделена заедница (нема управувачки клуч)

core-community-dissolved-accepts-no-new = Заедницата е распуштена и веќе не прифаќа модераторски дејства

core-community-hide-message-channel = Не можеш да ја скриеш пораката во овој канал

core-community-hide-system-channel = Не можеш да криеш системски пораки во овој канал

core-community-only-owner-dissolve-community = Само сопственикот може да ја распушти заедницата

core-community-been-dissolved-cannot-founded = Заедницата е распуштена и не може повторно да се основа

core-community-founding-requires-ban-permission = За повторно основање ти треба дозвола за банирање и улога над секој отстранет член

core-community-control-plane-too-deep = Управувачките податоци на заедницата се преобемни за сега да се прочитаат целосно; повторното основање запре за никој да не остане надвор.

core-community-do-member = Не можеш да го направиш тоа со овој член

core-community-move-them-voice-channel = Премести го членот во гласовен канал

core-community-banned-from-community = Имаш бан во оваа заедница

core-community-fragment-would-not-open = Еден фрагмент не се отвора, а можеби е најновата копија — затоа не се запишува

core-community-no-relay-we-write = Не одговори ниту еден релеј на кој пишуваме

core-community-hold-fragments-refusing-rewrite = Има { $count } од { $total } фрагменти — не презапишуваме нешто што не е целосно прочитано

core-community-tombstone-published-but-relays = Ознаката за распуштање е објавена, но ја нема на релеите

core-community-admin-rights-synced-device = Твоите администраторски права сè уште не се синхронизирани на уредов — отвори ја повторно заедницата и пробај пак

core-community-founded-mid-action-epoch = Заедницата беше повторно основана во текот на дејството (период { $old } -> { $new }); обиди се повторно

core-community-hold-community-staff-write = Го немаш тимскиот клуч за пишување, па сè уште не можеш да додаваш членови во тимот

core-community-held-staff-write-key = Зачуваниот тимски клуч за пишување е оштетен; синхронизирај повторно пред да додаваш членови во тимот

core-community-only-community-owner-grant = Само сопственикот на заедницата може да додели @admin

core-community-only-community-owner-revoke = Само сопственикот на заедницата може да одземе @admin

core-community-managing-roles-needs-manage = За улогите ти треба дозволата „Управување со улоги“

core-community-role-current-state-could = Сегашната состојба на улогата не може да се преземе; обиди се повторно кога релеите ќе ги достават управувачките податоци

core-community-holds-most-roles = Заедницата може да има најмногу { $max } улоги

core-community-there-no-room-beneath = Нема место за нова улога под твојата; прво преуреди ги улогите

core-community-give-role-permissions-hold = Не можеш да дадеш дозволи што ги немаш

core-community-only-edit-roles-beneath = Можеш да уредуваш само улоги под твојата

core-community-role-channel-changed-once = Каналот на улогата не може да се смени откако ќе се создаде

core-community-move-permissions-hold = Не можеш да ја преместиш „{ $role }“: има дозволи што ти ги немаш

core-community-still-uses-legacy-roster = Заедницата сè уште го користи стариот список на улоги

core-community-roles-read-try-again = Улогите на заедницата не се прочитаа; обиди се повторно

core-community-no-room-left-bottom = Нема повеќе место на дното; прво преуреди ги улогите

core-community-only-move-roles-beneath = Можеш да преместуваш само улоги под твојата, и тоа на место под твојата

core-community-no-room-between-those-roles-move = Нема место меѓу тие улоги; прво премести некоја соседна

core-community-moving-there-would-take = Ако ја преместиш „{ $role }“ таму, ќе им се одземе на членови на кои не можеш да им ја дадеш

core-community-only-delete-roles-beneath = Можеш да бришеш само улоги под твојата

core-community-give-everyone-permissions-hold = Не можеш на сите да им дадеш дозволи што ги немаш

core-community-only-channel-permissions-set = По канал може да се поставуваат само дозволи за канали

core-community-no-such-channel-category = Нема таков канал или категорија

core-community-owner-holds-every-permission = Сопственикот ги има сите дозволи насекаде

core-community-only-set-permissions-hold = Можеш да поставуваш само дозволи што ги имаш, за улоги и членови под тебе

core-community-syncing-swaps-permissions-set = Усогласувањето менува дозволи што не можеш да ги поставуваш; побарај од некој што може

core-community-change-who-see-private = Не можеш да менуваш кој го гледа приватниов канал: и ти немаш пристап до него.

core-community-device-hold-channel-key = Уредов го нема клучот за тој канал

core-community-active-signer-account = Активниот потпишувач не е од оваа сметка

core-community-roster-read-whole-no-key-delivered = Списокот на улоги не се прочита целосно; не е испратен ниту еден клуч

core-community-only-owner-moves-community = Само сопственикот може да ја префрли заедницата на новите улоги

core-community-already-uses-new-roles = Заедницата веќе ги користи новите улоги

core-community-moves-new-roles-most = На новите улоги може да премине заедница со најмногу { $max } канали

core-community-too-many-roles-carry = Премногу улоги за пренесување

core-community-the-control-plane-couldn-t-be = Управувачките податоци не се прочитаа целосно; ништо не е сменето

core-community-member-holds-permissions-their = Членот има дозволи што ти ги немаш, па одлуките на членот не може да се задржат; побарај од некој што ги има

core-community-member-decided-more-than = Членот има повеќе одлуки отколку што собира еден запис; ништо не е сменето

core-community-member-earlier-record-being = Претходниот запис за членот во моментов не е достапен; ништо не е сменето, обиди се повторно за кратко

core-community-only-owner-sets-owner = Само сопственикот си ги поставува своите улоги

core-community-owner-holds-roles-only = Сопственикот може да има улоги само со новите улоги

core-community-only-change-roles-members = Можеш да менуваш улоги само на членови под тебе

core-community-grant-beneath-own-role = Не можеш да ја доделиш „{ $role }“: не е под твојата улога

core-community-remove-beneath-own-role = Не можеш да ја одземеш „{ $role }“: не е под твојата улога

core-community-member-holds-most-roles = Членот може да има најмногу { $max } улоги

core-community-give-opens-access-someone = Не можеш да дадеш { $what }: отвора { $channels } до кои немаш пристап. Нека го направи тоа некој со пристап или прво обезбеди си пристап.

core-community-member-current-grant-could = Сегашните улоги на членот не може да се преземат; обиди се повторно кога релеите ќе ги достават управувачките податоци

core-community-editing-banlist-needs-ban = За уредување на листата на банирани ти треба дозвола за банирање

core-community-you-do-not-outrank-a-member = Банот опфаќа член што не е под тебе

core-community-private-channel-details-sealed = Деталите за приватниот канал се заклучени со клуч што го нема на уредов

core-community-history-read-full-try = Историјата на заедницата не се прочита целосно; обиди се повторно за момент

core-move-relay-address = { $address } не е адреса на релеј

core-move-community-needs-least-one = Заедницата мора да има барем еден релеј

core-move-community-lists-most-relays = Заедницата може да има најмногу { $max } релеи

core-move-answer = { $relay } не одговори

core-move-account-changed-during-move = Сметката се смени за време на преместувањето

core-move-accept-which-concord-community = { $relay } не прифаќа { $what }, а тоа ѝ треба на секоја заедница на Concord, па ништо не е сменето. Одговорот беше: { $error }

core-move-rate-limiting-check-relay = Ја ограничуваше проверката, а релеј што под оптоварување го отфрла прифатеното би губел објави кога во заедницата има многу активност.

core-move-said-saved-test-but = { $relay } пријави дека зачувал пробен запис ({ $what }), но не го враќа, па ништо не е сменето.{ $load }

core-move-only-reached-over-device = До { $relay } се стигнува само преку { $kind }, а уредов во моментов не користи { $kind }, па не можеше да се провери и ништо не е сменето.

core-move-checking = Се проверува { $relay }

core-move-checking-relays = { $count ->
    [one] Се проверува { $count } релеј
   *[other] Се проверуваат { $count } релеи
}

core-move-copying-message-history-far = Се копира историјата на пораки (досега { $count })

core-move-refused-some-message-history = { $relay } одби дел од историјата на пораки ({ $error })

core-move-catching-up-anything-posted = Се презема и она што е објавено во меѓувреме

core-move-channel-histories-read-whole = { $count ->
    [one] Историјата на { $count } канал не се прочита целосно
   *[other] Историјата на { $count } канали не се прочита целосно
} од старите релеи, па на новите може да недостигаат некои стари објави

core-move-reading-community-from-relays = Се чита заедницата од нејзините релеи

core-move-none-relays-could-read = Ниту еден од релеите не можеше да се прочита

core-move-read-end = { $relay } не можеше да се прочита до крај

core-move-read-whole = Не можеше да се прочита целосно

core-move-community-rules-read-full = Правилата на заедницата не се прочитаа целосно ({ $error }), па ништо не е сменето.

core-move-parts-community-history-read = { $count ->
    [one] { $count } дел од историјата на заедницата не се прочита целосно
   *[other] { $count } делови од историјата на заедницата не се прочитаа целосно
} од старите релеи

core-move-copying-community-structure = Се копира структурата на заедницата

core-move-accept-all-community-events = { $relay } не ги прифати сите настани на заедницата, па ништо не е сменето. Одговорот беше: { $error }

core-move-confirming-holds = Се потврдува дека { $relay } ги има податоците

core-move-accepted-community-events-but = { $relay } ги прифати настаните на заедницата, но не ги враќа сите, па ништо не е сменето.

core-move-announcing-move = Се објавува преместувањето

core-move-community-no-longer-held = Заедницата веќе ја нема на уредов

core-move-community-relays-changed-while = Релеите на заедницата се сменија за време на преместувањето, па ништо не е објавено; обиди се повторно

core-move-none-current-relays-took = Ниту еден од сегашните релеи не ја прими објавата, па членовите не можеа да дознаат за преместувањето и ништо не е сменето ({ $error })

core-move-take-announcement = { $relay } не ја прими објавата ({ $error })

core-move-updating-community-list = Се ажурира твојата листа на заедници

core-channel-join-calls-channel = Не можеш да влегуваш во повици во овој канал

core-channel-only-channel-writers-post = Овде може да објавуваат само тие што имаат право да пишуваат во каналот

core-crypto-account-changed-before-write = Сметката се смени пред зачувувањето; нејзиниот клуч веќе не е отклучен

core-crypto-decryption-failed-wrong-key = Дешифрирањето не успеа (погрешен клуч или оштетени податоци)

core-crypto-account-key-derivation-from = Клучот на сметката е создаден со понова верзија на Vector; ажурирај за да ја отклучиш

core-crypto-account-key-derivation-record = Записот за клучот на сметката е оштетен

core-crypto-account-encryption-changed-while = Шифрирањето на сметката се смени за време на отклучувањето; внеси го PIN-от повторно

core-crypto-incorrect-password = Погрешна лозинка

core-crypto-encryption-failed = Шифрирањето не успеа: { $error }

core-crypto-file-too-large-encrypt = Датотеката е преголема за шифрирање како еден прилог (над 64 GiB)

core-crypto-refusing-download-name-outside = Одбиено: името на преземената датотека води надвор од папката за преземања

core-crypto-file-changed-while-being = Датотеката се смени додека се испраќаше. Прикачи ја повторно за да ја испратиш.

core-delete-account-changed-before-deletion = Сметката се смени пред да се потпише бришењето

core-emoji-pack-not-found-any = Пакетот го нема на ниту еден релеј

core-emoji-equip-most-packs-remove = Можеш да користиш најмногу { $max } пакети. Отстрани некој за да додадеш друг.

core-emoji-pack-hold-most-emojis = Пакетот може да има најмногу { $max } емоџија.

core-emoji-cannot-delete-pack-own = Не можеш да избришеш туѓ пакет

core-emoji-account-swapped-during-reorder = Сметката се смени за време на преуредувањето — прекинато

core-send-too-large-send-once = Преголемо за испраќање: { $size } по шифрирањето, а релеите примаат најмногу 64 KB

core-send-read-file = Датотеката не може да се прочита: { $error }

core-send-upload-failed = Прикачувањето не успеа:

core-send-upload-failed-error = Прикачувањето не успеа: { $error }

core-send-no-relay-accepted-message = Ниту еден релеј не ја прифати пораката.

core-send-failed-send-dm-after = Директната порака не е испратена по { $max } обиди (ниту еден релеј не ја прифати)

core-send-invalid-npub = Неважечки npub: { $error }

core-i2p-service-port-i2p-sam = Услугата на порта { $port } не е I2P SAM-мост.

core-i2p-sam-port = SAM { $version } на порта { $port }

core-i2p-not-answering = Не одговара

core-i2p-building = Се гради… { $seconds } сек.

core-i2p-off-i2p-only = Исклучено (Само I2P)

core-i2p-no-outproxy-answering = Не одговара ниту еден излезен прокси

core-i2p-through = Преку { $name }

core-i2p-not-used-yet = Сè уште не е користено

core-i2p-reach-i2p-router-127 = Твојот I2P-рутер не е достапен на 127.0.0.1:{ $port }.

core-i2p-router-open-session = Рутерот не можеше да отвори сесија: { $error }

core-i2p-lost-i2p-session-reconnecting = I2P-сесијата се прекина. Повторно поврзување.

core-i2p-refused-port = Одбиена порта { $port } ({ $code })

core-i2p-busy = Зафатено ({ $code })

core-i2p-router-closed-session = Рутерот ја затвори сесијата

core-i2p-router-closed-connection = Рутерот ја затвори врската

core-i2p-no-router-answered-port = На порта { $port } не одговори ниту еден рутер

core-i2p-found-router-sam = Пронајден е рутер. SAM { $version }.

core-i2p-no-router-answered-on-this-port = На оваа порта не одговори ниту еден рутер.

core-i2p-port-sam-bridge = Оваа порта не е SAM-мост.

core-i2p-router-asks-sam-username = Рутерот бара корисничко име и лозинка за SAM.

core-i2p-router-turned-down-sam = Рутерот ги одби корисничкото име или лозинката за SAM.

core-i2p-router-sam-too-old = SAM на твојот рутер е престар. За Vector е потребна верзија 3.2 или понова.

core-i2p-router-speaks-sam-vector = Твојот рутер користи SAM { $version }. За Vector е потребна верзија 3.2 или понова.

core-i2p-looking = Се бара…

core-i2p-tunnels = Тунели

core-i2p-ready = Подготвено

core-i2p-waiting = Се чека…

core-image-svg-images-supported-use = SVG-сликите не се поддржани; користи PNG, JPEG, GIF или WebP

core-image-not-image-vector-read = Vector не може да ја прочита сликата (PNG, JPEG, GIF или WebP)

core-image-read-strip-metadata = Датотеката { $format } не може да се прочита за да се отстранат метаподатоците

core-image-x-too-many-pixels = Сликата е { $width }x{ $height }: премногу пиксели за обработка

core-image-brought-under-kb = Сликата не може да се намали под { $size } KB

core-image-gif-declares-x-canvas = GIF-от има платно од { $width }x{ $height }; најмногу е 4096x4096

core-inbox-i2p-only-their-inbox = „Само I2P“ е вклучено, па приемните релеи од другата страна се исклучени.

core-inbox-their-inbox-relays-only = До приемните релеи од другата страна се стигнува само преку { $network }.

core-inbox-none-their-inbox-relays = Ниту еден приемен релеј од другата страна не е достапен на оваа мрежа.

core-inbox-i2p-only-vector-find = „Само I2P“ е вклучено, па Vector не може да ги најде приемните релеи од другата страна.

core-inbox-vector-find-their-inbox = Vector не може да ги најде приемните релеи од другата страна на оваа мрежа.

core-app-dms-no-per-message = Директните пораки немаат посебен рок по порака

core-app-only-own-author-withdraw = Секој може да ја повлече само својата реакција

core-app-empty-image-file = Празна датотека со слика

core-app-no-blossom-servers-configured = Нема поставено сервери за Blossom

core-app-not-vector-invite-link = Ова не е линк за покана за Vector

core-app-community-been-dissolved-invite = Заедницата е распуштена — поканата е отстранета

core-app-npub-hex-pubkey = { $bot } не е npub ниту hex-клуч

core-app-empty-file = Празна датотека

core-app-community-been-dissolved = Заедницата е распуштена

core-app-reacted-message-not-found = Пораката за реакцијата не е пронајдена

core-app-message-not-found-already = Пораката не е пронајдена (можеби е веќе избришана)

core-app-no-such-channel-community = Нема таков канал во заедницата

core-app-private-channel-no-key = Приватниот канал сè уште нема клуч (се чека нов)

core-app-moderation-tools-require-concord = За модераторските алатки е потребна заедница на Concord v2

core-app-policies-require-concord-v2 = За политиките е потребна заедница на Concord v2

core-app-policy-exceeds-maximum-document = Политиката ја надминува најголемата дозволена големина

core-app-none-relays-answered = Не одговори ниту еден од твоите релеи

core-app-founding-requires-concord-v2 = За повторно основање е потребна заедница на Concord v2

core-app-kicking-requires-concord-v2 = За исфрлање е потребна заедница на Concord v2

core-app-pins-only-available-concord = Закачените пораки се достапни само во заедници на Concord v2

core-app-message-not-pinned = Таа порака не е закачена

core-app-pin-carries-no-attachment = Закачената порака нема прилог

core-app-roles-need-concord-v2 = За улогите е потребна заедница на Concord v2

core-app-new-roles-channel-access = Со новите улоги, пристапот се поставува на самиот канал

core-app-needs-concord-v2-community = За ова е потребна заедница на Concord v2

core-app-rescuing-requires-concord-v2 = За враќање членови е потребна заедница на Concord v2

core-app-community-image-url-refused = Адресата на сликата на заедницата е одбиена: { $error }

core-app-community-image-too-large = Сликата на заедницата е преголема

core-app-community-image-failed-integrity = Сликата на заедницата не ја помина проверката на интегритет

core-app-relay-address = { $relay } не е адреса на релеј

core-app-voice-relay-https-address = { $relay }: гласовниот релеј мора да има адреса https://

core-app-most-voice-relays = Најмногу { $max } гласовни релеи

core-app-join-leave-messages-go = Пораките за влегување и напуштање одат во канал за разговор

core-app-new-members-start-public = Новите членови почнуваат во јавен текстуален канал или форум

core-app-send-uncompressed-share = { $error }; испрати некомпресирано за да се сподели како што е

core-app-invalid-nsec = Неважечки nsec: { $error }

core-media-file-changed-while-being = Датотеката се смени додека се преместуваше

core-media-keep-file = Датотеката не можеше да се зачува: { $error }

core-net-only-http-urls-allowed = Дозволени се само адреси HTTP(S)

core-net-private-internal-ip-addresses = Приватни и внатрешни IP-адреси не се дозволени

core-net-local-hostnames-not-allowed = Локални имиња на сервери не се дозволени

core-net-vector-open-local-proxy = Vector не можеше да го отвори својот локален прокси.

core-net-network-changed = Мрежата се смени.

core-embed-not-post-article-video = Ова не води до објава, статија или видео

core-embed-not-found-any-relay = Го нема на ниту еден релеј

core-embed-repost-say-what-reposted = Во споделувањето не пишува што е споделено

core-embed-reposted-post-wasn-found = Споделената објава не е пронајдена

core-embed-unsupported-nostr-event-kind = Неподдржан настан на Nostr (тип { $kind })

core-notify-sent-message = Испратена е порака

core-notify-sent-you-a-message = Ти испрати порака

core-notify-new-message = Нова порака

core-notify-received-message = Имаш нова порака

core-pins-pin-up-chats-unpin = Можеш да закачиш најмногу { $max } разговори — прво откачи некој

core-pins-chat-not-pinned = Тој разговор не е закачен

core-profile-relays-one-vector-read = Vector не може да го прочита твојот профил на релеите, па го остави како што е

core-profile-find-profile-relays = Твојот профил не е пронајден на твоите релеи

core-profile-read-profile-from-relays = Твојот профил не можеше да се прочита од твоите релеи

core-rail-arranged-newer-version-vector = Страничната лента е средена со понова верзија на Vector

core-rail-holds-most-folders = Во страничната лента може да има најмногу { $max } папки

core-rail-no-such-folder = Нема таква папка

core-rail-no-such-row = Нема таков ред

core-rail-no-such-community = Нема таква заедница

core-download-file-exceeds-maximum-download = Датотеката ја надминува најголемата дозволена големина за преземање

core-download-cancelled = Преземањето е откажано

core-download-failed-prepare-download = Подготовката на преземањето не успеа

core-download-failed-save-download = Преземеното не можеше да се зачува

core-expiry-message-already-expired = Пораката е веќе истечена

core-signer-network-changed-try-again = Мрежата се смени. Обиди се повторно.

core-signer-connected-yet = Твојот потпишувач сè уште не е поврзан.

core-signer-invalid-bunker-url = Неважечка адреса на bunker: { $error }

core-start-pinned = Тоа не може да се закачи

core-start-pins-were-arranged-newer = Закачените ставки се средени со понова верзија на Vector; ажурирај за да ги менуваш

core-start-holds-up-pins = Во главното мени може да има најмногу { $max } закачени ставки

core-sync-archive-full-chats = Архивата е полна ({ $max } разговори)

core-sync-still-syncing-settings-try = Поставките сè уште се синхронизираат, обиди се повторно за момент

core-sync-list-full-would-no = Листата е полна: со уште една ставка веќе не би се собрала во еден настан

core-tor-exit-timed-out-reaching = На излезниот јазол на Tor му истече времето додека се поврзуваше со серверот.

core-tor-timed-out-building-path = Времето истече додека Tor градеше патека. Обиди се повторно.

core-tor-server-refused-connection-from = Серверот ја одби врската од Tor.

core-tor-no-tor-exit-allows = Ниту еден излезен јазол на Tor не ја дозволува оваа порта.

core-tor-exit-find-server = Излезниот јазол на Tor не го најде серверот.

core-tor-exit-reach-server = Излезниот јазол на Tor не стигна до серверот.

core-tor-server-closed-connection = Серверот ја затвори врската.

core-tor-relays-busy-try-again = Релеите на Tor се зафатени. Обиди се повторно.

core-tor-onion-service-found = Оваа onion-услуга не може да се најде.

core-tor-onion-service-online-right = Оваа onion-услуга во моментов не е онлајн.

core-tor-reach-onion-service = Нема врска со оваа onion-услуга.

core-tor-onion-service-answered-incorrectly = Оваа onion-услуга одговори неправилно.

core-tor-onion-service-needs-key = За оваа onion-услуга е потребен клуч што Vector го нема.

core-tor-onion-address-valid = Onion-адресата не е важечка.

core-tor-reach-server = Tor не стигна до серверот.

core-tor-needs-data-directories = На Tor му се потребни неговите папки за податоци.

core-tor-timed-out-after = Времето за Tor истече по { $seconds } сек.

core-tor-closed-connection = Tor ја затвори врската.

core-tor-program-port-tor = Програмата на оваа порта не е Tor.

core-tor-refused-vector-connection = Tor ја одби врската од Vector.

core-tor-answered-incorrectly = Tor одговори неправилно.

core-tor-exit-policy-refused-connection = Излезните правила на Tor ја одбија врската.

core-tor-exit-reach-server-network = Излезниот јазол на Tor не стигна до мрежата на серверот.

core-tor-onion-service-descriptor-invalid = Описот на оваа onion-услуга е неважечки.

core-tor-waiting-tor-port-open = Се чека Tor на порта { $port }. Отвори го Tor Browser или стартувај го tor.

core-tor-waiting-tor-open-tor = Се чека Tor. Отвори го Tor Browser или стартувај го tor.

core-tor-vector-built-without-tor = Оваа верзија на Vector е изградена без функцијата `tor`.

core-tor-install-via-brew-install = Инсталирај со `brew install obfs4proxy`.

core-tor-install-via-apt-install = Инсталирај со `apt install obfs4proxy` (или со менаџерот на пакети на твојата дистрибуција).

core-tor-download-obfs4proxy-exe-from = Преземи `obfs4proxy.exe` од torproject.org и додај го во PATH.

core-tor-obfs4-supported-android-yet = Obfs4 сè уште не е поддржан на Android.

core-tor-install-obfs4proxy-platform-add = Инсталирај `obfs4proxy` за твојата платформа и додај го во PATH.

core-tor-obfs4-bridges-configured-but = Поставени се мостови obfs4, но `obfs4proxy` (или `lyrebird`) не е пронајден. { $hint }

core-tor-not-running = Tor не работи

core-transfer-code-look-right-number = Кодот не изгледа точно. Треба да има број и три збора, на пример 7-orbit-lemon-stage.

core-transfer-one-code-words-check = „{ $word }“ не е од зборовите за код. Провери дали е добро напишан.

core-transfer-account-no-key-device = Оваа сметка нема клуч на уредов што може да се пренесе

core-transfer-newer-transfer-replaced-one = Понов пренос го замени овој

core-transfer-no-transfer-running = Нема пренос во тек

core-transfer-codes-match-check-code = Кодовите не се совпаднаа. Провери го кодот и обиди се повторно.

core-transfer-another-device-tried-use = Друг уред се обиде да го искористи кодот, па преносот запре. Почни повторно со нов код.

core-transfer-both-devices-signed-new = На двата уреда веќе има најавена сметка. На новиот уред, избери „Најави се со друг уред“ на екранот за најава.

core-transfer-neither-device-signed-signed = Ниту на еден уред нема најавена сметка. На уредот каде што имаш сметка, отвори ги поставките и избери „Најави се на друг уред“.

core-transfer-other-device-running-different = На другиот уред работи друга верзија на Vector. Ажурирај ги двата и обиди се повторно.

core-transfer-declined-other-device = Преносот е одбиен на другиот уред.

core-transfer-account-arrive-intact-nothing = Сметката не стигна цела, па ништо не е зачувано. Обиди се повторно.

core-transfer-number-entered-wrong-too = Бројот е внесен погрешно премногу пати. Почни одново.

core-transfer-something-went-wrong-between = Нешто тргна наопаку меѓу уредите. Обиди се повторно.

core-transfer-both-devices-same-side = Двата уреда се на иста страна од преносот. На едниот треба да има најавена сметка, а другиот да е нов.

core-transfer-the-number-was-entered-wrong-too = Бројот е внесен погрешно премногу пати на другиот уред. Почни одново.

core-transfer-other-device-stopped-waiting = Другиот уред престана да чека. Почни одново.

core-transfer-cancelled-other-device = Преносот е откажан на другиот уред.

core-transfer-lost-connection-relays-check = Врската со релеите се прекина. Провери ја врската и дали часовникот на уредот е точен.

core-transfer-nothing-happened-while-transfer = Подолго време ништо не се случи, па преносот запре. Почни одново кога сакаш.

core-transfer-code-expired-start-again = Кодот истече. Почни одново за да добиеш нов.

core-transfer-reach-relays-check-connection = Релеите не се достапни. Провери ја врската и обиди се повторно.

core-network-valid-server-address = Ова не е важечка адреса на сервер.

core-network-enter-b32-i2p-address = Внеси адреса .b32.i2p.

core-network-enter-onion-address = Внеси адреса .onion.

core-network-addresses-supported-yet = Адреси од типот { $kind } сè уште не се поддржани.

core-network-already-running = Веќе работи една мрежа.

core-network-add-up-8-outproxies = Можеш да додадеш најмногу 8 излезни проксија.

core-network-enter-name-up-32 = Внеси име со најмногу 32 знаци.

core-network-enter-b32-i2p-i2p = Внеси адреса .b32.i2p или .i2p.

core-network-outproxy-already-list = Овој излезен прокси е веќе во листата.

core-network-keep-one-outproxy-turn = Остави барем еден излезен прокси вклучен или вклучи „Само I2P“.

core-network-save-applies-until-vector = Ова не се зачува. Важи додека не се рестартира Vector.


core-network-vector-still-connecting = Vector сè уште се поврзува.

core-network-still-connecting = { $network } сè уште се поврзува.

core-network-cant-reach-tor = Tor не е достапен на 127.0.0.1:{ $port }.

core-network-i2p-name-router-address = Ова I2P-име го нема во адресарот на твојот рутер. Користи ја адресата .b32.i2p.

core-network-i2p-address-online-right = Оваа I2P-адреса во моментов не е онлајн.

core-network-outproxy-reach-server = Излезниот прокси { $name } не стигна до серверот.

core-network-no-outproxy-here-allows = Ниту еден излезен прокси овде не ја дозволува порта { $port }.

core-network-timed-out = Времето истече.

core-network-use-wss-ws-i2p = Користи wss://, или ws:// за адреса .i2p или .onion.

core-network-relay-url-must-include = Во адресата на релејот мора да има име на сервер

core-network-server-only-reachable-over = До серверот се стигнува само преку { $network }.

core-network-vector-reach-addresses-yet = Vector сè уште не може да стигне до адреси на { $network }.

core-network-i2p-only-server-off = „Само I2P“ е вклучено, па овој сервер е исклучен.

core-network-i2p-reach-bare-ip = I2P не може да се поврзе со обична IP-адреса.

core-network-local-addresses-reachable-over = До локални адреси не се стигнува преку I2P.

core-network-blocked = Блокирано: { $detail }

core-network-inside = Во { $network }

core-network-through-onion-address = Преку својата onion-адреса
core-network-through-i2p-address = Преку својата I2P-адреса

core-network-through-tor = Преку Tor

core-network-through-outproxy = Преку излезниот прокси { $name }

core-network-through-an-outproxy = Преку излезен прокси

core-network-build-include = Оваа верзија не содржи { $network }.

core-network-look-up-i2p-only = Не може да се провери во режимот „Само I2P“.

core-network-relay-no-onion-address = Релејот не наведува onion-адреса.
core-network-relay-no-i2p-address = Релејот не наведува I2P-адреса.

core-network-relay-onion-address = Релејот наведува onion-адреса.
core-network-relay-i2p-address = Релејот наведува I2P-адреса.

core-network-checked-serves = Проверено. Води до { $host }.

core-network-address-serve-vector-use = Адресата не води до { $host }. Vector нема да ја користи.

core-network-connect-check-address = Поврзи се на { $network } за да ја провериш адресата.

core-network-server-no-onion-address = Серверот сè уште нема onion-адреса.
core-network-server-no-i2p-address = Серверот сè уште нема I2P-адреса.

core-network-cancelled = Откажано.

core-wallpaper-image-too-large-mb = Сликата е преголема ({ $size } MB). Позадината може да има најмногу { $max } MB.

core-wallpaper-wallpapers-must-image-files = Позадината мора да биде слика.

core-wallpaper-svg-too-complex-use = SVG-датотеката е премногу сложена за позадина.

core-wallpaper-no-wallpaper-preview-publish = Нема преглед на позадината за објавување. Прво избери слика.

core-wallpaper-upload-failed = Прикачувањето на позадината не успеа: { $error }

core-wallpaper-send-wallpaper-check-relays = Позадината не е испратена. Провери дали се достапни релеите што ги делиш со соговорникот, па обиди се повторно. ({ $error })

core-wallpaper-download-failed = Преземањето на позадината не успеа: { $error }

core-wallpaper-remove-wallpaper-check-relays = Позадината не е отстранета. Провери дали се достапни релеите што ги делиш со соговорникот, па обиди се повторно. ({ $error })

core-permission-read-clipboard = Читање од таблата со исечоци

core-permission-write-clipboard = Запишување во таблата со исечоци

core-permission-autoplay-media = Автоматско пуштање медиуми

core-permission-screen-capture = Снимање на екранот

core-permission-midi-devices = MIDI-уреди

core-permission-keep-screen = Екранот да остане вклучен

core-permission-speaker-selection = Избор на звучник

core-permission-light-sensor = Сензор за светлина

core-permission-access-microphone-voice-chat = Пристап до микрофонот за гласовен разговор или снимање

core-permission-access-camera-video-calls = Пристап до камерата за видеоповици или фотографии

core-permission-access-device-location = Пристап до локацијата на уредот

core-permission-read-text-from-clipboard = Читање текст од таблата со исечоци

core-permission-copy-text-clipboard = Копирање текст во таблата со исечоци

core-permission-enter-fullscreen-mode = Отворање на цел екран

core-permission-automatically-play-audio-video = Автоматско пуштање звук и видео

core-permission-capture-screen-window = Снимање на екранот или на прозорец

core-permission-connect-midi-instruments-controllers = Поврзување со MIDI-инструменти и контролери

core-permission-play-video-floating-window = Пуштање видео во лебдечки прозорец

core-permission-prevent-screen-from-sleeping = Спречување екранот да заспие

core-permission-choose-which-speaker-use = Избор од кој звучник ќе се слуша звукот

core-permission-detect-device-acceleration-movement = Следење на забрзувањето и движењето на уредот

core-permission-detect-device-rotation-orientation = Следење на вртењето и положбата на уредот

core-permission-access-compass-magnetic-field = Пристап до компасот и магнетното поле

core-permission-detect-ambient-light-levels = Мерење на светлината во околината

core-permission-connect-bluetooth-devices = Поврзување со Bluetooth-уреди

core-permission-camera = Камера

core-permission-location = Локација

core-permission-fullscreen = Цел екран

core-permission-accelerometer = Акцелерометар

core-permission-gyroscope = Жироскоп

core-permission-magnetometer = Магнетометар

core-permission-bluetooth = Bluetooth

core-miniapp-listing-keeps-app-id = ID на апликацијата во огласот не се менува

core-miniapp-only-publisher-edit-listing = Огласот може да го уредува само тој што го објавил

core-miniapp-realtime-unavailable = Врската во живо не е достапна: { $error }

core-miniapp-not-community-channel = Ова не е канал во заедница

core-miniapp-invalid-mini-app = Неважечка мини апликација: { $error }

core-miniapp-invalid-manifest-too-large = Неважечки манифест: преголем е

core-miniapp-invalid-manifest = Неважечки манифест: { $error }

core-search-prepare-failed = Пребарувањето не можеше да се подготви: { $error }

core-search-query-failed = Пребарувањето не успеа: { $error }
core-signer-not-answering = Потпишувачот не одговара. Провери дали е отворен и поврзан на интернет.
core-signer-undecided = Потпишувачот не доби одговор навреме. Одобри го барањето таму, па обиди се повторно.
core-signer-relays-unreachable = Не може да се стигне до ниту едно реле на потпишувачот. Провери ја врската.
core-signer-declined = Потпишувачот го одби барањето.
core-signer-dismissed = Потпишувачот беше затворен пред да одговори.
core-signer-needs-foreground = Потпишувачот бара твое одобрување. Отвори го Vector и обиди се повторно.
core-signer-missing = Апликацијата на потпишувачот повеќе не е инсталирана. Инсталирај ја повторно, па обиди се пак.

core-dm-already-holds-pins = Овој разговор веќе има { $max } закачени пораки. Прво откачи некоја.
