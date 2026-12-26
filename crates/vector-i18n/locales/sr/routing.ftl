### sr: machine-drafted, awaiting review by native speakers.

routing-standard = Стандардна веза

routing-in-use = Користи се

routing-choose = Изабери како се Vector повезује.

routing-missing = Ова верзија не подржава { $network }.

routing-direct-note = Повезује се директно на релеје и сервере.

routing-connected = Повезано.

routing-bootstrapping-at = Покретање { $percent }%…

routing-bootstrapping = Покретање…

routing-failed = Покретање није успело.

routing-starting = Покретање…

routing-connected-inside = Повезано само унутар I2P мреже.

routing-finding-router = Тражи се твој рутер…

routing-building-tunnels = Успостављање тунела…

routing-not-in-use = Не користи се.

routing-held-call = Заврши позив да промениш мрежу.

routing-held-tor = Сачекај да се Tor повеже.

routing-retrying-in = Нови покушај за { $seconds } сек.

routing-retry-now = Покушај одмах

routing-retry = Покушај поново

routing-choose-title = Изабери мрежу

routing-tor-title = Усмери саобраћај кроз Tor

routing-direct-title = Директна веза

routing-route-through = Усмери саобраћај кроз { $network }

routing-spoken-connected = { $network }: повезано.

routing-spoken-failed = { $network }: покретање није успело.

routing-spoken-connecting = { $network }: повезивање.

routing-visit-tor = Посети torproject.org

routing-use = Користи: { $network }

routing-tor-external = Користи покренути Tor

routing-save = Сачувај

routing-find = Пронађи

routing-port = Порт

routing-found-tor-browser = Пронађен је Tor Browser на порту { $port }.

routing-found-tor = Пронађен је Tor на порту { $port }.

routing-no-tor = Tor није пронађен. Отвори Tor Browser или покрени tor.

routing-bridges = Користи мостове

routing-multi-circuit = Више путања

routing-bridges-none = Нема подешених мостова.

routing-bridges-count = { $count ->
    [one] Подешен је { $count } мост
    [few] Подешена су { $count } моста
   *[other] Подешено је { $count } мостова
}

routing-obfs4-missing = За obfs4 мостове мора да буде инсталиран obfs4proxy. Без њега ово не може да се сачува.

routing-bridges-hint = По један мост у реду. Препоручујемо obfs4 (заобилази DPI). За приватне мостове може и обичан запис: IP:порт отисак.

routing-bridges-get = Мостове можеш да добијеш на bridges.torproject.org.

routing-apply-reconnect = Примени и поново повежи

routing-circuit-new-tip = Успостави нову путању

routing-circuit-new = Нова

routing-circuits = Путање

routing-circuit-active = Активна путања

routing-circuits-external = Путање прави тај Tor. „Нова” сваком серверу даје свежу путању.

routing-circuits-active = { $count ->
    [one] активна путања
    [few] активне путање
   *[other] активних путања
}

routing-circuits-across = { $hosts ->
    [one] за { $hosts } релеј или сервер. Путању сваког видиш у његовим детаљима.
    [few] за { $hosts } релеја и сервера. Путању сваког видиш у његовим детаљима.
   *[other] за { $hosts } релеја и сервера. Путању сваког видиш у његовим детаљима.
}

routing-circuit-building = Успостављање путање…

routing-circuit-failed = Није успело: { $error }

routing-circuit-none = Нема активне путање.

routing-hop-guard = Улазни

routing-hop-middle = Средњи

routing-hop-exit = Излазни

routing-hop-onion = Onion

routing-hop-rendezvous = Место сусрета

routing-hop-bridge = { $position } · мост

routing-connection = Веза

routing-test = Тестирај

routing-router = Рутер

routing-signs-in-as = Корисничко име на рутеру: { $user }.

routing-remove = Уклони

routing-sam-password = SAM лозинка

routing-username = Корисничко име

routing-password = Лозинка

routing-add-sam-password = Додај SAM лозинку

routing-address = Адреса

routing-address-account = твоји релеји

routing-address-shared = други сервери

routing-new-address = Нова адреса

routing-renew = Обнови

routing-i2p-only = Само I2P

routing-stranded = Ниједан од твојих релеја није на I2P мрежи.

routing-open-network = Отвори Мрежу

routing-only-note = Само I2P сервери и I2P адресе које додаш.

routing-outproxies = Излазни проксији

routing-reset = Врати подразумевано

routing-move-up = Помери горе

routing-move-down = Помери доле

routing-stale = Последње познато стање. I2P није повезан.

routing-on = Укључено

routing-off = Искључено

routing-name = Назив

routing-add-outproxy = Додај излазни прокси

routing-outproxies-max = Највише излазних проксија: { $count }.

routing-foot = Ради уз i2pd или Java I2P са укљученим SAM-ом.

routing-health-untried = Још није испробано

routing-health-resting = Пауза { $minutes } мин

routing-health-failing = Не ради како треба

routing-health-ok = У реду

routing-health-ok-except = У реду, осим портова: { $ports }

routing-health-refuses = Одбија портове: { $ports }

routing-health-unreached = Још није коришћено

routing-notice-router-unreachable = I2P рутер не одговара.

routing-notice-sam-refused = На том порту нема I2P рутера.

routing-notice-sam-too-old = I2P рутер је престар за Vector.

routing-notice-sam-auth-required = I2P рутер тражи лозинку.

routing-notice-sam-auth-failed = I2P рутер је одбио лозинку.

routing-notice-session-failed = I2P рутер није отворио сесију.

routing-notice-session-lost = Поновно повезивање на I2P.

routing-notice-tor-failed = Tor није успео да се повеже.

routing-notice-not-starting = { $network } се не покреће.

routing-notice-unnamed-not-starting = Мрежа се не покреће.

routing-notice-stranded = Укључено је „Само I2P”, а ниједан твој релеј није на I2P мрежи.

routing-notice-no-outproxy = Тренутно није доступан ниједан излазни прокси.

routing-new-address-toast = Користи се нова I2P адреса.

routing-port-auto = Аутоматски

routing-i2p-only-ask = Укључити „Само I2P”?

routing-i2p-only-ask-text = Ниједан од твојих релеја није на I2P мрежи. Ипак укључити „Само I2P”?

routing-i2p-only-ask-confirm = Укључи

routing-outproxy-remove-ask = Уклонити { $name }?

routing-outproxy-remove-text = Vector више неће користити овај излазни прокси.

routing-outproxies-reset-ask = Користити уграђене излазне проксије?

routing-outproxies-reset-own = Твоји излазни проксији се уклањају.

routing-outproxies-reset-order = Враћа се уграђени редослед.

routing-address-copied = Адреса је копирана

routing-no-router = Ниједан I2P рутер не одговара на порту { $port }.

routing-switch-i2p-ask = Прећи на I2P?

routing-switch-i2p-text = { $reason } Ипак прећи?

routing-switch = Пређи

routing-keep-realtime-ask = Задржати сесију мини-апликације?

routing-keep-realtime-text = Повезује се директно, изван мреже { $network }.

routing-keep-realtime-end = Заврши је да све остане унутар мреже { $network }.

routing-keep = Задржи

routing-end = Заврши

routing-bridges-add-apply = Додај мостове, па примени.

routing-bridges-add-save = Додај мостове, па сачувај.

routing-bridges-enabling = Мостови се укључују, поновно повезивање…

routing-bridges-disabling = Мостови се искључују, поновно повезивање…

routing-bridges-applying = Примена и поновно повезивање…

routing-bridges-saving = Чување…

routing-bridges-enabled = Мостови су укључени. Tor је поново повезан.

routing-bridges-disabled = Мостови су искључени. Tor је поново повезан, сада директно.

routing-bridges-on = Мостови су укључени. Tor ће се повезивати преко њих.

routing-bridges-off = Мостови су искључени. Tor ће се повезивати директно.

routing-bridges-saved = Мостови су сачувани. Tor ће их користити.

routing-bridges-applied = Мостови су примењени. Tor је поново повезан.

routing-port-range = Унеси порт од 1 до 65535.

routing-pref-not-loaded = Подешавања мреже нису учитана.

routing-change-before-login = Мрежа овде може да се промени само пре пријаве.

routing-finish-signer = Прво заврши или откажи повезивање са потписником.

routing-end-call = Заврши позив да промениш мрежу.

routing-save-failed = Избор мреже није сачуван. Важи док се Vector поново не покрене.

routing-alias-needs-network = За проверу ове адресе користи Tor или I2P.

routing-alias-own-relays = Vector их тражи само за твоје релеје.

routing-tor-before-login = Tor овде може да се укључи или искључи само пре пријаве.

routing-circuit-timeout = Истекло је време за успостављање или читање путање (20 сек)
