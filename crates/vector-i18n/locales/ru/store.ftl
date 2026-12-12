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
store-made-for = Создано для { $needs }, а у этого устройства их, похоже, нет

## Controls

store-control-touch = Сенсор
store-control-keys = Клавиатура и мышь
store-control-pad = Геймпад

## Actions

store-play = Играть
store-open = Открыть
store-launching = Запуск…
store-opening = Открытие…
store-update = Обновить
store-install = Установить
store-update-ready = Есть обновление
store-see-all = Все
store-play-with-friends = Играть с друзьями
store-details = Подробнее
store-edit-listing = Изменить карточку
store-copy-link = Копировать ссылку
store-refresh = Обновить
store-try-again = Повторить
store-uninstall = Удалить { $name }

## When an app was last played

store-played-now = только что
store-played-minutes = { $count } мин назад
store-played-hours = { $count } ч назад
store-played-days = { $count } дн. назад
store-played = Запуск: { $when }
store-not-played = Ещё не запускалось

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
store-no-controls = Устройства управления не найдены
store-add-controller = Нажмите кнопку на геймпаде, чтобы добавить его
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
store-shelf-controller = Берите геймпад
store-shelf-touch = Играйте в дороге
store-shelf-keys = Для клавиатуры и мыши
store-shelf-recent = Вернуться к игре
store-shelf-together = Играйте вместе
store-new-arrivals = Новинки
store-browse = По категориям

## Lists

store-updates-ready = { $count ->
    [one] { $count } обновление готово
    [few] { $count } обновления готовы
    [many] { $count } обновлений готовы
   *[other] { $count } обновления готовы
}
store-updating = Обновление
store-update-all = Обновить все
store-no-results = Ничего не найдено по запросу «{ $query }»
store-no-results-hint = Попробуйте название, автора или жанр игры
store-library-empty = Пока ничего не установлено
store-library-empty-hint = Приложения, установленные из App Store, будут здесь
store-discover-apps = Найти приложения
store-up-to-date = У вас всё обновлено
store-up-to-date-hint = Все ваши приложения последней версии
store-nothing-fits = Ничего не подходит этому устройству
store-nothing-fits-hint = Всё это создано для других устройств управления
store-unfit = { $count ->
    [one] Ещё { $count } создано для других устройств управления
    [few] Ещё { $count } созданы для других устройств управления
    [many] Ещё { $count } созданы для других устройств управления
   *[other] Ещё { $count } созданы для других устройств управления
}
store-showing-unfit = Показано то, что может не подойти этому устройству
store-show = Показать
store-hide = Скрыть
store-loading = Открываем App Store
store-failed = App Store не загрузился

## An app's page

store-unknown-maker = Неизвестный автор
store-version = Версия
store-you-have = У вас { $version }
store-size = Размер
store-released = Выпущено
store-players = Игроки
store-kind = Тип
store-multiplayer = Мультиплеер
store-solo = Одиночная
store-app = Приложение
store-game = Игра
store-plays-with = Управление
store-about = Описание
store-whats-new = Что нового
store-version-number = Версия { $version }
store-publisher = Издатель
store-developer = Разработчик
store-category = Категория
store-installed = Установлено
store-source = Источник
store-app-id = ID приложения
store-information = Информация

## Permissions

store-permissions = Разрешения
store-permissions-loading = Загрузка разрешений…
store-permissions-hint = Что может использовать { $name }. Любое можно отключить в любой момент.
store-permissions-reset = Сбросить разрешения

## Around the store

store-search-placeholder = Поиск в App Store
store-refresh-failed = Не удалось обновить App Store
store-link-copied = Ссылка на приложение скопирована
store-installing = Установка
store-uninstalling = Удаление…
store-failed-action = Ошибка
store-uninstall-title = Удалить { $name }?
store-uninstall-text = Приложение будет удалено с вашего устройства. Его можно установить снова в любой момент.
store-uninstall-confirm = Удалить
store-uninstalled = Приложение удалено
store-install-first = Сначала установите его

## Playing with friends: picking a chat to send the app to

store-friends-search = Поиск чатов
store-friends-community = Сообщество
store-friends-dm = Личное сообщение
store-friends-hint = Отправьте { $name } в чат, и оно откроется у вас
store-friends-no-chats = Чатов пока нет: начните один, чтобы играть вместе
store-friends-no-match = Подходящих чатов нет
store-friends-send = Отправить

## Asking for permissions before an app opens

store-permissions-none = Нет доступных разрешений
store-permissions-failed = Не удалось загрузить разрешения
store-permissions-ask = { $name } запрашивает доступ
store-permissions-ask-text = Включите то, чем готовы поделиться. Возможно, оно будет работать и с меньшим, а изменить это можно позже на его странице в App Store.
store-permissions-continue = Продолжить
