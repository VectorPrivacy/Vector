preview-compressing-percent = Компресија... { $percent }%
preview-compressing = Компресија...
preview-compress-saving = ~{ $size } ({ $percent }% мање)
preview-compress-no-savings = Нема значајне уштеде
preview-compress-failed = Ова датотека није могла да се компресује
preview-compress-image = Компресуј слику
preview-compress-video = Компресуј видео
preview-keep-metadata = Задржи метаподатке
preview-keep-metadata-hint = Укључује локацију, камеру и датум

preview-zip-files = { $size } ({ $files ->
    [one] { $files } датотека
    [few] { $files } датотеке
   *[other] { $files } датотека
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } датотека
    [few] { $files } датотеке
   *[other] { $files } датотека
}, { $folders ->
    [one] { $folders } фасцикла
    [few] { $folders } фасцикле
   *[other] { $folders } фасцикли
})
preview-zip-too-large = { $size } — Превелика
preview-zip-more = ...и још { $count }
preview-zip-deep = Дубоко угнеждено...

preview-spoiler = Спојлер
preview-spoiler-remove = Уклони спојлер
preview-spoiler-mark = Означи као спојлер
preview-crop = Исеци
preview-publish = Објави
preview-send = Пошаљи
preview-done = Готово
preview-remove = Уклони
preview-too-large = Превелика
preview-sending-when-ready = Слање када буде спремно

preview-zip-name = Архива
preview-zip-folder = фасцикла
preview-zip-empty = Директоријум је празан
preview-zip-nothing = Нема шта да се запакује
preview-zip-too-deep = Угнеждење директоријума је предубоко (>128 нивоа)
preview-zip-read-dir-failed = Читање директоријума { $path } није успело: { $error }
preview-zip-read-entry-failed = Читање ставке није успело: { $error }
preview-zip-create-failed = Прављење zip датотеке није успело: { $error }
preview-zip-add-dir-failed = Додавање директоријума није успело: { $error }
preview-zip-start-file-failed = Почетак датотеке у zip-у није успео: { $error }
preview-zip-read-file-failed = Читање датотеке { $path } није успело: { $error }
preview-zip-write-failed = Писање у zip није успело: { $error }
preview-zip-finish-failed = Довршавање zip-а није успело: { $error }
