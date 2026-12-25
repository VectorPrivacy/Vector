### mk: machine-drafted, awaiting review by native speakers.

routing-standard = Стандардно

routing-in-use = Се користи

routing-choose = Избери како се поврзува Vector.

routing-missing = Оваа верзија не содржи { $network }.

routing-direct-note = Се поврзува директно со релеите и серверите.

routing-connected = Поврзано.

routing-bootstrapping-at = Се воспоставува врска… { $percent }%

routing-bootstrapping = Се воспоставува врска…

routing-failed = Стартувањето не успеа.

routing-starting = Се стартува…

routing-connected-inside = Поврзано само внатре во I2P.

routing-finding-router = Се бара твојот рутер…

routing-building-tunnels = Се градат тунели…

routing-not-in-use = Не се користи.

routing-held-call = Прекини го повикот за да ја смениш мрежата.

routing-held-tor = Почекај Tor да се поврзе.

routing-retrying-in = Нов обид за { $seconds } сек.

routing-retry-now = Обиди се веднаш

routing-retry = Обиди се повторно

routing-choose-title = Избери мрежа

routing-tor-title = Насочи го сообраќајот преку Tor

routing-direct-title = Директна врска

routing-route-through = Насочи го сообраќајот преку { $network }

routing-spoken-connected = { $network }: поврзано.

routing-spoken-failed = { $network }: стартувањето не успеа.

routing-spoken-connecting = { $network }: се поврзува.

routing-visit-tor = Отвори torproject.org

routing-use = Користи { $network }

routing-tor-external = Користи веќе отворен Tor

routing-save = Зачувај

routing-find = Најди

routing-port = Порта

routing-found-tor-browser = Пронајден е Tor Browser на порта { $port }.

routing-found-tor = Пронајден е Tor на порта { $port }.

routing-no-tor = Tor не е пронајден. Отвори го Tor Browser или стартувај го tor.

routing-bridges = Користи мостови

routing-multi-circuit = Повеќе патеки

routing-bridges-none = Нема поставени мостови.

routing-bridges-count = { $count ->
    [one] Поставен е { $count } мост
   *[other] Поставени се { $count } мостови
}

routing-obfs4-missing = За мостовите obfs4 мора да е инсталиран obfs4proxy. Без него нема да може да зачуваш.

routing-bridges-hint = По еден мост во ред. Се препорачува obfs4 (го заобиколува DPI). За приватни мостови може и обичен запис: IP:порта и отпечаток.

routing-bridges-get = Мостови има на bridges.torproject.org.

routing-apply-reconnect = Примени и поврзи се повторно

routing-circuit-new-tip = Изгради нова патека

routing-circuit-new = Нова

routing-circuits = Патеки

routing-circuit-active = Активна патека

routing-circuits-external = Патеките ги гради тој Tor, а не Vector. Со „Нова“ секој сервер добива свежа патека.

routing-circuits-active = { $count ->
    [one] активна патека
   *[other] активни патеки
}

routing-circuits-across = { $hosts ->
    [one] за { $hosts } сервер. Патеката е наведена во деталите за серверот.
   *[other] за { $hosts } релеи и сервери. Патеката е наведена во деталите за секој од нив.
}

routing-circuit-building = Се гради патека…

routing-circuit-failed = Не успеа: { $error }

routing-circuit-none = Нема активна патека.

routing-hop-guard = Влез

routing-hop-middle = Среден

routing-hop-exit = Излез

routing-hop-onion = Onion

routing-hop-rendezvous = Рандеву

routing-hop-bridge = { $position } · Мост

routing-connection = Врска

routing-test = Тестирај

routing-router = Рутер

routing-signs-in-as = Се најавува како { $user }.

routing-remove = Отстрани

routing-sam-password = SAM-лозинка

routing-username = Корисничко име

routing-password = Лозинка

routing-add-sam-password = Додај SAM-лозинка

routing-address = Адреса

routing-address-account = твоите релеи

routing-address-shared = други сервери

routing-new-address = Нова адреса

routing-renew = Обнови

routing-i2p-only = Само I2P

routing-stranded = Ниту еден од твоите релеи не е на I2P.

routing-open-network = Отвори „Мрежа“

routing-only-note = Само I2P-сервери и I2P-адресите што ги додаде.

routing-outproxies = Излезни проксија

routing-reset = Ресетирај

routing-move-up = Премести нагоре

routing-move-down = Премести надолу

routing-stale = Последна позната состојба. I2P не е поврзан.

routing-on = Вклучено

routing-off = Исклучено

routing-name = Име

routing-add-outproxy = Додај излезен прокси

routing-outproxies-max = Можеш да додадеш најмногу { $count } излезни проксија.

routing-foot = Работи со i2pd или Java I2P со вклучен SAM.

routing-health-untried = Не е пробано

routing-health-resting = Пауза { $minutes } мин.

routing-health-failing = Не работи

routing-health-ok = Работи

routing-health-ok-except = Работи, освен портата { $ports }

routing-health-refuses = Одбива порта { $ports }

routing-health-unreached = Сè уште нема врска

routing-notice-router-unreachable = I2P-рутерот не одговара.

routing-notice-sam-refused = Таа порта не е I2P-рутер.

routing-notice-sam-too-old = I2P-рутерот е престар за Vector.

routing-notice-sam-auth-required = I2P-рутерот бара лозинка.

routing-notice-sam-auth-failed = I2P-рутерот ја одби лозинката.

routing-notice-session-failed = I2P-рутерот не отвори сесија.

routing-notice-session-lost = Повторно поврзување со I2P.

routing-notice-tor-failed = Tor не се поврза.

routing-notice-not-starting = { $network } не се стартува.

routing-notice-unnamed-not-starting = Мрежата не се стартува.

routing-notice-stranded = „Само I2P“ е вклучено, а ниту еден твој релеј не е на I2P.

routing-notice-no-outproxy = Во моментов нема достапен излезен прокси.

routing-new-address-toast = Се користи нова I2P-адреса.

routing-port-auto = Автоматски

routing-i2p-only-ask = Да се вклучи „Само I2P“?

routing-i2p-only-ask-text = Ниту еден од твоите релеи не е на I2P. Сепак да се вклучи „Само I2P“?

routing-i2p-only-ask-confirm = Вклучи

routing-outproxy-remove-ask = Да се отстрани { $name }?

routing-outproxy-remove-text = Vector веќе нема да го користи овој излезен прокси.

routing-outproxies-reset-ask = Да се користат вградените излезни проксија?

routing-outproxies-reset-own = Твоите излезни проксија ќе се отстранат.

routing-outproxies-reset-order = Ќе се врати вградениот редослед.

routing-address-copied = Адресата е копирана

routing-no-router = На порта { $port } не одговори ниту еден I2P-рутер.

routing-switch-i2p-ask = Да се префрли на I2P?

routing-switch-i2p-text = { $reason } Сепак да се префрли?

routing-switch = Префрли

routing-keep-realtime-ask = Да се задржи сесијата во мини апликацијата?

routing-keep-realtime-text = Таа се поврзува директно, надвор од { $network }.

routing-keep-realtime-end = Прекини ја ако сакаш сè да оди преку { $network }.

routing-keep = Задржи

routing-end = Прекини

routing-bridges-add-apply = Додај мостови, па избери „Примени и поврзи се повторно“.

routing-bridges-add-save = Додај мостови, па избери „Зачувај“.

routing-bridges-enabling = Се вклучуваат мостовите, повторно поврзување…

routing-bridges-disabling = Се исклучуваат мостовите, повторно поврзување…

routing-bridges-applying = Се применува, повторно поврзување…

routing-bridges-saving = Се зачувува…

routing-bridges-enabled = Мостовите се вклучени. Tor е повторно поврзан.

routing-bridges-disabled = Мостовите се исклучени. Tor е повторно поврзан, директно.

routing-bridges-on = Мостовите се вклучени. Tor ќе се поврзува преку нив.

routing-bridges-off = Мостовите се исклучени. Tor ќе се поврзува директно.

routing-bridges-saved = Мостовите се зачувани. Tor ќе ги користи.

routing-bridges-applied = Мостовите се применети. Tor е повторно поврзан.

routing-port-range = Внеси порта од 1 до 65535.

routing-pref-not-loaded = Изборот на мрежа не е вчитан.

routing-change-before-login = Мрежата може да се смени тука само пред најавата.

routing-finish-signer = Прво заврши го или откажи го поврзувањето со потпишувачот.

routing-end-call = Прекини го повикот за да ја смениш мрежата.

routing-save-failed = Изборот на мрежа не се зачува. Важи додека не се рестартира Vector.

routing-alias-needs-network = За проверка на адресава, користи Tor или I2P.

routing-alias-own-relays = Vector ги бара само за твоите релеи.

routing-tor-before-login = Tor може да се вклучи или исклучи тука само пред најавата.

routing-circuit-timeout = Времето за градење или читање на патеката истече (20 сек.)
