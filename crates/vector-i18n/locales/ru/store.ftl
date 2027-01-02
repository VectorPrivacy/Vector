### ru: machine-drafted, awaiting review by native speakers.

store-title = App Store

## What an app needs to be played

store-needs-keys = клавиатуры
store-needs-pad = геймпада
store-needs-touch = сенсорного экрана
store-needs-keys-pad = клавиатуры или геймпада
store-needs-keys-touch = клавиатуры или сенсорного экрана
store-needs-pad-touch = геймпада или сенсорного экрана
store-needs-all = клавиатуры, геймпада или сенсорного экрана
store-needs-none = клавиатуры и мыши
store-for = Для { $needs }
store-made-for = Рассчитано на управление с { $needs }, а здесь этого, похоже, нет

## Controls

store-control-touch = Касания
store-control-keys = Клавиатура и мышь
store-control-pad = Геймпад

## Actions

store-play = Играть
store-open = Открыть
store-launching = Запускаем…
store-opening = Открываем…
store-update = Обновить
store-install = Установить
store-update-ready = Есть обновление
store-see-all = Все
store-play-with-friends = Играть с друзьями
store-details = Подробнее
store-edit-listing = Изменить карточку
store-copy-link = Скопировать ссылку
store-refresh = Обновить
store-try-again = Повторить
store-uninstall = Удалить { $name }

## When an app was last played

store-played-now = только что
store-played-minutes = { $count } мин назад
store-played-hours = { $count } ч назад
store-played-days = { $count } дн. назад
store-played = Последний запуск: { $when }
store-not-played = Ещё не запускали

## The sidebar and the phone's chips

store-discover = Обзор
store-library = Библиотека
store-updates = Обновления
store-all-apps = Все приложения
store-all = Все
store-categories = Категории
store-apps-tools = Приложения и инструменты
store-fewer = Меньше
store-more = Ещё { $count }
store-this-device = Это устройство
store-no-controls = Управлять нечем
store-add-controller = Нажмите любую кнопку на геймпаде, чтобы его добавить
store-fit-only = Только подходящие
store-fits = Подходит этому устройству
store-search = Поиск
store-results = Результаты
store-app-count = { $count ->
    [one] { $count } приложение
    [few] { $count } приложения
    [many] { $count } приложений
   *[other] { $count } приложения
}

## Discover

store-spotlight-together = Играйте вместе
store-spotlight-new = Новое в App Store
store-shelf-controller = Для геймпада
store-shelf-touch = Играйте на ходу
store-shelf-keys = Для клавиатуры и мыши
store-shelf-recent = Продолжить
store-shelf-together = Играйте вместе
store-new-arrivals = Новинки
store-browse = По категориям

## Lists

store-updates-ready = { $count ->
    [one] Есть { $count } обновление
    [few] Есть { $count } обновления
    [many] Есть { $count } обновлений
   *[other] Есть { $count } обновления
}
store-updating = Обновляем
store-update-all = Обновить все
store-no-results = По запросу «{ $query }» ничего не нашлось
store-no-results-hint = Попробуйте название, автора или жанр игры
store-library-empty = Пока ничего не установлено
store-library-empty-hint = Здесь появятся приложения, которые вы установите из App Store
store-discover-apps = Найти приложения
store-up-to-date = У вас всё обновлено
store-up-to-date-hint = У всех ваших приложений последняя версия
store-nothing-fits = Для этого устройства ничего не нашлось
store-nothing-fits-hint = Этим приложениям нужно другое управление
store-unfit = { $count ->
    [one] Ещё { $count } приложению нужно другое управление
    [few] Ещё { $count } приложениям нужно другое управление
    [many] Ещё { $count } приложениям нужно другое управление
   *[other] Ещё { $count } приложения требуют другого управления
}
store-showing-unfit = Показаны и те, что могут не подойти этому устройству
store-show = Показать
store-hide = Скрыть
store-loading = Открываем App Store
store-failed = App Store не загрузился

## An app's page

store-unknown-maker = Автор неизвестен
store-version = Версия
store-you-have = У вас { $version }
store-size = Размер
store-released = Вышло
store-players = Игроки
store-kind = Тип
store-multiplayer = Мультиплеер
store-solo = Для одного
store-app = Приложение
store-game = Игра
store-plays-with = Чем управлять
store-about = Об игре
store-whats-new = Что нового
store-version-number = Версия { $version }
store-publisher = Кто опубликовал
store-developer = Разработчик
store-category = Категория
store-installed = Установлено
store-source = Исходный код
store-app-id = App ID
store-information = Информация

## Permissions

store-permissions = Разрешения
store-permissions-loading = Загрузка разрешений…
store-permissions-hint = К чему есть доступ у { $name }. Любое разрешение можно отключить в любой момент.
store-permissions-reset = Сбросить разрешения

## Around the store

store-search-placeholder = Поиск в App Store
store-refresh-failed = Не удалось обновить App Store
store-link-copied = Ссылка на приложение скопирована
store-installing = Устанавливаем
store-uninstalling = Удаляем…
store-failed-action = Не удалось
store-uninstall-title = Удалить { $name }?
store-uninstall-text = Приложение удалится с этого устройства. Его всегда можно установить снова.
store-uninstall-confirm = Удалить
store-uninstalled = Приложение удалено
store-install-first = Сначала установите его

## Playing with friends: picking a chat to send the app to

store-friends-search = Найти чат
store-friends-community = Сообщество
store-friends-dm = Личное сообщение
store-friends-hint = Отправьте { $name } в чат, и у вас всё откроется
store-friends-no-chats = Чатов пока нет. Начните первый, чтобы играть вместе
store-friends-no-match = Таких чатов нет
store-friends-send = Отправить

## Asking for permissions before an app opens

store-permissions-none = Разрешений нет
store-permissions-failed = Не удалось загрузить разрешения
store-permissions-ask = { $name }: запрос доступа
store-permissions-ask-text = Включите только то, чем готовы поделиться. Скорее всего, приложение обойдётся и меньшим, а поменять это можно потом на его странице в App Store.
store-permissions-continue = Продолжить
store-filter-all = Все
store-filter-vector = Vector
store-filter-steam = Steam
store-steam-activity-shown = Все видят, что вы в это играете. Нажмите, чтобы скрыть
store-steam-activity-hidden = Никто не видит, что вы в это играете. Нажмите, чтобы показывать
store-steam-playing = Вы играете
store-filter-programs = Программы
store-add-program = Добавить программу
store-programs-empty = Программ пока нет
store-add-program-hint = Выберите .exe игры, чтобы открывать оверлей поверх неё
store-add-program-hint-mac = Выберите приложение игры, чтобы открывать оверлей поверх неё
store-add-program-hint-linux = Выберите программу игры, AppImage или .exe, чтобы открывать оверлей поверх неё
store-program-remove = Убрать из библиотеки
store-program-not-exe = Поверх этой программы Vector работать не может
store-program-failed = Не удалось запустить программу
store-program-missing = Файла { $name } больше нет на месте. Уберите его из библиотеки и добавьте снова
store-program-not-executable = Файл { $name } не разрешено запускать. Сделайте его исполняемым в свойствах файла или командой chmod +x и попробуйте снова
store-program-needs-wine = Чтобы запускать здесь программы для Windows, установите Wine
store-program-closed = Программа { $name } закрылась сразу после запуска
store-program-closed-appimage = Программа { $name } закрылась сразу после запуска. Некоторым AppImage нужен FUSE (libfuse2)
store-overlay-shown = Оверлей в этой игре включён. Нажмите, чтобы выключить
store-overlay-hidden = Оверлей в этой игре выключен. Нажмите, чтобы включить
