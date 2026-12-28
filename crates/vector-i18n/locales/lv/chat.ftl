### lv: machine-drafted, awaiting review by native speakers.

day-today = Šodien

day-yesterday = Vakar

typing-dm = Raksta…

typing-group = { $count ->
    [1] { $first } raksta…
    [2] { $first } un { $second } raksta…
    [3] { $first }, { $second } un { $third } raksta…
    [zero] Raksta vairāki cilvēki…
    [one] Raksta vairāki cilvēki…
   *[other] Raksta vairāki cilvēki…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> raksta
    [2] <b>{ $first }</b> un <b>{ $second }</b> raksta
    [3] <b>{ $first }</b>, <b>{ $second }</b> un <b>{ $third }</b> raksta
    [zero] Raksta { $count } cilvēku
    [one] Raksta { $count } cilvēks
   *[other] Raksta { $count } cilvēki
}
doing-recording = <b>{ $name }</b> ieraksta balss ziņu
doing-recording-short = <b>{ $name }</b> ieraksta
doing-sending-file = <b>{ $name }</b> sūta failu
doing-sending-image = <b>{ $name }</b> sūta attēlu
doing-sending-video = <b>{ $name }</b> sūta video
doing-sending-audio = <b>{ $name }</b> sūta audio failu
doing-sending-voice = <b>{ $name }</b> sūta balss ziņu
doing-and-others = { $said }, { $count ->
    [zero] vēl { $count } cilvēku raksta
    [one] vēl { $count } cilvēks raksta
   *[other] vēl { $count } cilvēki raksta
}
doing-as-yapping = <b>{ $name }</b> pļāpā
doing-as-scribing = <b>{ $name }</b> skribelē
doing-as-pondering = <b>{ $name }</b> prāto
doing-as-waffling = <b>{ $name }</b> muldina
doing-as-spilling-tea = <b>{ $name }</b> izklāsta tenkas
doing-as-ranting = <b>{ $name }</b> sirdās
doing-as-cooking = <b>{ $name }</b> kaut ko brūvē
doing-as-scheming = <b>{ $name }</b> kaļ plānus
doing-as-strongly-debating = <b>{ $name }</b> kaismīgi strīdas
doing-as-daydreaming = <b>{ $name }</b> sapņo nomodā
doing-as-overthinking = <b>{ $name }</b> pārdomā
doing-as-typing-with-paws = <b>{ $name }</b> raksta ar ķepām
doing-words-typing = raksta
doing-words-yapping = pļāpā
doing-words-scribing = skribelē
doing-words-pondering = prāto
doing-words-waffling = muldina
doing-words-spilling-tea = izklāsta tenkas
doing-words-ranting = sirdās
doing-words-cooking = kaut ko brūvē
doing-words-scheming = kaļ plānus
doing-words-strongly-debating = kaismīgi strīdas
doing-words-daydreaming = sapņo nomodā
doing-words-overthinking = pārdomā
doing-words-typing-with-paws = raksta ar ķepām
doing-own-hint = perina atriebību
doing-preview-recording = Ieraksta balss ziņu...
doing-preview-file = Sūta failu...
doing-preview-image = Sūta attēlu...
doing-preview-video = Sūta video...
doing-preview-audio = Sūta audio failu...
doing-preview-voice = Sūta balss ziņu...

hidden-blocked = Bloķēta ziņa

hidden-unauthorized = Autoram nav atļaujas

hidden-no-send = Rakstīts bez sūtīšanas atļaujas

hidden-timed-out = Sūtīts pagaidu klusuma laikā

hidden-blocked-run = { $count ->
    [zero] { $count } bloķētu ziņu
    [one] { $count } bloķēta ziņa
   *[other] { $count } bloķētas ziņas
}

hidden-hide = { $what } · Paslēpt

system-left = <b>{ $name }</b> aizgāja

system-joined = <b>{ $name }</b> pievienojās

system-joined-via = <b>{ $name }</b> pievienojās ar saiti { $link }

system-removed = Noņemts dalībnieks <b>{ $name }</b>

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> nomainīja čata fonu
    [zero] <b>{ $name }</b> nomainīja čata fonu { $count } reizes
    [one] <b>{ $name }</b> nomainīja čata fonu { $count } reizi
   *[other] <b>{ $name }</b> nomainīja čata fonu { $count } reizes
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> noņēma čata fonu
    [zero] <b>{ $name }</b> noņēma čata fonu { $count } reizes
    [one] <b>{ $name }</b> noņēma čata fonu { $count } reizi
   *[other] <b>{ $name }</b> noņēma čata fonu { $count } reizes
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> mainīja piespraustās ziņas
    [zero] <b>{ $name }</b> mainīja piespraustās ziņas { $count } reizes
    [one] <b>{ $name }</b> mainīja piespraustās ziņas { $count } reizi
   *[other] <b>{ $name }</b> mainīja piespraustās ziņas { $count } reizes
}

system-hide-title = { $count ->
    [1] Paslēpt šo sistēmas ziņu?
    [zero] Paslēpt šīs { $count } sistēmas ziņas?
    [one] Paslēpt šo { $count } sistēmas ziņu?
   *[other] Paslēpt šīs { $count } sistēmas ziņas?
}

system-hide-text = { $count ->
    [1] Šī sistēmas ziņa tiks neatgriezeniski paslēpta visiem kopienā. To nevarēs atsaukt.
    [zero] Šīs sistēmas ziņas tiks neatgriezeniski paslēptas visiem kopienā. To nevarēs atsaukt.
    [one] Šīs sistēmas ziņas tiks neatgriezeniski paslēptas visiem kopienā. To nevarēs atsaukt.
   *[other] Šīs sistēmas ziņas tiks neatgriezeniski paslēptas visiem kopienā. To nevarēs atsaukt.
}

system-timer-set = <b>{ $name }</b> iestatīja ziņu pašiznīcināšanās taimeri: { $duration }

system-timer-off = <b>{ $name }</b> izslēdza ziņu pašiznīcināšanās taimeri

system-via-tip = Ielūguma saite, ko izveidoja { $name }

compose-lock-blocked = Atbloķē, lai sūtītu ziņas

compose-lock-dissolved = Šī kopiena ir likvidēta.

compose-lock-no-permission = Šajā kanālā tu nevari sūtīt ziņas

compose-lock-key-pending = Atslēga, kas vajadzīga, lai šeit rakstītu, vēl ir ceļā

compose-lock-timed-out = Tu nevari rakstīt līdz { $until }

chat-end-blocked = Lietotājs ir bloķēts: jaunas ziņas no viņa nesaņemsi

chat-end-dissolved = Īpašnieks šo kopienu likvidēja.

chat-end-dissolved-named = Īpašnieks likvidēja kopienu { $name }.

wallpaper-remove-title = Noņemt čata fonu?

wallpaper-remove-text = Fons tiks noņemts, un čatam atkal būs noklusējuma izskats. Šī izmaiņa parādīsies arī sarunbiedram un citās tavās ierīcēs.

wallpaper-uploading = Augšupielādē…

wallpaper-uploading-percent = Augšupielādē… { $percent }%

block-user-title = Bloķēt lietotāju

block-user-text = Vai tiešām vēlies bloķēt šo lietotāju? Tu vairs nesaņemsi no viņa privātās ziņas.

chat-notify-failed = Paziņojumu iestatījumi

chat-mute-failed = Apklusināt

unread-jump-syncing = Sinhronizē…

unread-jump-syncing-percent = Sinhronizē… { $percent }%

unread-jump-unreachable = Neizdevās aizkļūt līdz pirmajai nelasītajai ziņai.

emoji-unavailable-title = Emocijzīme nav pieejama

emoji-unavailable-text = Šo emocijzīmi neizdevās ielādēt (iespējams, serveris ir bezsaistē vai fails ir izdzēsts).

emoji-unavailable-why = Šo emocijzīmi neizdevās ielādēt ({ $why }).

block-user-done = Lietotājs bloķēts

unblock-user-done = Lietotājs atbloķēts

unblock-user-title = Atbloķēt lietotāju

unblock-user-text = Vai tiešām vēlies atbloķēt lietotāju { $name }?

request-accept-failed = Neizdevās pieņemt

wallpaper-remove-failed = Neizdevās noņemt čata fonu

wallpaper-processing = Apstrādā attēlu…

wallpaper-bad-image = Šo attēlu neizdevās izmantot

wallpaper-edit-mode = Ir ieslēgts rediģēšanas režīms.

wallpaper-static-title = Tikai nekustīgi foni

wallpaper-static-text = Čata foni nevar būt animēti, tāpēc paņēmām attēla pirmo kadru.

wallpaper-hidden-title = Čata fons

wallpaper-hidden-text = Čata fons ir iestatīts. Lai to redzētu, ieslēdz <b>Iestatījumi → Izskats → Čata fons</b>.

wallpaper-not-sent = Čata fons nav nosūtīts

chat-notes = Piezīmes

chat-notes-subtitle = Šifrētas piezīmes sev

chat-call = Zvanīt

chat-options = Čata opcijas

chat-menu-self-destruct = Ziņu pašiznīcināšanās taimeris

chat-menu-auto-translate = Tulkot automātiski

chat-menu-edit-channel = Rediģēt kanālu

chat-menu-wallpaper-change = Mainīt čata fonu

chat-menu-wallpaper-remove = Noņemt čata fonu

self-destruct-permanent = Bez termiņa

self-destruct-channel = Kanāla taimeris ({ $duration })

self-destruct-years = { $count ->
    [zero] { $count } gadu
    [one] { $count } gads
   *[other] { $count } gadi
}

self-destruct-weeks = { $count ->
    [zero] { $count } nedēļu
    [one] { $count } nedēļa
   *[other] { $count } nedēļas
}

self-destruct-days = { $count ->
    [zero] { $count } dienu
    [one] { $count } diena
   *[other] { $count } dienas
}

self-destruct-hours = { $count ->
    [zero] { $count } stundu
    [one] { $count } stunda
   *[other] { $count } stundas
}

self-destruct-minutes = { $count ->
    [zero] { $count } minūšu
    [one] { $count } minūte
   *[other] { $count } minūtes
}

self-destruct-seconds = { $count ->
    [zero] { $count } sekunžu
    [one] { $count } sekunde
   *[other] { $count } sekundes
}

chat-timeline = Ziņas

day-divider = <b>{ $day }</b>, { $time }

history-loading = Ielādē vecākas ziņas…

history-failed = Neizdevās ielādēt vecākas ziņas

history-retry = Mēģināt vēlreiz

chat-unread-divider = Jaunas

chat-start-channel-title = Laipni lūdzam kanālā #{ $name }

chat-start-channel = Šis ir kanāla sākums.

chat-start-channel-alone = Šis ir pats kanāla sākums – sasveicinies! 👋

chat-start-limited = Šis ir tavas vēstures sākums.

chat-start-notes = Šeit sākas tavas piezīmes.

chat-start-dm = Šeit sākas jūsu saruna.

unread-jump-lots = Nelasītu ziņu ir daudz – turpināt ielādi?

unread-jump-count = Jaunas ziņas: { NUMBER($count) }+

request-title = Ziņas pieprasījums

request-load-pictures = Pieņem, lai ielādētu multividi un profilu

request-load = Pieņem, lai ielādētu multividi

request-block = Bloķēt

request-accept = Pieņemt

emoji-why-cancelled = atcelts

emoji-why-not-found = nav atrasta

emoji-why-invalid = nederīgs attēls

emoji-why-too-large = attēls ir pārāk liels

emoji-why-no-cache = nav kešatmiņas mapes

emoji-why-bad-url = nederīga emocijzīmes adrese

emoji-why-integrity = attēls neizturēja integritātes pārbaudi

wallpaper-blur = Izpludināšana

wallpaper-brightness = Spilgtums

react-by-1 = reaģēja { $a }

react-by-2 = reaģēja { $a } un { $b }

react-by-3 = reaģēja { $a }, { $b } un { $c }

react-by-more = { $count ->
    [zero] reaģēja { $a }, { $b }, { $c } un vēl { $count }
    [one] reaģēja { $a }, { $b }, { $c } un vēl { $count }
   *[other] reaģēja { $a }, { $b }, { $c } un vēl { $count }
}

react-details = Plašāka informācija – ar labo klikšķi

jump-present = Uz jaunākajām ziņām

jump-new = { $count ->
    [zero] { $count } jaunu ziņu
    [one] { $count } jauna ziņa
   *[other] { $count } jaunas ziņas
}

jump-new-many = 99+ jaunas ziņas

share-choose-chat = Izvēlies čatu, uz kuru pārsūtīt
self-destruct-share-failed = Ziņu pašiznīcināšanās taimeris netika mainīts
self-destruct-unshared = Jaunākā ziņa no lietotāja { $name } nav iestatīta izzušanai. Iespējams, šī lietotāja lietotne vēl nekopīgo taimeri.
