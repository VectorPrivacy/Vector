### ru: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector недавно не смог связаться с этим сервером. Загрузки направляются в другое место, пока он снова не ответит.
server-notice-maxed = Лимит на этом сервере исчерпан. Загрузки направляются в другое место, пока он не освободится.
server-notice-no-access = Этот сервер не принимает загрузки с вашей учётной записи.
server-notice-disabled = Отключён — загрузки сюда не направляются.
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
server-caps-title = Что мы узнали
server-caps-blurb = Этот сервер не сообщает, что он принимает, поэтому Vector узнаёт по ходу отправки: самый большой принятый файл каждого типа и типы, которые он отклонил. Загрузки автоматически направляются на наиболее подходящий сервер.
server-caps-loading = Загрузка…
server-caps-error = Не удалось загрузить данные о возможностях.
server-caps-none = Данных о возможностях пока нет. Vector узнаёт ограничения сервера по типам и размерам файлов по мере отправки.
server-caps-accepts = Принимает
server-caps-limited = Ограничено по размеру
server-caps-rejects = Отклоняет
server-cap-encrypted = Зашифрованные
    .tip = Проверено на зашифрованных данных чата
server-cap-public = Публичные
    .tip = Проверено на публичных загрузках (аватар, баннер и т. д.)
server-cap-max = макс. { $size }
server-cap-rejects-from = отклоняет от { $size }

## Why a media server couldn't be added or changed

server-exists = Сервер уже существует
server-not-found = Сервер не найден
server-is-default = Нельзя добавить сервер по умолчанию как пользовательский
