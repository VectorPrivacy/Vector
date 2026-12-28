### sq: machine-drafted, awaiting review by native speakers.

day-today = Sot

day-yesterday = Dje

typing-dm = Po shkruan...

typing-group = { $count ->
    [1] { $first } po shkruan...
    [2] { $first } dhe { $second } po shkruajnë...
    [3] { $first }, { $second } dhe { $third } po shkruajnë...
   *[other] Disa veta po shkruajnë...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> po shkruan
    [2] <b>{ $first }</b> dhe <b>{ $second }</b> po shkruajnë
    [3] <b>{ $first }</b>, <b>{ $second }</b> dhe <b>{ $third }</b> po shkruajnë
    [one] { $count } person po shkruan
   *[other] { $count } veta po shkruajnë
}
doing-recording = <b>{ $name }</b> po regjistron një mesazh zanor
doing-recording-short = <b>{ $name }</b> po regjistron
doing-sending-file = <b>{ $name }</b> po dërgon një skedar
doing-sending-image = <b>{ $name }</b> po dërgon një foto
doing-sending-video = <b>{ $name }</b> po dërgon një video
doing-sending-audio = <b>{ $name }</b> po dërgon një skedar audio
doing-sending-voice = <b>{ $name }</b> po dërgon një mesazh zanor
doing-and-others = { $said }, { $count ->
    [one] edhe { $count } tjetër po shkruan
   *[other] edhe { $count } të tjerë po shkruajnë
}
doing-as-yapping = <b>{ $name }</b> po llomotit
doing-as-scribing = <b>{ $name }</b> po shkarravit
doing-as-pondering = <b>{ $name }</b> po mediton
doing-as-waffling = <b>{ $name }</b> po dërdëllit
doing-as-spilling-tea = <b>{ $name }</b> po nxjerr thashethema
doing-as-ranting = <b>{ $name }</b> po shfryn
doing-as-cooking = <b>{ $name }</b> po gatuan diçka
doing-as-scheming = <b>{ $name }</b> po kurdis diçka
doing-as-strongly-debating = <b>{ $name }</b> po debaton fort
doing-as-daydreaming = <b>{ $name }</b> po ëndërron
doing-as-overthinking = <b>{ $name }</b> po e vret mendjen
doing-as-typing-with-paws = <b>{ $name }</b> po shkruan me putra
doing-words-typing = po shkruan
doing-words-yapping = po llomotit
doing-words-scribing = po shkarravit
doing-words-pondering = po mediton
doing-words-waffling = po dërdëllit
doing-words-spilling-tea = po nxjerr thashethema
doing-words-ranting = po shfryn
doing-words-cooking = po gatuan diçka
doing-words-scheming = po kurdis diçka
doing-words-strongly-debating = po debaton fort
doing-words-daydreaming = po ëndërron
doing-words-overthinking = po e vret mendjen
doing-words-typing-with-paws = po shkruan me putra
doing-own-hint = po thur hakmarrje
doing-preview-recording = Po regjistron një mesazh zanor...
doing-preview-file = Po dërgon një skedar...
doing-preview-image = Po dërgon një foto...
doing-preview-video = Po dërgon një video...
doing-preview-audio = Po dërgon një skedar audio...
doing-preview-voice = Po dërgon një mesazh zanor...

hidden-blocked = Mesazh i bllokuar

hidden-unauthorized = Nga dikush pa autorizim

hidden-no-send = Dërguar pa pasur leje këtu

hidden-timed-out = Dërguar gjatë pezullimit

hidden-blocked-run = { $count ->
    [one] { $count } mesazh i bllokuar
   *[other] { $count } mesazhe të bllokuara
}

hidden-hide = { $what } · Fshih

system-left = <b>{ $name }</b> doli

system-joined = <b>{ $name }</b> u bashkua

system-joined-via = <b>{ $name }</b> u bashkua me ftesën { $link }

system-removed = <b>{ $name }</b> u hoq

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ndryshoi sfondin
   *[other] <b>{ $name }</b> ndryshoi sfondin { $count } herë
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> hoqi sfondin
   *[other] <b>{ $name }</b> hoqi sfondin { $count } herë
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ndryshoi mesazhet e fiksuara
   *[other] <b>{ $name }</b> ndryshoi mesazhet e fiksuara { $count } herë
}

system-hide-title = { $count ->
    [one] Të fshihet nga pamja ky mesazh i sistemit?
   *[other] Të fshihen nga pamja këto { $count } mesazhe të sistemit?
}

system-hide-text = { $count ->
    [one] Ky mesazh i sistemit nuk do të shfaqet më për askënd në komunitet. Ky veprim nuk mund të zhbëhet.
   *[other] Këto mesazhe të sistemit nuk do të shfaqen më për askënd në komunitet. Ky veprim nuk mund të zhbëhet.
}

system-timer-set = <b>{ $name }</b> vendosi kohëmatësin e vetëshkatërrimit në { $duration }

system-timer-off = <b>{ $name }</b> çaktivizoi kohëmatësin e vetëshkatërrimit

system-via-tip = Lidhje ftese nga { $name }

compose-lock-blocked = Hiq bllokimin për të dërguar mesazhe

compose-lock-dissolved = Ky komunitet është shpërbërë.

compose-lock-no-permission = Nuk mund të dërgosh mesazhe në këtë kanal

compose-lock-key-pending = Çelësi yt për të shkruar këtu është rrugës

compose-lock-timed-out = Je në pezullim deri më { $until }

chat-end-blocked = E ke bllokuar: nuk do të marrësh më mesazhe nga ky person

chat-end-dissolved = Ky komunitet u shpërbë nga pronari.

chat-end-dissolved-named = { $name } u shpërbë nga pronari.

wallpaper-remove-title = Të hiqet sfondi?

wallpaper-remove-text = Sfondi do të hiqet dhe do të kthehet tema e parazgjedhur. Ndryshimi sinkronizohet me kontaktin dhe me pajisjet e tua të tjera.

wallpaper-uploading = Po ngarkohet…

wallpaper-uploading-percent = Po ngarkohet… { $percent }%

block-user-title = Blloko përdoruesin

block-user-text = Do ta bllokosh vërtet këtë përdorues? Nuk do të marrësh më mesazhe të drejtpërdrejta prej tij.

chat-notify-failed = Cilësimet e njoftimeve

chat-mute-failed = Heshtja e bisedës

unread-jump-syncing = Po sinkronizohet…

unread-jump-syncing-percent = Po sinkronizohet… { $percent }%

unread-jump-unreachable = Mesazhi i parë i palexuar nuk u arrit dot.

emoji-unavailable-title = Emoji nuk është i disponueshëm

emoji-unavailable-text = Ky emoji nuk u ngarkua dot (serveri mund të jetë jashtë linje, ose skedari është hequr).

emoji-unavailable-why = Ky emoji nuk u ngarkua dot ({ $why }).

block-user-done = Përdoruesi u bllokua

unblock-user-done = Përdoruesit iu hoq bllokimi

unblock-user-title = Hiqi bllokimin përdoruesit

unblock-user-text = T’i hiqet bllokimi përdoruesit { $name }?

request-accept-failed = Kërkesa nuk u pranua dot

wallpaper-remove-failed = Sfondi nuk u hoq

wallpaper-processing = Po përpunohet imazhi...

wallpaper-bad-image = Ai imazh nuk u përdor dot

wallpaper-edit-mode = Modaliteti i redaktimit është aktiv.

wallpaper-static-title = Vetëm sfonde statike

wallpaper-static-text = Sfondet në Vector nuk animohen. Si sfond do të përdoret kuadri i parë i imazhit tënd.

wallpaper-hidden-title = Sfondi i bisedave

wallpaper-hidden-text = Sfondi u vendos. Që ta shohësh, aktivizo <b>Cilësimet → Ekrani → Sfondi i bisedave</b>.

wallpaper-not-sent = Sfondi nuk u dërgua

chat-notes = Shënime

chat-notes-subtitle = Shënime të enkriptuara për veten

chat-call = Telefono

chat-options = Opsionet e bisedës

chat-menu-self-destruct = Kohëmatësi i vetëshkatërrimit

chat-menu-auto-translate = Përkthimi automatik

chat-menu-edit-channel = Ndrysho kanalin

chat-menu-wallpaper-change = Ndrysho sfondin

chat-menu-wallpaper-remove = Hiq sfondin

self-destruct-permanent = Përgjithmonë

self-destruct-channel = Koha e kanalit ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } vit
   *[other] { $count } vjet
}

self-destruct-weeks = { $count ->
    [one] { $count } javë
   *[other] { $count } javë
}

self-destruct-days = { $count ->
    [one] { $count } ditë
   *[other] { $count } ditë
}

self-destruct-hours = { $count ->
    [one] { $count } orë
   *[other] { $count } orë
}

self-destruct-minutes = { $count ->
    [one] { $count } minutë
   *[other] { $count } minuta
}

self-destruct-seconds = { $count ->
    [one] { $count } sekondë
   *[other] { $count } sekonda
}

chat-timeline = Mesazhet

day-divider = <b>{ $day }</b>, { $time }

history-loading = Po ngarkohen mesazhet e mëparshme…

history-failed = Mesazhet e mëparshme nuk u ngarkuan dot

history-retry = Provo përsëri

chat-unread-divider = Të reja

chat-start-channel-title = Mirë se erdhe në #{ $name }

chat-start-channel = Këtu fillon kanali.

chat-start-channel-alone = Kanali sapo ka nisur, përshëndet! 👋

chat-start-limited = Këtu fillon historiku yt.

chat-start-notes = Këtu fillojnë shënimet e tua.

chat-start-dm = Këtu fillon biseda juaj.

unread-jump-lots = Ka shumë mesazhe të palexuara: të vazhdojë ngarkimi?

unread-jump-count = { NUMBER($count) }+ mesazhe të reja

request-title = Kërkesë për mesazh

request-load-pictures = Prano për të ngarkuar median dhe profilin

request-load = Prano për të ngarkuar median

request-block = Blloko

request-accept = Prano

emoji-why-cancelled = U anulua

emoji-why-not-found = Nuk u gjet

emoji-why-invalid = Imazh i pavlefshëm

emoji-why-too-large = Imazhi është tepër i madh

emoji-why-no-cache = Mungon dosja e memories së përkohshme

emoji-why-bad-url = URL e pavlefshme e emojit

emoji-why-integrity = Imazhi nuk e kaloi kontrollin e integritetit

wallpaper-blur = Turbullimi

wallpaper-brightness = Ndriçimi

react-by-1 = reagoi { $a }

react-by-2 = reaguan { $a } dhe { $b }

react-by-3 = reaguan { $a }, { $b } dhe { $c }

react-by-more = { $count ->
    [one] reaguan { $a }, { $b }, { $c } dhe { $count } tjetër
   *[other] reaguan { $a }, { $b }, { $c } dhe { $count } të tjerë
}

react-details = Kliko me të djathtën për hollësi

jump-present = Shko te mesazhet e fundit

jump-new = { $count ->
    [one] { $count } mesazh i ri
   *[other] { $count } mesazhe të reja
}

jump-new-many = 99+ mesazhe të reja

share-choose-chat = Zgjidh bisedën ku do ta përcjellësh

self-destruct-share-failed = Kohëmatësi i vetëshkatërrimit nuk u ndryshua

self-destruct-unshared = Mesazhi më i ri nga { $name } nuk do të fshihet vetë. Ndoshta aplikacioni në anën tjetër ende nuk e ndan kohëmatësin.
