### sr: machine-drafted, awaiting review by native speakers.

packs-share = Подели пакет

packs-edit = Измени пакет

packs-remove = Уклони пакет

packs-emoji-rename = Преименуј емоџи

packs-emoji-delete = Обриши емоџи

packs-remove-failed = Пакет није уклоњен

packs-add-failed = Пакет није додат

packs-equipped = Пакет је додат

packs-full-title = Нема више места за пакете!

packs-full-text = Можеш да имаш највише { $max } пакета. Уклони један да додаш други.

packs-full-hint = Прво уклони неки пакет.

packs-name-placeholder = Назив пакета

packs-save = Сачувај пакет

packs-upload = Отпреми емоџи

packs-upload-drop = или превуци фајлове, фолдер или zip

packs-upload-many = изабери више њих или zip

packs-upload-full = Достигнут је максимум ({ $max })

packs-icon-gone = Иконица овог пакета више није доступна (можда је обрисана).

packs-emoji-gone = Овај емоџи више није доступан (можда је обрисан).

packs-got-it = Важи

packs-try-again = Покушај поново

packs-error-title = Покушај поново.

packs-skip = Прескочи

packs-discard = Одбаци

packs-delete = Обриши

packs-name-title = Дај назив емоџију

packs-shortcode-rules = Само слова, бројеви и доње црте.

packs-name-progress = { $done } од { $total }

packs-shortcode-used = :{ $shortcode }: се већ користи у овом пакету.

packs-shortcode-taken = Упс! Тај назив је заузет!

packs-shortcode-taken-text = :{ $shortcode }: већ користи други емоџи у овом пакету. Изабери други назив.

packs-shortcode-taken-title = Назив већ постоји.

packs-crop-failed = Упс! Исецање није успело!

packs-too-big = Упс! Фајл је превелик!

packs-too-big-text = Ова слика не може да се смањи испод 256 KB. Пробај мању или једноставнију.

packs-crop-too-big = Упс! Превелика је после исецања!

packs-crop-too-big-text = Када је исечена на квадрат, слика је прешла ограничење од 256 KB. Пробај слику која је већ квадратна или је мало смањи пре додавања.

packs-crop-too-big-title = Исечена слика је превелика.

packs-bad-format = Упс! Формат није подржан!

packs-bad-format-text = Користи PNG, JPG, GIF или WebP.

packs-unreadable = Упс! Ово не може да се прочита!

packs-unreadable-text = { $count ->
    [1] Та слика не може да се увезе. Пробај PNG, JPG, GIF или WebP.
    [one] { $count } слика не може да се увезе. Пробај PNG, JPG, GIF или WebP.
    [few] { $count } слике не могу да се увезу. Пробај PNG, JPG, GIF или WebP.
   *[other] { $count } слика не може да се увезе. Пробај PNG, JPG, GIF или WebP.
}

packs-unreadable-title = Слика није подржана.

packs-emoji-large = Упс! Емоџи је превелик!

packs-emoji-large-text = Овај емоџи је већи од 1 MB, па не може да се користи. Компресуј га испод 1 MB, обриши овај и отпреми мању верзију.

packs-emoji-large-title = Компресуј и поново отпреми.

packs-emoji-unavailable = Упс! Емоџи није доступан!

packs-emoji-unavailable-text = Овај емоџи је обрисан са сервера. Обриши га и овде, па га отпреми поново и радиће.

packs-emoji-unavailable-title = Обриши и поново отпреми.

packs-need-emoji = Упс! Прво додај емоџи!

packs-need-emoji-text = Пакет мора да има бар један емоџи. Додај га да сачуваш пакет или обриши пакет да одбациш нацрт.

packs-need-name = Упс! Прво дај назив пакету!

packs-need-name-text = Дај му назив да га сачуваш или га обриши да одбациш нацрт.

packs-need-shortcodes = Упс! Емоџијима недостају називи!

packs-need-shortcodes-text = Дај назив сваком емоџију, па сачувај.

packs-save-failed = Пакет није сачуван

packs-save-failed-text = Емоџији су на сигурном, ништа није изгубљено. Једно отпремање се није завршило (обично због краћег застоја на мрежи). Додирни „Готово” да покушаш поново.

packs-save-failed-title = Напредак је сачуван.

packs-discard-title = Одбацити овај пакет?

packs-discard-text = Овај пакет још није сачуван. Додати емоџији биће изгубљени.

packs-delete-title = Обрисати овај пакет?

packs-delete-text = Фајлови емоџија се трајно бришу са твојих медијских сервера, а пакет са мреже Nostr. Ово не може да се опозове.

packs-deleting = Брисање пакета

packs-deleting-files = { $count ->
    [one] Уклањање { $count } фајла са медијских сервера…
    [few] Уклањање { $count } фајла са медијских сервера…
   *[other] Уклањање { $count } фајлова са медијских сервера…
}

packs-deleting-nostr = Уклањање са мреже Nostr…

packs-deleting-emoji = Брисање емоџија са медијских сервера: { $done } од { $total }…

packs-deleting-icon = Брисање иконице пакета ({ $done } од { $total })…

packs-deleting-orphans = { $count ->
    [one] Чишћење { $count } заосталог фајла…
    [few] Чишћење { $count } заостала фајла…
   *[other] Чишћење { $count } заосталих фајлова…
}

packs-deleting-pack = Уклањање пакета са мреже Nostr…

packs-loading = Учитавање пакета…

packs-unavailable = Пакет није доступан

packs-fetch-failed = Преузимање није успело

packs-untitled = Без назива

packs-empty = Празан пакет

packs-removing = Уклањање…

packs-adding = Додавање…

packs-card-remove = Уклони

packs-add-pack = Додај пакет

packs-copy-share-link = Копирај линк за дељење

packs-details-count = { $count ->
    [one] <b>{ $count }</b> емоџи
    [few] <b>{ $count }</b> емоџија
   *[other] <b>{ $count }</b> емоџија
}

packs-emoji-count = { $count ->
    [one] { $count } емоџи
    [few] { $count } емоџија
   *[other] { $count } емоџија
}

packs-image-unreadable = Слика не може да се прочита (фајл није подржан или је оштећен)

packs-file-too-large = Фајл има { $size } KB, а највише је дозвољено { $max } KB.

packs-file-empty = Фајл је празан.

packs-no-media-servers = Није подешен ниједан Blossom сервер.

packs-needs-emoji = Пакет мора да има бар један емоџи.

packs-import-title = Увоз емоџија

packs-import-reading = Учитавање слика…

packs-import-count = Изабрано: { $count }, слободних места: { $room }

packs-import-fill = Попуни квадрат

packs-import-keep = Задржи кадар

packs-import-upload = { $count ->
    [one] Отпреми { $count } емоџи
    [few] Отпреми { $count } емоџија
   *[other] Отпреми { $count } емоџија
}

packs-import-over = { $over ->
    [one] { $over } емоџи је вишак за овај пакет.
    [few] { $over } емоџија су вишак за овај пакет.
   *[other] { $over } емоџија је вишак за овај пакет.
}

packs-import-trim = Изостави вишак

packs-import-skipped = { $count ->
    [one] Прескочен је { $count } фајл који није слика.
    [few] Прескочена су { $count } фајла која нису слике.
   *[other] Прескочено је { $count } фајлова који нису слике.
}

packs-import-cut = Узето је само првих { $max } слика.

packs-import-bad-zip = Неки zip не може да се отвори или је превелик.

packs-import-empty = Тамо нема слика.

packs-import-hint = Изабери емоџи да га преименујеш или исечеш.

packs-import-crop = Опсеци

packs-import-uncrop = Поништи исецање

packs-import-remove = Уклони

packs-import-renamed = Тај назив је заузет, па је додат број.

packs-import-wide = Слика је веома широка или висока, па може да изгледа ситно.

packs-import-duplicate = Два емоџија не могу да имају исти назив.

packs-import-unreadable = Ова слика не може да се прочита.

packs-import-too-large = Ова слика је превелика за увоз.

packs-import-too-long = Ова анимација има превише фрејмова.

packs-import-too-big = И после смањивања има више од 256 KB. Пробај да је исечеш.

packs-import-left-out = { $count ->
    [one] { $count } слика не може да се користи и биће изостављена.
    [few] { $count } слике не могу да се користе и биће изостављене.
   *[other] { $count } слика не може да се користи и биће изостављено.
}

packs-retry = { $count ->
    [one] Понови { $count } отпремање
    [few] Понови { $count } отпремања
   *[other] Понови { $count } отпремања
}

packs-upload-partial = Број емоџија који нису отпремљени: { $failed } од { $total }. Остали су сачувани овде: покушај поново да завршиш пакет.
