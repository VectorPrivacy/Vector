### nb: machine-drafted, awaiting review by native speakers.
day-today = I dag
day-yesterday = I går

typing-dm = Skriver …

typing-group = { $count ->
    [1] { $first } skriver …
    [2] { $first } og { $second } skriver …
    [3] { $first }, { $second } og { $third } skriver …
   *[other] Flere skriver …
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> skriver
    [2] <b>{ $first }</b> og <b>{ $second }</b> skriver
    [3] <b>{ $first }</b>, <b>{ $second }</b> og <b>{ $third }</b> skriver
   *[other] { $count } personer skriver
}
doing-recording = <b>{ $name }</b> tar opp en talemelding
doing-recording-short = <b>{ $name }</b> tar opp
doing-sending-file = <b>{ $name }</b> sender en fil
doing-sending-image = <b>{ $name }</b> sender et bilde
doing-sending-video = <b>{ $name }</b> sender en video
doing-sending-audio = <b>{ $name }</b> sender en lydfil
doing-sending-voice = <b>{ $name }</b> sender en talemelding
doing-and-others = { $said }, { $count ->
    [one] { $count } annen skriver
   *[other] { $count } andre skriver
}
doing-as-yapping = <b>{ $name }</b> skravler
doing-as-scribing = <b>{ $name }</b> rabler ned
doing-as-pondering = <b>{ $name }</b> grubler
doing-as-waffling = <b>{ $name }</b> vrøvler
doing-as-spilling-tea = <b>{ $name }</b> sladrer
doing-as-ranting = <b>{ $name }</b> raser
doing-as-cooking = <b>{ $name }</b> koker i hop noe
doing-as-scheming = <b>{ $name }</b> legger planer
doing-as-strongly-debating = <b>{ $name }</b> krangler vilt
doing-as-daydreaming = <b>{ $name }</b> dagdrømmer
doing-as-overthinking = <b>{ $name }</b> overtenker
doing-as-typing-with-paws = <b>{ $name }</b> taster med potene
doing-words-typing = skriver
doing-words-yapping = skravler
doing-words-scribing = rabler ned
doing-words-pondering = grubler
doing-words-waffling = vrøvler
doing-words-spilling-tea = sladrer
doing-words-ranting = raser
doing-words-cooking = koker i hop noe
doing-words-scheming = legger planer
doing-words-strongly-debating = krangler vilt
doing-words-daydreaming = dagdrømmer
doing-words-overthinking = overtenker
doing-words-typing-with-paws = taster med potene
doing-own-hint = pønsker på hevn
doing-preview-recording = Tar opp en talemelding …
doing-preview-file = Sender en fil …
doing-preview-image = Sender et bilde …
doing-preview-video = Sender en video …
doing-preview-audio = Sender en lydfil …
doing-preview-voice = Sender en talemelding …

hidden-blocked = Blokkert melding
hidden-unauthorized = Avsender uten tillatelse
hidden-no-send = Sendt et sted avsenderen ikke kan skrive
hidden-timed-out = Sendt under timeout
hidden-blocked-run = { $count ->
    [one] { $count } blokkert melding
   *[other] { $count } blokkerte meldinger
}
hidden-hide = { $what } · Skjul

system-left = <b>{ $name }</b> dro
system-joined = <b>{ $name }</b> ble med
system-joined-via = <b>{ $name }</b> ble med via { $link }
system-removed = <b>{ $name }</b> ble fjernet
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> endret bakgrunnsbildet
   *[other] <b>{ $name }</b> endret bakgrunnsbildet { $count } ganger
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> fjernet bakgrunnsbildet
   *[other] <b>{ $name }</b> fjernet bakgrunnsbildet { $count } ganger
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> endret de festede meldingene
   *[other] <b>{ $name }</b> endret de festede meldingene { $count } ganger
}
system-hide-title = { $count ->
    [one] Skjule denne systemmeldingen?
   *[other] Skjule disse { $count } systemmeldingene?
}
system-hide-text = { $count ->
    [one] Skjul denne systemmeldingen for alle i fellesskapet, for godt. Dette kan ikke angres.
   *[other] Skjul disse systemmeldingene for alle i fellesskapet, for godt. Dette kan ikke angres.
}
system-via-tip = Invitasjonslenken til { $name }

compose-lock-blocked = Fjern blokkeringen for å sende meldinger
compose-lock-dissolved = Dette fellesskapet er oppløst.
compose-lock-no-permission = Du kan ikke sende meldinger i denne kanalen
compose-lock-key-pending = Nøkkelen du trenger for å skrive her, er på vei
compose-lock-timed-out = Du har timeout til { $until }

chat-end-blocked = Blokkert: Du får ikke nye meldinger herfra
chat-end-dissolved = Dette fellesskapet ble oppløst av eieren.
chat-end-dissolved-named = { $name } ble oppløst av eieren.

wallpaper-remove-title = Fjerne bakgrunnsbildet?
wallpaper-remove-text = Dette fjerner bakgrunnsbildet og går tilbake til standardtemaet. Endringen synkroniseres til kontakten og til de andre enhetene dine.
wallpaper-uploading = Laster opp …
wallpaper-uploading-percent = Laster opp … { $percent } %

block-user-title = Blokker bruker
block-user-text = Er du sikker på at du vil blokkere denne brukeren? Du får ikke lenger direktemeldinger fra personen.

chat-notify-failed = Varslingsinnstillinger
chat-mute-failed = Demp

unread-jump-syncing = Synkroniserer …
unread-jump-syncing-percent = Synkroniserer … { $percent } %
unread-jump-unreachable = Fant ikke frem til den første uleste meldingen.

emoji-unavailable-title = Emojien er ikke tilgjengelig
emoji-unavailable-text = Kunne ikke laste denne emojien (serveren kan være nede, eller filen kan være fjernet).
emoji-unavailable-why = Kunne ikke laste denne emojien ({ $why }).

block-user-done = Bruker blokkert
unblock-user-done = Blokkeringen er fjernet
unblock-user-title = Fjern blokkering
unblock-user-text = Er du sikker på at du vil fjerne blokkeringen av { $name }?
request-accept-failed = Kunne ikke godta
wallpaper-remove-failed = Bakgrunnsbildet ble ikke fjernet
self-destruct-share-failed = Selvdestruksjonstimeren ble ikke endret
self-destruct-unshared = Den siste meldingen fra { $name } er ikke satt til å forsvinne. Kanskje appen i den andre enden ikke støtter timeren ennå.
wallpaper-processing = Behandler bildet …
wallpaper-bad-image = Kunne ikke bruke bildet
wallpaper-edit-mode = Redigeringsmodus er på.
wallpaper-static-title = Bare stillbilder som bakgrunn
wallpaper-static-text = Bakgrunnsbilder i Vector er ikke animerte, så vi bruker det første bildet i animasjonen din.
wallpaper-hidden-title = Bakgrunnsbilde
wallpaper-hidden-text = Bakgrunnsbildet er lagt inn. For å se det må du slå på <b>Innstillinger → Visning → Bakgrunnsbilde</b>.
wallpaper-not-sent = Bakgrunnsbildet ble ikke sendt

chat-notes = Notater
chat-notes-subtitle = Krypterte notater til deg selv
chat-call = Ring
chat-options = Chatvalg
chat-menu-self-destruct = Selvdestruksjon
chat-menu-auto-translate = Automatisk oversettelse
chat-menu-edit-channel = Rediger kanal
chat-menu-wallpaper-change = Endre bakgrunnsbilde
chat-menu-wallpaper-remove = Fjern bakgrunnsbilde

self-destruct-permanent = Permanent
self-destruct-weeks = { $count ->
    [one] { $count } uke
   *[other] { $count } uker
}
self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dager
}
self-destruct-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
self-destruct-minutes = { $count ->
    [one] { $count } minutt
   *[other] { $count } minutter
}
self-destruct-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

chat-timeline = Meldinger
day-divider = <b>{ $day }</b>, { $time }
history-loading = Laster eldre meldinger …
history-failed = Kunne ikke laste eldre meldinger
history-retry = Prøv igjen
chat-unread-divider = Nytt
chat-start-channel-title = Velkommen til #{ $name }
chat-start-channel = Her begynner kanalen.
chat-start-channel-alone = Kanalen er helt ny – si hei! 👋
chat-start-limited = Her begynner historikken din.
chat-start-notes = Her begynner notatene dine.
chat-start-dm = Her begynner samtalen deres.
unread-jump-lots = Mye ulest historikk: Vil du laste mer?
unread-jump-count = { NUMBER($count) }+ nye meldinger

request-title = Meldingsforespørsel
request-load-pictures = Godta for å laste medier og profil
request-load = Godta for å laste medier
request-block = Blokker
request-accept = Godta
emoji-why-cancelled = Avbrutt
emoji-why-not-found = Ikke funnet
emoji-why-invalid = Ugyldig bilde
emoji-why-too-large = Bildet er for stort
emoji-why-no-cache = Mangler mappe for hurtigbuffer
emoji-why-bad-url = Ugyldig emoji-URL
emoji-why-integrity = Bildet besto ikke integritetskontrollen
wallpaper-blur = Uskarphet
wallpaper-brightness = Lysstyrke

react-by-1 = { $a } reagerte
react-by-2 = { $a } og { $b } reagerte
react-by-3 = { $a }, { $b } og { $c } reagerte
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } og { $count } til reagerte
   *[other] { $a }, { $b }, { $c } og { $count } til reagerte
}
react-details = Høyreklikk for detaljer

jump-present = Hopp til nyeste
jump-new = { $count ->
    [one] { $count } ny melding
   *[other] { $count } nye meldinger
}
jump-new-many = 99+ nye meldinger
share-choose-chat = Velg en chat du vil videresende til

system-timer-set = <b>{ $name }</b> satte selvdestruksjon til { $duration }
system-timer-off = <b>{ $name }</b> slo av selvdestruksjon
self-destruct-channel = Som i kanalen ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}
