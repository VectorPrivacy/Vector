### Glasovni kanali: izbornik desnog klika za sudionika.

voice-mute-for-me = Utišaj za mene
voice-unmute-for-me = Ukloni utišavanje za mene
voice-volume = Glasnoća

## Redovi za moderatora

voice-server-mute = Utišaj na poslužitelju
voice-server-unmute = Ukloni utišavanje na poslužitelju
voice-server-deafen = Isključi zvuk na poslužitelju
voice-server-undeafen = Uključi zvuk na poslužitelju
voice-move-to = Premjesti u { $channel }
voice-disconnect = Prekini vezu

## Stanje sudionika, kao opis male ikone

voice-sharing-their-screen = Dijeli svoj zaslon
voice-camera-on = Kamera je uključena
voice-muted = Utišano
voice-muted-by-mod = Utišao moderator
voice-deafened = Zvuk isključen
voice-deafened-by-mod = Zvuk isključio moderator
voice-live = Uživo
voice-you = Ti
voice-stage-compact = Prikaži samo lica
voice-stage-minimise = Sažmi u jedan red
voice-stage-expand = Prikaži cijeli poziv
voice-note-elsewhere = druga aplikacija
voice-note-connecting = povezivanje
voice-elsewhere-tip = U ovom pozivu je u drugoj aplikaciji: ne možete čuti jedno drugo
voice-path-direct = { $ms } ms, gubitak { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, izravno
voice-path-relay = { $ms } ms, gubitak { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, preko releja
voice-path-usual-direct = { $ms } ms (obično { $usual } ms), gubitak { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, izravno
voice-path-usual-relay = { $ms } ms (obično { $usual } ms), gubitak { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }%, preko releja
voice-link-loss = gubitak { $percent }%
voice-hide-their-screen = Sakrij njihov zaslon
voice-show-their-screen = Prikaži njihov zaslon

## Tvoje kontrole

voice-mute-key = Utišaj ({ $key })
voice-unmute-key = Ukloni utišavanje ({ $key })
voice-deafen-key = Isključi zvuk ({ $key })
voice-undeafen-key = Uključi zvuk ({ $key })
voice-camera-turn-off = Isključi kameru
voice-camera-turn-on = Uključi kameru
voice-screen-stop = Prestani dijeliti zaslon
voice-screen-share = Podijeli zaslon
voice-leave = Napusti poziv
voice-join = Pridruži se glasovnom
voice-joining = Pridruživanje…

## Podijeljeni zaslon

voice-your-screen = Tvoj zaslon
voice-their-screen = Zaslon korisnika { $name }
voice-smaller = Manje
voice-bigger = Veće
voice-hide = Sakrij

## Redak stanja kanala i pločica dok si negdje drugdje

voice-nobody = Još nikoga nema
voice-in-call = { $count ->
    [one] { $count } u pozivu
    [few] { $count } u pozivu
   *[other] { $count } u pozivu
}
voice-sharing = Dijeliš svoj zaslon
voice-sharing-watched = { $count ->
    [one] Dijeliš svoj zaslon · { $count } gledatelj
    [few] Dijeliš svoj zaslon · { $count } gledatelja
   *[other] Dijeliš svoj zaslon · { $count } gledatelja
}
voice-no-mic = Nema pristupa mikrofonu: drugi te ne mogu čuti
voice-unstable = Tvoja veza je nestabilna
voice-unstable-tip = Većina tvojih veza je spora ili gubi pakete
voice-no-audio = Bez zvuka
voice-waiting = Čekanje drugih · { $time }
voice-in-call-time = { $count ->
    [one] { $count } u pozivu · { $time }
    [few] { $count } u pozivu · { $time }
   *[other] { $count } u pozivu · { $time }
}
voice-fallback-name = Glasovni
voice-here-you = Ovdje si u glasovnom pozivu
voice-here-someone = Netko je u glasovnom pozivu
voice-restore = Natrag na kanal (Esc)
