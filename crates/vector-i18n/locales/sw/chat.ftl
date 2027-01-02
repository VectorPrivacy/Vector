### sw: machine-drafted, awaiting review by native speakers.

## Date dividers in the message timeline

day-today = Leo
day-yesterday = Jana

## Typing

typing-dm = Anaandika...

typing-group = { $count ->
    [1] { $first } anaandika...
    [2] { $first } na { $second } wanaandika...
    [3] { $first }, { $second }, na { $third } wanaandika...
   *[other] Watu kadhaa wanaandika...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> anaandika
    [2] <b>{ $first }</b> na <b>{ $second }</b> wanaandika
    [3] <b>{ $first }</b>, <b>{ $second }</b> na <b>{ $third }</b> wanaandika
    [one] Mtu { $count } anaandika
   *[other] Watu { $count } wanaandika
}
doing-recording = <b>{ $name }</b> anarekodi ujumbe wa sauti
doing-recording-short = <b>{ $name }</b> anarekodi
doing-sending-file = <b>{ $name }</b> anatuma faili
doing-sending-image = <b>{ $name }</b> anatuma picha
doing-sending-video = <b>{ $name }</b> anatuma video
doing-sending-audio = <b>{ $name }</b> anatuma faili la sauti
doing-sending-voice = <b>{ $name }</b> anatuma ujumbe wa sauti
doing-and-others = { $said }, { $count ->
    [one] mwingine { $count } anaandika
   *[other] wengine { $count } wanaandika
}
doing-as-yapping = <b>{ $name }</b> anabwabwaja
doing-as-scribing = <b>{ $name }</b> anacharaza
doing-as-pondering = <b>{ $name }</b> anatafakari
doing-as-waffling = <b>{ $name }</b> anazungusha
doing-as-spilling-tea = <b>{ $name }</b> anamwaga umbea
doing-as-ranting = <b>{ $name }</b> anafoka
doing-as-cooking = <b>{ $name }</b> anapika kitu
doing-as-scheming = <b>{ $name }</b> anapanga njama
doing-as-strongly-debating = <b>{ $name }</b> anabisha vikali
doing-as-daydreaming = <b>{ $name }</b> anaota mchana
doing-as-overthinking = <b>{ $name }</b> anawaza mno
doing-as-typing-with-paws = <b>{ $name }</b> anachapa na makucha
doing-words-typing = anaandika
doing-words-yapping = anabwabwaja
doing-words-scribing = anacharaza
doing-words-pondering = anatafakari
doing-words-waffling = anazungusha
doing-words-spilling-tea = anamwaga umbea
doing-words-ranting = anafoka
doing-words-cooking = anapika kitu
doing-words-scheming = anapanga njama
doing-words-strongly-debating = anabisha vikali
doing-words-daydreaming = anaota mchana
doing-words-overthinking = anawaza mno
doing-words-typing-with-paws = anachapa na makucha
doing-own-hint = anapanga kisasi
doing-preview-recording = Anarekodi ujumbe wa sauti...
doing-preview-file = Anatuma faili...
doing-preview-image = Anatuma picha...
doing-preview-video = Anatuma video...
doing-preview-audio = Anatuma faili la sauti...
doing-preview-voice = Anatuma ujumbe wa sauti...

## Messages shown collapsed

hidden-blocked = Ujumbe wa uliyemzuia
hidden-unauthorized = Hana ruhusa ya kuandika
hidden-no-send = Umetumwa mahali asiporuhusiwa kuandika
hidden-timed-out = Umetumwa akiwa amezuiwa kwa muda
hidden-blocked-run = { $count ->
    [one] Ujumbe { $count } wa uliyemzuia
   *[other] Jumbe { $count } za uliowazuia
}
hidden-hide = { $what } · Ficha

## Membership and chat events

system-left = <b>{ $name }</b> ameondoka
system-joined = <b>{ $name }</b> amejiunga
system-joined-via = <b>{ $name }</b> amejiunga kupitia { $link }
system-removed = <b>{ $name }</b> ametolewa
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> amebadilisha mandhari
   *[other] <b>{ $name }</b> amebadilisha mandhari mara { $count }
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ameondoa mandhari
   *[other] <b>{ $name }</b> ameondoa mandhari mara { $count }
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> amebadilisha jumbe zilizobandikwa
   *[other] <b>{ $name }</b> amebadilisha jumbe zilizobandikwa mara { $count }
}
system-hide-title = { $count ->
    [one] Uufiche ujumbe huu wa mfumo?
   *[other] Uzifiche jumbe hizi { $count } za mfumo?
}
system-hide-text = { $count ->
    [one] Ujumbe huu wa mfumo utafichwa kabisa kwa kila mtu kwenye jumuiya. Hili haliwezi kutenduliwa.
   *[other] Jumbe hizi za mfumo zitafichwa kabisa kwa kila mtu kwenye jumuiya. Hili haliwezi kutenduliwa.
}
system-timer-set = <b>{ $name }</b> amewasha Kipima Muda cha Kufuta: { $duration }
system-timer-off = <b>{ $name }</b> amezima Kipima Muda cha Kufuta
system-via-tip = Kiungo cha mwaliko cha { $name }

## Why the composer can't send

compose-lock-blocked = Mwondolee kizuizi ili umtumie ujumbe
compose-lock-dissolved = Jumuiya hii imevunjwa.
compose-lock-no-permission = Huwezi kutuma jumbe katika chaneli hii
compose-lock-key-pending = Ufunguo wako wa kuandika hapa uko njiani
compose-lock-timed-out = Umezuiwa kwa muda hadi { $until }

## What closes the timeline

chat-end-blocked = Umemzuia: hutapokea jumbe mpya kutoka kwake
chat-end-dissolved = Jumuiya hii ilivunjwa na mmiliki.
chat-end-dissolved-named = { $name } ilivunjwa na mmiliki.

## A chat's wallpaper

wallpaper-remove-title = Uondoe mandhari?
wallpaper-remove-text = Mandhari itaondolewa na mwonekano wa kawaida utarudi. Mabadiliko haya yatafika pia kwa unayeongea naye na kwenye vifaa vyako vingine.
wallpaper-uploading = Inapakia…
wallpaper-uploading-percent = Inapakia… { $percent }%

## Blocking someone from a chat

block-user-title = Zuia Mtumiaji
block-user-text = Umzuie mtumiaji huyu? Hutapokea tena jumbe zake za faragha.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Mipangilio ya Arifa
chat-mute-failed = Haikunyamazishwa

## Jumping to the first unread message

unread-jump-syncing = Inasawazisha…
unread-jump-syncing-percent = Inasawazisha… { $percent }%
unread-jump-unreachable = Imeshindwa kufikia ujumbe wa kwanza ambao haujasomwa.

## A custom emoji that didn't load

emoji-unavailable-title = Emoji haipatikani
emoji-unavailable-text = Emoji hii haikupakia (huenda seva yake haipo hewani, au faili imeondolewa).
emoji-unavailable-why = Emoji hii haikupakia ({ $why }).

## Blocking and unblocking

block-user-done = Mtumiaji Amezuiwa
unblock-user-done = Mtumiaji Ameondolewa Kizuizi
unblock-user-title = Ondoa Kizuizi kwa Mtumiaji
unblock-user-text = Umwondolee { $name } kizuizi?
request-accept-failed = Haikukubalika
wallpaper-remove-failed = Mandhari haijaondolewa
self-destruct-share-failed = Kipima muda cha kufuta hakikubadilika
self-destruct-unshared = Ujumbe mpya zaidi wa { $name } haujawekwa ufutike. Huenda programu yake bado haijui kipima muda.
wallpaper-processing = Inaandaa picha...
wallpaper-bad-image = Picha hiyo haiwezi kutumika
wallpaper-edit-mode = Unahariri sasa.
wallpaper-static-title = Mandhari zisizosogea tu
wallpaper-static-text = Mandhari za Vector hazisogei. Tumetumia fremu ya kwanza ya picha yako.
wallpaper-hidden-title = Mandhari ya Gumzo
wallpaper-hidden-text = Mandhari yako imewekwa. Ili uione, washa <b>Mipangilio → Onyesho → Mandhari ya Gumzo</b>.
wallpaper-not-sent = Mandhari haijatumwa

## A chat's header

chat-notes = Madokezo
chat-notes-subtitle = Madokezo Yako ya Siri
chat-call = Piga Simu
chat-options = Chaguo za Gumzo
chat-menu-self-destruct = Kipima Muda cha Kufuta
chat-menu-auto-translate = Tafsiri Kiotomatiki
chat-menu-edit-channel = Hariri Chaneli
chat-menu-wallpaper-change = Badilisha Mandhari
chat-menu-wallpaper-remove = Ondoa Mandhari

## How long new messages last

self-destruct-permanent = Ya kudumu
self-destruct-channel = Muda wa Chaneli ({ $duration })
self-destruct-years = { $count ->
    [one] Mwaka { $count }
   *[other] Miaka { $count }
}
self-destruct-weeks = { $count ->
    [one] Wiki { $count }
   *[other] Wiki { $count }
}
self-destruct-days = { $count ->
    [one] Siku { $count }
   *[other] Siku { $count }
}
self-destruct-hours = { $count ->
    [one] Saa { $count }
   *[other] Saa { $count }
}
self-destruct-minutes = { $count ->
    [one] Dakika { $count }
   *[other] Dakika { $count }
}
self-destruct-seconds = { $count ->
    [one] Sekunde { $count }
   *[other] Sekunde { $count }
}

## The timeline

chat-timeline = Jumbe
day-divider = <b>{ $day }</b>, { $time }
history-loading = Inapakia jumbe za zamani…
history-failed = Imeshindwa kupakia jumbe za zamani
history-retry = Jaribu tena
chat-unread-divider = Mpya
chat-start-channel-title = Karibu #{ $name }
chat-start-channel = Hapa ndipo chaneli inapoanzia.
chat-start-channel-alone = Hapa ndipo chaneli inapoanzia kabisa, salimia! 👋
chat-start-limited = Hapa ndipo historia yako inapoanzia.
chat-start-notes = Hapa ndipo madokezo yako yanapoanzia.
chat-start-dm = Hapa ndipo mazungumzo yenu yanapoanzia.
unread-jump-lots = Kuna historia ndefu hujasoma: endelea kupakia?
unread-jump-count = Jumbe mpya { NUMBER($count) }+

## A message request

request-title = Ombi la ujumbe
request-load-pictures = Kubali ili uone picha na wasifu
request-load = Kubali ili uone picha
request-block = Zuia
request-accept = Kubali
emoji-why-cancelled = Imeghairiwa
emoji-why-not-found = Haipo
emoji-why-invalid = Picha si sahihi
emoji-why-too-large = Picha ni kubwa mno
emoji-why-no-cache = Folda ya akiba haipo
emoji-why-bad-url = Kiungo cha emoji si sahihi
emoji-why-integrity = Picha imeharibika au imebadilishwa
wallpaper-blur = Ukungu
wallpaper-brightness = Mwangaza

## Who reacted

react-by-1 = { $a } ameitikia
react-by-2 = { $a } na { $b } wameitikia
react-by-3 = { $a }, { $b } na { $c } wameitikia
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } na mwingine { $count } wameitikia
   *[other] { $a }, { $b }, { $c } na wengine { $count } wameitikia
}
react-details = Bofya kulia uone maelezo

## The button back to the newest message

jump-present = Rudi kwenye jumbe za sasa
jump-new = { $count ->
    [one] Ujumbe mpya { $count }
   *[other] Jumbe mpya { $count }
}
jump-new-many = Jumbe mpya 99+
share-choose-chat = Chagua gumzo la kusambazia
