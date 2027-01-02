### sl: machine-drafted, awaiting review by native speakers.

day-today = Danes

day-yesterday = Včeraj

typing-dm = Tipka ...

typing-group = { $count ->
    [1] { $first } tipka ...
    [2] { $first } in { $second } tipkata ...
    [3] { $first }, { $second } in { $third } tipkajo ...
   *[other] Več oseb tipka ...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> tipka
    [2] <b>{ $first }</b> in <b>{ $second }</b> tipkata
    [3] <b>{ $first }</b>, <b>{ $second }</b> in <b>{ $third }</b> tipkajo
    [one] { $count } oseba tipka
    [two] { $count } osebi tipkata
    [few] { $count } osebe tipkajo
   *[other] { $count } oseb tipka
}
doing-recording = <b>{ $name }</b> snema glasovno sporočilo
doing-recording-short = <b>{ $name }</b> snema
doing-sending-file = <b>{ $name }</b> pošilja datoteko
doing-sending-image = <b>{ $name }</b> pošilja sliko
doing-sending-video = <b>{ $name }</b> pošilja videoposnetek
doing-sending-audio = <b>{ $name }</b> pošilja zvočno datoteko
doing-sending-voice = <b>{ $name }</b> pošilja glasovno sporočilo
doing-and-others = { $said }, { $count ->
    [one] tipka še { $count } oseba
    [two] tipkata še { $count } osebi
    [few] tipkajo še { $count } osebe
   *[other] tipka še { $count } oseb
}
doing-as-yapping = <b>{ $name }</b> čveka
doing-as-scribing = <b>{ $name }</b> škrablja
doing-as-pondering = <b>{ $name }</b> tuhta
doing-as-waffling = <b>{ $name }</b> naklada
doing-as-spilling-tea = <b>{ $name }</b> širi govorice
doing-as-ranting = <b>{ $name }</b> se huduje
doing-as-cooking = <b>{ $name }</b> nekaj kuha
doing-as-scheming = <b>{ $name }</b> spletkari
doing-as-strongly-debating = <b>{ $name }</b> se krega
doing-as-daydreaming = <b>{ $name }</b> sanjari
doing-as-overthinking = <b>{ $name }</b> komplicira
doing-as-typing-with-paws = <b>{ $name }</b> tipka s tačkami
doing-words-typing = tipka
doing-words-yapping = čveka
doing-words-scribing = škrablja
doing-words-pondering = tuhta
doing-words-waffling = naklada
doing-words-spilling-tea = širi govorice
doing-words-ranting = se huduje
doing-words-cooking = nekaj kuha
doing-words-scheming = spletkari
doing-words-strongly-debating = se krega
doing-words-daydreaming = sanjari
doing-words-overthinking = komplicira
doing-words-typing-with-paws = tipka s tačkami
doing-own-hint = kuje maščevanje
doing-preview-recording = Snema glasovno sporočilo...
doing-preview-file = Pošilja datoteko...
doing-preview-image = Pošilja sliko...
doing-preview-video = Pošilja videoposnetek...
doing-preview-audio = Pošilja zvočno datoteko...
doing-preview-voice = Pošilja glasovno sporočilo...

hidden-blocked = Blokirano sporočilo

hidden-unauthorized = Avtor nima dovoljenja

hidden-no-send = Objavljeno brez dovoljenja za pisanje

hidden-timed-out = Poslano med začasnim utišanjem

hidden-blocked-run = { $count ->
    [one] { $count } blokirano sporočilo
    [two] { $count } blokirani sporočili
    [few] { $count } blokirana sporočila
   *[other] { $count } blokiranih sporočil
}

hidden-hide = { $what } · Skrij

system-left = Oseba <b>{ $name }</b> je odšla

system-joined = Oseba <b>{ $name }</b> se je pridružila

system-joined-via = Oseba <b>{ $name }</b> se je pridružila prek povezave { $link }

system-removed = Oseba <b>{ $name }</b> je bila odstranjena

system-wallpaper-changed = { $count ->
    [1] Oseba <b>{ $name }</b> je spremenila ozadje
    [one] Oseba <b>{ $name }</b> je spremenila ozadje ({ $count }-krat)
    [two] Oseba <b>{ $name }</b> je spremenila ozadje ({ $count }-krat)
    [few] Oseba <b>{ $name }</b> je spremenila ozadje ({ $count }-krat)
   *[other] Oseba <b>{ $name }</b> je spremenila ozadje ({ $count }-krat)
}

system-wallpaper-removed = { $count ->
    [1] Oseba <b>{ $name }</b> je odstranila ozadje
    [one] Oseba <b>{ $name }</b> je odstranila ozadje ({ $count }-krat)
    [two] Oseba <b>{ $name }</b> je odstranila ozadje ({ $count }-krat)
    [few] Oseba <b>{ $name }</b> je odstranila ozadje ({ $count }-krat)
   *[other] Oseba <b>{ $name }</b> je odstranila ozadje ({ $count }-krat)
}

system-pins-modified = { $count ->
    [1] Oseba <b>{ $name }</b> je spremenila pripeta sporočila
    [one] Oseba <b>{ $name }</b> je spremenila pripeta sporočila ({ $count }-krat)
    [two] Oseba <b>{ $name }</b> je spremenila pripeta sporočila ({ $count }-krat)
    [few] Oseba <b>{ $name }</b> je spremenila pripeta sporočila ({ $count }-krat)
   *[other] Oseba <b>{ $name }</b> je spremenila pripeta sporočila ({ $count }-krat)
}

system-hide-title = { $count ->
    [1] Želiš skriti to sistemsko sporočilo?
    [one] Želiš skriti { $count } sistemsko sporočilo?
    [two] Želiš skriti { $count } sistemski sporočili?
    [few] Želiš skriti { $count } sistemska sporočila?
   *[other] Želiš skriti { $count } sistemskih sporočil?
}

system-hide-text = { $count ->
    [1] To sistemsko sporočilo bo za vedno skrito za vse v skupnosti. Tega ni mogoče razveljaviti.
    [one] Ta sistemska sporočila bodo za vedno skrita za vse v skupnosti. Tega ni mogoče razveljaviti.
    [two] Ti sistemski sporočili bosta za vedno skriti za vse v skupnosti. Tega ni mogoče razveljaviti.
    [few] Ta sistemska sporočila bodo za vedno skrita za vse v skupnosti. Tega ni mogoče razveljaviti.
   *[other] Ta sistemska sporočila bodo za vedno skrita za vse v skupnosti. Tega ni mogoče razveljaviti.
}

system-timer-set = Oseba <b>{ $name }</b> je nastavila časovnik za samouničenje: { $duration }

system-timer-off = Oseba <b>{ $name }</b> je izklopila časovnik za samouničenje

system-via-tip = Povabilna povezava, avtor: { $name }

compose-lock-blocked = Za pošiljanje sporočil odblokiraj osebo

compose-lock-dissolved = Ta skupnost je bila razpuščena.

compose-lock-no-permission = V tem kanalu ne moreš pošiljati sporočil

compose-lock-key-pending = Ključ za objavljanje v tem kanalu je na poti

compose-lock-timed-out = Začasno ne moreš pisati, do { $until }

chat-end-blocked = Blokirano: nova sporočila te osebe te ne bodo dosegla

chat-end-dissolved = Lastnik je razpustil to skupnost.

chat-end-dissolved-named = Lastnik je razpustil skupnost { $name }.

wallpaper-remove-title = Želiš odstraniti ozadje?

wallpaper-remove-text = Ozadje bo odstranjeno, vrnila pa se bo privzeta tema. Sprememba se sinhronizira s sogovornikom in tvojimi drugimi napravami.

wallpaper-uploading = Nalaganje …

wallpaper-uploading-percent = Nalaganje … { $percent } %

block-user-title = Blokiraj uporabnika

block-user-text = Res želiš blokirati tega uporabnika? Njegova zasebna sporočila te ne bodo več dosegla.

chat-notify-failed = Nastavitve obvestil

chat-mute-failed = Utišaj

unread-jump-syncing = Sinhronizacija …

unread-jump-syncing-percent = Sinhronizacija … { $percent } %

unread-jump-unreachable = Prvega neprebranega sporočila ni bilo mogoče doseči.

emoji-unavailable-title = Emodži ni na voljo

emoji-unavailable-text = Tega emodžija ni bilo mogoče naložiti (gostitelj morda nima povezave ali pa je bila datoteka odstranjena).

emoji-unavailable-why = Tega emodžija ni bilo mogoče naložiti ({ $why }).

block-user-done = Uporabnik je blokiran

unblock-user-done = Uporabnik ni več blokiran

unblock-user-title = Odblokiraj uporabnika

unblock-user-text = Res želiš odblokirati uporabnika { $name }?

request-accept-failed = Sprejem ni uspel

wallpaper-remove-failed = Ozadje ni bilo odstranjeno

wallpaper-processing = Obdelava slike ...

wallpaper-bad-image = Te slike ni bilo mogoče uporabiti

wallpaper-edit-mode = Način urejanja je vklopljen.

wallpaper-static-title = Samo mirujoča ozadja

wallpaper-static-text = Ozadja v Vectorju se ne premikajo. Namesto animacije je uporabljena prva sličica tvoje slike.

wallpaper-hidden-title = Ozadje klepeta

wallpaper-hidden-text = Ozadje je nastavljeno. Če ga želiš videti, vklopi <b>Nastavitve → Prikaz → Ozadje klepeta</b>.

wallpaper-not-sent = Ozadje ni bilo poslano

chat-notes = Zapiski

chat-notes-subtitle = Šifrirani zapiski zase

chat-call = Klic

chat-options = Možnosti klepeta

chat-menu-self-destruct = Časovnik za samouničenje

chat-menu-auto-translate = Samodejno prevajanje

chat-menu-edit-channel = Uredi kanal

chat-menu-wallpaper-change = Spremeni ozadje

chat-menu-wallpaper-remove = Odstrani ozadje

self-destruct-permanent = Trajno

self-destruct-channel = Časovnik kanala ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } leto
    [two] { $count } leti
    [few] { $count } leta
   *[other] { $count } let
}

self-destruct-weeks = { $count ->
    [one] { $count } teden
    [two] { $count } tedna
    [few] { $count } tedni
   *[other] { $count } tednov
}

self-destruct-days = { $count ->
    [one] { $count } dan
    [two] { $count } dneva
    [few] { $count } dnevi
   *[other] { $count } dni
}

self-destruct-hours = { $count ->
    [one] { $count } ura
    [two] { $count } uri
    [few] { $count } ure
   *[other] { $count } ur
}

self-destruct-minutes = { $count ->
    [one] { $count } minuta
    [two] { $count } minuti
    [few] { $count } minute
   *[other] { $count } minut
}

self-destruct-seconds = { $count ->
    [one] { $count } sekunda
    [two] { $count } sekundi
    [few] { $count } sekunde
   *[other] { $count } sekund
}

chat-timeline = Sporočila

day-divider = <b>{ $day }</b>, { $time }

history-loading = Nalaganje starejših sporočil …

history-failed = Starejših sporočil ni bilo mogoče naložiti

history-retry = Poskusi znova

chat-unread-divider = Novo

chat-start-channel-title = Dobrodošli v kanalu #{ $name }

chat-start-channel = To je začetek kanala.

chat-start-channel-alone = To je čisti začetek kanala, pozdravi druge! 👋

chat-start-limited = To je začetek tvoje zgodovine.

chat-start-notes = To je začetek tvojih zapiskov.

chat-start-dm = To je začetek vajinega pogovora.

unread-jump-lots = Neprebranih sporočil je veliko. Naložim še več?

unread-jump-count = { NUMBER($count) }+ novih sporočil

request-title = Prošnja za sporočila

request-load-pictures = Sprejmi za nalaganje predstavnosti in profila

request-load = Sprejmi za nalaganje predstavnosti

request-block = Blokiraj

request-accept = Sprejmi

emoji-why-cancelled = Preklicano

emoji-why-not-found = Ni najdeno

emoji-why-invalid = Neveljavna slika

emoji-why-too-large = Slika je prevelika

emoji-why-no-cache = Ni mape za predpomnilnik

emoji-why-bad-url = Neveljaven naslov URL emodžija

emoji-why-integrity = Preverjanje celovitosti slike ni uspelo

wallpaper-blur = Zameglitev

wallpaper-brightness = Svetlost

react-by-1 = odziv: { $a }

react-by-2 = odziv: { $a } in { $b }

react-by-3 = odziv: { $a }, { $b } in { $c }

react-by-more = { $count ->
    [one] odziv: { $a }, { $b }, { $c } in še { $count }
    [two] odziv: { $a }, { $b }, { $c } in še { $count }
    [few] odziv: { $a }, { $b }, { $c } in še { $count }
   *[other] odziv: { $a }, { $b }, { $c } in še { $count }
}

react-details = Podrobnosti z desnim klikom

jump-present = Na najnovejše

jump-new = { $count ->
    [one] { $count } novo sporočilo
    [two] { $count } novi sporočili
    [few] { $count } nova sporočila
   *[other] { $count } novih sporočil
}

jump-new-many = 99+ novih sporočil

share-choose-chat = Izberi klepet, v katerega želiš posredovati

self-destruct-share-failed = Časovnik za samouničenje ni spremenjen
self-destruct-unshared = Najnovejše sporočilo te osebe ({ $name }) ni nastavljeno, da izgine. Njena aplikacija časovnika morda še ne deli.
