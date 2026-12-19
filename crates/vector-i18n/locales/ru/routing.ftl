### ru: machine-drafted, awaiting review by native speakers.

routing-standard = Обычная
routing-in-use = Используется
routing-choose = Выберите способ подключения Vector.
routing-missing = В этой сборке нет { $network }.
routing-direct-note = Подключается напрямую к релеям и серверам.
routing-connected = Подключено.
routing-bootstrapping-at = Запуск { $percent }%…
routing-bootstrapping = Запуск…
routing-failed = Не удалось запустить.
routing-starting = Запуск…
routing-connected-inside = Подключено только внутри I2P.
routing-finding-router = Поиск маршрутизатора…
routing-building-tunnels = Построение туннелей…
routing-not-in-use = Не используется.
routing-held-call = Завершите звонок, чтобы сменить сеть.
routing-held-tor = Дождитесь завершения подключения Tor.
routing-retrying-in = Повтор через { $seconds } с.
routing-retry-now = Повторить сейчас
routing-retry = Повторить
routing-choose-title = Выберите сеть
routing-tor-title = Направлять трафик через Tor
routing-direct-title = Прямое соединение
routing-route-through = Направлять трафик через { $network }
routing-spoken-connected = { $network }: подключено.
routing-spoken-failed = { $network }: не удалось запустить.
routing-spoken-connecting = { $network }: подключение.
routing-visit-tor = Открыть torproject.org
routing-use = Использовать { $network }

## Tor

routing-tor-external = Использовать запущенный Tor
routing-save = Сохранить
routing-find = Найти
routing-port = Порт
routing-found-tor-browser = Tor Browser найден на порту { $port }.
routing-found-tor = Tor найден на порту { $port }.
routing-no-tor = Tor не найден. Откройте Tor Browser или запустите tor.
routing-bridges = Использовать мосты
routing-multi-circuit = Несколько цепочек
routing-bridges-none = Мосты не настроены.
routing-bridges-count = { $count ->
    [one] Настроен { $count } мост
    [few] Настроено { $count } моста
    [many] Настроено { $count } мостов
   *[other] Настроено { $count } моста
}
routing-obfs4-missing = Для мостов obfs4 нужно установить obfs4proxy. Пока его нет, сохранение не удастся.
routing-bridges-hint = Один мост на строку. Рекомендуется obfs4 (обходит DPI). Для приватных мостов подходит и обычный формат IP:порт с отпечатком.
routing-bridges-get = Получить мосты можно на bridges.torproject.org.
routing-apply-reconnect = Применить и переподключиться
routing-circuit-new-tip = Построить новую цепочку
routing-circuit-new = Новая
routing-circuits = Цепочки
routing-circuit-active = Активная цепочка
routing-circuits-external = Цепочки строит тот Tor. «Новая» даёт каждому серверу свежую.
routing-circuits-active = { $count ->
    [one] активная цепочка
    [few] активные цепочки
    [many] активных цепочек
   *[other] активной цепочки
}
routing-circuits-across = { $hosts ->
    [one] через { $hosts } узел. Цепочка каждого указана в его сведениях.
    [few] через { $hosts } релея и сервера. Цепочка каждого указана в его сведениях.
    [many] через { $hosts } релеев и серверов. Цепочка каждого указана в его сведениях.
   *[other] через { $hosts } релея и сервера. Цепочка каждого указана в его сведениях.
}
routing-circuit-building = Построение цепочки…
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
routing-router = Маршрутизатор
routing-signs-in-as = Входит как { $user }.
routing-remove = Удалить
routing-sam-password = Пароль SAM
routing-username = Имя пользователя
routing-password = Пароль
routing-add-sam-password = Добавить пароль SAM
routing-address = Адрес
routing-address-account = ваши релеи
routing-address-shared = другие серверы
routing-new-address = Новый адрес
routing-renew = Обновить
routing-i2p-only = Только I2P
routing-stranded = Ни один из ваших релеев не в I2P.
routing-open-network = Открытая сеть
routing-only-note = Только серверы I2P и добавленные вами адреса I2P.
routing-outproxies = Аутпрокси
routing-reset = Сбросить
routing-move-up = Выше
routing-move-down = Ниже
routing-stale = Последнее известное. I2P не подключён.
routing-on = Вкл.
routing-off = Выкл.
routing-name = Название
routing-add-outproxy = Добавить аутпрокси
routing-outproxies-max = Можно добавить не более { $count } аутпрокси.
routing-foot = Работает с i2pd или Java I2P при включённом SAM.
routing-health-untried = Не пробовали
routing-health-resting = Пауза { $minutes } мин
routing-health-failing = Сбои
routing-health-ok = ОК
routing-health-ok-except = ОК, кроме порта { $ports }
routing-health-refuses = Отказывает на порту { $ports }
routing-health-unreached = Ещё не достигнут

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = Маршрутизатор I2P не отвечает.
routing-notice-sam-refused = Это не маршрутизатор I2P.
routing-notice-sam-too-old = Маршрутизатор I2P слишком старый для Vector.
routing-notice-sam-auth-required = Маршрутизатор I2P просит пароль.
routing-notice-sam-auth-failed = Маршрутизатор I2P отклонил пароль.
routing-notice-session-failed = Маршрутизатор I2P не смог открыть сеанс.
routing-notice-session-lost = Переподключение к I2P.
routing-notice-tor-failed = Tor не смог подключиться.
routing-notice-not-starting = { $network } не запускается.
routing-notice-unnamed-not-starting = Сеть не запускается.
routing-notice-stranded = Включён режим «Только I2P», а ни один из ваших релеев не в I2P.
routing-notice-no-outproxy = Сейчас ни один аутпрокси недоступен.

## Routing's popups, toasts and notes

routing-new-address-toast = Используется новый адрес I2P.
routing-port-auto = Авто
routing-i2p-only-ask = Включить «Только I2P»?
routing-i2p-only-ask-text = Ни один из ваших релеев не в I2P. Всё равно включить «Только I2P»?
routing-i2p-only-ask-confirm = Включить
routing-outproxy-remove-ask = Удалить { $name }?
routing-outproxy-remove-text = Vector перестанет использовать этот аутпрокси.
routing-outproxies-reset-ask = Использовать встроенные аутпрокси?
routing-outproxies-reset-own = Ваши собственные аутпрокси будут удалены.
routing-outproxies-reset-order = Вернётся встроенный порядок.
routing-address-copied = Адрес скопирован
routing-no-router = На порту { $port } не ответил ни один маршрутизатор I2P.
routing-switch-i2p-ask = Переключиться на I2P?
routing-switch-i2p-text = { $reason } Всё равно переключиться?
routing-switch = Переключить
routing-keep-realtime-ask = Сохранить сеанс мини-приложения?
routing-keep-realtime-text = Он подключается напрямую, вне { $network }.
routing-keep-realtime-end = Завершите его, чтобы весь трафик шёл через { $network }.
routing-keep = Сохранить
routing-end = Завершить
routing-bridges-add-apply = Добавьте строки мостов, затем нажмите «Применить».
routing-bridges-add-save = Добавьте строки мостов, затем нажмите «Сохранить».
routing-bridges-enabling = Включение мостов, переподключение…
routing-bridges-disabling = Отключение мостов, переподключение…
routing-bridges-applying = Применение и переподключение…
routing-bridges-saving = Сохранение…
routing-bridges-enabled = Мосты включены. Tor переподключён.
routing-bridges-disabled = Мосты отключены. Tor переподключён напрямую.
routing-bridges-on = Мосты включены. Tor будет подключаться через них.
routing-bridges-off = Мосты выключены. Tor будет подключаться напрямую.
routing-bridges-saved = Мосты сохранены. Tor будет их использовать.
routing-bridges-applied = Мосты применены. Tor переподключён.
routing-port-range = Введите порт от 1 до 65535.

## Why a network change was refused

routing-pref-not-loaded = Настройка сети не загружена.
routing-change-before-login = Сеть можно сменить здесь только до входа в учётную запись.
routing-finish-signer = Сначала завершите или отмените подключение подписывающего приложения.
routing-end-call = Завершите звонок, чтобы сменить сеть.
routing-save-failed = Не удалось сохранить выбор сети. Он действует до перезапуска Vector.
routing-alias-needs-network = Используйте Tor или I2P, чтобы проверить этот адрес.
routing-alias-own-relays = Vector ищет их только для ваших собственных релеев.
routing-tor-before-login = Tor можно переключить здесь только до входа в учётную запись.
routing-circuit-timeout = Тайм-аут построения/чтения цепочки (20 с)
