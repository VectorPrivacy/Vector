### hu: machine-drafted, awaiting review by native speakers.

day-today = Ma

day-yesterday = Tegnap

typing-dm = Ír...

typing-group = { $count ->
    [1] { $first } ír...
    [2] { $first } és { $second } ír...
    [3] { $first }, { $second } és { $third } ír...
   *[other] Többen írnak...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> ír
    [2] <b>{ $first }</b> és <b>{ $second }</b> ír
    [3] <b>{ $first }</b>, <b>{ $second }</b> és <b>{ $third }</b> ír
   *[other] { $count } ember ír
}
doing-recording = <b>{ $name }</b> hangüzenetet vesz fel
doing-recording-short = <b>{ $name }</b> hangot vesz fel
doing-sending-file = <b>{ $name }</b> fájlt küld
doing-sending-image = <b>{ $name }</b> képet küld
doing-sending-video = <b>{ $name }</b> videót küld
doing-sending-audio = <b>{ $name }</b> hangfájlt küld
doing-sending-voice = <b>{ $name }</b> hangüzenetet küld
doing-and-others = { $said }, { $count ->
    [one] még { $count } ember ír
   *[other] még { $count } ember ír
}
doing-as-yapping = <b>{ $name }</b> karattyol
doing-as-scribing = <b>{ $name }</b> körmöl
doing-as-pondering = <b>{ $name }</b> elmélkedik
doing-as-waffling = <b>{ $name }</b> süketel
doing-as-spilling-tea = <b>{ $name }</b> pletykál
doing-as-ranting = <b>{ $name }</b> dohog
doing-as-cooking = <b>{ $name }</b> kotyvaszt
doing-as-scheming = <b>{ $name }</b> ármánykodik
doing-as-strongly-debating = <b>{ $name }</b> hevesen vitázik
doing-as-daydreaming = <b>{ $name }</b> álmodozik
doing-as-overthinking = <b>{ $name }</b> túlagyal
doing-as-typing-with-paws = <b>{ $name }</b> mancsal gépel
doing-words-typing = ír
doing-words-yapping = karattyol
doing-words-scribing = körmöl
doing-words-pondering = elmélkedik
doing-words-waffling = süketel
doing-words-spilling-tea = pletykál
doing-words-ranting = dohog
doing-words-cooking = kotyvaszt
doing-words-scheming = ármánykodik
doing-words-strongly-debating = hevesen vitázik
doing-words-daydreaming = álmodozik
doing-words-overthinking = túlagyal
doing-words-typing-with-paws = mancsal gépel
doing-own-hint = bosszút forral
doing-preview-recording = Hangüzenetet vesz fel...
doing-preview-file = Fájlt küld...
doing-preview-image = Képet küld...
doing-preview-video = Videót küld...
doing-preview-audio = Hangfájlt küld...
doing-preview-voice = Hangüzenetet küld...

hidden-blocked = Letiltott üzenet

hidden-unauthorized = Jogosulatlan üzenet

hidden-no-send = Olyan helyre írt, ahová nem írhat

hidden-timed-out = Felfüggesztés alatt küldte

hidden-blocked-run = { $count ->
    [one] { $count } letiltott üzenet
   *[other] { $count } letiltott üzenet
}

hidden-hide = { $what } · Elrejtés

system-left = <b>{ $name }</b> kilépett

system-joined = <b>{ $name }</b> belépett

system-joined-via = <b>{ $name }</b> belépett · Meghívó: { $link }

system-removed = <b>{ $name }</b> el lett távolítva

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> megváltoztatta a háttérképet
   *[other] <b>{ $name }</b> { $count } alkalommal megváltoztatta a háttérképet
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> eltávolította a háttérképet
   *[other] <b>{ $name }</b> { $count } alkalommal eltávolította a háttérképet
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> módosította a kitűzött üzeneteket
   *[other] <b>{ $name }</b> { $count } alkalommal módosította a kitűzött üzeneteket
}
system-hide-title = { $count ->
    [one] Elrejted ezt a rendszerüzenetet?
   *[other] Elrejtesz { $count } rendszerüzenetet?
}
system-hide-text = { $count ->
    [one] Ezzel a közösségben mindenki elől végleg elrejted ezt a rendszerüzenetet. Ez nem vonható vissza.
   *[other] Ezzel a közösségben mindenki elől végleg elrejted ezeket a rendszerüzeneteket. Ez nem vonható vissza.
}

system-timer-set = <b>{ $name }</b> beállította az önmegsemmisítő időzítőt: { $duration }

system-timer-off = <b>{ $name }</b> kikapcsolta az önmegsemmisítő időzítőt

system-via-tip = Meghívólink – { $name }

compose-lock-blocked = Oldd fel a letiltást, ha írni szeretnél neki

compose-lock-dissolved = Ez a közösség megszűnt.

compose-lock-no-permission = Ebbe a csatornába nem írhatsz

compose-lock-key-pending = Már úton van a kulcs, amellyel ide írhatsz

compose-lock-timed-out = Fel vagy függesztve eddig: { $until }

chat-end-blocked = Letiltva: nem kapsz tőle új üzeneteket

chat-end-dissolved = A tulajdonos megszüntette ezt a közösséget.

chat-end-dissolved-named = A tulajdonos megszüntette ezt a közösséget: { $name }.

wallpaper-remove-title = Eltávolítod a háttérképet?

wallpaper-remove-text = Eltávolítja a háttérképet, és visszaállítja az alapértelmezett témát. A változás a beszélgetőpartnerednél és a többi eszközödön is megjelenik.

wallpaper-uploading = Feltöltés…

wallpaper-uploading-percent = Feltöltés… { $percent }%

block-user-title = Felhasználó letiltása

block-user-text = Biztosan letiltod ezt a felhasználót? Többé nem kapsz tőle közvetlen üzenetet.

chat-notify-failed = Értesítési beállítások

chat-mute-failed = Némítás

unread-jump-syncing = Szinkronizálás…

unread-jump-syncing-percent = Szinkronizálás… { $percent }%

unread-jump-unreachable = Nem sikerült eljutni az első olvasatlan üzenetig.

emoji-unavailable-title = Az emoji nem érhető el

emoji-unavailable-text = Nem sikerült betölteni ezt az emojit (lehet, hogy a tárhelye nem érhető el, vagy a fájlt törölték).

emoji-unavailable-why = Nem sikerült betölteni ezt az emojit ({ $why }).

block-user-done = Felhasználó letiltva

unblock-user-done = Letiltás feloldva

unblock-user-title = Letiltás feloldása

unblock-user-text = Biztosan feloldod a letiltását? { $name }

request-accept-failed = Nem sikerült elfogadni

wallpaper-remove-failed = Nem sikerült eltávolítani a háttérképet
self-destruct-share-failed = Nem változott az önmegsemmisítő időzítő
self-destruct-unshared = { $name } legújabb üzenete nem tűnik el magától. Lehet, hogy az alkalmazása még nem osztja meg az időzítőt.

wallpaper-processing = Kép feldolgozása...

wallpaper-bad-image = Ez a kép nem használható

wallpaper-edit-mode = A szerkesztési mód be van kapcsolva.

wallpaper-static-title = Csak állókép lehet

wallpaper-static-text = A Vector háttérképei nem mozognak, ezért a képed első képkockáját használjuk.

wallpaper-hidden-title = Háttérkép

wallpaper-hidden-text = A háttérképed be van állítva. Hogy lásd is, kapcsold be itt: <b>Beállítások → Megjelenítés → Háttérkép</b>.

wallpaper-not-sent = Nem sikerült elküldeni a háttérképet

chat-notes = Jegyzetek

chat-notes-subtitle = Titkosított jegyzetek magadnak

chat-call = Hívás

chat-options = Csevegési beállítások

chat-menu-self-destruct = Önmegsemmisítő időzítő

chat-menu-auto-translate = Automatikus fordítás

chat-menu-edit-channel = Csatorna szerkesztése

chat-menu-wallpaper-change = Háttérkép módosítása

chat-menu-wallpaper-remove = Háttérkép eltávolítása

self-destruct-permanent = Végleges

self-destruct-channel = Csatorna időzítője ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } év
   *[other] { $count } év
}

self-destruct-weeks = { $count ->
    [one] { $count } hét
   *[other] { $count } hét
}

self-destruct-days = { $count ->
    [one] { $count } nap
   *[other] { $count } nap
}

self-destruct-hours = { $count ->
    [one] { $count } óra
   *[other] { $count } óra
}

self-destruct-minutes = { $count ->
    [one] { $count } perc
   *[other] { $count } perc
}

self-destruct-seconds = { $count ->
    [one] { $count } másodperc
   *[other] { $count } másodperc
}

chat-timeline = Üzenetek

day-divider = <b>{ $day }</b>, { $time }

history-loading = Régebbi üzenetek betöltése…

history-failed = Nem sikerült betölteni a régebbi üzeneteket

history-retry = Újra

chat-unread-divider = Új

chat-start-channel-title = Üdv itt: #{ $name }

chat-start-channel = Itt kezdődik a csatorna.

chat-start-channel-alone = Itt kezdődik a csatorna, köszönj be! 👋

chat-start-limited = Itt kezdődnek az előzményeid.

chat-start-notes = Itt kezdődnek a jegyzeteid.

chat-start-dm = Itt kezdődik a beszélgetésetek.

unread-jump-lots = Rengeteg olvasatlan üzenet van. Betöltsük a többit is?

unread-jump-count = { NUMBER($count) }+ új üzenet

request-title = Üzenetkérés

request-load-pictures = Fogadd el, hogy betöltődjön a profil és a média

request-load = Fogadd el, hogy betöltődjön a média

request-block = Letiltás

request-accept = Elfogadás

emoji-why-cancelled = Megszakítva

emoji-why-not-found = Nem található

emoji-why-invalid = Érvénytelen kép

emoji-why-too-large = A kép túl nagy

emoji-why-no-cache = Nincs gyorsítótármappa

emoji-why-bad-url = Érvénytelen emoji-URL

emoji-why-integrity = A kép sérült vagy módosult

wallpaper-blur = Elmosás

wallpaper-brightness = Fényerő

react-by-1 = { $a } reakciója

react-by-2 = { $a } és { $b } reakciója

react-by-3 = { $a }, { $b } és { $c } reakciója

react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } és még { $count } ember reakciója
   *[other] { $a }, { $b }, { $c } és még { $count } ember reakciója
}

react-details = Részletek: jobb kattintás

jump-present = Ugrás a legújabbra

jump-new = { $count ->
    [one] { $count } új üzenet
   *[other] { $count } új üzenet
}

jump-new-many = 99+ új üzenet

share-choose-chat = Válaszd ki, melyik csevegésbe továbbítod
