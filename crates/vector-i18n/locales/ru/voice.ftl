### ru: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Отключить звук для меня
voice-unmute-for-me = Включить звук для меня
voice-volume = Громкость

## A moderator's rows

voice-server-mute = Отключить микрофон (сервер)
voice-server-unmute = Включить микрофон (сервер)
voice-server-deafen = Отключить прослушивание (сервер)
voice-server-undeafen = Включить прослушивание (сервер)
voice-move-to = Переместить в { $channel }
voice-disconnect = Отключить

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = Показывает экран
voice-camera-on = Камера включена
voice-muted = Микрофон отключён
voice-muted-by-mod = Микрофон отключён модератором
voice-deafened = Прослушивание отключено
voice-deafened-by-mod = Прослушивание отключено модератором
voice-live = В эфире
voice-you = Вы
voice-stage-compact = Показать только лица
voice-stage-minimise = Свернуть в одну строку
voice-stage-expand = Показать весь звонок
voice-note-elsewhere = другое приложение
voice-note-connecting = подключение
voice-elsewhere-tip = В этом звонке в другом приложении: вы не слышите друг друга
voice-path-direct = { $ms } мс, потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, напрямую
voice-path-relay = { $ms } мс, потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, через релей
voice-path-usual-direct = { $ms } мс (обычно { $usual } мс), потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, напрямую
voice-path-usual-relay = { $ms } мс (обычно { $usual } мс), потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, через релей
voice-link-loss = потери { $percent }%
voice-hide-their-screen = Скрыть экран
voice-show-their-screen = Показать экран

## Your controls.

voice-mute-key = Отключить микрофон ({ $key })
voice-unmute-key = Включить микрофон ({ $key })
voice-deafen-key = Отключить прослушивание ({ $key })
voice-undeafen-key = Включить прослушивание ({ $key })
voice-camera-turn-off = Выключить камеру
voice-camera-turn-on = Включить камеру
voice-screen-stop = Прекратить показ экрана
voice-screen-share = Показать экран
voice-leave = Покинуть звонок
voice-join = Войти в голосовой канал
voice-joining = Подключение…

## A shared screen

voice-your-screen = Ваш экран
voice-their-screen = Экран: { $name }
voice-smaller = Меньше
voice-bigger = Больше
voice-hide = Скрыть

## The channel's status line, and the pill while you're elsewhere

voice-nobody = Здесь пока никого нет
voice-in-call = { $count ->
    [one] { $count } в звонке
    [few] { $count } в звонке
    [many] { $count } в звонке
   *[other] { $count } в звонке
}
voice-sharing = Вы показываете экран
voice-sharing-watched = { $count ->
    [one] Вы показываете экран · смотрит { $count }
    [few] Вы показываете экран · смотрят { $count }
    [many] Вы показываете экран · смотрят { $count }
   *[other] Вы показываете экран · смотрят { $count }
}
voice-no-mic = Нет доступа к микрофону: вас не слышат
voice-unstable = Нестабильное соединение
voice-unstable-tip = Большинство ваших соединений медленные или теряют пакеты
voice-no-audio = Без звука
voice-waiting = Ожидание других · { $time }
voice-in-call-time = { $count ->
    [one] { $count } в звонке · { $time }
    [few] { $count } в звонке · { $time }
    [many] { $count } в звонке · { $time }
   *[other] { $count } в звонке · { $time }
}
voice-fallback-name = Голос
voice-here-you = Вы в голосовом звонке здесь
voice-here-someone = Кто-то в голосовом звонке
voice-restore = Назад в канал (Esc)
