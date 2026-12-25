### sl: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector tega strežnika v zadnjem času ni mogel doseči. Dokler se spet ne odzove, gredo nalaganja drugam.

server-notice-maxed = Ena od kvot na tem strežniku je porabljena. Dokler se ne sprosti, gredo nalaganja drugam.

server-notice-no-access = Ta strežnik ne sprejema nalaganj s tvojega računa.

server-notice-disabled = Izklopljeno – sem se nič ne nalaga.

server-remove = Odstrani

server-add-failed = Strežnika ni bilo mogoče dodati

server-disable = Izklopi

server-enable = Vklopi

server-latency = Zakasnitev

server-upload = Nalaganje

server-best = Najboljše

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } nalaganje
    [two] { $count } nalaganji
    [few] { $count } nalaganja
   *[other] { $count } nalaganj
}

server-speed-of-last = { $count ->
    [1] Hitrost zadnjega nalaganja
    [one] Hitrost zadnjih nalaganj ({ $count })
    [two] Hitrost zadnjih { $count } nalaganj
    [few] Hitrost zadnjih { $count } nalaganj
   *[other] Hitrost zadnjih { $count } nalaganj
}

server-meter-of = od { $size }

server-accepts-up-to = Sprejema datoteke do velikosti { $size }.

server-no-access = Ni dostopa

server-member = Član

server-your-plan = Tvoj paket

server-per-file = na datoteko

server-storage = Shramba

server-files = { $count ->
    [one] { $count } datoteka
    [two] { $count } datoteki
    [few] { $count } datoteke
   *[other] { $count } datotek
}

server-today = Danes

server-resets = ponastavitev ob 00.00 UTC

server-caps-title = Kaj vemo doslej

server-caps-blurb = Ta strežnik ne pove, kaj sprejema, zato se Vector uči sproti, ko pošiljaš: katera je največja sprejeta datoteka posamezne vrste in katere vrste zavrača. Nalaganja samodejno usmeri na najprimernejši strežnik.

server-caps-loading = Nalaganje …

server-caps-error = Podatkov o zmožnostih ni bilo mogoče naložiti.

server-caps-none = Podatkov o zmožnostih še ni. Vector omejitve vrst in velikosti datotek za vsak strežnik spoznava sproti, ko pošiljaš datoteke.

server-caps-accepts = Sprejema

server-caps-limited = Omejena velikost

server-caps-rejects = Zavrača

server-cap-encrypted = Šifrirano
    .tip = Preizkušeno s šifriranimi podatki klepetov

server-cap-public = Javno
    .tip = Preizkušeno z javnimi nalaganji (profilna slika, pasica ipd.)

server-cap-max = največ { $size }

server-cap-rejects-from = zavrača ≥ { $size }

server-exists = Strežnik že obstaja

server-not-found = Strežnika ni mogoče najti

server-is-default = Privzetega strežnika ni mogoče dodati kot strežnika po meri
