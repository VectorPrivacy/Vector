### da: machine-drafted, awaiting review by native speakers.
day-today = I dag
day-yesterday = I går

typing-dm = Skriver...

typing-group = { $count ->
    [1] { $first } skriver...
    [2] { $first } og { $second } skriver...
    [3] { $first }, { $second } og { $third } skriver...
   *[other] Flere skriver...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> skriver
    [2] <b>{ $first }</b> og <b>{ $second }</b> skriver
    [3] <b>{ $first }</b>, <b>{ $second }</b> og <b>{ $third }</b> skriver
   *[other] { $count } personer skriver
}
doing-recording = <b>{ $name }</b> optager en talebesked
doing-recording-short = <b>{ $name }</b> optager
doing-sending-file = <b>{ $name }</b> sender en fil
doing-sending-image = <b>{ $name }</b> sender et billede
doing-sending-video = <b>{ $name }</b> sender en video
doing-sending-audio = <b>{ $name }</b> sender en lydfil
doing-sending-voice = <b>{ $name }</b> sender en talebesked
doing-and-others = { $said }, { $count ->
    [one] { $count } anden skriver
   *[other] { $count } andre skriver
}
doing-as-yapping = <b>{ $name }</b> plaprer løs
doing-as-scribing = <b>{ $name }</b> kradser ned
doing-as-pondering = <b>{ $name }</b> grubler
doing-as-waffling = <b>{ $name }</b> vrøvler
doing-as-spilling-tea = <b>{ $name }</b> sladrer
doing-as-ranting = <b>{ $name }</b> brokker sig
doing-as-cooking = <b>{ $name }</b> brygger på noget
doing-as-scheming = <b>{ $name }</b> lægger planer
doing-as-strongly-debating = <b>{ $name }</b> diskuterer vildt
doing-as-daydreaming = <b>{ $name }</b> dagdrømmer
doing-as-overthinking = <b>{ $name }</b> overtænker
doing-as-typing-with-paws = <b>{ $name }</b> taster med poter
doing-words-typing = skriver
doing-words-yapping = plaprer løs
doing-words-scribing = kradser ned
doing-words-pondering = grubler
doing-words-waffling = vrøvler
doing-words-spilling-tea = sladrer
doing-words-ranting = brokker sig
doing-words-cooking = brygger på noget
doing-words-scheming = lægger planer
doing-words-strongly-debating = diskuterer vildt
doing-words-daydreaming = dagdrømmer
doing-words-overthinking = overtænker
doing-words-typing-with-paws = taster med poter
doing-own-hint = planlægger hævn
doing-preview-recording = Optager en talebesked...
doing-preview-file = Sender en fil...
doing-preview-image = Sender et billede...
doing-preview-video = Sender en video...
doing-preview-audio = Sender en lydfil...
doing-preview-voice = Sender en talebesked...

hidden-blocked = Blokeret besked
hidden-unauthorized = Må ikke skrive her
hidden-no-send = Skrevet et sted, hvor personen ikke må skrive
hidden-timed-out = Sendt under en timeout
hidden-blocked-run = { $count ->
    [one] { $count } blokeret besked
   *[other] { $count } blokerede beskeder
}
hidden-hide = { $what } · Skjul

system-left = <b>{ $name }</b> har forladt fællesskabet
system-joined = <b>{ $name }</b> er kommet med
system-joined-via = <b>{ $name }</b> er kommet med via { $link }
system-removed = <b>{ $name }</b> blev fjernet
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> skiftede baggrundsbilledet
   *[other] <b>{ $name }</b> skiftede baggrundsbilledet { $count } gange
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> fjernede baggrundsbilledet
   *[other] <b>{ $name }</b> fjernede baggrundsbilledet { $count } gange
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ændrede de fastgjorte beskeder
   *[other] <b>{ $name }</b> ændrede de fastgjorte beskeder { $count } gange
}
system-hide-title = { $count ->
    [one] Vil du skjule systembeskeden?
   *[other] Vil du skjule { $count } systembeskeder?
}
system-hide-text = { $count ->
    [one] Systembeskeden bliver skjult permanent for alle i fællesskabet. Det kan ikke fortrydes.
   *[other] Systembeskederne bliver skjult permanent for alle i fællesskabet. Det kan ikke fortrydes.
}
system-via-tip = Invitationslink fra { $name }

compose-lock-blocked = Fjern blokeringen for at sende beskeder
compose-lock-dissolved = Fællesskabet er nedlagt.
compose-lock-no-permission = Du kan ikke sende beskeder i denne kanal
compose-lock-key-pending = Din nøgle til at skrive her er på vej
compose-lock-timed-out = Du er i timeout indtil { $until }

chat-end-blocked = Blokeret: Du modtager ikke nye beskeder fra denne person
chat-end-dissolved = Fællesskabet blev nedlagt af ejeren.
chat-end-dissolved-named = { $name } blev nedlagt af ejeren.

wallpaper-remove-title = Vil du fjerne baggrundsbilledet?
wallpaper-remove-text = Baggrundsbilledet fjernes, og standardtemaet bruges igen. Ændringen synkroniseres til din kontakt og dine andre enheder.
wallpaper-uploading = Uploader…
wallpaper-uploading-percent = Uploader… { $percent } %

block-user-title = Blokér bruger
block-user-text = Vil du blokere denne bruger? Du modtager ikke længere private beskeder fra vedkommende.

chat-notify-failed = Notifikationsindstillinger
chat-mute-failed = Lydløs

unread-jump-syncing = Synkroniserer…
unread-jump-syncing-percent = Synkroniserer… { $percent } %
unread-jump-unreachable = Kunne ikke nå den første ulæste besked.

emoji-unavailable-title = Emoji ikke tilgængelig
emoji-unavailable-text = Emojien kunne ikke indlæses (serveren er måske offline, eller filen er blevet fjernet).
emoji-unavailable-why = Emojien kunne ikke indlæses ({ $why }).

block-user-done = Bruger blokeret
unblock-user-done = Blokering fjernet
unblock-user-title = Fjern blokering
unblock-user-text = Vil du fjerne blokeringen af { $name }?
request-accept-failed = Kunne ikke acceptere
wallpaper-remove-failed = Baggrundsbilledet blev ikke fjernet
self-destruct-share-failed = Selvdestruktionstimeren blev ikke ændret
self-destruct-unshared = Den nyeste besked fra { $name } er ikke sat til at forsvinde. Personens app deler måske ikke timeren endnu.
wallpaper-processing = Behandler billede...
wallpaper-bad-image = Billedet kunne ikke bruges
wallpaper-edit-mode = Redigeringstilstand er slået til.
wallpaper-static-title = Kun stillbilleder som baggrund
wallpaper-static-text = Baggrundsbilleder i Vector kan ikke være animerede, så vi brugte det første billede fra din fil.
wallpaper-hidden-title = Baggrundsbillede
wallpaper-hidden-text = Baggrundsbilledet er valgt. Slå <b>Indstillinger → Visning → Baggrundsbillede</b> til for at se det.
wallpaper-not-sent = Baggrundsbilledet blev ikke sendt

chat-notes = Noter
chat-notes-subtitle = Krypterede noter til dig selv
chat-call = Ring
chat-options = Chatindstillinger
chat-menu-self-destruct = Selvdestruktionstimer
chat-menu-auto-translate = Oversæt automatisk
chat-menu-edit-channel = Redigér kanal
chat-menu-wallpaper-change = Skift baggrundsbillede
chat-menu-wallpaper-remove = Fjern baggrundsbillede

self-destruct-permanent = Permanent
self-destruct-weeks = { $count ->
    [one] { $count } uge
   *[other] { $count } uger
}
self-destruct-days = { $count ->
    [one] { $count } dag
   *[other] { $count } dage
}
self-destruct-hours = { $count ->
    [one] { $count } time
   *[other] { $count } timer
}
self-destruct-minutes = { $count ->
    [one] { $count } minut
   *[other] { $count } minutter
}
self-destruct-seconds = { $count ->
    [one] { $count } sekund
   *[other] { $count } sekunder
}

chat-timeline = Beskeder
day-divider = <b>{ $day }</b>, { $time }
history-loading = Indlæser ældre beskeder…
history-failed = Kunne ikke indlæse ældre beskeder
history-retry = Prøv igen
chat-unread-divider = Nye
chat-start-channel-title = Velkommen til #{ $name }
chat-start-channel = Her begynder kanalen.
chat-start-channel-alone = Her begynder kanalen. Sig hej! 👋
chat-start-limited = Her begynder din historik.
chat-start-notes = Her begynder dine noter.
chat-start-dm = Her begynder jeres samtale.
unread-jump-lots = Der er mange ulæste beskeder. Vil du fortsætte med at indlæse?
unread-jump-count = { NUMBER($count) }+ nye beskeder

request-title = Beskedanmodning
request-load-pictures = Acceptér for at se medier og profil
request-load = Acceptér for at se medier
request-block = Blokér
request-accept = Acceptér
emoji-why-cancelled = Annulleret
emoji-why-not-found = Ikke fundet
emoji-why-invalid = Ugyldigt billede
emoji-why-too-large = Billedet er for stort
emoji-why-no-cache = Ingen cachemappe
emoji-why-bad-url = Ugyldig emoji-URL
emoji-why-integrity = Billedet bestod ikke ægthedstjekket
wallpaper-blur = Sløring
wallpaper-brightness = Lysstyrke

react-by-1 = reaktion fra { $a }
react-by-2 = reaktion fra { $a } og { $b }
react-by-3 = reaktion fra { $a }, { $b } og { $c }
react-by-more = { $count ->
    [one] reaktion fra { $a }, { $b }, { $c } og { $count } anden
   *[other] reaktion fra { $a }, { $b }, { $c } og { $count } andre
}
react-details = Højreklik for at se detaljer

jump-present = Hop til nyeste
jump-new = { $count ->
    [one] { $count } ny besked
   *[other] { $count } nye beskeder
}
jump-new-many = 99+ nye beskeder
share-choose-chat = Vælg en chat at videresende til

system-timer-set = <b>{ $name }</b> satte selvdestruktionstimeren til { $duration }
system-timer-off = <b>{ $name }</b> slog selvdestruktionstimeren fra
self-destruct-channel = Kanaltimer ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } år
   *[other] { $count } år
}
