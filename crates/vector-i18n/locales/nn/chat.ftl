### nn: machine-drafted, awaiting review by native speakers.

day-today = I dag

day-yesterday = I går

typing-dm = Skriv...

typing-group = { $count ->
    [1] { $first } skriv...
    [2] { $first } og { $second } skriv...
    [3] { $first }, { $second } og { $third } skriv...
   *[other] Fleire skriv...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> skriv
    [2] <b>{ $first }</b> og <b>{ $second }</b> skriv
    [3] <b>{ $first }</b>, <b>{ $second }</b> og <b>{ $third }</b> skriv
   *[other] { $count } personar skriv
}
doing-recording = <b>{ $name }</b> tek opp ei talemelding
doing-recording-short = <b>{ $name }</b> tek opp
doing-sending-file = <b>{ $name }</b> sender ei fil
doing-sending-image = <b>{ $name }</b> sender eit bilete
doing-sending-video = <b>{ $name }</b> sender ein video
doing-sending-audio = <b>{ $name }</b> sender ei lydfil
doing-sending-voice = <b>{ $name }</b> sender ei talemelding
doing-and-others = { $said }, { $count ->
    [one] { $count } annan skriv
   *[other] { $count } andre skriv
}
doing-as-yapping = <b>{ $name }</b> skravlar
doing-as-scribing = <b>{ $name }</b> rablar ned
doing-as-pondering = <b>{ $name }</b> grublar
doing-as-waffling = <b>{ $name }</b> vaser
doing-as-spilling-tea = <b>{ $name }</b> sladrar
doing-as-ranting = <b>{ $name }</b> rasar
doing-as-cooking = <b>{ $name }</b> kokar i hop noko
doing-as-scheming = <b>{ $name }</b> legg planar
doing-as-strongly-debating = <b>{ $name }</b> kranglar vilt
doing-as-daydreaming = <b>{ $name }</b> dagdrøymer
doing-as-overthinking = <b>{ $name }</b> overtenkjer
doing-as-typing-with-paws = <b>{ $name }</b> tastar med potene
doing-words-typing = skriv
doing-words-yapping = skravlar
doing-words-scribing = rablar ned
doing-words-pondering = grublar
doing-words-waffling = vaser
doing-words-spilling-tea = sladrar
doing-words-ranting = rasar
doing-words-cooking = kokar i hop noko
doing-words-scheming = legg planar
doing-words-strongly-debating = kranglar vilt
doing-words-daydreaming = dagdrøymer
doing-words-overthinking = overtenkjer
doing-words-typing-with-paws = tastar med potene
doing-own-hint = pønskar på hemn
doing-preview-recording = Tek opp ei talemelding...
doing-preview-file = Sender ei fil...
doing-preview-image = Sender eit bilete...
doing-preview-video = Sender ein video...
doing-preview-audio = Sender ei lydfil...
doing-preview-voice = Sender ei talemelding...

hidden-blocked = Blokkert melding

hidden-unauthorized = Avsendaren har ikkje løyve

hidden-no-send = Sendt utan løyve til å skrive her

hidden-timed-out = Sendt under timeout

hidden-blocked-run = { $count ->
    [one] { $count } blokkert melding
   *[other] { $count } blokkerte meldingar
}

hidden-hide = { $what } · Skjul

system-left = <b>{ $name }</b> har gått ut

system-joined = <b>{ $name }</b> har blitt med

system-joined-via = <b>{ $name }</b> har blitt med via { $link }

system-removed = <b>{ $name }</b> blei fjerna

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> endra bakgrunnen
   *[other] <b>{ $name }</b> endra bakgrunnen { $count } gonger
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> fjerna bakgrunnen
   *[other] <b>{ $name }</b> fjerna bakgrunnen { $count } gonger
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> endra dei festa meldingane
   *[other] <b>{ $name }</b> endra dei festa meldingane { $count } gonger
}

system-hide-title = { $count ->
    [one] Skjule denne systemmeldinga?
   *[other] Skjule desse { $count } systemmeldingane?
}

system-hide-text = { $count ->
    [one] Skjul denne systemmeldinga for alle i fellesskapet, for godt. Dette kan ikkje angrast.
   *[other] Skjul desse systemmeldingane for alle i fellesskapet, for godt. Dette kan ikkje angrast.
}

system-timer-set = <b>{ $name }</b> sette tidsuret for sjølvsletting til { $duration }

system-timer-off = <b>{ $name }</b> slo av tidsuret for sjølvsletting

system-via-tip = Invitasjonslenkja til { $name }

compose-lock-blocked = Opphev blokkeringa for å sende meldingar

compose-lock-dissolved = Dette fellesskapet er oppløyst.

compose-lock-no-permission = Du kan ikkje sende meldingar i denne kanalen

compose-lock-key-pending = Nøkkelen du treng for å skrive her, er på veg

compose-lock-timed-out = Du har timeout til { $until }

chat-end-blocked = Blokkert: Du får ikkje nye meldingar frå denne brukaren

chat-end-dissolved = Eigaren har løyst opp dette fellesskapet.

chat-end-dissolved-named = Eigaren har løyst opp { $name }.

wallpaper-remove-title = Fjerne bakgrunnen?

wallpaper-remove-text = Bakgrunnen blir fjerna, og du får tilbake standardtemaet. Endringa gjeld òg hos kontakten din og på dei andre einingane dine.

wallpaper-uploading = Lastar opp…

wallpaper-uploading-percent = Lastar opp… { $percent } %

block-user-title = Blokker brukaren

block-user-text = Er du sikker på at du vil blokkere denne brukaren? Du får ikkje lenger direktemeldingar frå vedkomande.

chat-notify-failed = Varselinnstillingar

chat-mute-failed = Demp

unread-jump-syncing = Synkroniserer…

unread-jump-syncing-percent = Synkroniserer… { $percent } %

unread-jump-unreachable = Fekk ikkje tak i den første ulesne meldinga.

emoji-unavailable-title = Emojien er ikkje tilgjengeleg

emoji-unavailable-text = Klarte ikkje å laste denne emojien (verten kan vere fråkopla, eller fila er fjerna).

emoji-unavailable-why = Klarte ikkje å laste denne emojien ({ $why }).

block-user-done = Brukaren er blokkert

unblock-user-done = Blokkeringa er oppheva

unblock-user-title = Opphev blokkeringa

unblock-user-text = Er du sikker på at du vil oppheve blokkeringa av { $name }?

request-accept-failed = Klarte ikkje å godta

wallpaper-remove-failed = Bakgrunnen blei ikkje fjerna

wallpaper-processing = Behandlar biletet...

wallpaper-bad-image = Kunne ikkje bruke biletet

wallpaper-edit-mode = Redigeringsmodus er på.

wallpaper-static-title = Berre stillbilete som bakgrunn

wallpaper-static-text = Bakgrunnar i Vector er ikkje animerte. Vi brukte det første biletet i animasjonen i staden.

wallpaper-hidden-title = Chatbakgrunn

wallpaper-hidden-text = Bakgrunnen er lagra. Vil du sjå han, må du slå på <b>Innstillingar → Utsjånad → Chatbakgrunn</b>.

wallpaper-not-sent = Bakgrunnen blei ikkje send

chat-notes = Notat

chat-notes-subtitle = Krypterte notat til deg sjølv

chat-call = Ring

chat-options = Val for chatten

chat-menu-self-destruct = Tidsur for sjølvsletting

chat-menu-auto-translate = Omset automatisk

chat-menu-edit-channel = Rediger kanalen

chat-menu-wallpaper-change = Byt bakgrunn

chat-menu-wallpaper-remove = Fjern bakgrunnen

self-destruct-permanent = Permanent

self-destruct-channel = Tida til kanalen ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}

self-destruct-weeks = { $count ->
    [one] { $count } veke
   *[other] { $count } veker
}

self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dagar
}

self-destruct-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timar
}

self-destruct-minutes = { $count ->
    [one] { $count } minutt
   *[other] { $count } minutt
}

self-destruct-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekund
}

chat-timeline = Meldingar

day-divider = <b>{ $day }</b>, { $time }

history-loading = Lastar eldre meldingar…

history-failed = Klarte ikkje å laste eldre meldingar

history-retry = Prøv igjen

chat-unread-divider = Nytt

chat-start-channel-title = Velkomen til #{ $name }

chat-start-channel = Dette er starten på kanalen.

chat-start-channel-alone = Dette er sjølve starten på kanalen, sei hei! 👋

chat-start-limited = Dette er starten på historikken din.

chat-start-notes = Dette er starten på notata dine.

chat-start-dm = Dette er starten på samtalen dykkar.

unread-jump-lots = Mykje ulesen historikk: halde fram med å laste?

unread-jump-count = { NUMBER($count) }+ nye meldingar

request-title = Meldingsførespurnad

request-load-pictures = Godta for å laste inn medium og profil

request-load = Godta for å laste inn medium

request-block = Blokker

request-accept = Godta

emoji-why-cancelled = Avbrote

emoji-why-not-found = Ikkje funne

emoji-why-invalid = Ugyldig bilete

emoji-why-too-large = Biletet er for stort

emoji-why-no-cache = Inga mappe for mellomlageret

emoji-why-bad-url = Ugyldig emojiadresse

emoji-why-integrity = Biletet er skadd eller endra

wallpaper-blur = Slør

wallpaper-brightness = Lysstyrke

react-by-1 = reaksjon frå { $a }

react-by-2 = reaksjonar frå { $a } og { $b }

react-by-3 = reaksjonar frå { $a }, { $b } og { $c }

react-by-more = { $count ->
    [one] reaksjonar frå { $a }, { $b }, { $c } og { $count } til
   *[other] reaksjonar frå { $a }, { $b }, { $c } og { $count } til
}

react-details = Høgreklikk for detaljar

jump-present = Hopp til nyaste

jump-new = { $count ->
    [one] { $count } ny melding
   *[other] { $count } nye meldingar
}

jump-new-many = 99+ nye meldingar

share-choose-chat = Vel ein chat å vidaresende til
self-destruct-share-failed = Tidsuret for sjølvsletting blei ikkje endra
self-destruct-unshared = Den nyaste meldinga frå { $name } er ikkje sett til å forsvinne. Det kan vere at appen deira ikkje deler tidsuret enno.
