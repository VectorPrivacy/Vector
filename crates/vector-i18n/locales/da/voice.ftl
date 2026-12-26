### da: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = Sæt på lydløs for mig
voice-unmute-for-me = Slå lyden til for mig
voice-volume = Lydstyrke

voice-server-mute = Slå mikrofonen fra for alle
voice-server-unmute = Slå mikrofonen til for alle
voice-server-deafen = Slå lyden fra for medlemmet
voice-server-undeafen = Slå lyden til for medlemmet
voice-move-to = Flyt til { $channel }
voice-disconnect = Afbryd forbindelsen

voice-sharing-their-screen = Deler sin skærm
voice-camera-on = Kamera slået til
voice-muted = Mikrofon slået fra
voice-muted-by-mod = Mikrofon slået fra af en moderator
voice-deafened = Lyd slået fra
voice-deafened-by-mod = Lyd slået fra af en moderator
voice-live = Live
voice-you = Dig
voice-stage-compact = Vis kun ansigter
voice-stage-minimise = Fold sammen til én række
voice-stage-expand = Vis hele opkaldet
voice-note-elsewhere = en anden app
voice-note-connecting = forbinder
voice-elsewhere-tip = Er med i opkaldet fra en anden app: I kan ikke høre hinanden
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tabt, direkte
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tabt, via et relay
voice-path-usual-direct = { $ms } ms (normalt { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tabt, direkte
voice-path-usual-relay = { $ms } ms (normalt { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tabt, via et relay
voice-link-loss = { $percent } % tabt
voice-hide-their-screen = Skjul skærmen
voice-show-their-screen = Vis skærmen

voice-mute-key = Slå mikrofonen fra ({ $key })
voice-unmute-key = Slå mikrofonen til ({ $key })
voice-deafen-key = Slå lyden fra ({ $key })
voice-undeafen-key = Slå lyden til ({ $key })
voice-camera-turn-off = Slå kameraet fra
voice-camera-turn-on = Slå kameraet til
voice-screen-stop = Stop skærmdeling
voice-screen-share = Del din skærm
voice-leave = Forlad opkaldet
voice-join = Deltag i tale
voice-joining = Deltager…

voice-your-screen = Din skærm
voice-their-screen = Skærm fra { $name }
voice-smaller = Mindre
voice-bigger = Større
voice-hide = Skjul

voice-nobody = Her er ikke nogen endnu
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
