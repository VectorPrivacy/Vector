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
   *[other] Többen írnak
}

hidden-blocked = Letiltott üzenet

hidden-unauthorized = Jogosulatlan feladó

hidden-no-send = Olyan helyen posztolt, ahová nem küldhet

hidden-timed-out = Időkorlátozás alatt küldve

hidden-blocked-run = { $count ->
    [one] { $count } letiltott üzenet
   *[other] { $count } letiltott üzenet
}

hidden-hide = { $what } · Elrejtés

system-left = <b>{ $name }</b> kilépett

system-joined = <b>{ $name }</b> csatlakozott

system-joined-via = <b>{ $name }</b> csatlakozott ezen át: { $link }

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
    [one] <b>{ $name }</b> módosította a kitűzötteket
   *[other] <b>{ $name }</b> { $count } alkalommal módosította a kitűzötteket
}

system-timer-set = <b>{ $name }</b> beállította az önmegsemmisítő időzítőt erre: { $duration }

system-timer-off = <b>{ $name }</b> kikapcsolta az önmegsemmisítő időzítőt

system-via-tip = { $name } meghívó linkje

compose-lock-blocked = Oldd fel a tiltást az üzenetküldéshez

compose-lock-dissolved = Ez a közösség fel lett oszlatva.

compose-lock-no-permission = Ebben a csatornában nem küldhetsz üzenetet

compose-lock-key-pending = A posztoláshoz szükséges kulcsod úton van

compose-lock-timed-out = Időkorlátozás alatt vagy eddig: { $until }

chat-end-blocked = Letiltva: nem kapsz új üzeneteket tőle

chat-end-dissolved = Ezt a közösséget a tulajdonos feloszlatta.

chat-end-dissolved-named = A(z) { $name } közösséget a tulajdonos feloszlatta.

wallpaper-remove-title = Eltávolítod a háttérképet?

wallpaper-remove-text = Ez eltávolítja a háttérképet, és visszaáll az alapértelmezett témára. A változás szinkronizálódik a partnereddel és a többi eszközöddel.

wallpaper-uploading = Feltöltés…

wallpaper-uploading-percent = Feltöltés… { $percent }%

block-user-title = Felhasználó letiltása

block-user-text = Biztosan letiltod ezt a felhasználót? Többé nem kapsz tőle közvetlen üzeneteket.

chat-notify-failed = Értesítési beállítások

chat-mute-failed = Némítás

unread-jump-syncing = Szinkronizálás…

unread-jump-syncing-percent = Szinkronizálás… { $percent }%

unread-jump-unreachable = Az első olvasatlan üzenet nem érhető el.

emoji-unavailable-title = Az emoji nem érhető el

emoji-unavailable-text = Ezt az emojit nem sikerült betölteni (a gazda lehet offline, vagy a fájl el lett távolítva).

emoji-unavailable-why = Ezt az emojit nem sikerült betölteni ({ $why }).

block-user-done = Felhasználó letiltva

unblock-user-done = Felhasználó tiltása feloldva

unblock-user-title = Felhasználó tiltásának feloldása

unblock-user-text = Biztosan feloldod { $name } tiltását?

request-accept-failed = Az elfogadás nem sikerült

wallpaper-remove-failed = A háttérkép nem lett eltávolítva

wallpaper-processing = Kép feldolgozása...

wallpaper-bad-image = Ezt a képet nem lehet használni

wallpaper-edit-mode = A szerkesztési mód be van kapcsolva.

wallpaper-static-title = Csak statikus háttérképek

wallpaper-static-text = A Vector háttérképei nem animáltak. A képed első képkockáját használjuk helyette.

wallpaper-hidden-title = Háttérkép

wallpaper-hidden-text = A háttérképed be van állítva. Ha látni szeretnéd, kapcsold be: <b>Beállítások → Megjelenés → Háttérkép</b>.

wallpaper-not-sent = A háttérkép nem lett elküldve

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

history-failed = A régebbi üzeneteket nem sikerült betölteni

history-retry = Újra

chat-unread-divider = Új

chat-start-channel-title = Üdv itt: #{ $name }

chat-start-channel = Ez a csatorna kezdete.

chat-start-channel-alone = Ez a csatorna legeslegeleje, köszönj be! 👋

chat-start-limited = Ez az előzményeid kezdete.

chat-start-notes = Ez a jegyzeteid kezdete.

chat-start-dm = Ez a beszélgetésetek kezdete.

unread-jump-lots = Rengeteg olvasatlan előzmény: folytatod a betöltést?

unread-jump-count = { NUMBER($count) }+ új üzenet

request-title = Üzenetkérés

request-load-pictures = Fogadd el a média és a profil betöltéséhez

request-load = Fogadd el a média betöltéséhez

request-block = Letiltás

request-accept = Elfogadás

emoji-why-cancelled = Megszakítva

emoji-why-not-found = Nem található

emoji-why-invalid = Érvénytelen kép

emoji-why-too-large = A kép túl nagy

emoji-why-no-cache = Nincs gyorsítótár-könyvtár

emoji-why-bad-url = Érvénytelen emoji URL

emoji-why-integrity = A kép nem felelt meg az integritásellenőrzésen

wallpaper-blur = Elmosás

wallpaper-brightness = Fényerő

react-by-1 = reagált: { $a }

react-by-2 = reagált: { $a } és { $b }

react-by-3 = reagált: { $a }, { $b } és { $c }

react-by-more = { $count ->
    [one] reagált: { $a }, { $b }, { $c } és { $count } másik
   *[other] reagált: { $a }, { $b }, { $c } és { $count } másik
}

react-details = Jobb kattintás a részletekhez

jump-present = Ugrás a legújabbra

jump-new = { $count ->
    [one] { $count } új üzenet
   *[other] { $count } új üzenet
}

jump-new-many = 99+ új üzenet

share-choose-chat = Válaszd ki a csevegést, ahová továbbítod
