preview-compressing-percent = Компресиране... { $percent }%
preview-compressing = Компресиране...
preview-compress-saving = ~{ $size } ({ $percent }% по-малко)
preview-compress-no-savings = Без значителна икономия
preview-compress-failed = Този файл не можа да се компресира
preview-compress-image = Компресирай изображението
preview-compress-video = Компресирай видеото
preview-keep-metadata = Запази метаданните
preview-keep-metadata-hint = Включва местоположение, камера и дата

preview-zip-files = { $size } ({ $files ->
    [one] { $files } файл
   *[other] { $files } файла
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } файл
   *[other] { $files } файла
}, { $folders ->
    [one] { $folders } папка
   *[other] { $folders } папки
})
preview-zip-too-large = { $size } — твърде голям
preview-zip-more = ...и още { $count }
preview-zip-deep = Дълбоко вложени...

preview-spoiler = Спойлер
preview-spoiler-remove = Премахни спойлера
preview-spoiler-mark = Маркирай като спойлер
preview-crop = Изрежи
preview-publish = Публикувай
preview-send = Изпрати
preview-done = Готово
preview-remove = Премахни
preview-too-large = Твърде голям
preview-sending-when-ready = Ще се изпрати, когато е готов

preview-zip-name = Архив
preview-zip-folder = папка
preview-zip-empty = Директорията е празна
preview-zip-nothing = Няма какво да се архивира
preview-zip-too-deep = Директорията е вложена твърде дълбоко (>128 нива)
preview-zip-read-dir-failed = Директорията { $path } не можа да се прочете: { $error }
preview-zip-read-entry-failed = Записът не можа да се прочете: { $error }
preview-zip-create-failed = Zip файлът не можа да се създаде: { $error }
preview-zip-add-dir-failed = Директорията не можа да се добави: { $error }
preview-zip-start-file-failed = Файлът в zip не можа да се започне: { $error }
preview-zip-read-file-failed = Файлът { $path } не можа да се прочете: { $error }
preview-zip-write-failed = Записът в zip не успя: { $error }
preview-zip-finish-failed = Zip файлът не можа да се завърши: { $error }
