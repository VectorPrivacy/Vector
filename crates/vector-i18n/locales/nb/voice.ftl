### nb: machine-drafted, awaiting review by native speakers.
voice-mute-for-me = Demp for meg
voice-unmute-for-me = Opphev demping for meg
voice-volume = Volum

voice-server-mute = Demp for alle
voice-server-unmute = Opphev demping for alle
voice-server-deafen = Slå av lyden for medlemmet
voice-server-undeafen = Slå på lyden for medlemmet
voice-move-to = Flytt til { $channel }
voice-disconnect = Koble fra

voice-sharing-their-screen = Deler skjermen sin
voice-camera-on = Kamera på
voice-muted = Dempet
voice-muted-by-mod = Dempet av en moderator
voice-deafened = Lyden er av
voice-deafened-by-mod = Lyden er slått av av en moderator
voice-live = Direkte
voice-you = Deg
voice-stage-compact = Vis bare ansikter
voice-stage-minimise = Samle på én rad
voice-stage-expand = Vis hele anropet
voice-note-elsewhere = en annen app
voice-note-connecting = kobler til
voice-elsewhere-tip = Er i dette anropet fra en annen app: Dere kan ikke høre hverandre
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tap, direkte
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tap, via et relé
voice-path-usual-direct = { $ms } ms (vanligvis { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tap, direkte
voice-path-usual-relay = { $ms } ms (vanligvis { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) } % tap, via et relé
voice-link-loss = { $percent } % tap
voice-hide-their-screen = Skjul skjermen
voice-show-their-screen = Vis skjermen

voice-mute-key = Demp ({ $key })
voice-unmute-key = Opphev demping ({ $key })
voice-deafen-key = Slå av lyden ({ $key })
voice-undeafen-key = Slå på lyden ({ $key })
voice-camera-turn-off = Slå av kameraet
voice-camera-turn-on = Slå på kameraet
voice-screen-stop = Slutt å dele skjermen
voice-screen-share = Del skjermen
voice-leave = Forlat anropet
voice-join = Bli med i talekanalen
voice-joining = Blir med …

voice-your-screen = Skjermen din
voice-their-screen = Skjermen til { $name }
voice-smaller = Mindre
voice-bigger = Større
voice-hide = Skjul

voice-nobody = Ingen er her ennå
voice-in-call = { $count ->
    [one] { $count } i anropet
   *[other] { $count } i anropet
}
voice-sharing = Deler skjermen din
voice-sharing-watched = { $count ->
    [one] Deler skjermen din · { $count } ser på
   *[other] Deler skjermen din · { $count } ser på
}
voice-no-mic = Uten mikrofontilgang kan ikke de andre høre deg
voice-unstable = Forbindelsen din er ustabil
voice-unstable-tip = De fleste forbindelsene dine er trege eller mister pakker
voice-no-audio = Uten lyd
voice-waiting = Venter på andre · { $time }
voice-in-call-time = { $count ->
    [one] { $count } i anropet · { $time }
   *[other] { $count } i anropet · { $time }
}
voice-fallback-name = Tale
voice-here-you = Du er i et taleanrop her
voice-here-someone = Noen er i et taleanrop
voice-restore = Tilbake til kanalen (Esc)
