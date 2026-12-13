voice-mute-for-me = Gør lydløs for mig
voice-unmute-for-me = Slå lyd til for mig
voice-volume = Lydstyrke

voice-server-mute = Gør lydløs på serveren
voice-server-unmute = Slå lyd til på serveren
voice-server-deafen = Gør døv på serveren
voice-server-undeafen = Ophæv døv på serveren
voice-move-to = Flyt til { $channel }
voice-disconnect = Afbryd forbindelsen

voice-sharing-their-screen = Deler sin skærm
voice-camera-on = Kamera tændt
voice-muted = Lydløs
voice-muted-by-mod = Gjort lydløs af en moderator
voice-deafened = Døv
voice-deafened-by-mod = Gjort døv af en moderator
voice-live = Live
voice-you = Dig
voice-stage-compact = Vis kun ansigter
voice-stage-minimise = Fold sammen til én række
voice-stage-expand = Vis hele opkaldet
voice-note-elsewhere = en anden app
voice-note-connecting = forbinder
voice-elsewhere-tip = I dette opkald på en anden app: I kan ikke høre hinanden
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tab, direkte
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tab, via et relay
voice-path-usual-direct = { $ms } ms (normalt { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tab, direkte
voice-path-usual-relay = { $ms } ms (normalt { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tab, via et relay
voice-link-loss = { $percent } % tab
voice-hide-their-screen = Skjul deres skærm
voice-show-their-screen = Vis deres skærm

voice-mute-key = Gør lydløs ({ $key })
voice-unmute-key = Slå lyd til ({ $key })
voice-deafen-key = Gør døv ({ $key })
voice-undeafen-key = Ophæv døv ({ $key })
voice-camera-turn-off = Sluk dit kamera
voice-camera-turn-on = Tænd dit kamera
voice-screen-stop = Stop deling af din skærm
voice-screen-share = Del din skærm
voice-leave = Forlad opkaldet
voice-join = Deltag i tale
voice-joining = Deltager…

voice-your-screen = Din skærm
voice-their-screen = { $name }s skærm
voice-smaller = Mindre
voice-bigger = Større
voice-hide = Skjul

voice-nobody = Der er ingen her endnu
voice-in-call = { $count ->
    [one] { $count } i opkaldet
   *[other] { $count } i opkaldet
}
voice-sharing = Deler din skærm
voice-sharing-watched = { $count ->
    [one] Deler din skærm · { $count } ser med
   *[other] Deler din skærm · { $count } ser med
}
voice-no-mic = Ingen adgang til mikrofonen: andre kan ikke høre dig
voice-unstable = Din forbindelse er ustabil
voice-unstable-tip = De fleste af dine forbindelser er langsomme eller taber pakker
voice-no-audio = Uden lyd
voice-waiting = Venter på andre · { $time }
voice-in-call-time = { $count ->
    [one] { $count } i opkaldet · { $time }
   *[other] { $count } i opkaldet · { $time }
}
voice-fallback-name = Tale
voice-here-you = Du er i et taleopkald her
voice-here-someone = Nogen er i et taleopkald
voice-restore = Tilbage til kanalen (Esc)
