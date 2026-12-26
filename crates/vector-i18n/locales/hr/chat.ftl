### Vectorov britanski engleski, jedini jezik ugrađen u aplikaciju. Svi ostali jezici
### preslikavaju ove datoteke.

## Razdjelnici datuma u vremenskoj crti poruka

day-today = Danas
day-yesterday = Jučer

## Tipkanje

typing-dm = Piše...

typing-group = { $count ->
    [1] { $first } piše...
    [2] { $first } i { $second } pišu...
    [3] { $first }, { $second } i { $third } pišu...
   *[other] Nekoliko ljudi piše...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> piše
    [2] <b>{ $first }</b> i <b>{ $second }</b> pišu
    [3] <b>{ $first }</b>, <b>{ $second }</b> i <b>{ $third }</b> pišu
   *[other] Nekoliko ljudi piše
}

## Poruke prikazane sažeto, na gumbu koji ih otkriva

hidden-blocked = Blokirana poruka
hidden-unauthorized = Neovlašteni pošiljatelj
hidden-no-send = Objavljeno gdje ne mogu slati
hidden-timed-out = Poslano dok je bio privremeno utišan
hidden-blocked-run = { $count ->
    [one] { $count } blokirana poruka
    [few] { $count } blokirane poruke
   *[other] { $count } blokiranih poruka
}
hidden-hide = { $what } · Sakrij

## Događaji članstva i chata, kao retci u vremenskoj crti

system-left = <b>{ $name }</b> je otišao
system-joined = <b>{ $name }</b> se pridružio
system-joined-via = <b>{ $name }</b> se pridružio putem { $link }
system-removed = <b>{ $name }</b> je uklonjen
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> je promijenio pozadinu
   *[other] <b>{ $name }</b> je promijenio pozadinu { $count } puta
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> je uklonio pozadinu
   *[other] <b>{ $name }</b> je uklonio pozadinu { $count } puta
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> je promijenio prikvačene poruke
   *[other] <b>{ $name }</b> je promijenio prikvačene poruke { $count } puta
}
system-timer-set = <b>{ $name }</b> je postavio Timer samouništenja na { $duration }
system-timer-off = <b>{ $name }</b> je isključio Timer samouništenja
system-via-tip = Poveznica za pozivnicu korisnika { $name }

## Zašto polje za pisanje ne može slati, prikazano kao rezervirani tekst

compose-lock-blocked = Odblokiraj za slanje poruka
compose-lock-dissolved = Ova zajednica je raspuštena.
compose-lock-no-permission = Ne možeš slati poruke u ovom kanalu
compose-lock-key-pending = Tvoj ključ za objavljivanje ovdje je na putu
compose-lock-timed-out = Privremeno si utišan do { $until }

## Što zatvara vremensku crtu

chat-end-blocked = Blokirano: nećeš primati nove poruke od njih
chat-end-dissolved = Vlasnik je raspustio ovu zajednicu.
chat-end-dissolved-named = Vlasnik je raspustio zajednicu { $name }.

## Pozadina chata

wallpaper-remove-title = Ukloniti pozadinu?
wallpaper-remove-text = Ovo će ukloniti pozadinu i vratiti zadanu temu. Ova promjena sinkronizira se s tvojim kontaktom i tvojim drugim uređajima.
wallpaper-uploading = Prijenos…
wallpaper-uploading-percent = Prijenos… { $percent }%

## Blokiranje nekoga iz chata

block-user-title = Blokiraj korisnika
block-user-text = Jesi li siguran da želiš blokirati ovog korisnika? Više nećeš primati izravne poruke od njega.

## Naslovi skočnog prozora kad se postavka obavijesti nije mogla spremiti

chat-notify-failed = Postavke obavijesti
chat-mute-failed = Utišavanje

## Skok na prvu nepročitanu poruku

unread-jump-syncing = Sinkronizacija…
unread-jump-syncing-percent = Sinkronizacija… { $percent }%
unread-jump-unreachable = Prva nepročitana poruka nije dostupna.

## Prilagođeni emoji koji se nije učitao, nakon klika na njega

emoji-unavailable-title = Emoji nije dostupan
emoji-unavailable-text = Ovaj emoji se nije mogao učitati (poslužitelj je možda izvan mreže ili je datoteka uklonjena).
emoji-unavailable-why = Ovaj emoji se nije mogao učitati ({ $why }).

## Blokiranje i odblokiranje: obavijest nakon što je gotovo

block-user-done = Korisnik blokiran
unblock-user-done = Korisnik odblokiran
unblock-user-title = Odblokiraj korisnika
unblock-user-text = Jesi li siguran da želiš odblokirati { $name }?
request-accept-failed = Prihvaćanje nije uspjelo
wallpaper-remove-failed = Pozadina nije uklonjena
wallpaper-processing = Obrada slike...
wallpaper-bad-image = Ta se slika ne može koristiti
wallpaper-edit-mode = Način uređivanja je uključen.
wallpaper-static-title = Samo statične pozadine
wallpaper-static-text = Vectorove pozadine nisu animirane. Umjesto toga uzeli smo prvi kadar tvoje slike.
wallpaper-hidden-title = Pozadinska slika
wallpaper-hidden-text = Tvoja pozadina je postavljena. Ako je želiš vidjeti, uključi <b>Postavke → Prikaz → Pozadinska slika</b>.
wallpaper-not-sent = Pozadina nije poslana

## Zaglavlje chata

chat-notes = Bilješke
chat-notes-subtitle = Šifrirane bilješke za sebe
chat-call = Poziv
chat-options = Opcije chata
chat-menu-self-destruct = Timer samouništenja
chat-menu-auto-translate = Automatski prijevod
chat-menu-edit-channel = Uredi kanal
chat-menu-wallpaper-change = Promijeni pozadinu
chat-menu-wallpaper-remove = Ukloni pozadinu

## Koliko dugo nove poruke traju, u izborniku Timera samouništenja

self-destruct-permanent = Trajno
self-destruct-channel = Timer kanala ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } godina
    [few] { $count } godine
   *[other] { $count } godina
}
self-destruct-weeks = { $count ->
    [one] { $count } tjedan
    [few] { $count } tjedna
   *[other] { $count } tjedana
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

## Vremenska crta

chat-timeline = Poruke
day-divider = <b>{ $day }</b>, { $time }
history-loading = Učitavanje starijih poruka…
history-failed = Starije poruke nisu se mogle učitati
history-retry = Pokušaj ponovo
chat-unread-divider = Novo
chat-start-channel-title = Dobro došao u #{ $name }
chat-start-channel = Ovo je početak kanala.
chat-start-channel-alone = Ovo je sam početak kanala, pozdravi! 👋
chat-start-limited = Ovo je početak tvoje povijesti.
chat-start-notes = Ovo je početak tvojih bilješki.
chat-start-dm = Ovo je početak tvog razgovora.
unread-jump-lots = Mnogo nepročitane povijesti: nastaviti učitavati?
unread-jump-count = { NUMBER($count) }+ novih poruka

## Zahtjev za poruku, iznad polja za pisanje

request-title = Zahtjev za poruku
request-load-pictures = Prihvati da učitaš medije i profil
request-load = Prihvati da učitaš medije
request-block = Blokiraj
request-accept = Prihvati
emoji-why-cancelled = Otkazano
emoji-why-not-found = Nije pronađeno
emoji-why-invalid = Neispravna slika
emoji-why-too-large = Slika je prevelika
emoji-why-no-cache = Nema mape predmemorije
emoji-why-bad-url = Neispravan URL emojija
emoji-why-integrity = Slika nije prošla provjeru cjelovitosti
wallpaper-blur = Zamućenje
wallpaper-brightness = Svjetlina

## Tko je reagirao, pri prelasku preko reakcije

react-by-1 = reagirao: { $a }
react-by-2 = reagirali: { $a } i { $b }
react-by-3 = reagirali: { $a }, { $b } i { $c }
react-by-more = { $count ->
    [one] reagirali: { $a }, { $b }, { $c } i još { $count }
   *[other] reagirali: { $a }, { $b }, { $c } i još { $count }
}
react-details = Desni klik za pojedinosti

## Gumb natrag na najnoviju poruku

jump-present = Skoči na najnovije
jump-new = { $count ->
    [one] { $count } nova poruka
    [few] { $count } nove poruke
   *[other] { $count } novih poruka
}
jump-new-many = 99+ novih poruka
share-choose-chat = Odaberi chat u koji želiš proslijediti
