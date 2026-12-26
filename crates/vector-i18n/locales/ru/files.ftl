### ru: machine-drafted, awaiting review by native speakers.

## Sending

file-not-sent = Не отправлено
file-sending = Отправка…
file-spoiler = Спойлер
file-accept-to-view = Примите запрос, чтобы посмотреть

## Downloading

file-unavailable = Файл недоступен
file-download-failed = Не удалось скачать
file-resume-download = Продолжить скачивание
file-download = Скачать
file-download-type = Скачать { $type }
file-gone = Файл удалён или потерялся на сервере
file-tap-retry = Нажмите, чтобы повторить
file-resume-note = Продолжить скачивание · { $progress }
file-resume-done = Готово: { $progress }
file-unknown-size = Размер неизвестен
file-failed-retry = Ошибка: { $reason } · Повторить
file-failed = Ошибка: { $reason }

## Why a download failed, after "Failed:"

file-why-missing = Нет на сервере ({ $code })
file-why-refused = Сервер отказал ({ $code })
file-why-busy = Сервер занят, попробуйте позже
file-why-down = Сервер недоступен ({ $code })
file-why-timeout = Сервер слишком долго не отвечал
file-why-unreachable = Нет связи с сервером
file-tap-to-load = Загрузить · { $host }
file-unavailable-gone = Недоступен · Удалён или потерялся на сервере
file-download-failed-retry = Не удалось скачать · Повторить
file-kind-size = { $kind } · { $size }

## A Mini App someone shared, and who is in it

file-app-playing = Вы играете
file-app-join = Присоединиться
file-app-play = Играть
file-app-online = { $count ->
    [one] { $count } в сети
    [few] { $count } в сети
    [many] { $count } в сети
   *[other] { $count } в сети
}

## Why a download stopped

file-too-large-to-hold = Файл слишком большой, чтобы открыть его без сохранения
file-already-downloading = Этот файл уже скачивается
file-memory-full = Открыто слишком много медиа, это уже не поместится

## Saving a file out of Vector

file-not-on-device = Этого файла больше нет на устройстве
file-save-failed = Не удалось сохранить файл: { $error }
file-save-mismatch = Не удалось сохранить файл: он записался с ошибками

## Sending a file

file-empty = Файл пустой (0 байт)
file-metadata-failed = Не удалось прочитать сведения о файле: { $error }
file-read-failed = Не удалось прочитать файл: { $error }
