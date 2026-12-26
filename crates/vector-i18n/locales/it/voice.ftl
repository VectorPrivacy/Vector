### it: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = Silenzia per me
voice-unmute-for-me = Riattiva per me
voice-volume = Volume
voice-server-mute = Silenzia nel server
voice-server-unmute = Riattiva nel server
voice-server-deafen = Disattiva audio in ingresso nel server
voice-server-undeafen = Riattiva audio in ingresso nel server
voice-move-to = Sposta in { $channel }
voice-disconnect = Disconnetti
voice-sharing-their-screen = Sta condividendo lo schermo
voice-camera-on = Fotocamera attiva
voice-muted = Silenziato
voice-muted-by-mod = Silenziato da un moderatore
voice-deafened = Audio in ingresso disattivato
voice-deafened-by-mod = Audio in ingresso disattivato da un moderatore
voice-live = Live
voice-you = Tu
voice-stage-compact = Mostra solo i volti
voice-stage-minimise = Riduci a una riga
voice-stage-expand = Mostra tutta la chiamata
voice-note-elsewhere = un'altra app
voice-note-connecting = connessione
voice-elsewhere-tip = In questa chiamata da un'altra app: non potete sentirvi
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% di perdita, diretta
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% di perdita, tramite relay
voice-path-usual-direct = { $ms } ms (di solito { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% di perdita, diretta
voice-path-usual-relay = { $ms } ms (di solito { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% di perdita, tramite relay
voice-link-loss = { $percent }% di perdita
voice-hide-their-screen = Nascondi il suo schermo
voice-show-their-screen = Mostra il suo schermo
voice-mute-key = Silenzia ({ $key })
voice-unmute-key = Riattiva ({ $key })
voice-deafen-key = Disattiva audio in ingresso ({ $key })
voice-undeafen-key = Riattiva audio in ingresso ({ $key })
voice-camera-turn-off = Spegni la fotocamera
voice-camera-turn-on = Accendi la fotocamera
voice-screen-stop = Smetti di condividere lo schermo
voice-screen-share = Condividi lo schermo
voice-leave = Lascia la chiamata
voice-join = Entra nel canale vocale
voice-joining = Connessione…
voice-your-screen = Il tuo schermo
voice-their-screen = Schermo di { $name }
voice-smaller = Più piccolo
voice-bigger = Più grande
voice-hide = Nascondi
voice-nobody = Non c'è ancora nessuno
voice-in-call = { $count ->
    [one] { $count } in chiamata
    [many] { $count } di persone in chiamata
   *[other] { $count } in chiamata
}
voice-sharing = Stai condividendo lo schermo
voice-sharing-watched = { $count ->
    [one] Stai condividendo lo schermo · { $count } spettatore
    [many] Stai condividendo lo schermo · { $count } di spettatori
   *[other] Stai condividendo lo schermo · { $count } spettatori
}
voice-no-mic = Nessun accesso al microfono: gli altri non possono sentirti
voice-unstable = La tua connessione è instabile
voice-unstable-tip = La maggior parte dei tuoi collegamenti è lenta o perde pacchetti
voice-no-audio = Senza audio
voice-waiting = In attesa di altri · { $time }
voice-in-call-time = { $count ->
    [one] { $count } in chiamata · { $time }
    [many] { $count } di persone in chiamata · { $time }
   *[other] { $count } in chiamata · { $time }
}
voice-fallback-name = Vocale
voice-here-you = Sei in una chiamata vocale qui
voice-here-someone = Qualcuno è in una chiamata vocale
voice-restore = Torna al canale (Esc)
