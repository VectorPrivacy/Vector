### lt: machine-drafted, awaiting review by native speakers.

day-today = Šiandien

day-yesterday = Vakar

typing-dm = Rašo...

typing-group = { $count ->
    [1] { $first } rašo...
    [2] { $first } ir { $second } rašo...
    [3] { $first }, { $second } ir { $third } rašo...
   *[other] Rašo keli žmonės...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> rašo
    [2] <b>{ $first }</b> ir <b>{ $second }</b> rašo
    [3] <b>{ $first }</b>, <b>{ $second }</b> ir <b>{ $third }</b> rašo
    [one] { $count } žmogus rašo
    [few] { $count } žmonės rašo
    [many] { $count } žmogaus rašo
   *[other] { $count } žmonių rašo
}
doing-recording = <b>{ $name }</b> įrašinėja balso žinutę
doing-recording-short = <b>{ $name }</b> įrašinėja
doing-sending-file = <b>{ $name }</b> siunčia failą
doing-sending-image = <b>{ $name }</b> siunčia nuotrauką
doing-sending-video = <b>{ $name }</b> siunčia vaizdo įrašą
doing-sending-audio = <b>{ $name }</b> siunčia garso failą
doing-sending-voice = <b>{ $name }</b> siunčia balso žinutę
doing-and-others = { $said }, { $count ->
    [one] dar { $count } žmogus rašo
    [few] dar { $count } žmonės rašo
    [many] dar { $count } žmogaus rašo
   *[other] dar { $count } žmonių rašo
}
doing-as-yapping = <b>{ $name }</b> plepa
doing-as-scribing = <b>{ $name }</b> keverzoja
doing-as-pondering = <b>{ $name }</b> mąsto
doing-as-waffling = <b>{ $name }</b> pila vandenį
doing-as-spilling-tea = <b>{ $name }</b> neša paskalas
doing-as-ranting = <b>{ $name }</b> burba
doing-as-cooking = <b>{ $name }</b> kažką verda
doing-as-scheming = <b>{ $name }</b> rezga planą
doing-as-strongly-debating = <b>{ $name }</b> karštai ginčijasi
doing-as-daydreaming = <b>{ $name }</b> svajoja
doing-as-overthinking = <b>{ $name }</b> persimąsto
doing-as-typing-with-paws = <b>{ $name }</b> rašo letenėlėmis
doing-words-typing = rašo
doing-words-yapping = plepa
doing-words-scribing = keverzoja
doing-words-pondering = mąsto
doing-words-waffling = pila vandenį
doing-words-spilling-tea = neša paskalas
doing-words-ranting = burba
doing-words-cooking = kažką verda
doing-words-scheming = rezga planą
doing-words-strongly-debating = karštai ginčijasi
doing-words-daydreaming = svajoja
doing-words-overthinking = persimąsto
doing-words-typing-with-paws = rašo letenėlėmis
doing-own-hint = planuoja kerštą
doing-preview-recording = Įrašinėja balso žinutę...
doing-preview-file = Siunčia failą...
doing-preview-image = Siunčia nuotrauką...
doing-preview-video = Siunčia vaizdo įrašą...
doing-preview-audio = Siunčia garso failą...
doing-preview-voice = Siunčia balso žinutę...

hidden-blocked = Užblokuota žinutė

hidden-unauthorized = Autorius neturi teisės rašyti

hidden-no-send = Parašyta ten, kur autoriui neleidžiama

hidden-timed-out = Išsiųsta laikino nutildymo metu

hidden-blocked-run = { $count ->
    [one] { $count } užblokuota žinutė
    [few] { $count } užblokuotos žinutės
    [many] { $count } užblokuotos žinutės
   *[other] { $count } užblokuotų žinučių
}

hidden-hide = { $what } · Slėpti

system-left = <b>{ $name }</b> išėjo

system-joined = <b>{ $name }</b> prisijungė

system-joined-via = <b>{ $name }</b> prisijungė per { $link }

system-removed = Narys <b>{ $name }</b> pašalintas

system-wallpaper-changed = { $count ->
    [1] <b>{ $name }</b> pakeitė foną
    [one] <b>{ $name }</b> pakeitė foną { $count } kartą
    [few] <b>{ $name }</b> pakeitė foną { $count } kartus
    [many] <b>{ $name }</b> pakeitė foną { $count } karto
   *[other] <b>{ $name }</b> pakeitė foną { $count } kartų
}

system-wallpaper-removed = { $count ->
    [1] <b>{ $name }</b> pašalino foną
    [one] <b>{ $name }</b> pašalino foną { $count } kartą
    [few] <b>{ $name }</b> pašalino foną { $count } kartus
    [many] <b>{ $name }</b> pašalino foną { $count } karto
   *[other] <b>{ $name }</b> pašalino foną { $count } kartų
}

system-pins-modified = { $count ->
    [1] <b>{ $name }</b> pakeitė prisegtas žinutes
    [one] <b>{ $name }</b> pakeitė prisegtas žinutes { $count } kartą
    [few] <b>{ $name }</b> pakeitė prisegtas žinutes { $count } kartus
    [many] <b>{ $name }</b> pakeitė prisegtas žinutes { $count } karto
   *[other] <b>{ $name }</b> pakeitė prisegtas žinutes { $count } kartų
}

system-hide-title = { $count ->
    [1] Slėpti šią sistemos žinutę?
    [one] Slėpti { $count } sistemos žinutę?
    [few] Slėpti { $count } sistemos žinutes?
    [many] Slėpti { $count } sistemos žinutės?
   *[other] Slėpti { $count } sistemos žinučių?
}

system-hide-text = { $count ->
    [1] Ši sistemos žinutė bus visam laikui paslėpta visiems bendruomenės nariams. To atšaukti nebus galima.
    [one] Šios sistemos žinutės bus visam laikui paslėptos visiems bendruomenės nariams. To atšaukti nebus galima.
    [few] Šios sistemos žinutės bus visam laikui paslėptos visiems bendruomenės nariams. To atšaukti nebus galima.
    [many] Šios sistemos žinutės bus visam laikui paslėptos visiems bendruomenės nariams. To atšaukti nebus galima.
   *[other] Šios sistemos žinutės bus visam laikui paslėptos visiems bendruomenės nariams. To atšaukti nebus galima.
}

system-timer-set = <b>{ $name }</b> nustatė žinučių išnykimo laikmatį: { $duration }

system-timer-off = <b>{ $name }</b> išjungė žinučių išnykimo laikmatį

system-via-tip = Kvietimo nuorodą sukūrė { $name }

compose-lock-blocked = Atblokuok, kad galėtum rašyti

compose-lock-dissolved = Ši bendruomenė panaikinta.

compose-lock-no-permission = Šiame kanale rašyti negali

compose-lock-key-pending = Raktas, su kuriuo galėsi čia rašyti, jau pakeliui

compose-lock-timed-out = Laikinas nutildymas iki { $until }

chat-end-blocked = Užblokuota: naujų šio naudotojo žinučių negausi

chat-end-dissolved = Savininkas panaikino šią bendruomenę.

chat-end-dissolved-named = Savininkas panaikino bendruomenę { $name }.

wallpaper-remove-title = Pašalinti foną?

wallpaper-remove-text = Fonas bus pašalintas ir grįš numatytoji tema. Tai pasikeis ir pašnekovui, ir kituose tavo įrenginiuose.

wallpaper-uploading = Įkeliama…

wallpaper-uploading-percent = Įkeliama… { $percent } %

block-user-title = Blokuoti naudotoją

block-user-text = Tikrai blokuoti šį naudotoją? Jo asmeninių žinučių nebegausi.

chat-notify-failed = Pranešimų nustatymai

chat-mute-failed = Nutildymas

unread-jump-syncing = Sinchronizuojama…

unread-jump-syncing-percent = Sinchronizuojama… { $percent } %

unread-jump-unreachable = Nepavyko pasiekti pirmos neskaitytos žinutės.

emoji-unavailable-title = Jaustukas nepasiekiamas

emoji-unavailable-text = Nepavyko įkelti šio jaustuko (gali neveikti serveris arba failas pašalintas).

emoji-unavailable-why = Nepavyko įkelti šio jaustuko ({ $why }).

block-user-done = Naudotojas užblokuotas

unblock-user-done = Naudotojas atblokuotas

unblock-user-title = Atblokuoti naudotoją

unblock-user-text = Tikrai atblokuoti naudotoją { $name }?

request-accept-failed = Nepavyko priimti

wallpaper-remove-failed = Fonas nepašalintas

wallpaper-processing = Apdorojamas paveikslėlis...

wallpaper-bad-image = Šio paveikslėlio naudoti nepavyko

wallpaper-edit-mode = Įjungtas redagavimo režimas.

wallpaper-static-title = Tik nejudantys fonai

wallpaper-static-text = Vector fonai nejuda. Panaudojome pirmą paveikslėlio kadrą.

wallpaper-hidden-title = Pokalbio fonas

wallpaper-hidden-text = Fonas nustatytas. Kad jį matytum, įjunk <b>Nustatymai → Išvaizda → Pokalbio fonas</b>.

wallpaper-not-sent = Fonas neišsiųstas

chat-notes = Užrašai

chat-notes-subtitle = Šifruoti užrašai sau

chat-call = Skambinti

chat-options = Pokalbio parinktys

chat-menu-self-destruct = Žinučių išnykimo laikmatis

chat-menu-auto-translate = Automatinis vertimas

chat-menu-edit-channel = Redaguoti kanalą

chat-menu-wallpaper-change = Keisti foną

chat-menu-wallpaper-remove = Pašalinti foną

self-destruct-permanent = Neišnyksta

self-destruct-channel = Kanalo laikmatis ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } metai
    [few] { $count } metai
    [many] { $count } metų
   *[other] { $count } metų
}

self-destruct-weeks = { $count ->
    [one] { $count } savaitė
    [few] { $count } savaitės
    [many] { $count } savaitės
   *[other] { $count } savaičių
}

self-destruct-days = { $count ->
    [one] { $count } diena
    [few] { $count } dienos
    [many] { $count } dienos
   *[other] { $count } dienų
}

self-destruct-hours = { $count ->
    [one] { $count } valanda
    [few] { $count } valandos
    [many] { $count } valandos
   *[other] { $count } valandų
}

self-destruct-minutes = { $count ->
    [one] { $count } minutė
    [few] { $count } minutės
    [many] { $count } minutės
   *[other] { $count } minučių
}

self-destruct-seconds = { $count ->
    [one] { $count } sekundė
    [few] { $count } sekundės
    [many] { $count } sekundės
   *[other] { $count } sekundžių
}

chat-timeline = Žinutės

day-divider = <b>{ $day }</b>, { $time }

history-loading = Įkeliamos senesnės žinutės…

history-failed = Nepavyko įkelti senesnių žinučių

history-retry = Bandyti dar kartą

chat-unread-divider = Nauja

chat-start-channel-title = Sveiki atvykę į #{ $name }

chat-start-channel = Čia kanalo pradžia.

chat-start-channel-alone = Čia pati kanalo pradžia – pasisveikink! 👋

chat-start-limited = Čia tau matomos istorijos pradžia.

chat-start-notes = Čia tavo užrašų pradžia.

chat-start-dm = Čia jūsų pokalbio pradžia.

unread-jump-lots = Daug neskaitytų žinučių: krauti toliau?

unread-jump-count = Naujų žinučių: { NUMBER($count) }+

request-title = Žinutės užklausa

request-load-pictures = Priimk, kad matytum mediją ir profilį

request-load = Priimk, kad matytum mediją

request-block = Blokuoti

request-accept = Priimti

emoji-why-cancelled = Atšaukta

emoji-why-not-found = Nerasta

emoji-why-invalid = Netinkamas paveikslėlis

emoji-why-too-large = Paveikslėlis per didelis

emoji-why-no-cache = Nėra podėlio aplanko

emoji-why-bad-url = Netinkamas jaustuko URL

emoji-why-integrity = Nepavyko patikrinti paveikslėlio vientisumo

wallpaper-blur = Suliejimas

wallpaper-brightness = Šviesumas

react-by-1 = sureagavo { $a }

react-by-2 = sureagavo { $a } ir { $b }

react-by-3 = sureagavo { $a }, { $b } ir { $c }

react-by-more = { $count ->
    [one] sureagavo { $a }, { $b }, { $c } ir dar { $count }
    [few] sureagavo { $a }, { $b }, { $c } ir dar { $count }
    [many] sureagavo { $a }, { $b }, { $c } ir dar { $count }
   *[other] sureagavo { $a }, { $b }, { $c } ir dar { $count }
}

react-details = Išsamiau – spustelėjus dešiniuoju mygtuku

jump-present = Prie naujausių

jump-new = { $count ->
    [one] { $count } nauja žinutė
    [few] { $count } naujos žinutės
    [many] { $count } naujos žinutės
   *[other] { $count } naujų žinučių
}

jump-new-many = 99+ naujų žinučių

share-choose-chat = Pasirink, į kurį pokalbį persiųsti
self-destruct-share-failed = Žinučių išnykimo laikmatis nepakeistas
self-destruct-unshared = Naujausiai { $name } žinutei išnykimas nenustatytas. Gali būti, kad šio žmogaus programėlė dar neperduoda laikmačio.
