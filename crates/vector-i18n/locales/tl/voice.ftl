### tl: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = I-mute para sa Akin
voice-unmute-for-me = I-unmute para sa Akin
voice-volume = Volume

voice-server-mute = Server Mute
voice-server-unmute = Server Unmute
voice-server-deafen = Server Deafen
voice-server-undeafen = Server Undeafen
voice-move-to = Ilipat sa { $channel }
voice-disconnect = I-disconnect

voice-sharing-their-screen = Ibinabahagi ang screen nila
voice-camera-on = Naka-on ang camera
voice-muted = Naka-mute
voice-muted-by-mod = Ini-mute ng moderator
voice-deafened = Naka-deafen
voice-deafened-by-mod = Ini-deafen ng moderator
voice-live = Live
voice-you = Ikaw
voice-stage-compact = Mukha lang ang ipakita
voice-stage-minimise = Gawing isang hilera
voice-stage-expand = Ipakita ang buong call
voice-note-elsewhere = ibang app
voice-note-connecting = kumokonekta
voice-elsewhere-tip = Nasa call na ito sa ibang app: hindi kayo magkarinigan
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% loss, direkta
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% loss, sa pamamagitan ng relay
voice-path-usual-direct = { $ms } ms (karaniwang { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% loss, direkta
voice-path-usual-relay = { $ms } ms (karaniwang { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% loss, sa pamamagitan ng relay
voice-link-loss = { $percent }% loss
voice-hide-their-screen = Itago ang screen nila
voice-show-their-screen = Ipakita ang screen nila

voice-mute-key = I-mute ({ $key })
voice-unmute-key = I-unmute ({ $key })
voice-deafen-key = I-deafen ({ $key })
voice-undeafen-key = I-undeafen ({ $key })
voice-camera-turn-off = I-off ang camera mo
voice-camera-turn-on = I-on ang camera mo
voice-screen-stop = Ihinto ang pagbabahagi ng screen mo
voice-screen-share = Ibahagi ang screen mo
voice-leave = Umalis sa call
voice-join = Sumali sa Voice
voice-joining = Sumasali…

voice-your-screen = Screen mo
voice-their-screen = Screen ni { $name }
voice-smaller = Mas Maliit
voice-bigger = Mas Malaki
voice-hide = Itago

voice-nobody = Wala pang tao rito
voice-in-call = { $count ->
    [one] { $count } sa call
   *[other] { $count } sa call
}
voice-sharing = Ibinabahagi ang screen mo
voice-sharing-watched = { $count ->
    [one] Ibinabahagi ang screen mo · { $count } ang nanonood
   *[other] Ibinabahagi ang screen mo · { $count } ang nanonood
}
voice-no-mic = Walang access sa mikropono: hindi ka maririnig ng iba
voice-unstable = Hindi stable ang koneksyon mo
voice-unstable-tip = Mabagal o nawawalan ng packet ang karamihan ng mga link mo
voice-no-audio = Walang audio
voice-waiting = Naghihintay sa iba · { $time }
voice-in-call-time = { $count ->
    [one] { $count } sa call · { $time }
   *[other] { $count } sa call · { $time }
}
voice-fallback-name = Voice
voice-here-you = Nasa voice call ka rito
voice-here-someone = May nasa voice call
voice-restore = Bumalik sa channel (Esc)
