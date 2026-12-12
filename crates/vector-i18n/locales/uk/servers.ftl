### uk: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector нещодавно не зміг зв’язатися з цим сервером. Вивантаження спрямовуються деінде, доки він знову не відповість.
server-notice-maxed = Ліміт на цьому сервері вичерпано. Вивантаження спрямовуються деінде, доки він не звільниться.
server-notice-no-access = Цей сервер не приймає вивантаження з вашого облікового запису.
server-notice-disabled = Вимкнено — вивантаження сюди не спрямовуються.
server-remove = Видалити
server-add-failed = Не вдалося додати сервер
server-disable = Вимкнути
server-enable = Увімкнути
server-latency = Затримка
server-upload = Вивантаження
server-best = Найкраще
server-unit-ms = мс
server-unit-mbits = Мбіт/с
server-mbits = { $speed } Мбіт/с
server-uploads = { $count ->
    [one] { $count } вивантаження
    [few] { $count } вивантаження
    [many] { $count } вивантажень
   *[other] { $count } вивантаження
}
server-speed-of-last = { $count ->
    [one] Швидкість вашого останнього вивантаження
   *[other] Швидкість ваших останніх вивантажень: { $count }
}
server-meter-of = із { $size }
server-accepts-up-to = Приймає файли до { $size }.
server-no-access = Немає доступу
server-member = Учасник
server-your-plan = Ваш тариф
server-per-file = на файл
server-storage = Сховище
server-files = { $count ->
    [one] { $count } файл
    [few] { $count } файли
    [many] { $count } файлів
   *[other] { $count } файла
}
server-today = Сьогодні
server-resets = скидається о 00:00 UTC
server-caps-title = Що ми дізналися
server-caps-blurb = Цей сервер не повідомляє, що він приймає, тож Vector дізнається в міру надсилання: найбільший файл кожного типу, який він прийняв, і типи, які він відхилив. Вивантаження автоматично спрямовуються на найбільш відповідний сервер.
server-caps-loading = Завантаження…
server-caps-error = Не вдалося завантажити дані про можливості.
server-caps-none = Даних про можливості ще немає. Vector дізнається про ліміти типів і розмірів файлів кожного сервера, коли ви надсилаєте файли.
server-caps-accepts = Приймає
server-caps-limited = Обмежений розмір
server-caps-rejects = Відхиляє
server-cap-encrypted = Зашифровано
    .tip = Перевірено із зашифрованими даними чату
server-cap-public = Публічно
    .tip = Перевірено з публічними вивантаженнями (аватар, банер тощо)
server-cap-max = макс. { $size }
server-cap-rejects-from = відхиляє ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Сервер уже існує
server-not-found = Сервер не знайдено
server-is-default = Не можна додати типовий сервер як власний
