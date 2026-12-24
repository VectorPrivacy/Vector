### be: machine-drafted, awaiting review by native speakers.

server-notice-offline = Нядаўна Vector не змог злучыцца з гэтым серверам. Пакуль ён не адкажа, файлы запампоўваюцца на іншыя.

server-notice-maxed = Ліміт на гэтым серверы вычарпаны. Пакуль ён не вызваліцца, файлы запампоўваюцца на іншыя серверы.

server-notice-no-access = Гэты сервер не прымае файлы з вашага ўліковага запісу.

server-notice-disabled = Выключаны: файлы сюды не запампоўваюцца.

server-remove = Прыбраць

server-add-failed = Не ўдалося дадаць сервер

server-disable = Выключыць

server-enable = Уключыць

server-latency = Затрымка

server-upload = Запампоўка

server-best = Найлепшая

server-unit-ms = мс

server-unit-mbits = Мбіт/с

server-mbits = { $speed } Мбіт/с

server-uploads = { $count ->
    [one] { $count } запампоўка
    [few] { $count } запампоўкі
    [many] { $count } запамповак
   *[other] { $count } запампоўкі
}

server-speed-of-last = { $count ->
    [1] Хуткасць апошняй запампоўкі
    [one] Хуткасць апошняй { $count } запампоўкі
    [few] Хуткасць апошніх { $count } запамповак
    [many] Хуткасць апошніх { $count } запамповак
   *[other] Хуткасць апошніх { $count } запампоўкі
}

server-meter-of = з { $size }

server-accepts-up-to = Прымае файлы да { $size }.

server-no-access = Няма доступу

server-member = Удзельнік

server-your-plan = Ваш тарыф

server-per-file = на файл

server-storage = Сховішча

server-files = { $count ->
    [one] { $count } файл
    [few] { $count } файлы
    [many] { $count } файлаў
   *[other] { $count } файла
}

server-today = Сёння

server-resets = абнуляецца ў 00:00 UTC

server-caps-title = Што мы высветлілі

server-caps-blurb = Гэты сервер не паведамляе, што ён прымае, таму Vector вучыцца падчас адпраўкі: запамінае найбольшы прыняты файл кожнага тыпу і тыпы, якія сервер адхіліў. Для кожнага файла аўтаматычна выбіраецца самы прыдатны сервер.

server-caps-loading = Загрузка…

server-caps-error = Не ўдалося загрузіць звесткі пра магчымасці сервера.

server-caps-none = Звестак пра магчымасці сервера пакуль няма. Калі вы адпраўляеце файлы, Vector вызначае, якія тыпы і памеры прымае кожны сервер.

server-caps-accepts = Прымае

server-caps-limited = З лімітам памеру

server-caps-rejects = Адхіляе

server-cap-encrypted = Зашыфраваныя
    .tip = Праверана на зашыфраваных даных чатаў

server-cap-public = Публічныя
    .tip = Праверана на публічных файлах (фота профілю, банер і інш.)

server-cap-max = да { $size }

server-cap-rejects-from = адхіляе ад { $size }

server-exists = Такі сервер ужо ёсць

server-not-found = Сервер не знойдзены

server-is-default = Гэты сервер ужо ёсць сярод прадвызначаных
