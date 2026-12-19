## Dijalog medijskog poslužitelja: njegovo stanje, brzine ovog uređaja prema njemu, plan na koji
## stavlja ovaj račun i što je Vector naučio da prihvaća iz prijenosa.

server-notice-offline = Vector nedavno nije mogao doći do ovog poslužitelja. Prijenosi se usmjeravaju drugamo dok se ponovno ne javi.
server-notice-maxed = Ograničenje na ovom poslužitelju je iskorišteno. Prijenosi se usmjeravaju drugamo dok se ne oslobodi.
server-notice-no-access = Ovaj poslužitelj neće primati prijenose s tvog računa.
server-notice-disabled = Onemogućeno — prijenosi se ovamo ne usmjeravaju.
server-remove = Ukloni
server-add-failed = Poslužitelj se nije mogao dodati
server-disable = Onemogući
server-enable = Omogući
server-latency = Latencija
server-upload = Prijenos
server-best = Najbolje
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } prijenos
    [few] { $count } prijenosa
   *[other] { $count } prijenosa
}
server-speed-of-last = { $count ->
    [one] Brzina tvog zadnjeg prijenosa
    [few] Brzina tvoja zadnja { $count } prijenosa
   *[other] Brzina tvojih zadnjih { $count } prijenosa
}
server-meter-of = od { $size }
server-accepts-up-to = Prihvaća datoteke do { $size }.
server-no-access = Nema pristupa
server-member = Član
server-your-plan = Tvoj plan
server-per-file = po datoteci
server-storage = Pohrana
server-files = { $count ->
    [one] { $count } datoteka
    [few] { $count } datoteke
   *[other] { $count } datoteka
}
server-today = Danas
server-resets = resetira se u 00:00 UTC
server-caps-title = Što smo naučili
server-caps-blurb = Ovaj poslužitelj ne kaže što prihvaća, pa Vector uči dok šalješ: najveću datoteku koju je primio za svaku vrstu i vrste koje je odbio. Prijenosi se automatski usmjeravaju na najprikladniji poslužitelj.
server-caps-loading = Učitavanje…
server-caps-error = Podaci o mogućnostima nisu se mogli učitati.
server-caps-none = Još nema podataka o mogućnostima. Vector uči ograničenja vrsta i veličina datoteka svakog poslužitelja dok šalješ datoteke.
server-caps-accepts = Prihvaća
server-caps-limited = Ograničeno veličinom
server-caps-rejects = Odbija
server-cap-encrypted = Šifrirano
    .tip = Testirano sa šifriranim podacima chata
server-cap-public = Javno
    .tip = Testirano s javnim prijenosima (avatar, banner itd.)
server-cap-max = maks. { $size }
server-cap-rejects-from = odbija ≥ { $size }

## Zašto se medijski poslužitelj nije mogao dodati ili promijeniti

server-exists = Poslužitelj već postoji
server-not-found = Poslužitelj nije pronađen
server-is-default = Zadani poslužitelj ne može se dodati kao prilagođeni
