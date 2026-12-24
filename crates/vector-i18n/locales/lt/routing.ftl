### lt: machine-drafted, awaiting review by native speakers.

routing-standard = Įprastas

routing-in-use = Naudojama

routing-choose = Pasirink, kaip Vector jungsis prie tinklo.

routing-missing = Šioje versijoje { $network } nėra.

routing-direct-note = Prie perdavimo ir kitų serverių jungiamasi tiesiogiai.

routing-connected = Prisijungta.

routing-bootstrapping-at = Jungiamasi prie tinklo { $percent } %…

routing-bootstrapping = Jungiamasi prie tinklo…

routing-failed = Nepavyko paleisti.

routing-starting = Paleidžiama…

routing-connected-inside = Prisijungta tik I2P viduje.

routing-finding-router = Ieškoma maršrutizatoriaus…

routing-building-tunnels = Kuriami tuneliai…

routing-not-in-use = Nenaudojama.

routing-held-call = Kad galėtum pakeisti tinklą, baik skambutį.

routing-held-tor = Palauk, kol Tor baigs jungtis.

routing-retrying-in = Vėl bandoma po { $seconds } s.

routing-retry-now = Bandyti dabar

routing-retry = Bandyti dar kartą

routing-choose-title = Pasirink tinklą

routing-tor-title = Siųsti srautą per Tor

routing-direct-title = Tiesioginis ryšys

routing-route-through = Siųsti srautą per { $network }

routing-spoken-connected = { $network }: prisijungta.

routing-spoken-failed = { $network }: nepavyko paleisti.

routing-spoken-connecting = { $network }: jungiamasi.

routing-visit-tor = Atidaryti torproject.org

routing-use = Naudoti „{ $network }“

routing-tor-external = Naudoti veikiantį Tor

routing-save = Išsaugoti

routing-find = Rasti

routing-port = Prievadas

routing-found-tor-browser = Rasta „Tor Browser“, prievadas { $port }.

routing-found-tor = Rastas Tor, prievadas { $port }.

routing-no-tor = Tor nerastas. Atidaryk „Tor Browser“ arba paleisk tor.

routing-bridges = Naudoti tiltus

routing-multi-circuit = Kelios grandinės

routing-bridges-none = Tiltų nenustatyta.

routing-bridges-count = { $count ->
    [one] Nustatytas { $count } tiltas
    [few] Nustatyti { $count } tiltai
    [many] Nustatyta { $count } tilto
   *[other] Nustatyta { $count } tiltų
}

routing-obfs4-missing = obfs4 tiltams reikia įdiegto obfs4proxy. Kol jo nėra, išsaugoti nepavyks.

routing-bridges-hint = Po vieną tiltą eilutėje. Rekomenduojama obfs4 (apeina DPI). Privatiems tiltams tinka ir paprastas formatas: IP:prievadas ir kontrolinis kodas.

routing-bridges-get = Tiltų gausi svetainėje bridges.torproject.org.

routing-apply-reconnect = Taikyti ir jungtis iš naujo

routing-circuit-new-tip = Sukurti naują grandinę

routing-circuit-new = Nauja

routing-circuits = Grandinės

routing-circuit-active = Aktyvi grandinė

routing-circuits-external = Grandines kuria tas jau veikiantis Tor. Paspaudus „Nauja“, kiekvienas serveris gauna naują grandinę.

routing-circuits-active = { $count ->
    [one] aktyvi grandinė
    [few] aktyvios grandinės
    [many] aktyvios grandinės
   *[other] aktyvių grandinių
}

routing-circuits-across = { $hosts ->
    [one] skirta { $hosts } serveriui. Kiekvieno grandinę rasi jo informacijoje.
    [few] skirta { $hosts } serveriams. Kiekvieno grandinę rasi jo informacijoje.
    [many] skirta { $hosts } serverio. Kiekvieno grandinę rasi jo informacijoje.
   *[other] skirta { $hosts } serverių. Kiekvieno grandinę rasi jo informacijoje.
}

routing-circuit-building = Kuriama grandinė…

routing-circuit-failed = Nepavyko: { $error }

routing-circuit-none = Aktyvių grandinių nėra.

routing-hop-guard = Įėjimas

routing-hop-middle = Tarpinis

routing-hop-exit = Išėjimas

routing-hop-onion = Onion

routing-hop-rendezvous = Susitikimas

routing-hop-bridge = { $position } · Tiltas

routing-connection = Ryšys

routing-test = Išbandyti

routing-router = Maršrutizatorius

routing-signs-in-as = Prisijungiama vardu { $user }.

routing-remove = Pašalinti

routing-sam-password = SAM slaptažodis

routing-username = Naudotojo vardas

routing-password = Slaptažodis

routing-add-sam-password = Pridėti SAM slaptažodį

routing-address = Adresas

routing-address-account = tavo perdavimo serveriams

routing-address-shared = kitiems serveriams

routing-new-address = Naujas adresas

routing-renew = Atnaujinti

routing-i2p-only = Tik I2P

routing-stranded = Nė vieno tavo perdavimo serverio nėra I2P tinkle.

routing-open-network = Atidaryti tinklą

routing-only-note = Tik I2P serveriai ir tavo pridėti I2P adresai.

routing-outproxies = Išėjimo tarpiniai serveriai

routing-reset = Atkurti

routing-move-up = Perkelti aukštyn

routing-move-down = Perkelti žemyn

routing-stale = Paskutiniai žinomi duomenys. I2P neprisijungęs.

routing-on = Įjungta

routing-off = Išjungta

routing-name = Pavadinimas

routing-add-outproxy = Pridėti išėjimo tarpinį serverį

routing-outproxies-max = Didžiausias išėjimo tarpinių serverių skaičius – { $count }.

routing-foot = Veikia su i2pd arba Java I2P, kai įjungtas SAM.

routing-health-untried = Neišbandyta

routing-health-resting = Pauzė { $minutes } min

routing-health-failing = Stringa

routing-health-ok = Veikia

routing-health-ok-except = Veikia, išskyrus prievadą { $ports }

routing-health-refuses = Atmeta prievadą { $ports }

routing-health-unreached = Dar nepasiekta

routing-notice-router-unreachable = I2P maršrutizatorius neatsako.

routing-notice-sam-refused = Šiame prievade nėra I2P maršrutizatoriaus.

routing-notice-sam-too-old = I2P maršrutizatorius per senas.

routing-notice-sam-auth-required = I2P maršrutizatorius prašo slaptažodžio.

routing-notice-sam-auth-failed = I2P maršrutizatorius atmetė slaptažodį.

routing-notice-session-failed = I2P maršrutizatorius neatidarė seanso.

routing-notice-session-lost = Iš naujo jungiamasi prie I2P.

routing-notice-tor-failed = Tor nepavyko prisijungti.

routing-notice-not-starting = { $network } nepasileidžia.

routing-notice-unnamed-not-starting = Tinklas nepasileidžia.

routing-notice-stranded = Įjungta „Tik I2P“, bet nė vieno tavo perdavimo serverio nėra I2P tinkle.

routing-notice-no-outproxy = Šiuo metu nepasiekiamas nė vienas išėjimo tarpinis serveris.

routing-new-address-toast = Naudojamas naujas I2P adresas.

routing-port-auto = Automatinis

routing-i2p-only-ask = Įjungti „Tik I2P“?

routing-i2p-only-ask-text = Nė vieno tavo perdavimo serverio nėra I2P tinkle. Vis tiek įjungti „Tik I2P“?

routing-i2p-only-ask-confirm = Įjungti

routing-outproxy-remove-ask = Pašalinti { $name }?

routing-outproxy-remove-text = Vector nebenaudos šio išėjimo tarpinio serverio.

routing-outproxies-reset-ask = Naudoti integruotus išėjimo tarpinius serverius?

routing-outproxies-reset-own = Tavo pridėti išėjimo tarpiniai serveriai bus pašalinti.

routing-outproxies-reset-order = Bus grąžinta pradinė eilės tvarka.

routing-address-copied = Adresas nukopijuotas

routing-no-router = Prievade { $port } I2P maršrutizatorius neatsako.

routing-switch-i2p-ask = Perjungti į I2P?

routing-switch-i2p-text = { $reason } Vis tiek perjungti?

routing-switch = Perjungti

routing-keep-realtime-ask = Palikti miniprogramėlės seansą?

routing-keep-realtime-text = Jis jungiasi tiesiogiai, ne per { $network }.

routing-keep-realtime-end = Baik jį, jei nori, kad viskas eitų per { $network }.

routing-keep = Palikti

routing-end = Baigti

routing-bridges-add-apply = Įrašyk tiltų eilutes ir pritaikyk.

routing-bridges-add-save = Įrašyk tiltų eilutes ir išsaugok.

routing-bridges-enabling = Įjungiami tiltai, jungiamasi iš naujo…

routing-bridges-disabling = Išjungiami tiltai, jungiamasi iš naujo…

routing-bridges-applying = Taikoma, jungiamasi iš naujo…

routing-bridges-saving = Išsaugoma…

routing-bridges-enabled = Tiltai įjungti. Tor vėl prisijungė.

routing-bridges-disabled = Tiltai išjungti. Tor vėl prisijungė tiesiogiai.

routing-bridges-on = Tiltai įjungti. Tor jungsis per juos.

routing-bridges-off = Tiltai išjungti. Tor jungsis tiesiogiai.

routing-bridges-saved = Tiltai išsaugoti. Tor juos naudos.

routing-bridges-applied = Tiltai pritaikyti. Tor vėl prisijungė.

routing-port-range = Įrašyk prievadą nuo 1 iki 65535.

routing-pref-not-loaded = Tinklo nustatymas dar neįkeltas.

routing-change-before-login = Čia tinklą galima pakeisti tik prieš prisijungiant.

routing-finish-signer = Pirma užbaik arba atšauk pasirašymo programos prijungimą.

routing-end-call = Kad galėtum pakeisti tinklą, baik skambutį.

routing-save-failed = Nepavyko išsaugoti pasirinkto tinklo. Jis bus naudojamas, kol Vector pasileis iš naujo.

routing-alias-needs-network = Kad patikrintum šį adresą, naudok Tor arba I2P.

routing-alias-own-relays = Vector šių adresų ieško tik tavo perdavimo serveriams.

routing-tor-before-login = Čia Tor galima perjungti tik prieš prisijungiant.

routing-circuit-timeout = Per ilgai kuriama arba skaitoma grandinė (20 s)
