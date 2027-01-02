### is: machine-drafted, awaiting review by native speakers.

day-today = Í dag

day-yesterday = Í gær

typing-dm = Skrifar...

typing-group = { $count ->
    [1] { $first } skrifar...
    [2] { $first } og { $second } skrifa...
    [3] { $first }, { $second } og { $third } skrifa...
    [one] Nokkrir eru að skrifa...
   *[other] Nokkrir eru að skrifa...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> skrifar
    [2] <b>{ $first }</b> og <b>{ $second }</b> skrifa
    [3] <b>{ $first }</b>, <b>{ $second }</b> og <b>{ $third }</b> skrifa
    [one] { $count } manneskja er að skrifa
   *[other] { $count } manns eru að skrifa
}
doing-recording = <b>{ $name }</b> tekur upp raddskilaboð
doing-recording-short = <b>{ $name }</b> tekur upp
doing-sending-file = <b>{ $name }</b> sendir skrá
doing-sending-image = <b>{ $name }</b> sendir mynd
doing-sending-video = <b>{ $name }</b> sendir myndband
doing-sending-audio = <b>{ $name }</b> sendir hljóðskrá
doing-sending-voice = <b>{ $name }</b> sendir raddskilaboð
doing-and-others = { $said }, og { $count ->
    [one] { $count } í viðbót skrifar
   *[other] { $count } í viðbót skrifa
}
doing-as-yapping = <b>{ $name }</b> blaðrar
doing-as-scribing = <b>{ $name }</b> párar
doing-as-pondering = <b>{ $name }</b> veltir vöngum
doing-as-waffling = <b>{ $name }</b> malar
doing-as-spilling-tea = <b>{ $name }</b> slúðrar
doing-as-ranting = <b>{ $name }</b> rausar
doing-as-cooking = <b>{ $name }</b> eldar eitthvað
doing-as-scheming = <b>{ $name }</b> bruggar ráð
doing-as-strongly-debating = <b>{ $name }</b> rökræðir stíft
doing-as-daydreaming = <b>{ $name }</b> dagdreymir
doing-as-overthinking = <b>{ $name }</b> ofhugsar
doing-as-typing-with-paws = <b>{ $name }</b> pikkar með loppum
doing-words-typing = skrifar
doing-words-yapping = blaðrar
doing-words-scribing = párar
doing-words-pondering = veltir vöngum
doing-words-waffling = malar
doing-words-spilling-tea = slúðrar
doing-words-ranting = rausar
doing-words-cooking = eldar eitthvað
doing-words-scheming = bruggar ráð
doing-words-strongly-debating = rökræðir stíft
doing-words-daydreaming = dagdreymir
doing-words-overthinking = ofhugsar
doing-words-typing-with-paws = pikkar með loppum
doing-own-hint = bruggar hefnd
doing-preview-recording = Tekur upp raddskilaboð...
doing-preview-file = Sendir skrá...
doing-preview-image = Sendir mynd...
doing-preview-video = Sendir myndband...
doing-preview-audio = Sendir hljóðskrá...
doing-preview-voice = Sendir raddskilaboð...

hidden-blocked = Skilaboð frá notanda sem þú lokaðir á

hidden-unauthorized = Sendandi án heimildar

hidden-no-send = Sent án heimildar til að skrifa hér

hidden-timed-out = Sent í tímabundinni þöggun

hidden-blocked-run = { $count ->
    [one] { $count } skilaboð frá notanda sem þú lokaðir á
   *[other] { $count } skilaboð frá notanda sem þú lokaðir á
}

hidden-hide = { $what } · Fela

system-left = <b>{ $name }</b> yfirgaf spjallið

system-joined = <b>{ $name }</b> bættist við

system-joined-via = <b>{ $name }</b> bættist við með hlekknum { $link }

system-removed = Notandinn <b>{ $name }</b> var fjarlægður

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> skipti um bakgrunn
    [one] <b>{ $name }</b> skipti { $count } sinni um bakgrunn
   *[other] <b>{ $name }</b> skipti { $count } sinnum um bakgrunn
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> fjarlægði bakgrunninn
    [one] <b>{ $name }</b> fjarlægði bakgrunninn { $count } sinni
   *[other] <b>{ $name }</b> fjarlægði bakgrunninn { $count } sinnum
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> breytti festum skilaboðum
    [one] <b>{ $name }</b> breytti festum skilaboðum { $count } sinni
   *[other] <b>{ $name }</b> breytti festum skilaboðum { $count } sinnum
}

system-hide-title = { $count ->
    [1] Fela þessi kerfisskilaboð?
    [one] Fela þessi { $count } kerfisskilaboð?
   *[other] Fela þessi { $count } kerfisskilaboð?
}

system-hide-text = { $count ->
    [one] Þessi kerfisskilaboð hverfa fyrir fullt og allt hjá öllum í samfélaginu. Ekki er hægt að afturkalla þetta.
   *[other] Þessi kerfisskilaboð hverfa fyrir fullt og allt hjá öllum í samfélaginu. Ekki er hægt að afturkalla þetta.
}

system-timer-set = <b>{ $name }</b> breytti eyðingartíma skilaboða: { $duration }

system-timer-off = <b>{ $name }</b> slökkti á eyðingartíma skilaboða

system-via-tip = Boðshlekkur frá { $name }

compose-lock-blocked = Opnaðu á notandann til að senda skilaboð

compose-lock-dissolved = Þetta samfélag hefur verið lagt niður.

compose-lock-no-permission = Þú getur ekki sent skilaboð á þessari rás

compose-lock-key-pending = Lykillinn sem þú þarft til að skrifa hér er á leiðinni

compose-lock-timed-out = Tímabundin þöggun til { $until }

chat-end-blocked = Lokað: þú færð engin ný skilaboð frá þessum notanda

chat-end-dissolved = Eigandinn lagði þetta samfélag niður.

chat-end-dissolved-named = Eigandinn lagði samfélagið { $name } niður.

wallpaper-remove-title = Fjarlægja bakgrunninn?

wallpaper-remove-text = Bakgrunnurinn hverfur og sjálfgefna þemað kemur í staðinn, líka hjá viðmælandanum og í öðrum tækjum þínum.

wallpaper-uploading = Hleð upp…

wallpaper-uploading-percent = Hleð upp… { $percent }%

block-user-title = Loka á notanda

block-user-text = Viltu loka á þennan notanda? Þú færð þá ekki lengur bein skilaboð frá viðkomandi.

chat-notify-failed = Tilkynningastillingar

chat-mute-failed = Þagga

unread-jump-syncing = Samstilli…

unread-jump-syncing-percent = Samstilli… { $percent }%

unread-jump-unreachable = Ekki tókst að finna fyrstu ólesnu skilaboðin.

emoji-unavailable-title = Tjákn ekki tiltækt

emoji-unavailable-text = Ekki tókst að sækja tjáknið. Kannski er netþjónninn ótengdur eða búið að fjarlægja skrána.

emoji-unavailable-why = Ekki tókst að sækja tjáknið ({ $why }).

block-user-done = Lokað á notanda

unblock-user-done = Opnað á notanda

unblock-user-title = Opna á notanda

unblock-user-text = Viltu opna aftur á notandann { $name }?

request-accept-failed = Ekki tókst að samþykkja

wallpaper-remove-failed = Ekki tókst að fjarlægja bakgrunninn

wallpaper-processing = Vinn úr mynd...

wallpaper-bad-image = Ekki tókst að nota þessa mynd

wallpaper-edit-mode = Kveikt er á breytingaham.

wallpaper-static-title = Aðeins kyrrstæðir bakgrunnar

wallpaper-static-text = Bakgrunnar í Vector hreyfast ekki. Við notuðum því fyrsta rammann úr myndinni þinni.

wallpaper-hidden-title = Bakgrunnur spjalls

wallpaper-hidden-text = Bakgrunnurinn er kominn á sinn stað. Kveiktu á <b>Stillingar → Útlit → Bakgrunnur spjalls</b> til að sjá hann.

wallpaper-not-sent = Ekki tókst að senda bakgrunninn

chat-notes = Minnispunktar

chat-notes-subtitle = Dulkóðaðir og aðeins fyrir þig

chat-call = Hringja

chat-options = Valkostir spjalls

chat-menu-self-destruct = Eyðingartími skilaboða

chat-menu-auto-translate = Þýða sjálfkrafa

chat-menu-edit-channel = Breyta rás

chat-menu-wallpaper-change = Skipta um bakgrunn

chat-menu-wallpaper-remove = Fjarlægja bakgrunn

self-destruct-permanent = Eyðast ekki

self-destruct-channel = Eins og rásin ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } ár
   *[other] { $count } ár
}

self-destruct-weeks = { $count ->
    [one] { $count } vika
   *[other] { $count } vikur
}

self-destruct-days = { $count ->
    [one] { $count } dagur
   *[other] { $count } dagar
}

self-destruct-hours = { $count ->
    [one] { $count } klukkustund
   *[other] { $count } klukkustundir
}

self-destruct-minutes = { $count ->
    [one] { $count } mínúta
   *[other] { $count } mínútur
}

self-destruct-seconds = { $count ->
    [one] { $count } sekúnda
   *[other] { $count } sekúndur
}

chat-timeline = Skilaboð

day-divider = <b>{ $day }</b>, { $time }

history-loading = Hleð eldri skilaboðum…

history-failed = Ekki tókst að hlaða eldri skilaboðum

history-retry = Reyna aftur

chat-unread-divider = Nýtt

chat-start-channel-title = Velkomin á rásina #{ $name }

chat-start-channel = Þetta er upphaf rásarinnar.

chat-start-channel-alone = Þetta er blábyrjunin á rásinni. Heilsaðu endilega! 👋

chat-start-limited = Hér byrja skilaboðin sem þú getur séð.

chat-start-notes = Hér byrja minnispunktarnir þínir.

chat-start-dm = Þetta er upphaf samtalsins.

unread-jump-lots = Þú átt ansi mörg ólesin skilaboð. Viltu halda áfram að hlaða þeim?

unread-jump-count = { NUMBER($count) }+ ný skilaboð

request-title = Skilaboðabeiðni

request-load-pictures = Samþykktu til að sækja myndefni og prófíl

request-load = Samþykktu til að sækja myndefni

request-block = Loka á

request-accept = Samþykkja

emoji-why-cancelled = Hætt við

emoji-why-not-found = Fannst ekki

emoji-why-invalid = Ógild mynd

emoji-why-too-large = Of stór mynd

emoji-why-no-cache = Engin skyndiminnismappa

emoji-why-bad-url = Ógild vefslóð tjákns

emoji-why-integrity = Myndskráin reyndist skemmd eða breytt

wallpaper-blur = Móða

wallpaper-brightness = Birta

react-by-1 = viðbragð frá { $a }

react-by-2 = viðbrögð frá { $a } og { $b }

react-by-3 = viðbrögð frá { $a }, { $b } og { $c }

react-by-more = { $count ->
    [one] viðbrögð frá { $a }, { $b }, { $c } og { $count } í viðbót
   *[other] viðbrögð frá { $a }, { $b }, { $c } og { $count } í viðbót
}

react-details = Hægrismelltu til að sjá nánar

jump-present = Fara í nýjustu skilaboðin

jump-new = { $count ->
    [one] { $count } ný skilaboð
   *[other] { $count } ný skilaboð
}

jump-new-many = 99+ ný skilaboð

share-choose-chat = Veldu spjall til að áframsenda í

self-destruct-share-failed = Eyðingartímanum var ekki breytt
self-destruct-unshared = Nýjustu skilaboðin frá { $name } eru ekki stillt á að hverfa. Kannski deilir appið hinum megin ekki eyðingartímanum enn.
