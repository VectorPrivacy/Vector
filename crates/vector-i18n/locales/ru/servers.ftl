### ru: machine-drafted, awaiting review by native speakers.

server-notice-offline = Недавно Vector не смог связаться с этим сервером. Пока он не ответит, файлы загружаются на другие.
server-notice-maxed = Лимит на этом сервере исчерпан. Пока он не обновится, файлы загружаются на другие.
server-notice-no-access = Этот сервер не принимает файлы от вашего аккаунта.
server-notice-disabled = Отключён, файлы сюда не загружаются.
server-remove = Удалить
server-add-failed = Не удалось добавить сервер
server-disable = Отключить
server-enable = Включить
server-latency = Задержка
server-upload = Загрузка
server-best = Лучший
server-unit-ms = мс
server-unit-mbits = Мбит/с
server-mbits = { $speed } Мбит/с
server-uploads = { $count ->
    [one] { $count } загрузка
    [few] { $count } загрузки
    [many] { $count } загрузок
   *[other] { $count } загрузки
}
server-speed-of-last = { $count ->
    [1] Скорость вашей последней загрузки
    [one] Скорость ваших последних { $count } загрузок
    [few] Скорость ваших последних { $count } загрузок
    [many] Скорость ваших последних { $count } загрузок
   *[other] Скорость ваших последних { $count } загрузок
}
server-meter-of = из { $size }
server-accepts-up-to = Принимает файлы до { $size }.
server-no-access = Нет доступа
server-member = Участник
server-your-plan = Ваш тариф
server-per-file = на файл
server-storage = Хранилище
server-files = { $count ->
    [one] { $count } файл
    [few] { $count } файла
    [many] { $count } файлов
   *[other] { $count } файла
}
server-today = Сегодня
server-resets = сброс в 00:00 UTC
server-caps-title = Что удалось узнать
server-caps-blurb = Этот сервер не говорит, какие файлы принимает, поэтому Vector узнаёт это по ходу дела: какой самый большой файл каждого типа прошёл и какие типы сервер отклонил. Подходящий сервер для каждого файла выбирается автоматически.
server-caps-loading = Загрузка…
server-caps-error = Не удалось загрузить сведения об ограничениях.
server-caps-none = Пока ничего не известно. Какие типы и размеры файлов принимает сервер, Vector узнаёт, когда вы их отправляете.
server-caps-accepts = Принимает
server-caps-limited = До определённого размера
server-caps-rejects = Не принимает
server-cap-encrypted = Зашифрованные
    .tip = Проверено на зашифрованных файлах из чатов
server-cap-public = Открытые
    .tip = Проверено на открытых файлах (аватар, баннер и т. п.)
server-cap-max = до { $size }
server-cap-rejects-from = не берёт от { $size }

## Why a media server couldn't be added or changed

server-exists = Этот сервер уже добавлен
server-not-found = Сервер не найден
server-is-default = Этот сервер уже есть среди стандартных
