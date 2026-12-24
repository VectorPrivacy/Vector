### eu: machine-drafted, awaiting review by native speakers.

day-today = Gaur

day-yesterday = Atzo

typing-dm = Idazten…

typing-group = { $count ->
    [1] { $first } idazten ari da…
    [2] { $first } eta { $second } idazten ari dira…
    [3] { $first }, { $second } eta { $third } idazten ari dira…
   *[other] Hainbat pertsona idazten ari dira…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> idazten ari da
    [2] <b>{ $first }</b> eta <b>{ $second }</b> idazten ari dira
    [3] <b>{ $first }</b>, <b>{ $second }</b> eta <b>{ $third }</b> idazten ari dira
   *[other] Hainbat pertsona idazten ari dira
}

hidden-blocked = Blokeatutako mezua

hidden-unauthorized = Baimenik gabeko egilea

hidden-no-send = Hemen idazteko baimenik gabe bidalia

hidden-timed-out = Isilaldian bidalia

hidden-blocked-run = { $count ->
    [one] Blokeatutako mezu bat
   *[other] Blokeatutako { $count } mezu
}

hidden-hide = { $what } · Ezkutatu

system-left = <b>{ $name }</b> irten da

system-joined = <b>{ $name }</b> sartu da

system-joined-via = <b>{ $name }</b> sartu da { $link } esteka erabiliz

system-removed = <b>{ $name }</b> kanporatu dute

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> erabiltzaileak horma-papera aldatu du
   *[other] <b>{ $name }</b> erabiltzaileak horma-papera { $count } aldiz aldatu du
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> erabiltzaileak horma-papera kendu du
   *[other] <b>{ $name }</b> erabiltzaileak horma-papera { $count } aldiz kendu du
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> erabiltzaileak finkatutako mezuak aldatu ditu
   *[other] <b>{ $name }</b> erabiltzaileak finkatutako mezuak { $count } aldiz aldatu ditu
}

system-hide-title = { $count ->
    [one] Sistemaren mezu hau ezkutatu nahi duzu?
   *[other] Sistemaren { $count } mezu hauek ezkutatu nahi dituzu?
}

system-hide-text = { $count ->
    [one] Sistemaren mezu hau betiko ezkutatuko da komunitateko kide guztientzat. Ezin da desegin.
   *[other] Sistemaren mezu hauek betiko ezkutatuko dira komunitateko kide guztientzat. Ezin da desegin.
}

system-timer-set = <b>{ $name }</b> erabiltzaileak autosuntsitze-tenporizadorea ezarri du: { $duration }

system-timer-off = <b>{ $name }</b> erabiltzaileak autosuntsitze-tenporizadorea desaktibatu du

system-via-tip = { $name } erabiltzailearen gonbidapen-esteka

compose-lock-blocked = Mezuak bidaltzeko, desblokeatu

compose-lock-dissolved = Komunitate hau desegin egin da.

compose-lock-no-permission = Ezin duzu mezurik bidali kanal honetan

compose-lock-key-pending = Hemen idazteko gakoa bidean duzu

compose-lock-timed-out = Isilaldian zaude, data honetara arte: { $until }

chat-end-blocked = Blokeatuta: ez duzu haren mezu berririk jasoko

chat-end-dissolved = Jabeak komunitate hau desegin du.

chat-end-dissolved-named = Jabeak { $name } desegin du.

wallpaper-remove-title = Horma-papera kendu nahi duzu?

wallpaper-remove-text = Horma-papera kendu eta gai lehenetsia itzuliko da. Aldaketa zure kontaktuari eta zure beste gailuei ere iritsiko zaie.

wallpaper-uploading = Igotzen…

wallpaper-uploading-percent = Igotzen… % { $percent }

block-user-title = Blokeatu erabiltzailea

block-user-text = Ziur erabiltzaile hau blokeatu nahi duzula? Ez duzu haren mezu zuzen gehiagorik jasoko.

chat-notify-failed = Jakinarazpen-ezarpenak

chat-mute-failed = Mututu

unread-jump-syncing = Sinkronizatzen…

unread-jump-syncing-percent = Sinkronizatzen… % { $percent }

unread-jump-unreachable = Ezin izan da irakurri gabeko lehen mezura iritsi.

emoji-unavailable-title = Emojia ez dago erabilgarri

emoji-unavailable-text = Ezin izan da emoji hau kargatu (baliteke zerbitzaria deskonektatuta egotea edo fitxategia ezabatu izana).

emoji-unavailable-why = Ezin izan da emoji hau kargatu ({ $why }).

block-user-done = Erabiltzailea blokeatuta

unblock-user-done = Erabiltzailea desblokeatuta

unblock-user-title = Desblokeatu erabiltzailea

unblock-user-text = Ziur { $name } desblokeatu nahi duzula?

request-accept-failed = Ezin izan da onartu

wallpaper-remove-failed = Ezin izan da horma-papera kendu

wallpaper-processing = Irudia prestatzen…

wallpaper-bad-image = Ezin izan da irudi hori erabili

wallpaper-edit-mode = Edizio modua aktibatuta dago.

wallpaper-static-title = Horma-paper geldiak bakarrik

wallpaper-static-text = Vector-en horma-paperak ez dira mugitzen. Zure irudiaren lehen fotograma erabili dugu.

wallpaper-hidden-title = Horma-papera

wallpaper-hidden-text = Horma-papera jarrita dago. Ikusi ahal izateko, aktibatu <b>Ezarpenak → Pantaila → Horma-papera</b>.

wallpaper-not-sent = Ezin izan da horma-papera bidali

chat-notes = Oharrak

chat-notes-subtitle = Zuretzako ohar zifratuak

chat-call = Deitu

chat-options = Txataren aukerak

chat-menu-self-destruct = Autosuntsitze-tenporizadorea

chat-menu-auto-translate = Itzulpen automatikoa

chat-menu-edit-channel = Editatu kanala

chat-menu-wallpaper-change = Aldatu horma-papera

chat-menu-wallpaper-remove = Kendu horma-papera

self-destruct-permanent = Betikoa

self-destruct-channel = Kanalaren tenporizadorea ({ $duration })

self-destruct-years = { $count ->
    [one] Urtebete
   *[other] { $count } urte
}

self-destruct-weeks = { $count ->
    [one] Astebete
   *[other] { $count } aste
}

self-destruct-days = { $count ->
    [one] Egun bat
   *[other] { $count } egun
}

self-destruct-hours = { $count ->
    [one] Ordubete
   *[other] { $count } ordu
}

self-destruct-minutes = { $count ->
    [one] Minutu bat
   *[other] { $count } minutu
}

self-destruct-seconds = { $count ->
    [one] Segundo bat
   *[other] { $count } segundo
}

chat-timeline = Mezuak

day-divider = <b>{ $day }</b>, { $time }

history-loading = Mezu zaharragoak kargatzen…

history-failed = Ezin izan dira mezu zaharragoak kargatu

history-retry = Saiatu berriro

chat-unread-divider = Berriak

chat-start-channel-title = Ongi etorri #{ $name } kanalera

chat-start-channel = Hemen hasten da kanala.

chat-start-channel-alone = Hementxe hasten da kanala. Agurtu! 👋

chat-start-limited = Hemen hasten da zure historia.

chat-start-notes = Hemen hasten dira zure oharrak.

chat-start-dm = Hemen hasten da zuen elkarrizketa.

unread-jump-lots = Mezu asko dituzu irakurri gabe: kargatzen jarraitu?

unread-jump-count = { NUMBER($count) }+ mezu berri

request-title = Mezu-eskaera

request-load-pictures = Onartu irudiak eta profila kargatzeko

request-load = Onartu irudiak eta bideoak kargatzeko

request-block = Blokeatu

request-accept = Onartu

emoji-why-cancelled = bertan behera utzita

emoji-why-not-found = ez da aurkitu

emoji-why-invalid = irudi baliogabea

emoji-why-too-large = irudia handiegia da

emoji-why-no-cache = ez dago cache-karpetarik

emoji-why-bad-url = emojiaren URLa ez da zuzena

emoji-why-integrity = irudia hondatuta edo aldatuta dago

wallpaper-blur = Lausotzea

wallpaper-brightness = Distira

react-by-1 = erreakzioa: { $a }

react-by-2 = erreakzioak: { $a } eta { $b }

react-by-3 = erreakzioak: { $a }, { $b } eta { $c }

react-by-more = { $count ->
    [one] erreakzioak: { $a }, { $b }, { $c } eta beste bat
   *[other] erreakzioak: { $a }, { $b }, { $c } eta beste { $count }
}

react-details = Xehetasunetarako, egin klik eskuineko botoiarekin

jump-present = Joan azken mezura

jump-new = { $count ->
    [one] Mezu berri bat
   *[other] { $count } mezu berri
}

jump-new-many = 99+ mezu berri

share-choose-chat = Aukeratu zein txatetara birbidali

self-destruct-share-failed = Autosuntsitze-tenporizadorea ez da aldatu

self-destruct-unshared = { $name } erabiltzailearen azken mezua ez dago desagertzeko jarrita. Baliteke haren aplikazioak tenporizadorea oraindik ez partekatzea.
