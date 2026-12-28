### tl: machine-drafted, awaiting review by native speakers.

day-today = Ngayon
day-yesterday = Kahapon

typing-dm = Nagta-type...

typing-group = { $count ->
    [1] Nagta-type si { $first }...
    [2] Nagta-type sina { $first } at { $second }...
    [3] Nagta-type sina { $first }, { $second }, at { $third }...
   *[other] Maraming nagta-type...
}

typing-strip = { $count ->
    [1] Nagta-type si <b>{ $first }</b>
    [2] Nagta-type sina <b>{ $first }</b> at <b>{ $second }</b>
    [3] Nagta-type sina <b>{ $first }</b>, <b>{ $second }</b> at <b>{ $third }</b>
   *[other] { $count } ang nagta-type
}
doing-recording = Nagre-record ng voice message si <b>{ $name }</b>
doing-recording-short = Nagre-record si <b>{ $name }</b>
doing-sending-file = Nagpapadala ng file si <b>{ $name }</b>
doing-sending-image = Nagpapadala ng picture si <b>{ $name }</b>
doing-sending-video = Nagpapadala ng video si <b>{ $name }</b>
doing-sending-audio = Nagpapadala ng audio file si <b>{ $name }</b>
doing-sending-voice = Nagpapadala ng voice message si <b>{ $name }</b>
doing-and-others = { $said }, { $count ->
    [one] { $count } pa ang nagta-type
   *[other] { $count } pa ang nagta-type
}
doing-as-yapping = Dumadaldal si <b>{ $name }</b>
doing-as-scribing = Kumakatha si <b>{ $name }</b>
doing-as-pondering = Napapaisip si <b>{ $name }</b>
doing-as-waffling = Pasikot-sikot si <b>{ $name }</b>
doing-as-spilling-tea = May chika si <b>{ $name }</b>
doing-as-ranting = Nagra-rant si <b>{ $name }</b>
doing-as-cooking = May niluluto si <b>{ $name }</b>
doing-as-scheming = May binabalak si <b>{ $name }</b>
doing-as-strongly-debating = Todo-debate si <b>{ $name }</b>
doing-as-daydreaming = Nananaginip si <b>{ $name }</b>
doing-as-overthinking = Nag-o-overthink si <b>{ $name }</b>
doing-as-typing-with-paws = Nagpa-paws si <b>{ $name }</b>
doing-words-typing = nagta-type
doing-words-yapping = dumadaldal
doing-words-scribing = kumakatha
doing-words-pondering = napapaisip
doing-words-waffling = pasikot-sikot
doing-words-spilling-tea = may chika
doing-words-ranting = nagra-rant
doing-words-cooking = may niluluto
doing-words-scheming = may binabalak
doing-words-strongly-debating = todo-debate
doing-words-daydreaming = nananaginip
doing-words-overthinking = nag-o-overthink
doing-words-typing-with-paws = nagta-type gamit paws
doing-own-hint = nagpaplano ng ganti
doing-preview-recording = Nagre-record ng voice message...
doing-preview-file = Nagpapadala ng file...
doing-preview-image = Nagpapadala ng picture...
doing-preview-video = Nagpapadala ng video...
doing-preview-audio = Nagpapadala ng audio file...
doing-preview-voice = Nagpapadala ng voice message...

hidden-blocked = Naka-block na mensahe
hidden-unauthorized = Poster na walang pahintulot
hidden-no-send = Nag-post kung saan hindi sila pwedeng magpadala
hidden-timed-out = Ipinadala habang naka-timeout
hidden-blocked-run = { $count ->
    [one] { $count } naka-block na mensahe
   *[other] { $count } na naka-block na mensahe
}
hidden-hide = { $what } · Itago

system-left = Umalis si <b>{ $name }</b>
system-joined = Sumali si <b>{ $name }</b>
system-joined-via = Sumali si <b>{ $name }</b> gamit ang { $link }
system-removed = Inalis si <b>{ $name }</b>
system-wallpaper-changed = { $count ->
    [one] Pinalitan ni <b>{ $name }</b> ang wallpaper
   *[other] Pinalitan ni <b>{ $name }</b> ang wallpaper nang { $count } beses
}
system-wallpaper-removed = { $count ->
    [one] Inalis ni <b>{ $name }</b> ang wallpaper
   *[other] Inalis ni <b>{ $name }</b> ang wallpaper nang { $count } beses
}
system-pins-modified = { $count ->
    [one] Binago ni <b>{ $name }</b> ang mga Pin
   *[other] Binago ni <b>{ $name }</b> ang mga Pin nang { $count } beses
}
system-hide-title = { $count ->
    [one] Itago ang { $count } system message na ito?
   *[other] Itago ang { $count } system message na ito?
}
system-hide-text = { $count ->
    [one] Permanenteng itago ang system message na ito para sa lahat sa komunidad. Hindi na ito mababawi.
   *[other] Permanenteng itago ang mga system message na ito para sa lahat sa komunidad. Hindi na ito mababawi.
}
system-timer-set = Itinakda ni <b>{ $name }</b> ang Self-Destruct Timer sa { $duration }
system-timer-off = Pinatay ni <b>{ $name }</b> ang Self-Destruct Timer
system-via-tip = Invite link ni { $name }

compose-lock-blocked = I-unblock para makapagpadala ng mensahe
compose-lock-dissolved = Binuwag na ang komunidad na ito.
compose-lock-no-permission = Hindi ka pwedeng magpadala ng mensahe sa channel na ito
compose-lock-key-pending = Parating na ang key mo para mag-post dito
compose-lock-timed-out = Naka-timeout ka hanggang { $until }

chat-end-blocked = Naka-block: hindi ka makakatanggap ng mga bagong mensahe mula sa kanila
chat-end-dissolved = Binuwag ng may-ari ang komunidad na ito.
chat-end-dissolved-named = Binuwag ng may-ari ang { $name }.

wallpaper-remove-title = Alisin ang wallpaper?
wallpaper-remove-text = Aalisin nito ang wallpaper at babalik sa default na theme. Magsi-sync ang pagbabagong ito sa contact mo at sa iba mo pang device.
wallpaper-uploading = Ina-upload…
wallpaper-uploading-percent = Ina-upload… { $percent }%

block-user-title = I-block ang User
block-user-text = Sigurado ka bang gusto mong i-block ang user na ito? Hindi ka na makakatanggap ng mga DM mula sa kanila.

chat-notify-failed = Mga Notification Setting
chat-mute-failed = I-mute

unread-jump-syncing = Nagsi-sync…
unread-jump-syncing-percent = Nagsi-sync… { $percent }%
unread-jump-unreachable = Hindi maabot ang unang hindi pa nababasang mensahe.

emoji-unavailable-title = Hindi available ang emoji
emoji-unavailable-text = Hindi ma-load ang emoji na ito (maaaring offline ang host, o inalis ang file).
emoji-unavailable-why = Hindi ma-load ang emoji na ito ({ $why }).

block-user-done = Na-block ang User
unblock-user-done = Na-unblock ang User
unblock-user-title = I-unblock ang User
unblock-user-text = Sigurado ka bang gusto mong i-unblock si { $name }?
request-accept-failed = Hindi natanggap
wallpaper-remove-failed = Hindi naalis ang wallpaper
self-destruct-share-failed = Hindi nabago ang self-destruct timer
self-destruct-unshared = Hindi nakatakdang mawala ang pinakabagong mensahe ni { $name }. Baka hindi pa ibinabahagi ng app niya ang timer.
wallpaper-processing = Pinoproseso ang larawan...
wallpaper-bad-image = Hindi magamit ang larawang iyon
wallpaper-edit-mode = Naka-enable ang Edit Mode.
wallpaper-static-title = Static na wallpaper lang
wallpaper-static-text = Hindi gumagalaw ang mga wallpaper ng Vector. Kinuha namin ang unang frame ng larawan mo para gamitin.
wallpaper-hidden-title = Background Wallpaper
wallpaper-hidden-text = Naitakda na ang wallpaper mo. Kung gusto mo itong makita, paki-enable ang <b>Settings → Display → Background Wallpaper</b>.
wallpaper-not-sent = Hindi naipadala ang wallpaper

chat-notes = Mga Tala
chat-notes-subtitle = Mga Naka-encrypt na Tala para sa Sarili
chat-call = Tumawag
chat-options = Mga Opsyon ng Chat
chat-menu-self-destruct = Self-Destruct Timer
chat-menu-auto-translate = Auto Translate
chat-menu-edit-channel = I-edit ang Channel
chat-menu-wallpaper-change = Palitan ang Wallpaper
chat-menu-wallpaper-remove = Alisin ang Wallpaper

self-destruct-permanent = Permanente
self-destruct-channel = Timer ng Channel ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } Taon
   *[other] { $count } Taon
}
self-destruct-weeks = { $count ->
    [one] { $count } Linggo
   *[other] { $count } Linggo
}
self-destruct-days = { $count ->
    [one] { $count } Araw
   *[other] { $count } Araw
}
self-destruct-hours = { $count ->
    [one] { $count } Oras
   *[other] { $count } Oras
}
self-destruct-minutes = { $count ->
    [one] { $count } Minuto
   *[other] { $count } Minuto
}
self-destruct-seconds = { $count ->
    [one] { $count } Segundo
   *[other] { $count } Segundo
}

chat-timeline = Mga Mensahe
day-divider = <b>{ $day }</b>, { $time }
history-loading = Nilo-load ang mga mas lumang mensahe…
history-failed = Hindi ma-load ang mga mas lumang mensahe
history-retry = Subukan Ulit
chat-unread-divider = Bago
chat-start-channel-title = Welcome sa #{ $name }
chat-start-channel = Ito ang simula ng channel.
chat-start-channel-alone = Ito ang pinakasimula ng channel, mag-hello ka na! 👋
chat-start-limited = Ito ang simula ng history mo.
chat-start-notes = Ito ang simula ng mga tala mo.
chat-start-dm = Ito ang simula ng usapan ninyo.
unread-jump-lots = Maraming hindi pa nababasang history: ituloy ang pag-load?
unread-jump-count = { NUMBER($count) }+ bagong mensahe

request-title = Message request
request-load-pictures = Tanggapin para i-load ang media at profile
request-load = Tanggapin para i-load ang media
request-block = I-block
request-accept = Tanggapin
emoji-why-cancelled = Nakansela
emoji-why-not-found = Hindi mahanap
emoji-why-invalid = Di-wastong larawan
emoji-why-too-large = Masyadong malaki ang larawan
emoji-why-no-cache = Walang cache directory
emoji-why-bad-url = Di-wastong emoji URL
emoji-why-integrity = Hindi pumasa ang larawan sa integrity check
wallpaper-blur = Blur
wallpaper-brightness = Liwanag

react-by-1 = nag-react si { $a }
react-by-2 = nag-react sina { $a } at { $b }
react-by-3 = nag-react sina { $a }, { $b }, at { $c }
react-by-more = { $count ->
    [one] nag-react sina { $a }, { $b }, { $c }, at { $count } pa
   *[other] nag-react sina { $a }, { $b }, { $c }, at { $count } pa
}
react-details = I-right-click para sa detalye

jump-present = Pumunta sa pinakabago
jump-new = { $count ->
    [one] { $count } bagong mensahe
   *[other] { $count } bagong mensahe
}
jump-new-many = 99+ bagong mensahe
share-choose-chat = Pumili ng chat na pagpapadalhan
