### mk: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Стивни само за мене

voice-unmute-for-me = Вклучи звук за мене

voice-volume = Јачина на звукот

voice-server-mute = Исклучи го микрофонот на членот

voice-server-unmute = Вклучи го микрофонот на членот

voice-server-deafen = Исклучи го звукот на членот

voice-server-undeafen = Вклучи го звукот на членот

voice-move-to = Премести во { $channel }

voice-disconnect = Прекини врска

voice-sharing-their-screen = Споделува екран

voice-camera-on = Камерата е вклучена

voice-muted = Микрофонот е исклучен

voice-muted-by-mod = Модератор го исклучи микрофонот

voice-deafened = Звукот е исклучен

voice-deafened-by-mod = Модератор го исклучи звукот

voice-live = Во живо

voice-you = Ти

voice-stage-compact = Прикажи само лица

voice-stage-minimise = Собери во еден ред

voice-stage-expand = Прикажи го целиот повик

voice-note-elsewhere = друга апликација

voice-note-connecting = се поврзува

voice-elsewhere-tip = Во повиков е од друга апликација: не се слушате меѓу себе

voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губење, директно

voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губење, преку релеј

voice-path-usual-direct = { $ms } ms (вообичаено { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губење, директно

voice-path-usual-relay = { $ms } ms (вообичаено { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% губење, преку релеј

voice-link-loss = { $percent }% губење

voice-hide-their-screen = Скриј го екранот

voice-show-their-screen = Прикажи го екранот

voice-mute-key = Исклучи микрофон ({ $key })

voice-unmute-key = Вклучи микрофон ({ $key })

voice-deafen-key = Исклучи звук ({ $key })

voice-undeafen-key = Вклучи звук ({ $key })

voice-camera-turn-off = Исклучи ја камерата

voice-camera-turn-on = Вклучи ја камерата

voice-screen-stop = Прекини го споделувањето на екранот

voice-screen-share = Сподели екран

voice-leave = Напушти го повикот

voice-join = Влези во каналот

voice-joining = Се влегува…

voice-your-screen = Твојот екран

voice-their-screen = Екран: { $name }

voice-smaller = Помало

voice-bigger = Поголемо

voice-hide = Скриј

voice-nobody = Сè уште нема никого

voice-in-call = { $count ->
    [one] { $count } во повикот
   *[other] { $count } во повикот
}

voice-sharing = Го споделуваш екранот

voice-sharing-watched = { $count ->
    [one] Го споделуваш екранот · гледа { $count }
   *[other] Го споделуваш екранот · гледаат { $count }
}

voice-no-mic = Нема пристап до микрофонот: другите не те слушаат

voice-unstable = Твојата врска е нестабилна

voice-unstable-tip = Поголемиот дел од врските се бавни или губат пакети

voice-no-audio = Без звук

voice-waiting = Се чекаат другите · { $time }

voice-in-call-time = { $count ->
    [one] { $count } во повикот · { $time }
   *[other] { $count } во повикот · { $time }
}

voice-fallback-name = Глас

voice-here-you = Овде си во гласовен повик

voice-here-someone = Некој е во гласовен повик

voice-restore = Назад во каналот (Esc)
