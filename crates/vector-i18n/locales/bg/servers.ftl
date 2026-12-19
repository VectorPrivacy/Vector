server-notice-offline = Vector не можа да достигне този сървър наскоро. Качванията се пренасочват другаде, докато не отговори отново.
server-notice-maxed = Лимит на този сървър е изчерпан. Качванията се пренасочват другаде, докато не се освободи.
server-notice-no-access = Този сървър няма да приема качвания от твоя акаунт.
server-notice-disabled = Изключен — качванията не се пренасочват тук.
server-remove = Премахни
server-add-failed = Сървърът не можа да се добави
server-disable = Изключи
server-enable = Включи
server-latency = Забавяне
server-upload = Качване
server-best = Най-добър
server-unit-ms = мс
server-unit-mbits = Мбит/с
server-mbits = { $speed } Мбит/с
server-uploads = { $count ->
    [one] { $count } качване
   *[other] { $count } качвания
}
server-speed-of-last = { $count ->
    [one] Скорост на последното ти качване
   *[other] Скорост на последните ти { $count } качвания
}
server-meter-of = от { $size }
server-accepts-up-to = Приема файлове до { $size }.
server-no-access = Няма достъп
server-member = Член
server-your-plan = Твоят план
server-per-file = на файл
server-storage = Хранилище
server-files = { $count ->
    [one] { $count } файл
   *[other] { $count } файла
}
server-today = Днес
server-resets = нулира се в 00:00 UTC
server-caps-title = Какво научихме
server-caps-blurb = Този сървър не казва какво приема, затова Vector се учи, докато изпращаш: най-големия файл от всеки вид, който е приел, и видовете, които е отказал. Качванията автоматично се пренасочват към най-подходящия сървър.
server-caps-loading = Зареждане…
server-caps-error = Данните за възможностите не можаха да се заредят.
server-caps-none = Още няма данни за възможностите. Vector научава ограниченията за вид и размер на файловете на всеки сървър, докато изпращаш файлове.
server-caps-accepts = Приема
server-caps-limited = С ограничен размер
server-caps-rejects = Отхвърля
server-cap-encrypted = Криптирано
    .tip = Тествано с криптирани данни от чат
server-cap-public = Публично
    .tip = Тествано с публични качвания (аватар, банер и т.н.)
server-cap-max = до { $size }
server-cap-rejects-from = отхвърля ≥ { $size }

server-exists = Сървърът вече съществува
server-not-found = Сървърът не е намерен
server-is-default = Не може да добавиш сървър по подразбиране като собствен
