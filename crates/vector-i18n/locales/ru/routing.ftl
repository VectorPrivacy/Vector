### ru: machine-drafted, awaiting review by native speakers.

routing-standard = Обычная
routing-in-use = Используется
routing-choose = Выберите, как Vector будет подключаться.
routing-missing = В этой сборке нет { $network }.
routing-direct-note = Прямая связь с релеями и серверами.
routing-connected = Подключено.
routing-bootstrapping-at = Запускаем { $percent }%…
routing-bootstrapping = Запускаем…
routing-failed = Не удалось запустить.
routing-starting = Запускаем…
routing-connected-inside = Подключено, но только внутри I2P.
routing-finding-router = Ищем ваш роутер…
routing-building-tunnels = Строим туннели…
routing-not-in-use = Не используется.
routing-held-call = Завершите звонок, чтобы сменить сеть.
routing-held-tor = Подождите, пока Tor подключится.
routing-retrying-in = Повтор через { $seconds } с.
routing-retry-now = Повторить сейчас
routing-retry = Повторить
routing-choose-title = Выберите сеть
routing-tor-title = Подключаться через Tor
routing-direct-title = Прямое соединение
routing-route-through = Подключаться через { $network }
routing-spoken-connected = { $network }: подключено.
routing-spoken-failed = { $network }: не удалось запустить.
routing-spoken-connecting = { $network }: подключаемся.
routing-visit-tor = Открыть torproject.org
routing-use = Использовать { $network }

## Tor

routing-tor-external = Использовать уже запущенный Tor
routing-save = Сохранить
routing-find = Найти
routing-port = Порт
routing-found-tor-browser = Tor Browser нашёлся на порту { $port }.
routing-found-tor = Tor нашёлся на порту { $port }.
routing-no-tor = Tor не нашёлся. Откройте Tor Browser или запустите tor.
routing-bridges = Использовать мосты
routing-multi-circuit = Несколько цепочек
routing-bridges-none = Мосты не настроены.
routing-bridges-count = { $count ->
    [one] Настроен { $count } мост
    [few] Настроено { $count } моста
    [many] Настроено { $count } мостов
   *[other] Настроено { $count } моста
}
routing-obfs4-missing = Для мостов obfs4 нужен obfs4proxy. Пока он не установлен, сохранить не получится.
routing-bridges-hint = По одному мосту в строке. Советуем obfs4: он обходит DPI. Для приватных мостов подойдёт и обычная строка IP:порт с отпечатком.
routing-bridges-get = Мосты можно взять на bridges.torproject.org.
routing-apply-reconnect = Применить и переподключиться
routing-circuit-new-tip = Построить новую цепочку
routing-circuit-new = Новая
routing-circuits = Цепочки
routing-circuit-active = Активная цепочка
routing-circuits-external = Цепочки строит запущенный Tor. Кнопка «Новая» даст каждому серверу свежую.
routing-circuits-active = { $count ->
    [one] активная цепочка
    [few] активные цепочки
    [many] активных цепочек
   *[other] активной цепочки
}
routing-circuits-across = { $hosts ->
    [one] для { $hosts } сервера. Его цепочку видно в сведениях о нём.
    [few] для { $hosts } релеев и серверов. Цепочку каждого видно в сведениях о нём.
    [many] для { $hosts } релеев и серверов. Цепочку каждого видно в сведениях о нём.
   *[other] для { $hosts } релея и сервера. Цепочку каждого видно в сведениях о нём.
}
routing-circuit-building = Строим цепочку…
routing-circuit-failed = Ошибка: { $error }
routing-circuit-none = Нет активной цепочки.
routing-hop-guard = Входной
routing-hop-middle = Средний
routing-hop-exit = Выходной
routing-hop-onion = Onion
routing-hop-rendezvous = Точка встречи
routing-hop-bridge = { $position } · Мост

## I2P

routing-connection = Подключение
routing-test = Проверить
routing-router = Роутер
routing-signs-in-as = Входит под именем { $user }.
routing-remove = Удалить
routing-sam-password = Пароль SAM
routing-username = Имя пользователя
routing-password = Пароль
routing-add-sam-password = Добавить пароль SAM
routing-address = Адрес
routing-address-account = ваши релеи
routing-address-shared = другие серверы
routing-new-address = Новый адрес
routing-renew = Сменить
routing-i2p-only = Только I2P
routing-stranded = Среди ваших релеев нет ни одного в I2P.
routing-open-network = Открытый интернет
routing-only-note = Только серверы I2P и адреса I2P, которые вы добавили.
routing-outproxies = Outproxy
routing-reset = Сбросить
routing-move-up = Выше
routing-move-down = Ниже
routing-stale = Последние известные данные. I2P не подключён.
routing-on = Вкл.
routing-off = Выкл.
routing-name = Название
routing-add-outproxy = Добавить outproxy
routing-outproxies-max = Можно добавить не больше { $count } outproxy.
routing-foot = Подойдёт i2pd или Java I2P с включённым SAM.
routing-health-untried = Ещё не пробовали
routing-health-resting = Пауза, { $minutes } мин
routing-health-failing = Не отвечает
routing-health-ok = Работает
routing-health-ok-except = Работает, кроме порта { $ports }
routing-health-refuses = Не пускает на порт { $ports }
routing-health-unreached = Связи ещё не было

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = Роутер I2P не отвечает.
routing-notice-sam-refused = На этом порту не роутер I2P.
routing-notice-sam-too-old = Роутер I2P слишком старый для Vector.
routing-notice-sam-auth-required = Роутер I2P спрашивает пароль.
routing-notice-sam-auth-failed = Роутер I2P не принял пароль.
routing-notice-session-failed = Роутер I2P не смог открыть сеанс.
routing-notice-session-lost = Снова подключаемся к I2P.
routing-notice-tor-failed = Tor не смог подключиться.
routing-notice-not-starting = { $network } не запускается.
routing-notice-unnamed-not-starting = Сеть не запускается.
routing-notice-stranded = Включён режим «Только I2P», а среди ваших релеев нет ни одного в I2P.
routing-notice-no-outproxy = Сейчас нет связи ни с одним outproxy.

## Routing's popups, toasts and notes

routing-new-address-toast = Используется новый адрес I2P.
routing-port-auto = Авто
routing-i2p-only-ask = Включить «Только I2P»?
routing-i2p-only-ask-text = Среди ваших релеев нет ни одного в I2P. Всё равно включить «Только I2P»?
routing-i2p-only-ask-confirm = Включить
routing-outproxy-remove-ask = Удалить { $name }?
routing-outproxy-remove-text = Vector больше не будет использовать этот outproxy.
routing-outproxies-reset-ask = Вернуть встроенные outproxy?
routing-outproxies-reset-own = Добавленные вами outproxy удалятся.
routing-outproxies-reset-order = Порядок снова станет стандартным.
routing-address-copied = Адрес скопирован
routing-no-router = На порту { $port } нет роутера I2P.
routing-switch-i2p-ask = Перейти на I2P?
routing-switch-i2p-text = { $reason } Всё равно перейти?
routing-switch = Переключить
routing-keep-realtime-ask = Оставить мини-приложение на связи?
routing-keep-realtime-text = Оно подключено напрямую, в обход { $network }.
routing-keep-realtime-end = Завершите его, чтобы всё шло через { $network }.
routing-keep = Оставить
routing-end = Завершить
routing-bridges-add-apply = Добавьте строки мостов и нажмите «Применить».
routing-bridges-add-save = Добавьте строки мостов и нажмите «Сохранить».
routing-bridges-enabling = Включаем мосты, переподключаемся…
routing-bridges-disabling = Отключаем мосты, переподключаемся…
routing-bridges-applying = Применяем и переподключаемся…
routing-bridges-saving = Сохранение…
routing-bridges-enabled = Мосты включены, Tor снова подключён.
routing-bridges-disabled = Мосты отключены, Tor подключён напрямую.
routing-bridges-on = Мосты включены. Tor будет подключаться через них.
routing-bridges-off = Мосты выключены. Tor будет подключаться напрямую.
routing-bridges-saved = Мосты сохранены. Tor будет их использовать.
routing-bridges-applied = Мосты применены, Tor снова подключён.
routing-port-range = Введите порт от 1 до 65535.

## Why a network change was refused

routing-pref-not-loaded = Настройка сети не загрузилась.
routing-change-before-login = Здесь сеть можно сменить только до входа в аккаунт.
routing-finish-signer = Сначала закончите или отмените подключение приложения для подписи.
routing-end-call = Завершите звонок, чтобы сменить сеть.
routing-save-failed = Не удалось сохранить выбор сети. Он действует, пока вы не перезапустите Vector.
routing-alias-needs-network = Чтобы проверить этот адрес, включите Tor или I2P.
routing-alias-own-relays = Vector ищет такие адреса только для ваших релеев.
routing-tor-before-login = Здесь Tor можно включить или выключить только до входа в аккаунт.
routing-circuit-timeout = Цепочка строилась слишком долго (20 с)
