### lt: machine-drafted, awaiting review by native speakers.

server-notice-offline = Pastaruoju metu Vector nepavyko pasiekti šio serverio. Kol jis vėl atsilieps, failai keliami į kitus.

server-notice-maxed = Išnaudotas šio serverio limitas. Kol jis atsinaujins, failai keliami į kitus serverius.

server-notice-no-access = Šis serveris nepriima failų iš tavo paskyros.

server-notice-disabled = Išjungta – failai čia nekeliami.

server-remove = Pašalinti

server-add-failed = Nepavyko pridėti serverio

server-disable = Išjungti

server-enable = Įjungti

server-latency = Delsa

server-upload = Įkėlimas

server-best = Geriausias

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } įkėlimas
    [few] { $count } įkėlimai
    [many] { $count } įkėlimo
   *[other] { $count } įkėlimų
}

server-speed-of-last = { $count ->
    [1] Paskutinio įkėlimo greitis
    [one] Paskutinių įkėlimų ({ $count }) greitis
    [few] Paskutinių įkėlimų ({ $count }) greitis
    [many] Paskutinių įkėlimų ({ $count }) greitis
   *[other] Paskutinių įkėlimų ({ $count }) greitis
}

server-meter-of = iš { $size }

server-accepts-up-to = Priima iki { $size } dydžio failus.

server-no-access = Nėra prieigos

server-member = Narys

server-your-plan = Tavo planas

server-per-file = vienam failui

server-storage = Saugykla

server-files = { $count ->
    [one] { $count } failas
    [few] { $count } failai
    [many] { $count } failo
   *[other] { $count } failų
}

server-today = Šiandien

server-resets = atsinaujina 00:00 UTC

server-caps-title = Ką jau žinome

server-caps-blurb = Šis serveris nepraneša, ką priima, todėl Vector mokosi, kai siunti failus: įsimena didžiausią priimtą kiekvieno tipo failą ir atmestus tipus. Failai automatiškai keliami į tinkamiausią serverį.

server-caps-loading = Įkeliama…

server-caps-error = Nepavyko įkelti duomenų apie serverio galimybes.

server-caps-none = Duomenų apie serverio galimybes dar nėra. Kai siunti failus, Vector sužino, kokius failų tipus ir dydžius priima kiekvienas serveris.

server-caps-accepts = Priima

server-caps-limited = Ribojamas dydis

server-caps-rejects = Atmeta

server-cap-encrypted = Šifruota
    .tip = Išbandyta su šifruotais pokalbių duomenimis

server-cap-public = Vieša
    .tip = Išbandyta su viešais failais (profilio nuotrauka, viršeliu ir pan.)

server-cap-max = iki { $size }

server-cap-rejects-from = atmeta nuo { $size }

server-exists = Toks serveris jau yra

server-not-found = Serveris nerastas

server-is-default = Numatytojo serverio negalima pridėti kaip savo
