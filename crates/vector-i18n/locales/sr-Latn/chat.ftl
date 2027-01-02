### sr-Latn: machine-drafted, awaiting review by native speakers.

day-today = Danas

day-yesterday = Juče

typing-dm = Piše...

typing-group = { $count ->
    [1] { $first } piše...
    [2] { $first } i { $second } pišu...
    [3] { $first }, { $second } i { $third } pišu...
    [one] Više ljudi piše...
    [few] Više ljudi piše...
   *[other] Više ljudi piše...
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
doing-as-cooking = <b>{ $name }</b> nešto kuva
doing-as-scheming = <b>{ $name }</b> kuje zaveru
doing-as-strongly-debating = <b>{ $name }</b> žustro raspravlja
doing-as-daydreaming = <b>{ $name }</b> sanjari
doing-as-overthinking = <b>{ $name }</b> previše mozga
doing-as-typing-with-paws = <b>{ $name }</b> kuca šapama
doing-words-typing = piše
doing-words-yapping = blebeće
doing-words-scribing = škraba perom
doing-words-pondering = mudruje
doing-words-waffling = melje bez veze
doing-words-spilling-tea = prosipa trač
doing-words-ranting = se žesti
doing-words-cooking = nešto kuva
doing-words-scheming = kuje zaveru
doing-words-strongly-debating = žustro raspravlja
doing-words-daydreaming = sanjari
doing-words-overthinking = previše mozga
doing-words-typing-with-paws = kuca šapama
doing-own-hint = sprema osvetu
doing-preview-recording = Snima glasovnu poruku...
doing-preview-file = Šalje fajl...
doing-preview-image = Šalje sliku...
doing-preview-video = Šalje video...
doing-preview-audio = Šalje audio fajl...
doing-preview-voice = Šalje glasovnu poruku...

hidden-blocked = Poruka blokirane osobe

hidden-unauthorized = Autor bez dozvole

hidden-no-send = Poslato bez dozvole za pisanje

hidden-timed-out = Poslato tokom ućutkavanja

hidden-blocked-run = { $count ->
    [one] { $count } blokirana poruka
    [few] { $count } blokirane poruke
   *[other] { $count } blokiranih poruka
}

hidden-hide = { $what } · Sakrij

system-left = <b>{ $name }</b> napušta zajednicu

system-joined = <b>{ $name }</b> se pridružuje

system-joined-via = <b>{ $name }</b> se pridružuje preko: { $link }

system-removed = Uklonjen je član <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> menja pozadinu
    [one] <b>{ $name }</b> menja pozadinu { $count } put
    [few] <b>{ $name }</b> menja pozadinu { $count } puta
   *[other] <b>{ $name }</b> menja pozadinu { $count } puta
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> uklanja pozadinu
    [one] <b>{ $name }</b> uklanja pozadinu { $count } put
    [few] <b>{ $name }</b> uklanja pozadinu { $count } puta
   *[other] <b>{ $name }</b> uklanja pozadinu { $count } puta
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> menja zakačene poruke
    [one] <b>{ $name }</b> menja zakačene poruke { $count } put
    [few] <b>{ $name }</b> menja zakačene poruke { $count } puta
   *[other] <b>{ $name }</b> menja zakačene poruke { $count } puta
}

system-hide-title = { $count ->
    [1] Sakriti ovu sistemsku poruku?
    [one] Sakriti { $count } sistemsku poruku?
    [few] Sakriti { $count } sistemske poruke?
   *[other] Sakriti { $count } sistemskih poruka?
}

system-hide-text = { $count ->
    [1] Ova sistemska poruka biće trajno sakrivena za sve u zajednici. To ne može da se opozove.
    [one] Ove sistemske poruke ({ $count }) biće trajno sakrivene za sve u zajednici. To ne može da se opozove.
    [few] Ove sistemske poruke biće trajno sakrivene za sve u zajednici. To ne može da se opozove.
   *[other] Ove sistemske poruke biće trajno sakrivene za sve u zajednici. To ne može da se opozove.
}

system-timer-set = <b>{ $name }</b> menja Tajmer samouništenja: { $duration }

system-timer-off = <b>{ $name }</b> isključuje Tajmer samouništenja

system-via-tip = Link pozivnice (autor: { $name })

compose-lock-blocked = Odblokiraj da pošalješ poruku

compose-lock-dissolved = Ova zajednica je raspuštena.

compose-lock-no-permission = Ne možeš da šalješ poruke u ovom kanalu

compose-lock-key-pending = Tvoj ključ za pisanje ovde je na putu

compose-lock-timed-out = Ne možeš da pišeš do { $until }

chat-end-blocked = Blokirano: nove poruke od ove osobe ti neće stizati

chat-end-dissolved = Vlasnik je raspustio ovu zajednicu.

chat-end-dissolved-named = Zajednicu { $name } raspustio je vlasnik.

wallpaper-remove-title = Ukloniti pozadinu?

wallpaper-remove-text = Pozadina se uklanja i vraća se podrazumevana tema. Promena važi i kod sagovornika i na tvojim drugim uređajima.

wallpaper-uploading = Otpremanje…

wallpaper-uploading-percent = Otpremanje… { $percent }%

block-user-title = Blokiranje korisnika

block-user-text = Stvarno želiš da blokiraš ovog korisnika? Privatne poruke od ove osobe ti više neće stizati.

chat-notify-failed = Podešavanja obaveštenja

chat-mute-failed = Utišavanje

unread-jump-syncing = Sinhronizacija…

unread-jump-syncing-percent = Sinhronizacija… { $percent }%

unread-jump-unreachable = Prva nepročitana poruka nije dostupna.

emoji-unavailable-title = Emodži nije dostupan

emoji-unavailable-text = Ovaj emodži nije mogao da se učita (server je možda van mreže ili je fajl uklonjen).

emoji-unavailable-why = Ovaj emodži nije mogao da se učita ({ $why }).

block-user-done = Korisnik je blokiran

unblock-user-done = Korisnik je odblokiran

unblock-user-title = Odblokiranje korisnika

unblock-user-text = Stvarno želiš da odblokiraš korisnika { $name }?

request-accept-failed = Prihvatanje nije uspelo

wallpaper-remove-failed = Pozadina nije uklonjena

wallpaper-processing = Obrada slike...

wallpaper-bad-image = Ta slika ne može da se koristi

wallpaper-edit-mode = Uključen je režim za izmene.

wallpaper-static-title = Samo statične pozadine

wallpaper-static-text = Pozadine u aplikaciji Vector se ne animiraju, pa smo uzeli prvi kadar tvoje slike.

wallpaper-hidden-title = Pozadina u ćaskanju

wallpaper-hidden-text = Pozadina je postavljena. Da bi se videla, uključi <b>Podešavanja → Prikaz → Pozadina u ćaskanju</b>.

wallpaper-not-sent = Pozadina nije poslata

chat-notes = Beleške

chat-notes-subtitle = Šifrovane beleške za sebe

chat-call = Pozovi

chat-options = Opcije ćaskanja

chat-menu-self-destruct = Tajmer samouništenja

chat-menu-auto-translate = Automatski prevod

chat-menu-edit-channel = Izmeni kanal

chat-menu-wallpaper-change = Promeni pozadinu

chat-menu-wallpaper-remove = Ukloni pozadinu

self-destruct-permanent = Trajno

self-destruct-channel = Tajmer kanala ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } godina
    [few] { $count } godine
   *[other] { $count } godina
}

self-destruct-weeks = { $count ->
    [one] { $count } nedelja
    [few] { $count } nedelje
   *[other] { $count } nedelja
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
    [one] { $count } minut
    [few] { $count } minuta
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

history-failed = Starije poruke nisu učitane

history-retry = Pokušaj ponovo

chat-unread-divider = Novo

chat-start-channel-title = Dobro došli u #{ $name }

chat-start-channel = Ovo je početak kanala.

chat-start-channel-alone = Ovo je sam početak kanala. Javi se! 👋

chat-start-limited = Ovo je početak tvoje istorije.

chat-start-notes = Ovo je početak tvojih beležaka.

chat-start-dm = Ovo je početak vašeg razgovora.

unread-jump-lots = Ima mnogo nepročitanih poruka. Nastaviti učitavanje?

unread-jump-count = Nove poruke: { NUMBER($count) }+

request-title = Zahtev za poruku

request-load-pictures = Prihvati da se učitaju mediji i profil

request-load = Prihvati da se učitaju mediji

request-block = Blokiraj

request-accept = Prihvati

emoji-why-cancelled = Otkazano

emoji-why-not-found = Nije pronađeno

emoji-why-invalid = Neispravna slika

emoji-why-too-large = Slika je prevelika

emoji-why-no-cache = Nema foldera za keš

emoji-why-bad-url = Neispravan URL emodžija

emoji-why-integrity = Slika nije prošla proveru ispravnosti

wallpaper-blur = Zamućenje

wallpaper-brightness = Osvetljenost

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

share-choose-chat = Izaberi ćaskanje za prosleđivanje

self-destruct-share-failed = Tajmer samouništenja nije promenjen
self-destruct-unshared = Najnovija poruka korisnika { $name } nije podešena da nestane. Možda aplikacija te osobe još ne deli tajmer.
