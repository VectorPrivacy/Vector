### uk: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Стиснення... { $percent }%
preview-compressing = Стиснення...
preview-compress-saving = ~{ $size } (менше на { $percent }%)
preview-compress-no-savings = Суттєвої економії немає
preview-compress-failed = Не вдалося стиснути цей файл
preview-compress-image = Стиснути зображення
preview-compress-video = Стиснути відео
preview-keep-metadata = Зберегти метадані
preview-keep-metadata-hint = Містить місцезнаходження, камеру й дату

preview-zip-files = { $size } ({ $files ->
    [one] { $files } файл
    [few] { $files } файли
    [many] { $files } файлів
   *[other] { $files } файлу
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } файл
    [few] { $files } файли
    [many] { $files } файлів
   *[other] { $files } файлу
}, { $folders ->
    [one] { $folders } тека
    [few] { $folders } теки
    [many] { $folders } тек
   *[other] { $folders } теки
})
preview-zip-too-large = { $size } — завелике
preview-zip-more = ...і ще { $count }
preview-zip-deep = Надто глибока вкладеність...

preview-spoiler = Спойлер
preview-spoiler-remove = Прибрати спойлер
preview-spoiler-mark = Позначити як спойлер
preview-crop = Обрізати
preview-publish = Опублікувати
preview-send = Надіслати
preview-done = Готово
preview-remove = Вилучити
preview-too-large = Завелике
preview-sending-when-ready = Буде надіслано, щойно буде готово

preview-zip-name = Архів
preview-zip-folder = тека
preview-zip-empty = Тека порожня
preview-zip-nothing = Нічого архівувати
preview-zip-too-deep = Надто глибока вкладеність тек (>128 рівнів)
preview-zip-read-dir-failed = Не вдалося прочитати теку { $path }: { $error }
preview-zip-read-entry-failed = Не вдалося прочитати запис: { $error }
preview-zip-create-failed = Не вдалося створити zip-файл: { $error }
preview-zip-add-dir-failed = Не вдалося додати теку: { $error }
preview-zip-start-file-failed = Не вдалося почати файл у zip: { $error }
preview-zip-read-file-failed = Не вдалося прочитати файл { $path }: { $error }
preview-zip-write-failed = Не вдалося записати в zip: { $error }
preview-zip-finish-failed = Не вдалося завершити zip: { $error }
