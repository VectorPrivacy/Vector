### pl: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Wycisz dla mnie
voice-unmute-for-me = Wyłącz wyciszenie dla mnie
voice-volume = Głośność

voice-server-mute = Wycisz dla wszystkich
voice-server-unmute = Wyłącz wyciszenie dla wszystkich
voice-server-deafen = Wyłącz dźwięk dla wszystkich
voice-server-undeafen = Włącz dźwięk dla wszystkich
voice-move-to = Przenieś do { $channel }
voice-disconnect = Rozłącz

voice-sharing-their-screen = Udostępnia ekran
voice-camera-on = Kamera włączona
voice-muted = Wyciszony
voice-muted-by-mod = Wyciszony przez moderatora
voice-deafened = Dźwięk wyłączony
voice-deafened-by-mod = Dźwięk wyłączony przez moderatora
voice-live = Na żywo
voice-you = Ty
voice-stage-compact = Pokaż tylko twarze
voice-stage-minimise = Zwiń do jednego rzędu
voice-stage-expand = Pokaż całą rozmowę
voice-note-elsewhere = inna aplikacja
voice-note-connecting = łączenie
voice-elsewhere-tip = W tej rozmowie w innej aplikacji: nie słyszycie się nawzajem
voice-path-direct = { $ms } ms, utrata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, bezpośrednio
voice-path-relay = { $ms } ms, utrata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, przez przekaźnik
voice-path-usual-direct = { $ms } ms (zwykle { $usual } ms), utrata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, bezpośrednio
voice-path-usual-relay = { $ms } ms (zwykle { $usual } ms), utrata { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, przez przekaźnik
voice-link-loss = utrata { $percent }%
voice-hide-their-screen = Ukryj jego ekran
voice-show-their-screen = Pokaż jego ekran

voice-mute-key = Wycisz ({ $key })
voice-unmute-key = Wyłącz wyciszenie ({ $key })
voice-deafen-key = Wyłącz dźwięk ({ $key })
voice-undeafen-key = Włącz dźwięk ({ $key })
voice-camera-turn-off = Wyłącz kamerę
voice-camera-turn-on = Włącz kamerę
voice-screen-stop = Przestań udostępniać ekran
voice-screen-share = Udostępnij ekran
voice-leave = Opuść rozmowę
voice-join = Dołącz do rozmowy
voice-joining = Dołączanie…

voice-your-screen = Twój ekran
voice-their-screen = Ekran: { $name }
voice-smaller = Mniejszy
voice-bigger = Większy
voice-hide = Ukryj

voice-nobody = Nikogo tu jeszcze nie ma
voice-in-call = { $count ->
    [one] { $count } w rozmowie
    [few] { $count } w rozmowie
    [many] { $count } w rozmowie
   *[other] { $count } w rozmowie
}
voice-sharing = Udostępniasz ekran
voice-sharing-watched = { $count ->
    [one] Udostępniasz ekran · ogląda { $count }
    [few] Udostępniasz ekran · ogląda { $count }
    [many] Udostępniasz ekran · ogląda { $count }
   *[other] Udostępniasz ekran · ogląda { $count }
}
voice-no-mic = Brak dostępu do mikrofonu: inni cię nie słyszą
voice-unstable = Twoje połączenie jest niestabilne
voice-unstable-tip = Większość twoich połączeń jest wolna lub gubi pakiety
voice-no-audio = Bez dźwięku
voice-waiting = Czekanie na innych · { $time }
voice-in-call-time = { $count ->
    [one] { $count } w rozmowie · { $time }
    [few] { $count } w rozmowie · { $time }
    [many] { $count } w rozmowie · { $time }
   *[other] { $count } w rozmowie · { $time }
}
voice-fallback-name = Głos
voice-here-you = Jesteś tu w rozmowie głosowej
voice-here-someone = Ktoś jest w rozmowie głosowej
voice-restore = Wróć do kanału (Esc)
