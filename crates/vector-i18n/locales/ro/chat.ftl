### ro: machine-drafted, awaiting review by native speakers.

day-today = Azi

day-yesterday = Ieri

typing-dm = Scrie...

typing-group = { $count ->
    [1] { $first } scrie...
    [2] { $first } și { $second } scriu...
    [3] { $first }, { $second } și { $third } scriu...
   *[other] Mai multe persoane scriu...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> scrie
    [2] <b>{ $first }</b> și <b>{ $second }</b> scriu
    [3] <b>{ $first }</b>, <b>{ $second }</b> și <b>{ $third }</b> scriu
   *[other] Mai multe persoane scriu
}

hidden-blocked = Mesaj blocat

hidden-unauthorized = Autor neautorizat

hidden-no-send = Postat unde nu pot trimite

hidden-timed-out = Trimis în timpul suspendării temporare

hidden-blocked-run = { $count ->
    [one] { $count } mesaj blocat
    [few] { $count } mesaje blocate
   *[other] { $count } de mesaje blocate
}

hidden-hide = { $what } · Ascunde

system-left = <b>{ $name }</b> a plecat

system-joined = <b>{ $name }</b> s-a alăturat

system-joined-via = <b>{ $name }</b> s-a alăturat prin { $link }

system-removed = <b>{ $name }</b> a fost eliminat

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> a schimbat fundalul
    [few] <b>{ $name }</b> a schimbat fundalul de { $count } ori
   *[other] <b>{ $name }</b> a schimbat fundalul de { $count } de ori
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> a eliminat fundalul
    [few] <b>{ $name }</b> a eliminat fundalul de { $count } ori
   *[other] <b>{ $name }</b> a eliminat fundalul de { $count } de ori
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> a modificat mesajele fixate
    [few] <b>{ $name }</b> a modificat mesajele fixate de { $count } ori
   *[other] <b>{ $name }</b> a modificat mesajele fixate de { $count } de ori
}

system-timer-set = <b>{ $name }</b> a setat cronometrul de autodestrugere la { $duration }

system-timer-off = <b>{ $name }</b> a oprit cronometrul de autodestrugere

system-via-tip = Linkul de invitație al lui { $name }

compose-lock-blocked = Deblochează pentru a trimite mesaje

compose-lock-dissolved = Această comunitate a fost desființată.

compose-lock-no-permission = Nu poți trimite mesaje în acest canal

compose-lock-key-pending = Cheia ta pentru a posta aici este pe drum

compose-lock-timed-out = Ești suspendat temporar până la { $until }

chat-end-blocked = Blocat: nu vei primi mesaje noi de la această persoană

chat-end-dissolved = Această comunitate a fost desființată de proprietar.

chat-end-dissolved-named = { $name } a fost desființată de proprietar.

wallpaper-remove-title = Elimini fundalul?

wallpaper-remove-text = Fundalul va fi eliminat și se revine la tema implicită. Această modificare se sincronizează cu contactul tău și cu celelalte dispozitive.

wallpaper-uploading = Se încarcă…

wallpaper-uploading-percent = Se încarcă… { $percent }%

block-user-title = Blochează utilizatorul

block-user-text = Sigur vrei să blochezi acest utilizator? Nu vei mai primi mesaje directe de la el.

chat-notify-failed = Setări de notificări

chat-mute-failed = Fără sunet

unread-jump-syncing = Se sincronizează…

unread-jump-syncing-percent = Se sincronizează… { $percent }%

unread-jump-unreachable = Primul mesaj necitit nu a putut fi atins.

emoji-unavailable-title = Emoji indisponibil

emoji-unavailable-text = Acest emoji nu a putut fi încărcat (gazda poate fi offline sau fișierul a fost eliminat).

emoji-unavailable-why = Acest emoji nu a putut fi încărcat ({ $why }).

block-user-done = Utilizator blocat

unblock-user-done = Utilizator deblocat

unblock-user-title = Deblochează utilizatorul

unblock-user-text = Sigur vrei să deblochezi { $name }?

request-accept-failed = Acceptarea a eșuat

wallpaper-remove-failed = Fundalul nu a fost eliminat

wallpaper-processing = Se procesează imaginea...

wallpaper-bad-image = Imaginea nu a putut fi folosită

wallpaper-edit-mode = Modul de editare este activat.

wallpaper-static-title = Doar fundaluri statice

wallpaper-static-text = Fundalurile Vector nu sunt animate. Am luat primul cadru al imaginii tale și l-am folosit în loc.

wallpaper-hidden-title = Fundal

wallpaper-hidden-text = Fundalul tău este setat. Dacă vrei să-l vezi, activează <b>Setări → Afișare → Imagine de fundal</b>.

wallpaper-not-sent = Fundalul nu a fost trimis

chat-notes = Note

chat-notes-subtitle = Note criptate pentru tine

chat-call = Apel

chat-options = Opțiuni conversație

chat-menu-self-destruct = Cronometru de autodestrugere

chat-menu-auto-translate = Traducere automată

chat-menu-edit-channel = Editează canalul

chat-menu-wallpaper-change = Schimbă fundalul

chat-menu-wallpaper-remove = Elimină fundalul

self-destruct-permanent = Permanent

self-destruct-channel = Cronometrul canalului ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } an
    [few] { $count } ani
   *[other] { $count } de ani
}

self-destruct-weeks = { $count ->
    [one] { $count } săptămână
    [few] { $count } săptămâni
   *[other] { $count } de săptămâni
}

self-destruct-days = { $count ->
    [one] { $count } zi
    [few] { $count } zile
   *[other] { $count } de zile
}

self-destruct-hours = { $count ->
    [one] { $count } oră
    [few] { $count } ore
   *[other] { $count } de ore
}

self-destruct-minutes = { $count ->
    [one] { $count } minut
    [few] { $count } minute
   *[other] { $count } de minute
}

self-destruct-seconds = { $count ->
    [one] { $count } secundă
    [few] { $count } secunde
   *[other] { $count } de secunde
}

chat-timeline = Mesaje

day-divider = <b>{ $day }</b>, { $time }

history-loading = Se încarcă mesajele mai vechi…

history-failed = Mesajele mai vechi nu au putut fi încărcate

history-retry = Reîncearcă

chat-unread-divider = Nou

chat-start-channel-title = Bun venit în #{ $name }

chat-start-channel = Acesta este începutul canalului.

chat-start-channel-alone = Acesta este chiar începutul canalului, spune salut! 👋

chat-start-limited = Acesta este începutul istoricului tău.

chat-start-notes = Acesta este începutul notelor tale.

chat-start-dm = Acesta este începutul conversației tale.

unread-jump-lots = Mult istoric necitit: continui încărcarea?

unread-jump-count = { NUMBER($count) }+ mesaje noi

request-title = Cerere de mesaj

request-load-pictures = Acceptă pentru a încărca media și profilul

request-load = Acceptă pentru a încărca media

request-block = Blochează

request-accept = Acceptă

emoji-why-cancelled = Anulat

emoji-why-not-found = Negăsit

emoji-why-invalid = Imagine nevalidă

emoji-why-too-large = Imagine prea mare

emoji-why-no-cache = Niciun director de cache

emoji-why-bad-url = URL de emoji nevalid

emoji-why-integrity = Imaginea a eșuat la verificarea integrității

wallpaper-blur = Estompare

wallpaper-brightness = Luminozitate

react-by-1 = reacție de la { $a }

react-by-2 = reacție de la { $a } și { $b }

react-by-3 = reacție de la { $a }, { $b } și { $c }

react-by-more = { $count ->
    [one] reacție de la { $a }, { $b }, { $c } și încă { $count }
    [few] reacție de la { $a }, { $b }, { $c } și alți { $count }
   *[other] reacție de la { $a }, { $b }, { $c } și alți { $count }
}

react-details = Clic dreapta pentru detalii

jump-present = Sari la prezent

jump-new = { $count ->
    [one] { $count } mesaj nou
    [few] { $count } mesaje noi
   *[other] { $count } de mesaje noi
}

jump-new-many = 99+ mesaje noi

share-choose-chat = Alege o conversație în care să redirecționezi
