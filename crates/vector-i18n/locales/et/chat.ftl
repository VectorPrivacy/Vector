### et: machine-drafted, awaiting review by native speakers.

day-today = Täna

day-yesterday = Eile

typing-dm = Kirjutab…

typing-group = { $count ->
    [1] { $first } kirjutab…
    [2] { $first } ja { $second } kirjutavad…
    [3] { $first }, { $second } ja { $third } kirjutavad…
   *[other] Mitu inimest kirjutab…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> kirjutab
    [2] <b>{ $first }</b> ja <b>{ $second }</b> kirjutavad
    [3] <b>{ $first }</b>, <b>{ $second }</b> ja <b>{ $third }</b> kirjutavad
   *[other] { $count } inimest kirjutavad
}
doing-recording = <b>{ $name }</b> salvestab häälsõnumit
doing-recording-short = <b>{ $name }</b> salvestab
doing-sending-file = <b>{ $name }</b> saadab faili
doing-sending-image = <b>{ $name }</b> saadab pilti
doing-sending-video = <b>{ $name }</b> saadab videot
doing-sending-audio = <b>{ $name }</b> saadab helifaili
doing-sending-voice = <b>{ $name }</b> saadab häälsõnumit
doing-and-others = { $said }, { $count ->
    [one] veel { $count } kirjutab
   *[other] veel { $count } kirjutavad
}
doing-as-yapping = <b>{ $name }</b> lobiseb
doing-as-scribing = <b>{ $name }</b> kritseldab
doing-as-pondering = <b>{ $name }</b> mõtiskleb
doing-as-waffling = <b>{ $name }</b> heietab
doing-as-spilling-tea = <b>{ $name }</b> jagab kuulujutte
doing-as-ranting = <b>{ $name }</b> vahutab
doing-as-cooking = <b>{ $name }</b> keedab midagi
doing-as-scheming = <b>{ $name }</b> sepitseb
doing-as-strongly-debating = <b>{ $name }</b> vaidleb tuliselt
doing-as-daydreaming = <b>{ $name }</b> unistab
doing-as-overthinking = <b>{ $name }</b> mõtleb üle
doing-as-typing-with-paws = <b>{ $name }</b> trükib käppadega
doing-words-typing = kirjutab
doing-words-yapping = lobiseb
doing-words-scribing = kritseldab
doing-words-pondering = mõtiskleb
doing-words-waffling = heietab
doing-words-spilling-tea = jagab kuulujutte
doing-words-ranting = vahutab
doing-words-cooking = keedab midagi
doing-words-scheming = sepitseb
doing-words-strongly-debating = vaidleb tuliselt
doing-words-daydreaming = unistab
doing-words-overthinking = mõtleb üle
doing-words-typing-with-paws = trükib käppadega
doing-own-hint = haub kättemaksu
doing-preview-recording = Salvestab häälsõnumit...
doing-preview-file = Saadab faili...
doing-preview-image = Saadab pilti...
doing-preview-video = Saadab videot...
doing-preview-audio = Saadab helifaili...
doing-preview-voice = Saadab häälsõnumit...

hidden-blocked = Blokeeritud kasutaja sõnum

hidden-unauthorized = Saatjal polnud kirjutamisõigust

hidden-no-send = Saatjal pole siin kirjutamisõigust

hidden-timed-out = Saadetud ajutise vaigistuse ajal

hidden-blocked-run = { $count ->
    [one] { $count } sõnum blokeeritud kasutajalt
   *[other] { $count } sõnumit blokeeritud kasutajalt
}

hidden-hide = { $what } · Peida

system-left = <b>{ $name }</b> lahkus

system-joined = <b>{ $name }</b> liitus

system-joined-via = <b>{ $name }</b> liitus lingi { $link } kaudu

system-removed = <b>{ $name }</b> eemaldati

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> muutis taustapilti
   *[other] <b>{ $name }</b> muutis taustapilti { $count } korda
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> eemaldas taustapildi
   *[other] <b>{ $name }</b> eemaldas taustapildi { $count } korda
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> muutis kinnitatud sõnumeid
   *[other] <b>{ $name }</b> muutis kinnitatud sõnumeid { $count } korda
}

system-hide-title = { $count ->
    [one] Kas peita see süsteemiteade?
   *[other] Kas peita need { $count } süsteemiteadet?
}

system-hide-text = { $count ->
    [one] See süsteemiteade peidetakse jäädavalt kõigi kogukonna liikmete eest. Seda ei saa tagasi võtta.
   *[other] Need süsteemiteated peidetakse jäädavalt kõigi kogukonna liikmete eest. Seda ei saa tagasi võtta.
}

system-timer-set = <b>{ $name }</b> määras sõnumite kadumise taimeri: { $duration }

system-timer-off = <b>{ $name }</b> lülitas sõnumite kadumise taimeri välja

system-via-tip = Kasutaja { $name } kutselink

compose-lock-blocked = Sõnumite saatmiseks eemalda blokeering

compose-lock-dissolved = See kogukond on laiali saadetud.

compose-lock-no-permission = Sul pole õigust siia kanalisse kirjutada

compose-lock-key-pending = Võti, millega siia kirjutada saad, on teel

compose-lock-timed-out = Oled ajutiselt vaigistatud (kuni { $until })

chat-end-blocked = Blokeeritud: uusi sõnumeid sa temalt ei saa

chat-end-dissolved = Omanik saatis selle kogukonna laiali.

chat-end-dissolved-named = Omanik saatis laiali kogukonna { $name }.

wallpaper-remove-title = Kas eemaldada taustapilt?

wallpaper-remove-text = Taustapilt eemaldatakse ja asemele tuleb vaiketeema. Muudatus jõuab ka vestluskaaslaseni ja sinu teistesse seadmetesse.

wallpaper-uploading = Üleslaadimine…

wallpaper-uploading-percent = Üleslaadimine… { $percent }%

block-user-title = Blokeeri kasutaja

block-user-text = Kas soovid kindlasti selle kasutaja blokeerida? Sa ei saa temalt enam privaatsõnumeid.

chat-notify-failed = Teavituste seaded

chat-mute-failed = Vaigista

unread-jump-syncing = Sünkroonimine…

unread-jump-syncing-percent = Sünkroonimine… { $percent }%

unread-jump-unreachable = Esimese lugemata sõnumini ei õnnestunud jõuda.

emoji-unavailable-title = Emoji pole saadaval

emoji-unavailable-text = Seda emojit ei õnnestunud laadida (server võib olla maas või on fail eemaldatud).

emoji-unavailable-why = Seda emojit ei õnnestunud laadida ({ $why }).

block-user-done = Kasutaja blokeeritud

unblock-user-done = Blokeering eemaldatud

unblock-user-title = Eemalda blokeering

unblock-user-text = Kas soovid kindlasti eemaldada kasutaja { $name } blokeeringu?

request-accept-failed = Vastuvõtmine ebaõnnestus

wallpaper-remove-failed = Taustapilti ei eemaldatud

wallpaper-processing = Pildi töötlemine…

wallpaper-bad-image = Seda pilti ei saanud kasutada

wallpaper-edit-mode = Muutmisrežiim on sees.

wallpaper-static-title = Ainult liikumatud taustapildid

wallpaper-static-text = Vectori taustapildid ei liigu. Kasutasime selle asemel sinu pildi esimest kaadrit.

wallpaper-hidden-title = Vestluse taust

wallpaper-hidden-text = Taustapilt on määratud. Kui soovid seda ka ise näha, lülita sisse <b>Seaded → Välimus → Vestluse taust</b>.

wallpaper-not-sent = Taustapilti ei saadetud

chat-notes = Märkmed

chat-notes-subtitle = Krüptitud märkmed iseendale

chat-call = Helista

chat-options = Vestluse valikud

chat-menu-self-destruct = Sõnumite kadumise taimer

chat-menu-auto-translate = Automaatne tõlge

chat-menu-edit-channel = Muuda kanalit

chat-menu-wallpaper-change = Muuda taustapilti

chat-menu-wallpaper-remove = Eemalda taustapilt

self-destruct-permanent = Jäävad alles

self-destruct-channel = Kanali taimer ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } aasta
   *[other] { $count } aastat
}

self-destruct-weeks = { $count ->
    [one] { $count } nädal
   *[other] { $count } nädalat
}

self-destruct-days = { $count ->
    [one] { $count } päev
   *[other] { $count } päeva
}

self-destruct-hours = { $count ->
    [one] { $count } tund
   *[other] { $count } tundi
}

self-destruct-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutit
}

self-destruct-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekundit
}

chat-timeline = Sõnumid

day-divider = <b>{ $day }</b>, { $time }

history-loading = Vanemate sõnumite laadimine…

history-failed = Vanemaid sõnumeid ei õnnestunud laadida

history-retry = Proovi uuesti

chat-unread-divider = Uued

chat-start-channel-title = Tere tulemast kanalisse #{ $name }!

chat-start-channel = Siit algab see kanal.

chat-start-channel-alone = Siit saab see kanal alguse. Ütle tere! 👋

chat-start-limited = Siit algab sinu ajalugu.

chat-start-notes = Siit algavad sinu märkmed.

chat-start-dm = Siit algab teie vestlus.

unread-jump-lots = Lugemata sõnumeid on palju. Kas laadida edasi?

unread-jump-count = { NUMBER($count) }+ uut sõnumit

request-title = Sõnumitaotlus

request-load-pictures = Meedia ja profiili nägemiseks võta taotlus vastu

request-load = Meedia nägemiseks võta taotlus vastu

request-block = Blokeeri

request-accept = Võta vastu

emoji-why-cancelled = Tühistatud

emoji-why-not-found = Ei leitud

emoji-why-invalid = Vigane pilt

emoji-why-too-large = Pilt on liiga suur

emoji-why-no-cache = Vahemälu kausta pole

emoji-why-bad-url = Vigane emoji URL

emoji-why-integrity = Pilt ei läbinud terviklikkuse kontrolli

wallpaper-blur = Hägusus

wallpaper-brightness = Heledus

react-by-1 = reageeris { $a }

react-by-2 = reageerisid { $a } ja { $b }

react-by-3 = reageerisid { $a }, { $b } ja { $c }

react-by-more = { $count ->
    [one] reageerisid { $a }, { $b }, { $c } ja veel { $count } inimene
   *[other] reageerisid { $a }, { $b }, { $c } ja veel { $count } inimest
}

react-details = Üksikasjade nägemiseks tee paremklõps

jump-present = Mine uusimate juurde

jump-new = { $count ->
    [one] { $count } uus sõnum
   *[other] { $count } uut sõnumit
}

jump-new-many = 99+ uut sõnumit

share-choose-chat = Vali vestlus, kuhu edastada
self-destruct-share-failed = Sõnumite kadumise taimer jäi muutmata
self-destruct-unshared = Kasutaja { $name } uusim sõnum pole seatud kaduma. Võimalik, et tema rakendus ei jaga veel taimerit.
