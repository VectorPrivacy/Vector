### ru: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Заглушить для себя
voice-unmute-for-me = Снова слышать
voice-volume = Громкость

## A moderator's rows

voice-server-mute = Выключить микрофон (для всех)
voice-server-unmute = Включить микрофон (для всех)
voice-server-deafen = Отключить звук (для всех)
voice-server-undeafen = Включить звук (для всех)
voice-move-to = Переместить в { $channel }
voice-disconnect = Отключить

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = Показывает экран
voice-camera-on = Камера включена
voice-muted = Микрофон выключен
voice-muted-by-mod = Модератор выключил микрофон
voice-deafened = Звук отключён
voice-deafened-by-mod = Модератор отключил звук
voice-live = В эфире
voice-you = Вы
voice-stage-compact = Показать только лица
voice-stage-minimise = Свернуть в одну строку
voice-stage-expand = Показать весь звонок
voice-note-elsewhere = другое приложение
voice-note-connecting = подключение
voice-elsewhere-tip = Участвует через другое приложение: вы друг друга не слышите
voice-path-direct = { $ms } мс, потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, напрямую
voice-path-relay = { $ms } мс, потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, через релей
voice-path-usual-direct = { $ms } мс (обычно { $usual } мс), потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, напрямую
voice-path-usual-relay = { $ms } мс (обычно { $usual } мс), потери { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, через релей
voice-link-loss = потери { $percent }%
voice-hide-their-screen = Скрыть экран
voice-show-their-screen = Показать экран

## Your controls.

voice-mute-key = Выключить микрофон ({ $key })
voice-unmute-key = Включить микрофон ({ $key })
voice-deafen-key = Отключить звук ({ $key })
voice-undeafen-key = Включить звук ({ $key })
voice-camera-turn-off = Выключить камеру
voice-camera-turn-on = Включить камеру
voice-screen-stop = Прекратить показ экрана
voice-screen-share = Показать экран
voice-leave = Выйти из звонка
voice-join = Войти в звонок
voice-joining = Подключаемся…

## A shared screen

voice-your-screen = Ваш экран
voice-their-screen = Экран: { $name }
voice-smaller = Меньше
voice-bigger = Больше
voice-hide = Скрыть

## The channel's status line, and the pill while you're elsewhere

voice-nobody = Здесь пока никого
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
voice-no-mic = Vector не слышит микрофон, и вас не слышит никто
voice-unstable = У вас нестабильная связь
voice-unstable-tip = Связь с большинством участников медленная или теряет пакеты
voice-no-audio = Без звука
voice-waiting = Ждём остальных · { $time }
voice-in-call-time = { $count ->
    [one] { $count } в звонке · { $time }
    [few] { $count } в звонке · { $time }
    [many] { $count } в звонке · { $time }
   *[other] { $count } в звонке · { $time }
}
voice-fallback-name = Голос
voice-here-you = Вы сейчас здесь в звонке
voice-here-someone = Здесь идёт звонок
voice-restore = Назад в канал (Esc)
