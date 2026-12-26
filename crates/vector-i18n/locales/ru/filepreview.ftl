### ru: machine-drafted, awaiting review by native speakers.

## Compressing

preview-compressing-percent = Сжатие… { $percent }%
preview-compressing = Сжатие…
preview-compress-saving = ~{ $size } (меньше на { $percent }%)
preview-compress-no-savings = Сжатие почти ничего не даст
preview-compress-failed = Не удалось сжать этот файл
preview-compress-image = Сжать изображение
preview-compress-video = Сжать видео
preview-keep-metadata = Сохранить метаданные
preview-keep-metadata-hint = Место съёмки, камера и дата

## A folder, zipped

preview-zip-files = { $size } ({ $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } файл
    [few] { $files } файла
    [many] { $files } файлов
   *[other] { $files } файла
}, { $folders ->
    [one] { $folders } папка
    [few] { $folders } папки
    [many] { $folders } папок
   *[other] { $folders } папки
})
preview-zip-too-large = { $size }, слишком большой
preview-zip-more = …и ещё { $count }
preview-zip-deep = Слишком много вложенных папок…

## Spoilers and buttons

preview-spoiler = Спойлер
preview-spoiler-remove = Убрать спойлер
preview-spoiler-mark = Скрыть под спойлер
preview-crop = Обрезать
preview-publish = Опубликовать
preview-send = Отправить
preview-done = Готово
preview-remove = Убрать
preview-too-large = Слишком большой
preview-sending-when-ready = Отправится, как только будет готово

## A folder that couldn't be zipped

preview-zip-name = Архив
preview-zip-folder = папка
preview-zip-empty = Папка пуста
preview-zip-nothing = Архивировать нечего
preview-zip-too-deep = Слишком много вложенных папок (больше 128 уровней)
preview-zip-read-dir-failed = Не удалось прочитать папку { $path }: { $error }
preview-zip-read-entry-failed = Не удалось прочитать содержимое папки: { $error }
preview-zip-create-failed = Не удалось создать zip-файл: { $error }
preview-zip-add-dir-failed = Не удалось добавить папку: { $error }
preview-zip-start-file-failed = Не удалось добавить файл в zip: { $error }
preview-zip-read-file-failed = Не удалось прочитать файл { $path }: { $error }
preview-zip-write-failed = Не удалось записать в zip: { $error }
preview-zip-finish-failed = Не удалось закончить zip: { $error }
