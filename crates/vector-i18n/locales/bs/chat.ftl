### bs: machine-drafted, awaiting review by native speakers.

day-today = Danas

day-yesterday = Jučer

typing-dm = Piše...

typing-group = { $count ->
    [1] { $first } piše...
    [2] { $first } i { $second } pišu...
    [3] { $first }, { $second } i { $third } pišu...
   *[other] Više osoba piše...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> piše
    [2] <b>{ $first }</b> i <b>{ $second }</b> pišu
    [3] <b>{ $first }</b>, <b>{ $second }</b> i <b>{ $third }</b> pišu
    [one] { $count } osoba piše
    [few] { $count } osobe pišu
   *[other] { $count } osoba piše
}
doing-recording = <b>{ $name }</b> snima glasovnu poruku
doing-recording-short = <b>{ $name }</b> snima
doing-sending-file = <b>{ $name }</b> šalje fajl
doing-sending-image = <b>{ $name }</b> šalje sliku
doing-sending-video = <b>{ $name }</b> šalje video
doing-sending-audio = <b>{ $name }</b> šalje audio fajl
doing-sending-voice = <b>{ $name }</b> šalje glasovnu poruku
doing-and-others = { $said }, { $count ->
    [one] još { $count } osoba piše
    [few] još { $count } osobe pišu
   *[other] još { $count } osoba piše
}
doing-as-yapping = <b>{ $name }</b> blebeće
doing-as-scribing = <b>{ $name }</b> škraba perom
doing-as-pondering = <b>{ $name }</b> mudruje
doing-as-waffling = <b>{ $name }</b> melje bez veze
doing-as-spilling-tea = <b>{ $name }</b> prosipa trač
doing-as-ranting = <b>{ $name }</b> se žesti
doing-as-cooking = <b>{ $name }</b> nešto kuha
doing-as-scheming = <b>{ $name }</b> kuje zavjeru
doing-as-strongly-debating = <b>{ $name }</b> žestoko raspravlja
doing-as-daydreaming = <b>{ $name }</b> sanjari
doing-as-overthinking = <b>{ $name }</b> previše mozga
doing-as-typing-with-paws = <b>{ $name }</b> tipka šapama
doing-words-typing = piše
doing-words-yapping = blebeće
doing-words-scribing = škraba perom
doing-words-pondering = mudruje
doing-words-waffling = melje bez veze
doing-words-spilling-tea = prosipa trač
doing-words-ranting = se žesti
doing-words-cooking = nešto kuha
doing-words-scheming = kuje zavjeru
doing-words-strongly-debating = žestoko raspravlja
doing-words-daydreaming = sanjari
doing-words-overthinking = previše mozga
doing-words-typing-with-paws = tipka šapama
doing-own-hint = sprema osvetu
doing-preview-recording = Snima glasovnu poruku...
doing-preview-file = Šalje fajl...
doing-preview-image = Šalje sliku...
doing-preview-video = Šalje video...
doing-preview-audio = Šalje audio fajl...
doing-preview-voice = Šalje glasovnu poruku...

hidden-blocked = Poruka blokirane osobe

hidden-unauthorized = Autor bez dozvole

hidden-no-send = Poslano bez dozvole za pisanje

hidden-timed-out = Poslano tokom ušutkavanja

hidden-blocked-run = { $count ->
    [one] { $count } blokirana poruka
    [few] { $count } blokirane poruke
   *[other] { $count } blokiranih poruka
}

hidden-hide = { $what } · Sakrij

system-left = <b>{ $name }</b> odlazi

system-joined = <b>{ $name }</b> se pridružuje

system-joined-via = <b>{ $name }</b> se pridružuje preko: { $link }

system-removed = Uklonjen je član <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> mijenja pozadinu
    [one] <b>{ $name }</b> mijenja pozadinu { $count } put
    [few] <b>{ $name }</b> mijenja pozadinu { $count } puta
   *[other] <b>{ $name }</b> mijenja pozadinu { $count } puta
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> uklanja pozadinu
    [one] <b>{ $name }</b> uklanja pozadinu { $count } put
    [few] <b>{ $name }</b> uklanja pozadinu { $count } puta
   *[other] <b>{ $name }</b> uklanja pozadinu { $count } puta
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> mijenja zakačene poruke
    [one] <b>{ $name }</b> mijenja zakačene poruke { $count } put
    [few] <b>{ $name }</b> mijenja zakačene poruke { $count } puta
   *[other] <b>{ $name }</b> mijenja zakačene poruke { $count } puta
}

system-hide-title = { $count ->
    [1] Sakriti ovu sistemsku poruku?
    [one] Sakriti { $count } sistemsku poruku?
    [few] Sakriti { $count } sistemske poruke?
   *[other] Sakriti { $count } sistemskih poruka?
}

system-hide-text = { $count ->
    [1] Ova sistemska poruka bit će trajno sakrivena za sve u zajednici. To se ne može poništiti.
    [one] Ove sistemske poruke ({ $count }) bit će trajno sakrivene za sve u zajednici. To se ne može poništiti.
    [few] Ove sistemske poruke bit će trajno sakrivene za sve u zajednici. To se ne može poništiti.
   *[other] Ove sistemske poruke bit će trajno sakrivene za sve u zajednici. To se ne može poništiti.
}

system-timer-set = <b>{ $name }</b> postavlja Tajmer samouništenja na { $duration }

system-timer-off = <b>{ $name }</b> isključuje Tajmer samouništenja

system-via-tip = Pozivni link (autor: { $name })

compose-lock-blocked = Odblokiraj za slanje poruka

compose-lock-dissolved = Ova zajednica je raspuštena.

compose-lock-no-permission = Ne možeš slati poruke u ovom kanalu

compose-lock-key-pending = Tvoj ključ za pisanje ovdje je na putu

compose-lock-timed-out = Ne možeš pisati do { $until }

chat-end-blocked = Blokirano: nećeš primati nove poruke od ove osobe

chat-end-dissolved = Vlasnik je raspustio ovu zajednicu.

chat-end-dissolved-named = Zajednicu { $name } raspustio je vlasnik.

wallpaper-remove-title = Ukloniti pozadinu?

wallpaper-remove-text = Pozadina će biti uklonjena i vratit će se zadana tema. Promjena se odnosi i na tvoj kontakt i na tvoje druge uređaje.

wallpaper-uploading = Otpremanje…

wallpaper-uploading-percent = Otpremanje… { $percent }%

block-user-title = Blokiranje korisnika

block-user-text = Želiš li zaista blokirati ovog korisnika? Više nećeš primati njegove privatne poruke.

chat-notify-failed = Postavke obavještenja

chat-mute-failed = Utišavanje

unread-jump-syncing = Sinhronizacija…

unread-jump-syncing-percent = Sinhronizacija… { $percent }%

unread-jump-unreachable = Prva nepročitana poruka nije dostupna.

emoji-unavailable-title = Emoji nije dostupan

emoji-unavailable-text = Ovaj emoji se nije uspio učitati (server je možda van mreže ili je fajl uklonjen).

emoji-unavailable-why = Ovaj emoji se nije uspio učitati ({ $why }).

block-user-done = Korisnik je blokiran

unblock-user-done = Korisnik je odblokiran

unblock-user-title = Odblokiranje korisnika

unblock-user-text = Želiš li zaista odblokirati korisnika { $name }?

request-accept-failed = Prihvatanje nije uspjelo

wallpaper-remove-failed = Pozadina nije uklonjena

wallpaper-processing = Obrada slike...

wallpaper-bad-image = Ta slika se ne može koristiti

wallpaper-edit-mode = Uključen je režim uređivanja.

wallpaper-static-title = Samo statične pozadine

wallpaper-static-text = Pozadine u Vectoru nisu animirane. Umjesto toga uzeli smo prvu sličicu tvoje slike.

wallpaper-hidden-title = Pozadina u chatu

wallpaper-hidden-text = Pozadina je postavljena. Da je vidiš, uključi <b>Postavke → Prikaz → Pozadina u chatu</b>.

wallpaper-not-sent = Pozadina nije poslana

chat-notes = Bilješke

chat-notes-subtitle = Šifrirane bilješke za sebe

chat-call = Pozovi

chat-options = Opcije chata

chat-menu-self-destruct = Tajmer samouništenja

chat-menu-auto-translate = Automatski prevodi

chat-menu-edit-channel = Uredi kanal

chat-menu-wallpaper-change = Promijeni pozadinu

chat-menu-wallpaper-remove = Ukloni pozadinu

self-destruct-permanent = Trajno

self-destruct-channel = Tajmer kanala ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } godina
    [few] { $count } godine
   *[other] { $count } godina
}

self-destruct-weeks = { $count ->
    [one] { $count } sedmica
    [few] { $count } sedmice
   *[other] { $count } sedmica
}

self-destruct-days = { $count ->
    [one] { $count } dan
    [few] { $count } dana
   *[other] { $count } dana
}

self-destruct-hours = { $count ->
    [one] { $count } sat
    [few] { $count } sata
   *[other] { $count } sati
}

self-destruct-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minute
   *[other] { $count } minuta
}

self-destruct-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekunde
   *[other] { $count } sekundi
}

chat-timeline = Poruke

day-divider = <b>{ $day }</b>, { $time }

history-loading = Učitavanje starijih poruka…

history-failed = Starije poruke se nisu učitale

history-retry = Pokušaj ponovo

chat-unread-divider = Novo

chat-start-channel-title = Dobro došli u #{ $name }

chat-start-channel = Ovo je početak kanala.

chat-start-channel-alone = Ovo je sami početak kanala. Javi se! 👋

chat-start-limited = Ovo je početak tvoje historije.

chat-start-notes = Ovo je početak tvojih bilješki.

chat-start-dm = Ovo je početak vašeg razgovora.

unread-jump-lots = Ima mnogo nepročitanog. Nastaviti učitavanje?

unread-jump-count = Nove poruke: { NUMBER($count) }+

request-title = Zahtjev za poruku

request-load-pictures = Prihvati za učitavanje medija i profila

request-load = Prihvati za učitavanje medija

request-block = Blokiraj

request-accept = Prihvati

emoji-why-cancelled = Otkazano

emoji-why-not-found = Nije pronađeno

emoji-why-invalid = Neispravna slika

emoji-why-too-large = Slika je prevelika

emoji-why-no-cache = Nema foldera za keš

emoji-why-bad-url = Neispravan URL emojija

emoji-why-integrity = Slika nije prošla provjeru ispravnosti

wallpaper-blur = Zamućenje

wallpaper-brightness = Svjetlina

react-by-1 = reakcija: { $a }

react-by-2 = reakcije: { $a } i { $b }

react-by-3 = reakcije: { $a }, { $b } i { $c }

react-by-more = { $count ->
    [one] reakcije: { $a }, { $b }, { $c } i još { $count } osoba
    [few] reakcije: { $a }, { $b }, { $c } i još { $count } osobe
   *[other] reakcije: { $a }, { $b }, { $c } i još { $count } osoba
}

react-details = Desni klik za detalje

jump-present = Na najnovije

jump-new = { $count ->
    [one] { $count } nova poruka
    [few] { $count } nove poruke
   *[other] { $count } novih poruka
}

jump-new-many = 99+ novih poruka

share-choose-chat = Odaberi chat za prosljeđivanje

self-destruct-share-failed = Tajmer samouništenja nije promijenjen
self-destruct-unshared = Najnovija poruka korisnika { $name } nije podešena da nestane. Možda aplikacija te osobe još ne dijeli tajmer.
