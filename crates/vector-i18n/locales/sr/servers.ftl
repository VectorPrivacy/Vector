server-notice-offline = Vector је недавно био без везе са овим сервером. Отпремања се усмеравају на други док се не јави.
server-notice-maxed = Квота на овом серверу је искоришћена. Отпремања се усмеравају на други док се не ослободи.
server-notice-no-access = Овај сервер неће примати отпремања са твог налога.
server-notice-disabled = Искључено — отпремања се не усмеравају овамо.
server-remove = Уклони
server-add-failed = Сервер није могао да се дода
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
    [one] Брзина твог последњег отпремања
    [few] Брзина твоја последња { $count } отпремања
   *[other] Брзина твојих последњих { $count } отпремања
}
server-meter-of = од { $size }
server-accepts-up-to = Прихвата датотеке до { $size }.
server-no-access = Без приступа
server-member = Члан
server-your-plan = Твој пакет
server-per-file = по датотеци
server-storage = Складиште
server-files = { $count ->
    [one] { $count } датотека
    [few] { $count } датотеке
   *[other] { $count } датотека
}
server-today = Данас
server-resets = ресетује се у 00:00 UTC
server-caps-title = Шта смо научили
server-caps-blurb = Овај сервер не каже шта прихвата, па Vector учи док шаљеш: највећу датотеку сваког типа коју је примио и типове које је одбио. Отпремања се аутоматски усмеравају на најприкладнији сервер.
server-caps-loading = Учитавање…
server-caps-error = Подаци о могућностима нису могли да се учитају.
server-caps-none = Још нема података о могућностима. Vector учи ограничења типова и величине датотека сваког сервера док шаљеш датотеке.
server-caps-accepts = Прихвата
server-caps-limited = Ограничена величина
server-caps-rejects = Одбија
server-cap-encrypted = Шифровано
    .tip = Тестирано са шифрованим подацима ћаскања
server-cap-public = Јавно
    .tip = Тестирано са јавним отпремањима (аватар, банер итд.)
server-cap-max = највише { $size }
server-cap-rejects-from = одбија ≥ { $size }

server-exists = Сервер већ постоји
server-not-found = Сервер није пронађен
server-is-default = Подразумевани сервер се не може додати као прилагођени
