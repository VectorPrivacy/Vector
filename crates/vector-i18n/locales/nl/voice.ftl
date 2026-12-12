### nl: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = Voor mij dempen
voice-unmute-for-me = Voor mij dempen opheffen
voice-volume = Volume

## A moderator's rows

voice-server-mute = Op de server dempen
voice-server-unmute = Dempen op de server opheffen
voice-server-deafen = Geluid op de server uitschakelen
voice-server-undeafen = Geluid op de server inschakelen
voice-move-to = Verplaatsen naar { $channel }
voice-disconnect = Verbinding verbreken

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = Deelt hun scherm
voice-camera-on = Camera aan
voice-muted = Gedempt
voice-muted-by-mod = Gedempt door een moderator
voice-deafened = Geluid uitgeschakeld
voice-deafened-by-mod = Geluid uitgeschakeld door een moderator
voice-live = Live
voice-you = Jij
voice-stage-compact = Alleen gezichten tonen
voice-stage-minimise = Inklappen tot één rij
voice-stage-expand = Het hele gesprek tonen
voice-note-elsewhere = een andere app
voice-note-connecting = verbinden
voice-elsewhere-tip = In dit gesprek op een andere app: jullie kunnen elkaar niet horen
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% verlies, direct
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% verlies, via een relay
voice-path-usual-direct = { $ms } ms (normaal { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% verlies, direct
voice-path-usual-relay = { $ms } ms (normaal { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% verlies, via een relay
voice-link-loss = { $percent }% verlies
voice-hide-their-screen = Hun scherm verbergen
voice-show-their-screen = Hun scherm tonen

## Your controls.

voice-mute-key = Dempen ({ $key })
voice-unmute-key = Dempen opheffen ({ $key })
voice-deafen-key = Geluid uitschakelen ({ $key })
voice-undeafen-key = Geluid inschakelen ({ $key })
voice-camera-turn-off = Je camera uitzetten
voice-camera-turn-on = Je camera aanzetten
voice-screen-stop = Stoppen met je scherm delen
voice-screen-share = Je scherm delen
voice-leave = Het gesprek verlaten
voice-join = Spraak starten
voice-joining = Deelnemen…

## A shared screen

voice-your-screen = Je scherm
voice-their-screen = Scherm van { $name }
voice-smaller = Kleiner
voice-bigger = Groter
voice-hide = Verbergen

## The channel's status line, and the pill while you're elsewhere

voice-nobody = Er is nog niemand
voice-in-call = { $count ->
    [one] { $count } in het gesprek
   *[other] { $count } in het gesprek
}
voice-sharing = Je scherm wordt gedeeld
voice-sharing-watched = { $count ->
    [one] Je scherm wordt gedeeld · { $count } kijkt mee
   *[other] Je scherm wordt gedeeld · { $count } kijken mee
}
voice-no-mic = Geen toegang tot de microfoon: anderen kunnen je niet horen
voice-unstable = Je verbinding is instabiel
voice-unstable-tip = De meeste van je verbindingen zijn traag of verliezen pakketten
voice-no-audio = Zonder audio
voice-waiting = Wachten op anderen · { $time }
voice-in-call-time = { $count ->
    [one] { $count } in het gesprek · { $time }
   *[other] { $count } in het gesprek · { $time }
}
voice-fallback-name = Spraak
voice-here-you = Je zit hier in een spraakgesprek
voice-here-someone = Iemand zit in een spraakgesprek
voice-restore = Terug naar het kanaal (Esc)
