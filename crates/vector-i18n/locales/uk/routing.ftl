### uk: machine-drafted, awaiting review by native speakers.

routing-standard = Стандартна
routing-in-use = Використовується
routing-choose = Оберіть, як Vector підключається.
routing-missing = Ця збірка не містить { $network }.
routing-direct-note = Підключається напряму до реле й серверів.
routing-connected = Підключено.
routing-bootstrapping-at = Початкове завантаження { $percent }%…
routing-bootstrapping = Початкове завантаження…
routing-failed = Не вдалося запустити.
routing-starting = Запуск…
routing-connected-inside = Підключено лише всередині I2P.
routing-finding-router = Пошук вашого маршрутизатора…
routing-building-tunnels = Побудова тунелів…
routing-not-in-use = Не використовується.
routing-held-call = Завершіть виклик, щоб змінити мережу.
routing-held-tor = Зачекайте, поки Tor завершить підключення.
routing-retrying-in = Повтор через { $seconds } с.
routing-retry-now = Повторити зараз
routing-retry = Повторити
routing-choose-title = Оберіть мережу
routing-tor-title = Спрямовувати трафік через Tor
routing-direct-title = Пряме з’єднання
routing-route-through = Спрямовувати трафік через { $network }
routing-spoken-connected = { $network } підключено.
routing-spoken-failed = { $network } не вдалося запустити.
routing-spoken-connecting = { $network } підключається.
routing-visit-tor = Відкрити torproject.org
routing-use = Використовувати { $network }

## Tor

routing-tor-external = Використовувати запущений Tor
routing-save = Зберегти
routing-find = Знайти
routing-port = Порт
routing-found-tor-browser = Знайдено Tor Browser на порту { $port }.
routing-found-tor = Знайдено Tor на порту { $port }.
routing-no-tor = Tor не знайдено. Відкрийте Tor Browser або запустіть tor.
routing-bridges = Використовувати мости
routing-multi-circuit = Кілька ланцюжків
routing-bridges-none = Мости не налаштовано.
routing-bridges-count = { $count ->
    [one] Налаштовано { $count } міст
    [few] Налаштовано { $count } мости
    [many] Налаштовано { $count } мостів
   *[other] Налаштовано { $count } моста
}
routing-obfs4-missing = Мости obfs4 потребують встановленого obfs4proxy. Збереження не вдаватиметься, доки його не буде.
routing-bridges-hint = Один міст на рядок. Рекомендовано obfs4 (обходить DPI). Для приватних мостів також працює звичайний IP:порт з відбитком.
routing-bridges-get = Отримайте мости на bridges.torproject.org.
routing-apply-reconnect = Застосувати й перепідключитися
routing-circuit-new-tip = Побудувати новий ланцюжок
routing-circuit-new = Новий
routing-circuits = Ланцюжки
routing-circuit-active = Активний ланцюжок
routing-circuits-external = Ланцюжки будує той Tor. «Новий» дає кожному серверу свіжий.
routing-circuits-active = { $count ->
    [one] активний ланцюжок
    [few] активні ланцюжки
    [many] активних ланцюжків
   *[other] активного ланцюжка
}
routing-circuits-across = { $hosts ->
    [one] на { $hosts } хості. Ланцюжок кожного — у його відомостях.
    [few] на { $hosts } реле та серверах. Ланцюжок кожного — у його відомостях.
    [many] на { $hosts } реле та серверах. Ланцюжок кожного — у його відомостях.
   *[other] на { $hosts } реле та серверах. Ланцюжок кожного — у його відомостях.
}
routing-circuit-building = Побудова ланцюжка…
routing-circuit-failed = Помилка: { $error }
routing-circuit-none = Немає активного ланцюжка.
routing-hop-guard = Вхідний
routing-hop-middle = Проміжний
routing-hop-exit = Вихідний
routing-hop-onion = Onion
routing-hop-rendezvous = Рандеву
routing-hop-bridge = { $position } · Міст

## I2P

routing-connection = З’єднання
routing-test = Перевірити
routing-router = Маршрутизатор
routing-signs-in-as = Входить як { $user }.
routing-remove = Видалити
routing-sam-password = Пароль SAM
routing-username = Ім’я користувача
routing-password = Пароль
routing-add-sam-password = Додати пароль SAM
routing-address = Адреса
routing-address-account = ваші реле
routing-address-shared = інші сервери
routing-new-address = Нова адреса
routing-renew = Оновити
routing-i2p-only = Лише I2P
routing-stranded = Жодне з ваших реле не в I2P.
routing-open-network = Відкрита мережа
routing-only-note = Лише сервери I2P та додані вами адреси I2P.
routing-outproxies = Аутпроксі
routing-reset = Скинути
routing-move-up = Перемістити вгору
routing-move-down = Перемістити вниз
routing-stale = Останні відомі дані. I2P не підключено.
routing-on = Увімк.
routing-off = Вимк.
routing-name = Назва
routing-add-outproxy = Додати аутпроксі
routing-outproxies-max = Можна додати до { $count } аутпроксі.
routing-foot = Працює з i2pd або Java I2P із увімкненим SAM.
routing-health-untried = Не пробували
routing-health-resting = Пауза { $minutes } хв
routing-health-failing = Збої
routing-health-ok = Гаразд
routing-health-ok-except = Гаразд, крім порту { $ports }
routing-health-refuses = Відхиляє порт { $ports }
routing-health-unreached = Ще не досягнуто

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = Маршрутизатор I2P не відповідає.
routing-notice-sam-refused = Цей порт — не маршрутизатор I2P.
routing-notice-sam-too-old = Маршрутизатор I2P застарий для Vector.
routing-notice-sam-auth-required = Маршрутизатор I2P просить пароль.
routing-notice-sam-auth-failed = Маршрутизатор I2P відхилив пароль.
routing-notice-session-failed = Маршрутизатор I2P не зміг відкрити сеанс.
routing-notice-session-lost = Перепідключення до I2P.
routing-notice-tor-failed = Tor не вдалося підключитися.
routing-notice-not-starting = { $network } не запускається.
routing-notice-unnamed-not-starting = Мережа не запускається.
routing-notice-stranded = Увімкнено «Лише I2P», але жодне з ваших реле не в I2P.
routing-notice-no-outproxy = Зараз немає доступного аутпроксі.

## Routing's popups, toasts and notes

routing-new-address-toast = Використовується нова адреса I2P.
routing-port-auto = Авто
routing-i2p-only-ask = Увімкнути «Лише I2P»?
routing-i2p-only-ask-text = Жодне з ваших реле не в I2P. Усе одно ввімкнути «Лише I2P»?
routing-i2p-only-ask-confirm = Увімкнути
routing-outproxy-remove-ask = Видалити { $name }?
routing-outproxy-remove-text = Vector перестане використовувати цей аутпроксі.
routing-outproxies-reset-ask = Використовувати вбудовані аутпроксі?
routing-outproxies-reset-own = Ваші власні аутпроксі буде видалено.
routing-outproxies-reset-order = Повернеться вбудований порядок.
routing-address-copied = Адресу скопійовано
routing-no-router = Жоден маршрутизатор I2P не відповів на порту { $port }.
routing-switch-i2p-ask = Перейти на I2P?
routing-switch-i2p-text = { $reason } Усе одно перейти?
routing-switch = Перейти
routing-keep-realtime-ask = Зберегти сеанс міні-застосунку?
routing-keep-realtime-text = Він підключається напряму, поза { $network }.
routing-keep-realtime-end = Завершіть його, щоб усе залишалося в { $network }.
routing-keep = Зберегти
routing-end = Завершити
routing-bridges-add-apply = Додайте рядки мостів, потім натисніть «Застосувати».
routing-bridges-add-save = Додайте рядки мостів, потім натисніть «Зберегти».
routing-bridges-enabling = Увімкнення мостів, перепідключення…
routing-bridges-disabling = Вимкнення мостів, перепідключення…
routing-bridges-applying = Застосування й перепідключення…
routing-bridges-saving = Збереження…
routing-bridges-enabled = Мости увімкнено. Tor перепідключився.
routing-bridges-disabled = Мости вимкнено. Tor перепідключився напряму.
routing-bridges-on = Мости увімкнено. Tor підключатиметься через них.
routing-bridges-off = Мости вимкнено. Tor підключатиметься напряму.
routing-bridges-saved = Мости збережено. Tor їх використовуватиме.
routing-bridges-applied = Мости застосовано. Tor перепідключився.
routing-port-range = Введіть порт від 1 до 65535.

## Why a network change was refused

routing-pref-not-loaded = Налаштування мережі ще не завантажено.
routing-change-before-login = Мережу тут можна змінити лише до входу.
routing-finish-signer = Спершу завершіть або скасуйте з’єднання із застосунком підпису.
routing-end-call = Завершіть виклик, щоб змінити мережу.
routing-save-failed = Не вдалося зберегти вибір мережі. Він діє, доки Vector не перезапуститься.
routing-alias-needs-network = Використовуйте Tor або I2P, щоб перевірити цю адресу.
routing-alias-own-relays = Vector шукає їх лише для ваших власних реле.
routing-tor-before-login = Tor тут можна перемкнути лише до входу.
routing-circuit-timeout = Час очікування побудови/читання ланцюжка вичерпано (20 с)
