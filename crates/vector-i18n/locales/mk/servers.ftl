### mk: machine-drafted, awaiting review by native speakers.

server-notice-offline = Серверот во последно време не е достапен за Vector. Датотеките се прикачуваат на друго место додека пак не одговори.

server-notice-maxed = Некој лимит на серверот е потрошен. Датотеките се прикачуваат на друго место додека не се ослободи.

server-notice-no-access = Серверот не прима датотеки од твојата сметка.

server-notice-disabled = Исклучен — тука не се прикачуваат датотеки.

server-remove = Отстрани

server-add-failed = Серверот не се додаде

server-disable = Исклучи

server-enable = Вклучи

server-latency = Доцнење

server-upload = Прикачување

server-best = Најдобро

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } прикачување
   *[other] { $count } прикачувања
}

server-speed-of-last = { $count ->
    [1] Брзина на последното прикачување
    [one] Брзина на последните { $count } прикачувања
   *[other] Брзина на последните { $count } прикачувања
}

server-meter-of = од { $size }

server-accepts-up-to = Прима датотеки до { $size }.

server-no-access = Нема пристап

server-member = Член

server-your-plan = Твој план

server-per-file = по датотека

server-storage = Простор

server-files = { $count ->
    [one] { $count } датотека
   *[other] { $count } датотеки
}

server-today = Денес

server-resets = се обновува во 00:00 по UTC

server-caps-title = Што досега дознавме

server-caps-blurb = Серверот не кажува што прифаќа, па Vector учи додека испраќаш: која е најголемата датотека што ја прифатил од секој тип и кои типови ги одбил. Датотеките автоматски се прикачуваат на најсоодветниот сервер.

server-caps-loading = Се вчитува…

server-caps-error = Податоците за серверот не се вчитаа.

server-caps-none = Сè уште нема податоци. Vector ги учи ограничувањата за тип и големина на секој сервер додека испраќаш датотеки.

server-caps-accepts = Прифаќа

server-caps-limited = Ограничена големина

server-caps-rejects = Одбива

server-cap-encrypted = Шифрирано
    .tip = Проверено со шифрирани датотеки од разговори

server-cap-public = Јавно
    .tip = Проверено со јавни датотеки (профилна слика, банер итн.)

server-cap-max = најмногу { $size }

server-cap-rejects-from = одбива ≥ { $size }

server-exists = Серверот веќе постои

server-not-found = Серверот не е пронајден

server-is-default = Стандарден сервер не може да се додаде како свој
