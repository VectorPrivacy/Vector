routing-standard = Стандардно
routing-in-use = У употреби
routing-choose = Изабери како се Vector повезује.
routing-missing = Ова верзија не садржи { $network }.
routing-direct-note = Повезује се директно на релеје и сервере.
routing-connected = Повезано.
routing-bootstrapping-at = Покретање { $percent }%…
routing-bootstrapping = Покретање…
routing-failed = Покретање није успело.
routing-starting = Покретање…
routing-connected-inside = Повезано само унутар I2P-а.
routing-finding-router = Тражим твој рутер…
routing-building-tunnels = Градим тунеле…
routing-not-in-use = Није у употреби.
routing-held-call = Заврши позив да промениш мреже.
routing-held-tor = Сачекај да се Tor повеже.
routing-retrying-in = Нови покушај за { $seconds } с.
routing-retry-now = Покушај одмах
routing-retry = Покушај поново
routing-choose-title = Изабери мрежу
routing-tor-title = Усмери саобраћај преко Tor-а
routing-direct-title = Директна веза
routing-route-through = Усмери саобраћај преко: { $network }
routing-spoken-connected = { $network } је повезан.
routing-spoken-failed = { $network } није успео да се покрене.
routing-spoken-connecting = { $network } се повезује.
routing-visit-tor = Посети torproject.org
routing-use = Користи { $network }

routing-tor-external = Користи Tor који је већ покренут
routing-save = Сачувај
routing-find = Пронађи
routing-port = Порт
routing-found-tor-browser = Пронађен Tor Browser на порту { $port }.
routing-found-tor = Пронађен Tor на порту { $port }.
routing-no-tor = Tor није пронађен. Отвори Tor Browser или покрени tor.
routing-bridges = Користи мостове
routing-multi-circuit = Више кругова
routing-bridges-none = Ниједан мост није подешен.
routing-bridges-count = { $count ->
    [one] { $count } мост је подешен
    [few] { $count } моста су подешена
   *[other] { $count } мостова је подешено
}
routing-obfs4-missing = obfs4 мостови захтевају инсталиран obfs4proxy. Чување неће успети док не буде доступан.
routing-bridges-hint = Један мост по реду. Препоручен је obfs4 (заобилази DPI). За приватне мостове ради и обичан IP:порт отисак.
routing-bridges-get = Набави мостове на bridges.torproject.org.
routing-apply-reconnect = Примени и поново повежи
routing-circuit-new-tip = Направи нови круг
routing-circuit-new = Нови
routing-circuits = Кругови
routing-circuit-active = Активни круг
routing-circuits-external = Тај Tor гради кругове. „Нови“ даје сваком серверу нови круг.
routing-circuits-active = { $count ->
    [one] активан круг
    [few] активна круга
   *[other] активних кругова
}
routing-circuits-across = { $hosts ->
    [one] преко { $hosts } домаћина. Круг сваког је у његовим подацима.
    [few] преко { $hosts } релеја и сервера. Круг сваког је у његовим подацима.
   *[other] преко { $hosts } релеја и сервера. Круг сваког је у његовим подацима.
}
routing-circuit-building = Градим круг…
routing-circuit-failed = Неуспех: { $error }
routing-circuit-none = Нема активног круга.
routing-hop-guard = Чувар
routing-hop-middle = Средњи
routing-hop-exit = Излазни
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · мост

routing-connection = Веза
routing-test = Тестирај
routing-router = Рутер
routing-signs-in-as = Пријављује се као { $user }.
routing-remove = Уклони
routing-sam-password = SAM лозинка
routing-username = Корисничко име
routing-password = Лозинка
routing-add-sam-password = Додај SAM лозинку
routing-address = Адреса
routing-address-account = твоји релеји
routing-address-shared = остали сервери
routing-new-address = Нова адреса
routing-renew = Обнови
routing-i2p-only = Само I2P
routing-stranded = Ниједан твој релеј није на I2P-у.
routing-open-network = Отворена мрежа
routing-only-note = Само I2P сервери и I2P адресе које си додао(ла).
routing-outproxies = Излазни проксији
routing-reset = Ресетуј
routing-move-up = Помери горе
routing-move-down = Помери доле
routing-stale = Последње познато. I2P није повезан.
routing-on = Укључено
routing-off = Искључено
routing-name = Назив
routing-add-outproxy = Додај излазни прокси
routing-outproxies-max = Можеш да додаш до { $count } излазних проксија.
routing-foot = Ради са i2pd или Java I2P са укљученим SAM-ом.
routing-health-untried = Није пробано
routing-health-resting = Одмара { $minutes } мин
routing-health-failing = Не ради
routing-health-ok = У реду
routing-health-ok-except = У реду, осим порта { $ports }
routing-health-refuses = Одбија порт { $ports }
routing-health-unreached = Још није досегнут

routing-notice-router-unreachable = I2P рутер не одговара.
routing-notice-sam-refused = Тај порт није I2P рутер.
routing-notice-sam-too-old = I2P рутер је престар за Vector.
routing-notice-sam-auth-required = I2P рутер тражи лозинку.
routing-notice-sam-auth-failed = I2P рутер је одбио лозинку.
routing-notice-session-failed = I2P рутер није могао да отвори сесију.
routing-notice-session-lost = Поновно повезивање на I2P.
routing-notice-tor-failed = Tor није могао да се повеже.
routing-notice-not-starting = { $network } се не покреће.
routing-notice-unnamed-not-starting = Мрежа се не покреће.
routing-notice-stranded = Само I2P је укључен, а ниједан твој релеј није на I2P-у.
routing-notice-no-outproxy = Тренутно ниједан излазни прокси није доступан.

routing-new-address-toast = Нова I2P адреса је у употреби.
routing-port-auto = Аутоматски
routing-i2p-only-ask = Укључити „Само I2P“?
routing-i2p-only-ask-text = Ниједан твој релеј није на I2P-у. Ипак укључити „Само I2P“?
routing-i2p-only-ask-confirm = Укључи
routing-outproxy-remove-ask = Уклонити { $name }?
routing-outproxy-remove-text = Vector престаје да користи овај излазни прокси.
routing-outproxies-reset-ask = Користити уграђене излазне проксије?
routing-outproxies-reset-own = Твоји сопствени излазни проксији се уклањају.
routing-outproxies-reset-order = Враћа се уграђени редослед.
routing-address-copied = Адреса је копирана
routing-no-router = Ниједан I2P рутер није одговорио на порту { $port }.
routing-switch-i2p-ask = Прећи на I2P?
routing-switch-i2p-text = { $reason } Ипак прећи?
routing-switch = Пређи
routing-keep-realtime-ask = Задржати сесију Mini App-а?
routing-keep-realtime-text = Повезује се директно, ван мреже { $network }.
routing-keep-realtime-end = Прекини је да све остане на мрежи { $network }.
routing-keep = Задржи
routing-end = Прекини
routing-bridges-add-apply = Додај редове мостова, па Примени.
routing-bridges-add-save = Додај редове мостова, па Сачувај.
routing-bridges-enabling = Укључујем мостове, поново се повезујем…
routing-bridges-disabling = Искључујем мостове, поново се повезујем…
routing-bridges-applying = Примењујем и поново се повезујем…
routing-bridges-saving = Чување…
routing-bridges-enabled = Мостови су укључени. Tor се поново повезао.
routing-bridges-disabled = Мостови су искључени. Tor се поново повезао директно.
routing-bridges-on = Мостови су укључени. Tor ће се повезати преко њих.
routing-bridges-off = Мостови су искључени. Tor ће се повезати директно.
routing-bridges-saved = Мостови су сачувани. Tor ће их користити.
routing-bridges-applied = Мостови су примењени. Tor се поново повезао.
routing-port-range = Унеси порт од 1 до 65535.

routing-pref-not-loaded = Подешавање мреже није учитано.
routing-change-before-login = Мрежа може да се промени овде само пре пријаве.
routing-finish-signer = Прво заврши или откажи везу са потписником.
routing-end-call = Заврши позив да промениш мреже.
routing-save-failed = Избор мреже није могао да се сачува. Важи док се Vector поново не покрене.
routing-alias-needs-network = Користи Tor или I2P да провериш ову адресу.
routing-alias-own-relays = Vector ово тражи само за твоје сопствене релеје.
routing-tor-before-login = Tor може да се укључи овде само пре пријаве.
routing-circuit-timeout = Истекло време за грађење/читање круга (20 с)
