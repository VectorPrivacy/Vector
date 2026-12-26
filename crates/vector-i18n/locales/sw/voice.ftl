### sw: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = Nisimsikie
voice-unmute-for-me = Nimsikie Tena
voice-volume = Sauti

voice-server-mute = Mzimie Maikrofoni
voice-server-unmute = Mwashie Maikrofoni
voice-server-deafen = Mzimie Sauti
voice-server-undeafen = Mwashie Sauti
voice-move-to = Mhamishie { $channel }
voice-disconnect = Mtoe Kwenye Simu

voice-sharing-their-screen = Anashiriki skrini yake
voice-camera-on = Kamera imewashwa
voice-muted = Maikrofoni imezimwa
voice-muted-by-mod = Msimamizi amezima maikrofoni yake
voice-deafened = Amezima sauti
voice-deafened-by-mod = Amezimiwa sauti na msimamizi
voice-live = Mubashara
voice-you = Wewe
voice-stage-compact = Onyesha nyuso tu
voice-stage-minimise = Kunja iwe safu moja
voice-stage-expand = Onyesha simu nzima
voice-note-elsewhere = programu nyingine
voice-note-connecting = inaunganisha
voice-elsewhere-tip = Yuko kwenye simu hii kwa programu nyingine: hamsikilizani
voice-path-direct = ms { $ms }, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% inapotea, moja kwa moja
voice-path-relay = ms { $ms }, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% inapotea, kupitia relay
voice-path-usual-direct = ms { $ms } (kawaida ms { $usual }), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% inapotea, moja kwa moja
voice-path-usual-relay = ms { $ms } (kawaida ms { $usual }), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% inapotea, kupitia relay
voice-link-loss = { $percent }% inapotea
voice-hide-their-screen = Ficha skrini yake
voice-show-their-screen = Onyesha skrini yake

voice-mute-key = Zima maikrofoni ({ $key })
voice-unmute-key = Washa maikrofoni ({ $key })
voice-deafen-key = Zima sauti ({ $key })
voice-undeafen-key = Washa sauti ({ $key })
voice-camera-turn-off = Zima kamera yako
voice-camera-turn-on = Washa kamera yako
voice-screen-stop = Acha kushiriki skrini yako
voice-screen-share = Shiriki skrini yako
voice-leave = Toka kwenye simu
voice-join = Ingia Kwenye Simu
voice-joining = Unajiunga...

voice-your-screen = Skrini yako
voice-their-screen = Skrini ya { $name }
voice-smaller = Punguza
voice-bigger = Kuza
voice-hide = Ficha

voice-nobody = Bado hakuna mtu hapa
voice-in-call = { $count ->
    [one] Mtu { $count } kwenye simu
   *[other] Watu { $count } kwenye simu
}
voice-sharing = Unashiriki skrini yako
voice-sharing-watched = { $count ->
    [one] Unashiriki skrini yako · { $count } anatazama
   *[other] Unashiriki skrini yako · { $count } wanatazama
}
voice-no-mic = Vector haina ruhusa ya maikrofoni: wengine hawakusikii
voice-unstable = Mtandao wako unayumba
voice-unstable-tip = Miunganisho yako mingi ina kasi ndogo au inapoteza data
voice-no-audio = Bila sauti
voice-waiting = Unasubiri wengine · { $time }
voice-in-call-time = { $count ->
    [one] Mtu { $count } kwenye simu · { $time }
   *[other] Watu { $count } kwenye simu · { $time }
}
voice-fallback-name = Sauti
voice-here-you = Uko kwenye simu hapa
voice-here-someone = Kuna mtu kwenye simu
voice-restore = Rudi kwenye chaneli (Esc)
