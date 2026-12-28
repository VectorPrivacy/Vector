### cy: machine-drafted, awaiting review by native speakers.

day-today = Heddiw

day-yesterday = Ddoe

typing-dm = Yn teipio…

typing-group = { $count ->
    [1] Mae { $first } yn teipio…
    [2] Mae { $first } & { $second } yn teipio…
    [3] Mae { $first }, { $second } & { $third } yn teipio…
   *[other] Mae sawl un yn teipio…
}

typing-strip = { $count ->
    [1] Mae <b>{ $first }</b> yn teipio
    [2] Mae <b>{ $first }</b> & <b>{ $second }</b> yn teipio
    [3] Mae <b>{ $first }</b>, <b>{ $second }</b> & <b>{ $third }</b> yn teipio
    [many] Mae { $count } pherson yn teipio
   *[other] Mae { $count } person yn teipio
}
doing-recording = Mae <b>{ $name }</b> yn recordio neges lais
doing-recording-short = Mae <b>{ $name }</b> yn recordio
doing-sending-file = Mae <b>{ $name }</b> yn anfon ffeil
doing-sending-image = Mae <b>{ $name }</b> yn anfon llun
doing-sending-video = Mae <b>{ $name }</b> yn anfon fideo
doing-sending-audio = Mae <b>{ $name }</b> yn anfon ffeil sain
doing-sending-voice = Mae <b>{ $name }</b> yn anfon neges lais
doing-and-others = { $said }; { $count ->
    [one] mae { $count } arall yn teipio hefyd
   *[other] mae { $count } arall yn teipio hefyd
}
doing-as-yapping = Mae <b>{ $name }</b> yn clebran
doing-as-scribing = Mae <b>{ $name }</b> yn sgriblo
doing-as-pondering = Mae <b>{ $name }</b> yn pendroni
doing-as-waffling = Mae <b>{ $name }</b> yn malu awyr
doing-as-spilling-tea = Mae <b>{ $name }</b> yn hel clecs
doing-as-ranting = Mae <b>{ $name }</b> yn rhefru
doing-as-cooking = Mae <b>{ $name }</b> yn coginio
doing-as-scheming = Mae <b>{ $name }</b> yn cynllwynio
doing-as-strongly-debating = Mae <b>{ $name }</b> yn dadlau’n frwd
doing-as-daydreaming = Mae <b>{ $name }</b> yn pensynnu
doing-as-overthinking = Mae <b>{ $name }</b> yn gor-feddwl
doing-as-typing-with-paws = Mae <b>{ $name }</b> yn teipio â phawennau
doing-words-typing = yn teipio
doing-words-yapping = yn clebran
doing-words-scribing = yn sgriblo
doing-words-pondering = yn pendroni
doing-words-waffling = yn malu awyr
doing-words-spilling-tea = yn hel clecs
doing-words-ranting = yn rhefru
doing-words-cooking = yn coginio
doing-words-scheming = yn cynllwynio
doing-words-strongly-debating = yn dadlau’n frwd
doing-words-daydreaming = yn pensynnu
doing-words-overthinking = yn gor-feddwl
doing-words-typing-with-paws = yn teipio â phawennau
doing-own-hint = yn cynllunio dial
doing-preview-recording = Wrthi’n recordio neges lais…
doing-preview-file = Wrthi’n anfon ffeil…
doing-preview-image = Wrthi’n anfon llun…
doing-preview-video = Wrthi’n anfon fideo…
doing-preview-audio = Wrthi’n anfon ffeil sain…
doing-preview-voice = Wrthi’n anfon neges lais…

hidden-blocked = Neges wedi’i blocio

hidden-unauthorized = Neges gan rywun heb ganiatâd

hidden-no-send = Neges heb ganiatâd i bostio yma

hidden-timed-out = Neges a anfonwyd yn ystod saib

hidden-blocked-run = { $count ->
    [1] { $count } neges wedi’i blocio
   *[other] { $count } neges wedi’u blocio
}

hidden-hide = { $what } · Cuddio

system-left = Mae <b>{ $name }</b> wedi gadael

system-joined = Mae <b>{ $name }</b> wedi ymuno

system-joined-via = Mae <b>{ $name }</b> wedi ymuno drwy { $link }

system-removed = Tynnwyd <b>{ $name }</b> o’r sgwrs

system-wallpaper-changed = { $count ->
    [1] Newidiodd <b>{ $name }</b> y papur wal
    [2] Newidiodd <b>{ $name }</b> y papur wal { $count } waith
   *[other] Newidiodd <b>{ $name }</b> y papur wal { $count } gwaith
}

system-wallpaper-removed = { $count ->
    [1] Tynnodd <b>{ $name }</b> y papur wal
    [2] Tynnodd <b>{ $name }</b> y papur wal { $count } waith
   *[other] Tynnodd <b>{ $name }</b> y papur wal { $count } gwaith
}

system-pins-modified = { $count ->
    [1] Newidiodd <b>{ $name }</b> y negeseuon wedi’u pinio
    [2] Newidiodd <b>{ $name }</b> y negeseuon wedi’u pinio { $count } waith
   *[other] Newidiodd <b>{ $name }</b> y negeseuon wedi’u pinio { $count } gwaith
}

system-hide-title = { $count ->
    [1] Cuddio’r neges system hon?
   *[other] Cuddio’r { $count } neges system yma?
}

system-hide-text = { $count ->
    [1] Bydd y neges system hon yn cael ei chuddio am byth rhag pawb yn y Gymuned. Does dim modd dadwneud hyn.
   *[other] Bydd y negeseuon system hyn yn cael eu cuddio am byth rhag pawb yn y Gymuned. Does dim modd dadwneud hyn.
}

system-timer-set = Gosododd <b>{ $name }</b> yr amserydd hunan-ddileu: { $duration }

system-timer-off = Diffoddodd <b>{ $name }</b> yr amserydd hunan-ddileu

system-via-tip = Dolen wahodd gan { $name }

compose-lock-blocked = Dadflociwch i anfon negeseuon

compose-lock-dissolved = Mae’r Gymuned hon wedi’i diddymu.

compose-lock-no-permission = Chewch chi ddim anfon negeseuon yn y sianel hon

compose-lock-key-pending = Mae’ch allwedd i bostio yma ar ei ffordd

compose-lock-timed-out = Rydych chi ar saib tan { $until }

chat-end-blocked = Wedi blocio: fyddwch chi ddim yn cael negeseuon newydd ganddyn nhw

chat-end-dissolved = Mae’r perchennog wedi diddymu’r Gymuned hon.

chat-end-dissolved-named = Mae’r perchennog wedi diddymu’r Gymuned { $name }.

wallpaper-remove-title = Tynnu’r papur wal?

wallpaper-remove-text = Bydd hyn yn tynnu’r papur wal ac yn mynd yn ôl i’r thema arferol. Bydd eich cyswllt a’ch dyfeisiau eraill yn gweld y newid hefyd.

wallpaper-uploading = Wrthi’n uwchlwytho…

wallpaper-uploading-percent = Wrthi’n uwchlwytho… { $percent }%

block-user-title = Blocio’r defnyddiwr

block-user-text = Ydych chi’n siŵr eich bod am flocio’r defnyddiwr hwn? Fyddwch chi ddim yn cael negeseuon uniongyrchol ganddyn nhw mwyach.

chat-notify-failed = Gosodiadau hysbysiadau

chat-mute-failed = Tewi

unread-jump-syncing = Wrthi’n cysoni…

unread-jump-syncing-percent = Wrthi’n cysoni… { $percent }%

unread-jump-unreachable = Methu cyrraedd y neges gyntaf heb ei darllen.

emoji-unavailable-title = Emoji ddim ar gael

emoji-unavailable-text = Methu llwytho’r emoji hwn (efallai fod y gweinydd all-lein, neu fod y ffeil wedi’i thynnu).

emoji-unavailable-why = Methu llwytho’r emoji hwn ({ $why }).

block-user-done = Defnyddiwr wedi’i flocio

unblock-user-done = Defnyddiwr wedi’i ddadflocio

unblock-user-title = Dadflocio’r defnyddiwr

unblock-user-text = Ydych chi’n siŵr eich bod am ddadflocio { $name }?

request-accept-failed = Methu derbyn

wallpaper-remove-failed = Papur wal heb ei dynnu

wallpaper-processing = Wrthi’n prosesu’r llun…

wallpaper-bad-image = Methu defnyddio’r llun hwnnw

wallpaper-edit-mode = Mae’r modd golygu ymlaen.

wallpaper-static-title = Papur wal llonydd yn unig

wallpaper-static-text = Dydy papurau wal Vector ddim yn symud. Rydyn ni wedi defnyddio ffrâm gyntaf eich llun yn lle hynny.

wallpaper-hidden-title = Papur wal yn y cefndir

wallpaper-hidden-text = Mae’ch papur wal wedi’i osod. Os ydych am ei weld, trowch hwn ymlaen: <b>Gosodiadau → Arddangos → Papur wal yn y cefndir</b>.

wallpaper-not-sent = Papur wal heb ei anfon

chat-notes = Nodiadau

chat-notes-subtitle = Nodiadau i chi’ch hun, wedi’u hamgryptio

chat-call = Galw

chat-options = Dewisiadau’r sgwrs

chat-menu-self-destruct = Amserydd hunan-ddileu

chat-menu-auto-translate = Cyfieithu’n awtomatig

chat-menu-edit-channel = Golygu’r sianel

chat-menu-wallpaper-change = Newid y papur wal

chat-menu-wallpaper-remove = Tynnu’r papur wal

self-destruct-permanent = Parhaol

self-destruct-channel = Amserydd y sianel ({ $duration })

self-destruct-years = { $count ->
    [1] { $count } flwyddyn
    [2] { $count } flynedd
    [3] { $count } blynedd
    [4] { $count } blynedd
    [6] { $count } blynedd
   *[other] { $count } mlynedd
}

self-destruct-weeks = { $count } wythnos

self-destruct-days = { $count ->
    [2] { $count } ddiwrnod
   *[other] { $count } diwrnod
}

self-destruct-hours = { $count } awr

self-destruct-minutes = { $count ->
    [2] { $count } funud
   *[other] { $count } munud
}

self-destruct-seconds = { $count } eiliad

chat-timeline = Negeseuon

day-divider = <b>{ $day }</b>, { $time }

history-loading = Wrthi’n llwytho negeseuon hŷn…

history-failed = Methu llwytho negeseuon hŷn

history-retry = Ceisio eto

chat-unread-divider = Newydd

chat-start-channel-title = Croeso i #{ $name }

chat-start-channel = Dyma ddechrau’r sianel.

chat-start-channel-alone = Dyma ddechrau’r sianel. Dywedwch helô! 👋

chat-start-limited = Dyma ddechrau’ch hanes.

chat-start-notes = Dyma ddechrau’ch nodiadau.

chat-start-dm = Dyma ddechrau’ch sgwrs.

unread-jump-lots = Mae llawer o negeseuon heb eu darllen. Dal i lwytho?

unread-jump-count = { NUMBER($count) }+ neges newydd

request-title = Cais am sgwrs

request-load-pictures = Derbyniwch i lwytho’r cyfryngau a’r proffil

request-load = Derbyniwch i lwytho’r cyfryngau

request-block = Blocio

request-accept = Derbyn

emoji-why-cancelled = Wedi’i ganslo

emoji-why-not-found = Heb ei ganfod

emoji-why-invalid = Llun annilys

emoji-why-too-large = Llun rhy fawr

emoji-why-no-cache = Dim ffolder storfa dros dro

emoji-why-bad-url = URL emoji annilys

emoji-why-integrity = Methodd y llun y gwiriad diogelwch

wallpaper-blur = Pylu

wallpaper-brightness = Disgleirdeb

react-by-1 = adwaith gan { $a }

react-by-2 = adwaith gan { $a } & { $b }

react-by-3 = adwaith gan { $a }, { $b } & { $c }

react-by-more = adwaith gan { $a }, { $b }, { $c } & { $count } arall

react-details = De-gliciwch am fanylion

jump-present = Neidio i’r diweddaraf

jump-new = { $count } neges newydd

jump-new-many = 99+ neges newydd

share-choose-chat = Dewiswch sgwrs i anfon hyn ymlaen iddi

self-destruct-share-failed = Amserydd hunan-ddileu heb ei newid

self-destruct-unshared = Dydy neges ddiweddaraf { $name } ddim wedi’i gosod i ddiflannu. Efallai nad yw eu hap yn rhannu’r amserydd eto.
