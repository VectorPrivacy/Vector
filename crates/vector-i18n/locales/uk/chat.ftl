### uk: machine-drafted, awaiting review by native speakers.

day-today = Сьогодні
day-yesterday = Учора

typing-dm = Друкує...

typing-group = { $count ->
    [1] { $first } друкує...
    [2] { $first } і { $second } друкують...
    [3] { $first }, { $second } і { $third } друкують...
   *[other] Кілька людей друкують...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> друкує
    [2] <b>{ $first }</b> і <b>{ $second }</b> друкують
    [3] <b>{ $first }</b>, <b>{ $second }</b> і <b>{ $third }</b> друкують
   *[other] Друкують кілька людей: { $count }
}
doing-recording = <b>{ $name }</b> записує голосове повідомлення
doing-recording-short = <b>{ $name }</b> веде запис
doing-sending-file = <b>{ $name }</b> надсилає файл
doing-sending-image = <b>{ $name }</b> надсилає картинку
doing-sending-video = <b>{ $name }</b> надсилає відео
doing-sending-audio = <b>{ $name }</b> надсилає аудіофайл
doing-sending-voice = <b>{ $name }</b> надсилає голосове повідомлення
doing-and-others = { $said }, { $count ->
    [one] друкує ще { $count } людина
    [few] друкують ще { $count } людини
    [many] друкують ще { $count } людей
   *[other] друкують ще { $count } людини
}
doing-as-yapping = <b>{ $name }</b> патякає
doing-as-scribing = <b>{ $name }</b> строчить
doing-as-pondering = <b>{ $name }</b> мізкує
doing-as-waffling = <b>{ $name }</b> ллє воду
doing-as-spilling-tea = <b>{ $name }</b> зливає плітки
doing-as-ranting = <b>{ $name }</b> бурчить
doing-as-cooking = <b>{ $name }</b> щось мутить
doing-as-scheming = <b>{ $name }</b> плете інтриги
doing-as-strongly-debating = <b>{ $name }</b> палко сперечається
doing-as-daydreaming = <b>{ $name }</b> витає в хмарах
doing-as-overthinking = <b>{ $name }</b> накручує себе
doing-as-typing-with-paws = <b>{ $name }</b> тицяє лапками
doing-words-typing = друкує
doing-words-yapping = патякає
doing-words-scribing = строчить
doing-words-pondering = мізкує
doing-words-waffling = ллє воду
doing-words-spilling-tea = зливає плітки
doing-words-ranting = бурчить
doing-words-cooking = щось мутить
doing-words-scheming = плете інтриги
doing-words-strongly-debating = палко сперечається
doing-words-daydreaming = витає в хмарах
doing-words-overthinking = накручує себе
doing-words-typing-with-paws = тицяє лапками
doing-own-hint = готує план помсти
doing-preview-recording = Записує голосове повідомлення...
doing-preview-file = Надсилає файл...
doing-preview-image = Надсилає картинку...
doing-preview-video = Надсилає відео...
doing-preview-audio = Надсилає аудіофайл...
doing-preview-voice = Надсилає голосове повідомлення...

hidden-blocked = Заблоковане повідомлення
hidden-unauthorized = Автор без дозволу
hidden-no-send = Опубліковано там, де надсилання заборонено
hidden-timed-out = Надіслано під час тайм-ауту
hidden-blocked-run = { $count ->
    [one] { $count } заблоковане повідомлення
    [few] { $count } заблоковані повідомлення
    [many] { $count } заблокованих повідомлень
   *[other] { $count } заблокованого повідомлення
}
hidden-hide = { $what } · Сховати

system-left = <b>{ $name }</b> залишає чат
system-joined = <b>{ $name }</b> приєднується
system-joined-via = <b>{ $name }</b> приєднується за посиланням { $link }
system-removed = <b>{ $name }</b> вилучено
system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> змінює шпалери
    [one] <b>{ $name }</b> змінює шпалери ({ $count } раз)
    [few] <b>{ $name }</b> змінює шпалери ({ $count } рази)
    [many] <b>{ $name }</b> змінює шпалери ({ $count } разів)
   *[other] <b>{ $name }</b> змінює шпалери ({ $count } рази)
}
system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> прибирає шпалери
    [one] <b>{ $name }</b> прибирає шпалери ({ $count } раз)
    [few] <b>{ $name }</b> прибирає шпалери ({ $count } рази)
    [many] <b>{ $name }</b> прибирає шпалери ({ $count } разів)
   *[other] <b>{ $name }</b> прибирає шпалери ({ $count } рази)
}
system-pins-modified = { $count ->
    [1] <b>{ $name }</b> змінює закріплені повідомлення
    [one] <b>{ $name }</b> змінює закріплені повідомлення ({ $count } раз)
    [few] <b>{ $name }</b> змінює закріплені повідомлення ({ $count } рази)
    [many] <b>{ $name }</b> змінює закріплені повідомлення ({ $count } разів)
   *[other] <b>{ $name }</b> змінює закріплені повідомлення ({ $count } рази)
}
system-hide-title = { $count ->
    [one] Приховати { $count } системне повідомлення?
    [few] Приховати ці { $count } системні повідомлення?
    [many] Приховати ці { $count } системних повідомлень?
   *[other] Приховати ці { $count } системного повідомлення?
}
system-hide-text = { $count ->
    [1] Це системне повідомлення буде назавжди приховано для всіх у спільноті. Цю дію не можна скасувати.
   *[other] Ці системні повідомлення буде назавжди приховано для всіх у спільноті. Цю дію не можна скасувати.
}
system-timer-set = <b>{ $name }</b> встановлює Таймер самознищення: { $duration }
system-timer-off = <b>{ $name }</b> вимикає Таймер самознищення
system-via-tip = Посилання-запрошення від { $name }

compose-lock-blocked = Розблокуйте, щоб надсилати повідомлення
compose-lock-dissolved = Цю спільноту розпущено.
compose-lock-no-permission = Ви не можете надсилати повідомлення в цьому каналі
compose-lock-key-pending = Ваш ключ для публікації тут уже в дорозі
compose-lock-timed-out = У вас тайм-аут до { $until }

chat-end-blocked = Заблоковано: ви не отримуватимете нових повідомлень від цього користувача
chat-end-dissolved = Власник розпустив цю спільноту.
chat-end-dissolved-named = Власник розпустив спільноту { $name }.

wallpaper-remove-title = Прибрати шпалери?
wallpaper-remove-text = Шпалери буде прибрано, і чат повернеться до теми за замовчуванням. Ця зміна синхронізується з вашим контактом і вашими іншими пристроями.
wallpaper-uploading = Завантаження…
wallpaper-uploading-percent = Завантаження… { $percent }%

block-user-title = Заблокувати користувача
block-user-text = Ви впевнені, що хочете заблокувати цього користувача? Ви більше не отримуватимете від нього особистих повідомлень.

chat-notify-failed = Налаштування сповіщень
chat-mute-failed = Вимкнення звуку

unread-jump-syncing = Синхронізація…
unread-jump-syncing-percent = Синхронізація… { $percent }%
unread-jump-unreachable = Не вдалося дійти до першого непрочитаного повідомлення.

emoji-unavailable-title = Емодзі недоступне
emoji-unavailable-text = Не вдалося завантажити це емодзі (хост може бути офлайн, або файл видалено).
emoji-unavailable-why = Не вдалося завантажити це емодзі ({ $why }).

block-user-done = Користувача заблоковано
unblock-user-done = Користувача розблоковано
unblock-user-title = Розблокувати користувача
unblock-user-text = Ви впевнені, що хочете розблокувати { $name }?
request-accept-failed = Не вдалося прийняти
wallpaper-remove-failed = Шпалери не прибрано
self-destruct-share-failed = Таймер самознищення не змінено
self-destruct-unshared = { $name }: найновіше повідомлення не налаштоване на зникнення. Можливо, застосунок співрозмовника ще не передає таймер.
wallpaper-processing = Обробка зображення...
wallpaper-bad-image = Не вдалося використати це зображення
wallpaper-edit-mode = Режим редагування увімкнено.
wallpaper-static-title = Лише статичні шпалери
wallpaper-static-text = Шпалери Vector не анімуються. Замість них використано перший кадр вашого зображення.
wallpaper-hidden-title = Фонові шпалери
wallpaper-hidden-text = Шпалери встановлено. Щоб їх бачити, увімкніть <b>Налаштування → Екран → Фонові шпалери</b>.
wallpaper-not-sent = Шпалери не надіслано

chat-notes = Нотатки
chat-notes-subtitle = Зашифровані нотатки для себе
chat-call = Дзвінок
chat-options = Параметри чату
chat-menu-self-destruct = Таймер самознищення
chat-menu-auto-translate = Автопереклад
chat-menu-edit-channel = Редагувати канал
chat-menu-wallpaper-change = Змінити шпалери
chat-menu-wallpaper-remove = Прибрати шпалери

self-destruct-permanent = Постійно
self-destruct-channel = Таймер каналу ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } рік
    [few] { $count } роки
    [many] { $count } років
   *[other] { $count } року
}
self-destruct-weeks = { $count ->
    [one] { $count } тиждень
    [few] { $count } тижні
    [many] { $count } тижнів
   *[other] { $count } тижня
}
self-destruct-days = { $count ->
    [one] { $count } день
    [few] { $count } дні
    [many] { $count } днів
   *[other] { $count } дня
}
self-destruct-hours = { $count ->
    [one] { $count } година
    [few] { $count } години
    [many] { $count } годин
   *[other] { $count } години
}
self-destruct-minutes = { $count ->
    [one] { $count } хвилина
    [few] { $count } хвилини
    [many] { $count } хвилин
   *[other] { $count } хвилини
}
self-destruct-seconds = { $count ->
    [one] { $count } секунда
    [few] { $count } секунди
    [many] { $count } секунд
   *[other] { $count } секунди
}

chat-timeline = Повідомлення
day-divider = <b>{ $day }</b>, { $time }
history-loading = Завантаження старіших повідомлень…
history-failed = Не вдалося завантажити старіші повідомлення
history-retry = Повторити
chat-unread-divider = Нові
chat-start-channel-title = Ласкаво просимо до #{ $name }
chat-start-channel = Це початок каналу.
chat-start-channel-alone = Це самісінький початок каналу, привітайтеся! 👋
chat-start-limited = Це початок вашої історії.
chat-start-notes = Це початок ваших нотаток.
chat-start-dm = Це початок вашої розмови.
unread-jump-lots = Багато непрочитаної історії: продовжити завантаження?
unread-jump-count = { NUMBER($count) }+ нових повідомлень

request-title = Запит на повідомлення
request-load-pictures = Прийміть, щоб завантажити медіа й профіль
request-load = Прийміть, щоб завантажити медіа
request-block = Заблокувати
request-accept = Прийняти
emoji-why-cancelled = Скасовано
emoji-why-not-found = Не знайдено
emoji-why-invalid = Недійсне зображення
emoji-why-too-large = Зображення завелике
emoji-why-no-cache = Немає теки кешу
emoji-why-bad-url = Недійсна URL-адреса емодзі
emoji-why-integrity = Зображення не пройшло перевірку цілісності
wallpaper-blur = Розмиття
wallpaper-brightness = Яскравість

react-by-1 = реакція від { $a }
react-by-2 = реакція від { $a } і { $b }
react-by-3 = реакція від { $a }, { $b } і { $c }
react-by-more = { $count ->
    [one] реакція від { $a }, { $b }, { $c } та ще { $count } користувач
    [few] реакція від { $a }, { $b }, { $c } та ще { $count } користувачі
    [many] реакція від { $a }, { $b }, { $c } та ще { $count } користувачів
   *[other] реакція від { $a }, { $b }, { $c } та ще { $count } користувача
}
react-details = Клацніть правою кнопкою для подробиць

jump-present = До останнього повідомлення
jump-new = { $count ->
    [one] { $count } нове повідомлення
    [few] { $count } нові повідомлення
    [many] { $count } нових повідомлень
   *[other] { $count } нового повідомлення
}
jump-new-many = 99+ нових повідомлень
share-choose-chat = Оберіть чат, куди переслати
