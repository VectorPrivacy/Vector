voice-mute-for-me = Stlmiť pre mňa
voice-unmute-for-me = Zrušiť stlmenie pre mňa
voice-volume = Hlasitosť

voice-server-mute = Stlmiť na serveri
voice-server-unmute = Zrušiť stlmenie na serveri
voice-server-deafen = Ohlušiť na serveri
voice-server-undeafen = Zrušiť ohlušenie na serveri
voice-move-to = Presunúť do { $channel }
voice-disconnect = Odpojiť

voice-sharing-their-screen = Zdieľa obrazovku
voice-camera-on = Kamera zapnutá
voice-muted = Stlmený
voice-muted-by-mod = Stlmený moderátorom
voice-deafened = Ohlušený
voice-deafened-by-mod = Ohlušený moderátorom
voice-live = Naživo
voice-you = Ty
voice-stage-compact = Zobraziť iba tváre
voice-stage-minimise = Zložiť do jedného riadka
voice-stage-expand = Zobraziť celý hovor
voice-note-elsewhere = iná aplikácia
voice-note-connecting = pripája sa
voice-elsewhere-tip = Je v tomto hovore v inej aplikácii: nepočujete sa navzájom
voice-path-direct = { $ms } ms, strata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, priamo
voice-path-relay = { $ms } ms, strata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, cez relé
voice-path-usual-direct = { $ms } ms (zvyčajne { $usual } ms), strata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, priamo
voice-path-usual-relay = { $ms } ms (zvyčajne { $usual } ms), strata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, cez relé
voice-link-loss = strata { $percent }%
voice-hide-their-screen = Skryť jeho obrazovku
voice-show-their-screen = Zobraziť jeho obrazovku

voice-mute-key = Stlmiť ({ $key })
voice-unmute-key = Zrušiť stlmenie ({ $key })
voice-deafen-key = Ohlušiť ({ $key })
voice-undeafen-key = Zrušiť ohlušenie ({ $key })
voice-camera-turn-off = Vypnúť kameru
voice-camera-turn-on = Zapnúť kameru
voice-screen-stop = Prestať zdieľať obrazovku
voice-screen-share = Zdieľať obrazovku
voice-leave = Opustiť hovor
voice-join = Pripojiť sa k hlasu
voice-joining = Pripájanie…

voice-your-screen = Tvoja obrazovka
voice-their-screen = Obrazovka: { $name }
voice-smaller = Menšie
voice-bigger = Väčšie
voice-hide = Skryť

voice-nobody = Zatiaľ tu nikto nie je
voice-in-call = { $count ->
    [one] { $count } v hovore
    [few] { $count } v hovore
    [many] { $count } v hovore
   *[other] { $count } v hovore
}
voice-sharing = Zdieľaš obrazovku
voice-sharing-watched = { $count ->
    [one] Zdieľaš obrazovku · sleduje { $count }
    [few] Zdieľaš obrazovku · sledujú { $count }
    [many] Zdieľaš obrazovku · sleduje { $count }
   *[other] Zdieľaš obrazovku · sleduje { $count }
}
voice-no-mic = Bez prístupu k mikrofónu: ostatní ťa nepočujú
voice-unstable = Tvoje pripojenie je nestabilné
voice-unstable-tip = Väčšina tvojich spojení je pomalá alebo stráca pakety
voice-no-audio = Bez zvuku
voice-waiting = Čaká sa na ostatných · { $time }
voice-in-call-time = { $count ->
    [one] { $count } v hovore · { $time }
    [few] { $count } v hovore · { $time }
    [many] { $count } v hovore · { $time }
   *[other] { $count } v hovore · { $time }
}
voice-fallback-name = Hlas
voice-here-you = Si tu v hlasovom hovore
voice-here-someone = Niekto je v hlasovom hovore
voice-restore = Späť do kanála (Esc)
