### sr: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Утишај само за мене

voice-unmute-for-me = Врати звук за мене

voice-volume = Јачина звука

voice-server-mute = Искључи микрофон члану

voice-server-unmute = Укључи микрофон члану

voice-server-deafen = Искључи звук члану

voice-server-undeafen = Укључи звук члану

voice-move-to = Премести у { $channel }

voice-disconnect = Избаци из позива

voice-sharing-their-screen = Дели екран

voice-camera-on = Камера је укључена

voice-muted = Микрофон је искључен

voice-muted-by-mod = Модератор је искључио микрофон

voice-deafened = Звук је искључен

voice-deafened-by-mod = Модератор је искључио звук

voice-live = Уживо

voice-you = Ти

voice-stage-compact = Прикажи само лица

voice-stage-minimise = Скупи у један ред

voice-stage-expand = Прикажи цео позив

voice-note-elsewhere = друга апликација

voice-note-connecting = повезивање

voice-elsewhere-tip = У овом позиву, али преко друге апликације: не чујете се међусобно

voice-path-direct = { $ms } ms, губитак { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, директно

voice-path-relay = { $ms } ms, губитак { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, преко релеја

voice-path-usual-direct = { $ms } ms (обично { $usual } ms), губитак { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, директно

voice-path-usual-relay = { $ms } ms (обично { $usual } ms), губитак { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, преко релеја

voice-link-loss = губитак { $percent }%

voice-hide-their-screen = Сакриј екран ове особе

voice-show-their-screen = Прикажи екран ове особе

voice-mute-key = Искључи микрофон ({ $key })

voice-unmute-key = Укључи микрофон ({ $key })

voice-deafen-key = Искључи звук ({ $key })

voice-undeafen-key = Укључи звук ({ $key })

voice-camera-turn-off = Искључи камеру

voice-camera-turn-on = Укључи камеру

voice-screen-stop = Прекини дељење екрана

voice-screen-share = Подели екран

voice-leave = Изађи из позива

voice-join = Уђи у позив

voice-joining = Улазак у позив…

voice-your-screen = Твој екран

voice-their-screen = Екран: { $name }

voice-smaller = Мање

voice-bigger = Веће

voice-hide = Сакриј

voice-nobody = Овде још нема никога

voice-in-call = { $count ->
    [one] { $count } у позиву
    [few] { $count } у позиву
   *[other] { $count } у позиву
}

voice-sharing = Делиш екран

voice-sharing-watched = { $count ->
    [one] Делиш екран · гледа { $count }
    [few] Делиш екран · гледају { $count }
   *[other] Делиш екран · гледа { $count }
}

voice-no-mic = Нема приступа микрофону: други те не чују

voice-unstable = Веза ти је нестабилна

voice-unstable-tip = Већина твојих веза је спора или губи пакете

voice-no-audio = Без звука

voice-waiting = Чекамо остале · { $time }

voice-in-call-time = { $count ->
    [one] { $count } у позиву · { $time }
    [few] { $count } у позиву · { $time }
   *[other] { $count } у позиву · { $time }
}

voice-fallback-name = Глас

voice-here-you = Овде си у гласовном позиву

voice-here-someone = Неко је у гласовном позиву

voice-restore = Назад у канал (Esc)
