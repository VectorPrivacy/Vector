### eo: machine-drafted, awaiting review by native speakers.

day-today = Hodiaŭ

day-yesterday = Hieraŭ

typing-dm = Tajpas…

typing-group = { $count ->
    [1] { $first } tajpas…
    [2] { $first } kaj { $second } tajpas…
    [3] { $first }, { $second } kaj { $third } tajpas…
   *[other] Pluraj personoj tajpas…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> tajpas
    [2] <b>{ $first }</b> kaj <b>{ $second }</b> tajpas
    [3] <b>{ $first }</b>, <b>{ $second }</b> kaj <b>{ $third }</b> tajpas
   *[other] { $count } personoj tajpas
}
doing-recording = <b>{ $name }</b> registras voĉmesaĝon
doing-recording-short = <b>{ $name }</b> registras
doing-sending-file = <b>{ $name }</b> sendas dosieron
doing-sending-image = <b>{ $name }</b> sendas bildon
doing-sending-video = <b>{ $name }</b> sendas videon
doing-sending-audio = <b>{ $name }</b> sendas sondosieron
doing-sending-voice = <b>{ $name }</b> sendas voĉmesaĝon
doing-and-others = { $said }, { $count ->
    [one] { $count } alia tajpas
   *[other] { $count } aliaj tajpas
}
doing-as-yapping = <b>{ $name }</b> babilaĉas
doing-as-scribing = <b>{ $name }</b> plumumas
doing-as-pondering = <b>{ $name }</b> cerbumas
doing-as-waffling = <b>{ $name }</b> galimatias
doing-as-spilling-tea = <b>{ $name }</b> klaĉas
doing-as-ranting = <b>{ $name }</b> tiradas
doing-as-cooking = <b>{ $name }</b> ion kuiras
doing-as-scheming = <b>{ $name }</b> komplotas
doing-as-strongly-debating = <b>{ $name }</b> arde debatas
doing-as-daydreaming = <b>{ $name }</b> revas
doing-as-overthinking = <b>{ $name }</b> troanalizas
doing-as-typing-with-paws = <b>{ $name }</b> tajpas piedete
doing-words-typing = tajpas
doing-words-yapping = babilaĉas
doing-words-scribing = plumumas
doing-words-pondering = cerbumas
doing-words-waffling = galimatias
doing-words-spilling-tea = klaĉas
doing-words-ranting = tiradas
doing-words-cooking = ion kuiras
doing-words-scheming = komplotas
doing-words-strongly-debating = arde debatas
doing-words-daydreaming = revas
doing-words-overthinking = troanalizas
doing-words-typing-with-paws = tajpas piedete
doing-own-hint = planas venĝon
doing-preview-recording = Registrado de voĉmesaĝo…
doing-preview-file = Sendado de dosiero…
doing-preview-image = Sendado de bildo…
doing-preview-video = Sendado de video…
doing-preview-audio = Sendado de sondosiero…
doing-preview-voice = Sendado de voĉmesaĝo…

hidden-blocked = Blokita mesaĝo

hidden-unauthorized = Sendita de iu sen rajto

hidden-no-send = Sendita sen rajto skribi ĉi tie

hidden-timed-out = Sendita dum portempa silentigo

hidden-blocked-run = { $count ->
    [one] { $count } blokita mesaĝo
   *[other] { $count } blokitaj mesaĝoj
}

hidden-hide = { $what } · Kaŝi

system-left = <b>{ $name }</b> foriris

system-joined = <b>{ $name }</b> aliĝis

system-joined-via = <b>{ $name }</b> aliĝis per { $link }

system-removed = <b>{ $name }</b> estis forigita el la komunumo

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ŝanĝis la fonbildon
   *[other] <b>{ $name }</b> ŝanĝis la fonbildon { $count } fojojn
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> forigis la fonbildon
   *[other] <b>{ $name }</b> forigis la fonbildon { $count } fojojn
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ŝanĝis la alpinglitajn mesaĝojn
   *[other] <b>{ $name }</b> ŝanĝis la alpinglitajn mesaĝojn { $count } fojojn
}

system-hide-title = { $count ->
    [one] Ĉu kaŝi ĉi tiun sisteman mesaĝon?
   *[other] Ĉu kaŝi ĉi tiujn { $count } sistemajn mesaĝojn?
}

system-hide-text = { $count ->
    [one] La sistema mesaĝo estos por ĉiam kaŝita al ĉiuj en la komunumo. Tio ne estas malfarebla.
   *[other] La sistemaj mesaĝoj estos por ĉiam kaŝitaj al ĉiuj en la komunumo. Tio ne estas malfarebla.
}

system-timer-set = <b>{ $name }</b> ŝaltis memforigon de mesaĝoj post { $duration }

system-timer-off = <b>{ $name }</b> malŝaltis memforigon de mesaĝoj

system-via-tip = Invitligilo de { $name }

compose-lock-blocked = Malbloku por sendi mesaĝojn

compose-lock-dissolved = Ĉi tiu komunumo estas malfondita.

compose-lock-no-permission = Vi ne rajtas sendi mesaĝojn en ĉi tiu kanalo

compose-lock-key-pending = Via ŝlosilo por skribi ĉi tie baldaŭ alvenos

compose-lock-timed-out = Vi estas silentigita ĝis { $until }

chat-end-blocked = Blokita: vi ne ricevos novajn mesaĝojn de ĉi tiu persono

chat-end-dissolved = La posedanto malfondis ĉi tiun komunumon.

chat-end-dissolved-named = La posedanto malfondis la komunumon { $name }.

wallpaper-remove-title = Ĉu forigi la fonbildon?

wallpaper-remove-text = La fonbildo estos forigita kaj la babilo ricevos denove la kutiman aspekton. La ŝanĝo validos ankaŭ por via kontakto kaj en viaj aliaj aparatoj.

wallpaper-uploading = Alŝutado…

wallpaper-uploading-percent = Alŝutado… { $percent }%

block-user-title = Bloki uzanton

block-user-text = Ĉu vi certe volas bloki ĉi tiun uzanton? Vi ne plu ricevos rektajn mesaĝojn de tiu persono.

chat-notify-failed = Agordoj de sciigoj

chat-mute-failed = Silentigi

unread-jump-syncing = Sinkronigado…

unread-jump-syncing-percent = Sinkronigado… { $percent }%

unread-jump-unreachable = Ne eblis atingi la unuan nelegitan mesaĝon.

emoji-unavailable-title = Emoĝio nedisponebla

emoji-unavailable-text = Ne eblis ŝargi ĉi tiun emoĝion (eble la servilo estas eksterreta aŭ la dosiero estis forigita).

emoji-unavailable-why = Ne eblis ŝargi ĉi tiun emoĝion ({ $why }).

block-user-done = Uzanto blokita

unblock-user-done = Uzanto malblokita

unblock-user-title = Malbloki uzanton

unblock-user-text = Ĉu vi certe volas malbloki la uzanton { $name }?

request-accept-failed = Ne eblis akcepti

wallpaper-remove-failed = Fonbildo ne forigita

wallpaper-processing = Prilaborado de la bildo…

wallpaper-bad-image = Ne eblis uzi tiun bildon

wallpaper-edit-mode = Redakta reĝimo estas ŝaltita.

wallpaper-static-title = Nur senmovaj fonbildoj

wallpaper-static-text = Fonbildoj en Vector ne moviĝas. Ni uzis la unuan kadron de via bildo.

wallpaper-hidden-title = Fonbildo

wallpaper-hidden-text = Via fonbildo estas konservita. Por vidi ĝin, ŝaltu <b>Agordoj → Ekrano → Fonbildo</b>.

wallpaper-not-sent = Fonbildo ne sendita

chat-notes = Notoj

chat-notes-subtitle = Ĉifritaj notoj por mi

chat-call = Voki

chat-options = Opcioj de la babilo

chat-menu-self-destruct = Tempo ĝis memforigo

chat-menu-auto-translate = Aŭtomata tradukado

chat-menu-edit-channel = Redakti kanalon

chat-menu-wallpaper-change = Ŝanĝi fonbildon

chat-menu-wallpaper-remove = Forigi fonbildon

self-destruct-permanent = Neniam

self-destruct-channel = Laŭ la kanalo ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } jaro
   *[other] { $count } jaroj
}

self-destruct-weeks = { $count ->
    [one] { $count } semajno
   *[other] { $count } semajnoj
}

self-destruct-days = { $count ->
    [one] { $count } tago
   *[other] { $count } tagoj
}

self-destruct-hours = { $count ->
    [one] { $count } horo
   *[other] { $count } horoj
}

self-destruct-minutes = { $count ->
    [one] { $count } minuto
   *[other] { $count } minutoj
}

self-destruct-seconds = { $count ->
    [one] { $count } sekundo
   *[other] { $count } sekundoj
}

chat-timeline = Mesaĝoj

day-divider = <b>{ $day }</b>, { $time }

history-loading = Ŝargado de pli malnovaj mesaĝoj…

history-failed = Ne eblis ŝargi pli malnovajn mesaĝojn

history-retry = Provi denove

chat-unread-divider = Novaj

chat-start-channel-title = Bonvenon en #{ $name }

chat-start-channel = Jen la komenco de la kanalo.

chat-start-channel-alone = Jen la komenco de la kanalo. Diru saluton! 👋

chat-start-limited = Jen la komenco de via historio.

chat-start-notes = Jen la komenco de viaj notoj.

chat-start-dm = Jen la komenco de via konversacio.

unread-jump-lots = Estas multe da nelegitaj mesaĝoj. Ĉu ŝargi pli?

unread-jump-count = { NUMBER($count) }+ novaj mesaĝoj

request-title = Mesaĝpeto

request-load-pictures = Akceptu por ŝargi aŭdvidaĵojn kaj profilon

request-load = Akceptu por ŝargi aŭdvidaĵojn

request-block = Bloki

request-accept = Akcepti

emoji-why-cancelled = Nuligita

emoji-why-not-found = Ne trovita

emoji-why-invalid = Nevalida bildo

emoji-why-too-large = Bildo tro granda

emoji-why-no-cache = Mankas dosierujo por la kaŝmemoro

emoji-why-bad-url = Nevalida adreso de emoĝio

emoji-why-integrity = La bildo ŝajnas difektita aŭ ŝanĝita

wallpaper-blur = Malklareco

wallpaper-brightness = Heleco

react-by-1 = reago de { $a }

react-by-2 = reagoj de { $a } kaj { $b }

react-by-3 = reagoj de { $a }, { $b } kaj { $c }

react-by-more = { $count ->
    [one] reagoj de { $a }, { $b }, { $c } kaj { $count } alia
   *[other] reagoj de { $a }, { $b }, { $c } kaj { $count } aliaj
}

react-details = Dekstre klaku por detaloj

jump-present = Al la plej novaj mesaĝoj

jump-new = { $count ->
    [one] { $count } nova mesaĝo
   *[other] { $count } novaj mesaĝoj
}

jump-new-many = 99+ novaj mesaĝoj

share-choose-chat = Elektu babilon, al kiu plusendi

self-destruct-share-failed = La tempo ĝis memforigo ne ŝanĝiĝis

self-destruct-unshared = La plej nova mesaĝo de { $name } ne estas agordita por malaperi. Eble tiu aplikaĵo ankoraŭ ne kunhavigas la tempon.
