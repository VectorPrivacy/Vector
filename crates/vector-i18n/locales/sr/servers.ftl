### sr: machine-drafted, awaiting review by native speakers.

server-notice-offline = Овај сервер у последње време није доступан. Док се не јави, фајлови се отпремају на друге сервере.

server-notice-maxed = Једно од ограничења овог сервера је достигнуто. Док се не ослободи, фајлови се отпремају на друге сервере.

server-notice-no-access = Овај сервер не прима фајлове са твог налога.

server-notice-disabled = Искључен: фајлови се не отпремају овде.

server-remove = Уклони

server-add-failed = Сервер није додат

server-disable = Искључи

server-enable = Укључи

server-latency = Кашњење

server-upload = Отпремање

server-best = Најбоље

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } отпремање
    [few] { $count } отпремања
   *[other] { $count } отпремања
}

server-speed-of-last = { $count ->
    [1] Брзина последњег отпремања
    [one] Брзина последњих отпремања ({ $count })
    [few] Брзина последња { $count } отпремања
   *[other] Брзина последњих { $count } отпремања
}

server-meter-of = од { $size }

server-accepts-up-to = Прима фајлове до { $size }.

server-no-access = Нема приступа

server-member = Члан

server-your-plan = Твој пакет

server-per-file = по фајлу

server-storage = Простор

server-files = { $count ->
    [one] { $count } фајл
    [few] { $count } фајла
   *[other] { $count } фајлова
}

server-today = Данас

server-resets = обнавља се у 00:00 UTC

server-caps-title = Шта знамо о серверу

server-caps-blurb = Овај сервер не наводи шта прима, па Vector учи док шаљеш: памти највећи фајл сваке врсте који је сервер примио и врсте које је одбио. Сваки фајл аутоматски иде на сервер који му највише одговара.

server-caps-loading = Учитавање…

server-caps-error = Подаци о могућностима сервера нису учитани.

server-caps-none = Још нема података. Док шаљеш фајлове, Vector учи које врсте и величине прима који сервер.

server-caps-accepts = Прима

server-caps-limited = Ограничена величина

server-caps-rejects = Одбија

server-cap-encrypted = Шифровано
    .tip = Испробано са шифрованим подацима из ћаскања

server-cap-public = Јавно
    .tip = Испробано са јавним фајловима (профилна слика, банер итд.)

server-cap-max = највише { $size }

server-cap-rejects-from = одбија ≥ { $size }

server-exists = Сервер је већ додат

server-not-found = Сервер није пронађен

server-is-default = Подразумевани сервер не може да се дода као прилагођени
