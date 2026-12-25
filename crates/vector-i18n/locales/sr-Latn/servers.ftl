### sr-Latn: machine-drafted, awaiting review by native speakers.

server-notice-offline = Ovaj server u poslednje vreme nije dostupan. Dok se ne javi, fajlovi se otpremaju na druge servere.

server-notice-maxed = Jedno od ograničenja ovog servera je dostignuto. Dok se ne oslobodi, fajlovi se otpremaju na druge servere.

server-notice-no-access = Ovaj server ne prima fajlove sa tvog naloga.

server-notice-disabled = Isključen: fajlovi se ne otpremaju ovde.

server-remove = Ukloni

server-add-failed = Server nije dodat

server-disable = Isključi

server-enable = Uključi

server-latency = Kašnjenje

server-upload = Otpremanje

server-best = Najbolje

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } otpremanje
    [few] { $count } otpremanja
   *[other] { $count } otpremanja
}

server-speed-of-last = { $count ->
    [1] Brzina poslednjeg otpremanja
    [one] Brzina poslednjih otpremanja ({ $count })
    [few] Brzina poslednja { $count } otpremanja
   *[other] Brzina poslednjih { $count } otpremanja
}

server-meter-of = od { $size }

server-accepts-up-to = Prima fajlove do { $size }.

server-no-access = Nema pristupa

server-member = Član

server-your-plan = Tvoj paket

server-per-file = po fajlu

server-storage = Prostor

server-files = { $count ->
    [one] { $count } fajl
    [few] { $count } fajla
   *[other] { $count } fajlova
}

server-today = Danas

server-resets = obnavlja se u 00:00 UTC

server-caps-title = Šta znamo o serveru

server-caps-blurb = Ovaj server ne navodi šta prima, pa Vector uči dok šalješ: pamti najveći fajl svake vrste koji je server primio i vrste koje je odbio. Svaki fajl automatski ide na server koji mu najviše odgovara.

server-caps-loading = Učitavanje…

server-caps-error = Podaci o mogućnostima servera nisu učitani.

server-caps-none = Još nema podataka. Dok šalješ fajlove, Vector uči koje vrste i veličine prima koji server.

server-caps-accepts = Prima

server-caps-limited = Ograničena veličina

server-caps-rejects = Odbija

server-cap-encrypted = Šifrovano
    .tip = Isprobano sa šifrovanim podacima iz ćaskanja

server-cap-public = Javno
    .tip = Isprobano sa javnim fajlovima (profilna slika, baner itd.)

server-cap-max = najviše { $size }

server-cap-rejects-from = odbija ≥ { $size }

server-exists = Server je već dodat

server-not-found = Server nije pronađen

server-is-default = Podrazumevani server ne može da se doda kao prilagođeni
