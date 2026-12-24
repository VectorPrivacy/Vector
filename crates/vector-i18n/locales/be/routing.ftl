### be: machine-drafted, awaiting review by native speakers.

routing-standard = Стандартная

routing-in-use = Выкарыстоўваецца

routing-choose = Выберыце, як Vector падключаецца да сеткі.

routing-missing = У гэтай зборцы няма { $network }.

routing-direct-note = Падключаецца да рэлеяў і сервераў напрамую.

routing-connected = Падключана.

routing-bootstrapping-at = Падключэнне да сеткі: { $percent }%…

routing-bootstrapping = Падключэнне да сеткі…

routing-failed = Не ўдалося запусціць.

routing-starting = Запуск…

routing-connected-inside = Падключана толькі ўнутры I2P.

routing-finding-router = Шукаем ваш маршрутызатар…

routing-building-tunnels = Пабудова тунэляў…

routing-not-in-use = Не выкарыстоўваецца.

routing-held-call = Каб змяніць сетку, завяршыце званок.

routing-held-tor = Пачакайце, пакуль Tor падключыцца.

routing-retrying-in = Новая спроба праз { $seconds } с.

routing-retry-now = Паўтарыць зараз

routing-retry = Паўтарыць

routing-choose-title = Выберыце сетку

routing-tor-title = Накіроўваць трафік праз Tor

routing-direct-title = Прамое злучэнне

routing-route-through = Накіроўваць трафік праз { $network }

routing-spoken-connected = { $network }: падключана.

routing-spoken-failed = { $network }: не ўдалося запусціць.

routing-spoken-connecting = { $network }: падключэнне.

routing-visit-tor = Адкрыць torproject.org

routing-use = Выбраць: { $network }

routing-tor-external = Выкарыстоўваць запушчаны Tor

routing-save = Захаваць

routing-find = Знайсці

routing-port = Порт

routing-found-tor-browser = Знойдзены Tor Browser на порце { $port }.

routing-found-tor = Знойдзены Tor на порце { $port }.

routing-no-tor = Tor не знойдзены. Адкрыйце Tor Browser або запусціце tor.

routing-bridges = Выкарыстоўваць масты

routing-multi-circuit = Некалькі ланцугоў

routing-bridges-none = Масты не наладжаны.

routing-bridges-count = { $count ->
    [one] Наладжаны { $count } мост
    [few] Наладжаны { $count } масты
    [many] Наладжана { $count } мастоў
   *[other] Наладжана { $count } моста
}

routing-obfs4-missing = Для мастоў obfs4 трэба ўсталяваць obfs4proxy. Без яго захаваць не ўдасца.

routing-bridges-hint = Па адным мосце ў радку. Раім obfs4 (абыходзіць DPI). Для прыватных мастоў падыдзе і звычайны запіс: IP:порт і адбітак.

routing-bridges-get = Атрымаць масты можна на bridges.torproject.org.

routing-apply-reconnect = Прымяніць і перападключыцца

routing-circuit-new-tip = Пабудаваць новы ланцуг

routing-circuit-new = Новы

routing-circuits = Ланцугі

routing-circuit-active = Актыўны ланцуг

routing-circuits-external = Ланцугі будуе гэты Tor. Кнопка «Новы» дае кожнаму серверу новы ланцуг.

routing-circuits-active = { $count ->
    [one] актыўны ланцуг
    [few] актыўныя ланцугі
    [many] актыўных ланцугоў
   *[other] актыўнага ланцуга
}

routing-circuits-across = Рэлеяў і сервераў: { $hosts }. Ланцуг кожнага — у яго звестках.

routing-circuit-building = Пабудова ланцуга…

routing-circuit-failed = Не ўдалося: { $error }

routing-circuit-none = Няма актыўнага ланцуга.

routing-hop-guard = Уваходны

routing-hop-middle = Прамежкавы

routing-hop-exit = Выхадны

routing-hop-onion = Onion

routing-hop-rendezvous = Пункт сустрэчы

routing-hop-bridge = { $position } · мост

routing-connection = Злучэнне

routing-test = Праверыць

routing-router = Маршрутызатар

routing-signs-in-as = Уваходзіць як { $user }.

routing-remove = Прыбраць

routing-sam-password = Пароль SAM

routing-username = Імя карыстальніка

routing-password = Пароль

routing-add-sam-password = Дадаць пароль SAM

routing-address = Адрас

routing-address-account = вашы рэлеі

routing-address-shared = іншыя серверы

routing-new-address = Новы адрас

routing-renew = Абнавіць

routing-i2p-only = Толькі I2P

routing-stranded = Ніводнага з вашых рэлеяў няма ў I2P.

routing-open-network = Адкрытая сетка

routing-only-note = Толькі серверы I2P і дададзеныя вамі адрасы I2P.

routing-outproxies = Выхадныя проксі

routing-reset = Скінуць

routing-move-up = Вышэй

routing-move-down = Ніжэй

routing-stale = Апошнія вядомыя звесткі. I2P не падключаны.

routing-on = Укл.

routing-off = Выкл.

routing-name = Назва

routing-add-outproxy = Дадаць выхадны проксі

routing-outproxies-max = Выхадных проксі можна дадаць не больш за { $count }.

routing-foot = Працуе з i2pd або Java I2P, калі ўключаны SAM.

routing-health-untried = Яшчэ не выкарыстоўваўся

routing-health-resting = Паўза { $minutes } хв

routing-health-failing = Збоі

routing-health-ok = Працуе

routing-health-ok-except = Працуе, акрамя партоў: { $ports }

routing-health-refuses = Не прымае парты: { $ports }

routing-health-unreached = Сувязі яшчэ не было

routing-notice-router-unreachable = Маршрутызатар I2P не адказвае.

routing-notice-sam-refused = На гэтым порце няма маршрутызатара I2P.

routing-notice-sam-too-old = Маршрутызатар I2P састарэлы для Vector.

routing-notice-sam-auth-required = Маршрутызатар I2P патрабуе пароль.

routing-notice-sam-auth-failed = Маршрутызатар I2P не прыняў пароль.

routing-notice-session-failed = Маршрутызатар I2P не змог адкрыць сеанс.

routing-notice-session-lost = Перападключэнне да I2P.

routing-notice-tor-failed = Tor не змог падключыцца.

routing-notice-not-starting = { $network } не запускаецца.

routing-notice-unnamed-not-starting = Сетка не запускаецца.

routing-notice-stranded = Уключаны рэжым «Толькі I2P», а вашых рэлеяў у I2P няма.

routing-notice-no-outproxy = Цяпер ніводзін выхадны проксі не адказвае.

routing-new-address-toast = Новы адрас I2P ужо працуе.

routing-port-auto = Аўта

routing-i2p-only-ask = Уключыць рэжым «Толькі I2P»?

routing-i2p-only-ask-text = Ніводнага з вашых рэлеяў няма ў I2P. Усё роўна ўключыць «Толькі I2P»?

routing-i2p-only-ask-confirm = Уключыць

routing-outproxy-remove-ask = Прыбраць { $name }?

routing-outproxy-remove-text = Vector больш не будзе карыстацца гэтым выхадным проксі.

routing-outproxies-reset-ask = Вярнуць убудаваныя выхадныя проксі?

routing-outproxies-reset-own = Дададзеныя вамі выхадныя проксі будуць выдалены.

routing-outproxies-reset-order = Вернецца ўбудаваны парадак.

routing-address-copied = Адрас скапіяваны

routing-no-router = На порце { $port } маршрутызатар I2P не адказаў.

routing-switch-i2p-ask = Перайсці на I2P?

routing-switch-i2p-text = { $reason } Усё роўна перайсці?

routing-switch = Перайсці

routing-keep-realtime-ask = Працягнуць сеанс міні-праграмы?

routing-keep-realtime-text = Яна падключаецца напрамую, у абыход { $network }.

routing-keep-realtime-end = Завяршыце сеанс, каб увесь трафік ішоў праз { $network }.

routing-keep = Працягнуць

routing-end = Завяршыць

routing-bridges-add-apply = Дадайце радкі мастоў і націсніце «Прымяніць і перападключыцца».

routing-bridges-add-save = Дадайце радкі мастоў і націсніце «Захаваць».

routing-bridges-enabling = Уключаем масты і перападключаемся…

routing-bridges-disabling = Выключаем масты і перападключаемся…

routing-bridges-applying = Прымяняем і перападключаемся…

routing-bridges-saving = Захаванне…

routing-bridges-enabled = Масты ўключаны. Tor падключаны зноў.

routing-bridges-disabled = Масты выключаны. Tor зноў падключаны, ужо напрамую.

routing-bridges-on = Масты ўключаны. Tor будзе падключацца праз іх.

routing-bridges-off = Масты выключаны. Tor будзе падключацца напрамую.

routing-bridges-saved = Масты захаваны. Tor будзе іх выкарыстоўваць.

routing-bridges-applied = Масты прыменены. Tor падключаны зноў.

routing-port-range = Увядзіце порт ад 1 да 65535.

routing-pref-not-loaded = Налада сеткі яшчэ не загрузілася.

routing-change-before-login = Тут змяніць сетку можна толькі да ўваходу.

routing-finish-signer = Спачатку завяршыце або скасуйце падключэнне падпісанта.

routing-end-call = Каб змяніць сетку, завяршыце званок.

routing-save-failed = Не ўдалося захаваць выбар сеткі. Ён дзейнічае да перазапуску Vector.

routing-alias-needs-network = Каб праверыць гэты адрас, падключыцеся праз Tor або I2P.

routing-alias-own-relays = Vector шукае такія адрасы толькі для вашых рэлеяў.

routing-tor-before-login = Тут уключыць або выключыць Tor можна толькі да ўваходу.

routing-circuit-timeout = Ланцуг не адказаў своечасова (20 с)
