### uk: machine-drafted, awaiting review by native speakers.
### The audio player in messages, and albums of songs.

audio-not-found = Аудіофайл не знайдено
audio-video-not-found = Відеофайл не знайдено
audio-model-downloading = Завантаження моделі...
audio-play = Відтворити
audio-pause = Пауза
audio-previous = Попередня
audio-next = Наступна
audio-seek = Перемотування
audio-lyrics = Текст пісні
audio-lyrics-hide = Сховати текст
audio-cover-art = Переглянути обкладинку

## An album

audio-album-stats = { $count ->
    [one] { $count } пісня · { $minutes } хв
    [few] { $count } пісні · { $minutes } хв
    [many] { $count } пісень · { $minutes } хв
   *[other] { $count } пісні · { $minutes } хв
}
audio-album-songs = { $count ->
    [one] { $count } пісня
    [few] { $count } пісні
    [many] { $count } пісень
   *[other] { $count } пісні
}
audio-shuffle = Перемішати
audio-repeat = Повторювати
audio-repeat-one = Повторити одну
audio-repeat-all = Повторити всі
audio-show-all = { $count ->
    [one] Показати { $count } пісню
    [few] Показати всі { $count } пісні
    [many] Показати всі { $count } пісень
   *[other] Показати всі { $count } пісні
}
audio-show-fewer = Показати менше

## A video's controls

video-speed = Швидкість відтворення
video-mute = Вимкнути звук
video-unmute = Увімкнути звук
video-volume = Гучність
video-full-screen = На весь екран
video-exit-full-screen = Вийти з повноекранного режиму
media-pop-out = Відкрити в окремому вікні
video-popped-out = Відтворюється в окремому вікні

## Turning a voice message into text

transcript-downloading = Завантаження... { $percent }%
transcript-ready = Готово!
transcript-download-failed = Не вдалося завантажити
transcript-error = Помилка: { $error }
transcript-language = Визначена мова:
transcript-none = Розшифровка недоступна
video-sound-stopped = Не вдалося завантажити звук
viewer-scroll-zoom = Прокручуйте, щоб змінити масштаб
viewer-pinch-zoom = Зводьте й розводьте пальці, щоб змінити масштаб
captions-toggle = Субтитри
captions-settings = Налаштування субтитрів
captions-translate = Перекладати
captions-translate-off = Вимкнено
captions-spoken = Мова озвучення
captions-auto = Визначати автоматично
captions-auto-heard = Автовизначення ({ $language })
captions-size = Розмір
captions-size-small = Малий
captions-size-medium = Середній
captions-size-large = Великий
captions-size-huge = Дуже великий
captions-background = Тло
captions-bg-clear = Немає
captions-bg-shaded = Напівпрозоре
captions-bg-solid = Суцільне
captions-back = Назад
captions-model = Завантаження моделі розпізнавання... { $percent }%
captions-fetching = Отримання перекладу...
captions-unavailable = Для цього відео субтитри недоступні
captions-slow = На цьому пристрої субтитри не встигають
captions-retry = Спробувати субтитри ще раз
captions-sounds = Звукові ефекти
