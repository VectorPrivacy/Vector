voice-mute-for-me = Заглуши за мен
voice-unmute-for-me = Включи звука за мен
voice-volume = Сила на звука

voice-server-mute = Заглуши в сървъра
voice-server-unmute = Включи в сървъра
voice-server-deafen = Оглуши в сървъра
voice-server-undeafen = Върни звука в сървъра
voice-move-to = Премести в { $channel }
voice-disconnect = Изключи

voice-sharing-their-screen = Споделя екрана си
voice-camera-on = Камерата е включена
voice-muted = Заглушен
voice-muted-by-mod = Заглушен от модератор
voice-deafened = Оглушен
voice-deafened-by-mod = Оглушен от модератор
voice-live = На живо
voice-you = Ти
voice-stage-compact = Покажи само лицата
voice-stage-minimise = Сгъни в един ред
voice-stage-expand = Покажи целия разговор
voice-note-elsewhere = друго приложение
voice-note-connecting = свързване
voice-elsewhere-tip = В този разговор от друго приложение: не се чувате
voice-path-direct = { $ms } мс, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% загуба, директно
voice-path-relay = { $ms } мс, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% загуба, през релей
voice-path-usual-direct = { $ms } мс (обикновено { $usual } мс), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% загуба, директно
voice-path-usual-relay = { $ms } мс (обикновено { $usual } мс), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% загуба, през релей
voice-link-loss = { $percent }% загуба
voice-hide-their-screen = Скрий екрана му
voice-show-their-screen = Покажи екрана му

voice-mute-key = Заглуши ({ $key })
voice-unmute-key = Включи микрофона ({ $key })
voice-deafen-key = Оглуши ({ $key })
voice-undeafen-key = Върни звука ({ $key })
voice-camera-turn-off = Изключи камерата си
voice-camera-turn-on = Включи камерата си
voice-screen-stop = Спри споделянето на екрана
voice-screen-share = Сподели екрана си
voice-leave = Напусни разговора
voice-join = Влез в гласа
voice-joining = Влизане…

voice-your-screen = Твоят екран
voice-their-screen = Екранът на { $name }
voice-smaller = По-малък
voice-bigger = По-голям
voice-hide = Скрий

voice-nobody = Още няма никой
voice-in-call = { $count ->
    [one] { $count } в разговора
   *[other] { $count } в разговора
}
voice-sharing = Споделяш екрана си
voice-sharing-watched = { $count ->
    [one] Споделяш екрана си · гледа { $count }
   *[other] Споделяш екрана си · гледат { $count }
}
voice-no-mic = Няма достъп до микрофона: другите не те чуват
voice-unstable = Връзката ти е нестабилна
voice-unstable-tip = Повечето ти връзки са бавни или губят пакети
voice-no-audio = Без звук
voice-waiting = Изчакване на други · { $time }
voice-in-call-time = { $count ->
    [one] { $count } в разговора · { $time }
   *[other] { $count } в разговора · { $time }
}
voice-fallback-name = Глас
voice-here-you = Тук си в гласов разговор
voice-here-someone = Някой е в гласов разговор
voice-restore = Обратно към канала (Esc)
