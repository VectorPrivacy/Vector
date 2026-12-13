voice-mute-for-me = Утишај за мене
voice-unmute-for-me = Укључи звук за мене
voice-volume = Јачина звука

voice-server-mute = Утишај на серверу
voice-server-unmute = Укључи звук на серверу
voice-server-deafen = Заглуши на серверу
voice-server-undeafen = Одглуши на серверу
voice-move-to = Премести у { $channel }
voice-disconnect = Прекини везу

voice-sharing-their-screen = Дели свој екран
voice-camera-on = Камера је укључена
voice-muted = Утишан(а)
voice-muted-by-mod = Утишао(ла) модератор
voice-deafened = Заглушено
voice-deafened-by-mod = Заглушио модератор
voice-live = Уживо
voice-you = Ти
voice-stage-compact = Прикажи само лица
voice-stage-minimise = Скупи у један ред
voice-stage-expand = Прикажи цео позив
voice-note-elsewhere = друга апликација
voice-note-connecting = повезивање
voice-elsewhere-tip = У овом позиву је на другој апликацији: не чујете једни друге
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губитка, директно
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губитка, преко релеја
voice-path-usual-direct = { $ms } ms (обично { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губитка, директно
voice-path-usual-relay = { $ms } ms (обично { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губитка, преко релеја
voice-link-loss = { $percent }% губитка
voice-hide-their-screen = Сакриј његов екран
voice-show-their-screen = Прикажи његов екран

voice-mute-key = Утишај ({ $key })
voice-unmute-key = Укључи звук ({ $key })
voice-deafen-key = Заглуши ({ $key })
voice-undeafen-key = Одглуши ({ $key })
voice-camera-turn-off = Искључи камеру
voice-camera-turn-on = Укључи камеру
voice-screen-stop = Престани да делиш екран
voice-screen-share = Подели екран
voice-leave = Напусти позив
voice-join = Придружи се гласу
voice-joining = Придруживање…

voice-your-screen = Твој екран
voice-their-screen = Екран корисника { $name }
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
voice-unstable = Твоја веза је нестабилна
voice-unstable-tip = Већина твојих веза је спора или губи пакете
voice-no-audio = Без звука
voice-waiting = Чекам остале · { $time }
voice-in-call-time = { $count ->
    [one] { $count } у позиву · { $time }
    [few] { $count } у позиву · { $time }
   *[other] { $count } у позиву · { $time }
}
voice-fallback-name = Глас
voice-here-you = У гласовном позиву си овде
voice-here-someone = Неко је у гласовном позиву
voice-restore = Назад на канал (Esc)
