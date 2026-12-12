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
   *[other] Watu kadhaa wanaandika
}

## Messages shown collapsed

hidden-blocked = Ujumbe uliozuiwa
hidden-unauthorized = Mtumaji asiyeruhusiwa
hidden-no-send = Umetumwa mahali asipoweza kutuma
hidden-timed-out = Umetumwa akiwa na zuio la muda
hidden-blocked-run = { $count ->
    [one] Ujumbe { $count } uliozuiwa
   *[other] Jumbe { $count } zilizozuiwa
}
hidden-hide = { $what } · Ficha

## Membership and chat events

system-left = <b>{ $name }</b> ameondoka
system-joined = <b>{ $name }</b> amejiunga
system-joined-via = <b>{ $name }</b> amejiunga kupitia { $link }
system-removed = <b>{ $name }</b> ameondolewa
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> amebadilisha mandhari
   *[other] <b>{ $name }</b> amebadilisha mandhari mara { $count }
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ameondoa mandhari
   *[other] <b>{ $name }</b> ameondoa mandhari mara { $count }
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> amebadilisha Vilivyobandikwa
   *[other] <b>{ $name }</b> amebadilisha Vilivyobandikwa mara { $count }
}
system-timer-set = <b>{ $name }</b> ameweka Kipima muda cha kujiharibu kuwa { $duration }
system-timer-off = <b>{ $name }</b> amezima Kipima muda cha kujiharibu
system-via-tip = Kiungo cha mwaliko cha { $name }

## Why the composer can't send

compose-lock-blocked = Ondoa kizuizi ili kutuma jumbe
compose-lock-dissolved = Jumuiya hii imevunjwa.
compose-lock-no-permission = Huwezi kutuma jumbe katika chaneli hii
compose-lock-key-pending = Ufunguo wako wa kuchapisha hapa unakuja
compose-lock-timed-out = Una zuio la muda hadi { $until }

## What closes the timeline

chat-end-blocked = Umemzuia: hutapokea jumbe mpya kutoka kwake
chat-end-dissolved = Jumuiya hii ilivunjwa na mmiliki.
chat-end-dissolved-named = { $name } ilivunjwa na mmiliki.

## A chat's wallpaper

wallpaper-remove-title = Ondoa mandhari?
wallpaper-remove-text = Hii itaondoa mandhari na kurudi kwenye mandhari ya chaguo-msingi. Badiliko hili husawazishwa kwa mwasiliani wako na vifaa vyako vingine.
wallpaper-uploading = Inapakia…
wallpaper-uploading-percent = Inapakia… { $percent }%

## Blocking someone from a chat

block-user-title = Zuia Mtumiaji
block-user-text = Una uhakika unataka kumzuia mtumiaji huyu? Hutapokea tena ujumbe wa moja kwa moja kutoka kwake.

## Titles of the popup when a notification setting couldn't be saved

chat-notify-failed = Mipangilio ya Arifa
chat-mute-failed = Nyamazisha

## Jumping to the first unread message

unread-jump-syncing = Inasawazisha…
unread-jump-syncing-percent = Inasawazisha… { $percent }%
unread-jump-unreachable = Haikuweza kufikia ujumbe wa kwanza ambao haujasomwa.

## A custom emoji that didn't load

emoji-unavailable-title = Emoji haipatikani
emoji-unavailable-text = Emoji hii haikuweza kupakiwa (huenda seva iko nje ya mtandao, au faili iliondolewa).
emoji-unavailable-why = Emoji hii haikuweza kupakiwa ({ $why }).

## Blocking and unblocking

block-user-done = Mtumiaji Amezuiwa
unblock-user-done = Mtumiaji Ameondolewa Kizuizi
unblock-user-title = Ondoa Kizuizi kwa Mtumiaji
unblock-user-text = Una uhakika unataka kumwondolea { $name } kizuizi?
request-accept-failed = Imeshindwa kukubali
wallpaper-remove-failed = Mandhari haikuondolewa
wallpaper-processing = Inachakata picha...
wallpaper-bad-image = Haikuweza kutumia picha hiyo
wallpaper-edit-mode = Hali ya Kuhariri imewashwa.
wallpaper-static-title = Mandhari tulivu pekee
wallpaper-static-text = Mandhari za Vector hazisogei. Tumechukua fremu ya kwanza ya picha yako kuitumia badala yake.
wallpaper-hidden-title = Mandhari ya Gumzo
wallpaper-hidden-text = Mandhari yako imewekwa. Ukitaka kuiona, tafadhali washa <b>Mipangilio → Onyesho → Mandhari ya Gumzo</b>.
wallpaper-not-sent = Mandhari haikutumwa

## A chat's header

chat-notes = Madokezo
chat-notes-subtitle = Madokezo Yaliyosimbwa kwa Ajili Yako
chat-call = Piga Simu
chat-options = Chaguo za Gumzo
chat-menu-self-destruct = Kipima muda cha kujiharibu
chat-menu-auto-translate = Tafsiri Kiotomatiki
chat-menu-edit-channel = Hariri Chaneli
chat-menu-wallpaper-change = Badilisha Mandhari
chat-menu-wallpaper-remove = Ondoa Mandhari

## How long new messages last

self-destruct-permanent = Ya kudumu
self-destruct-channel = Kipima muda cha Chaneli ({ $duration })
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
history-failed = Haikuweza kupakia jumbe za zamani
history-retry = Jaribu tena
chat-unread-divider = Mpya
chat-start-channel-title = Karibu kwenye #{ $name }
chat-start-channel = Hapa ndipo chaneli inapoanzia.
chat-start-channel-alone = Hapa ndipo chaneli inapoanzia kabisa, sema habari! 👋
chat-start-limited = Hapa ndipo historia yako inapoanzia.
chat-start-notes = Hapa ndipo madokezo yako yanapoanzia.
chat-start-dm = Hapa ndipo mazungumzo yenu yanapoanzia.
unread-jump-lots = Historia nyingi ambazo hazijasomwa: endelea kupakia?
unread-jump-count = Jumbe mpya { NUMBER($count) }+

## A message request

request-title = Ombi la ujumbe
request-load-pictures = Kubali ili kupakia media na wasifu
request-load = Kubali ili kupakia media
request-block = Zuia
request-accept = Kubali
emoji-why-cancelled = Imeghairiwa
emoji-why-not-found = Haikupatikana
emoji-why-invalid = Picha si sahihi
emoji-why-too-large = Picha ni kubwa mno
emoji-why-no-cache = Hakuna folda ya akiba
emoji-why-bad-url = URL ya emoji si sahihi
emoji-why-integrity = Picha ilishindwa ukaguzi wa uadilifu
wallpaper-blur = Ukungu
wallpaper-brightness = Mwangaza

## Who reacted

react-by-1 = mwitikio wa { $a }
react-by-2 = mwitikio wa { $a } na { $b }
react-by-3 = mwitikio wa { $a }, { $b }, na { $c }
react-by-more = { $count ->
    [one] mwitikio wa { $a }, { $b }, { $c }, na mtu mwingine { $count }
   *[other] mwitikio wa { $a }, { $b }, { $c }, na watu wengine { $count }
}
react-details = Bofya kulia kwa maelezo

## The button back to the newest message

jump-present = Rukia ya sasa
jump-new = { $count ->
    [one] Ujumbe mpya { $count }
   *[other] Jumbe mpya { $count }
}
jump-new-many = Jumbe mpya 99+
share-choose-chat = Chagua gumzo la kutumia
