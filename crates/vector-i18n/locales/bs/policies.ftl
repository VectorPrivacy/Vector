### bs: machine-drafted, awaiting review by native speakers.

policies-relaxed = Blago
    .desc = Javlja se tek nakon dva pogotka u jednoj poruci, uz nižu pouzdanost.

policies-balanced = Uravnoteženo
    .desc = Dovoljan je jedan pogodak, uz pouzdanost koju predviđa šablon.

policies-strict = Strogo
    .desc = Dovoljan je jedan pogodak, uz višu pouzdanost.

policies-sensitivity = Osjetljivost

policies-sensitivity-intro = Osjetljivost određuje koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.

policies-sensitivity-relaxed = Blago: dva pogotka u jednoj poruci, uz nižu pouzdanost.

policies-sensitivity-balanced = Uravnoteženo: jedan pogodak, uz pouzdanost koju predviđa šablon.

policies-sensitivity-strict = Strogo: jedan pogodak, uz višu pouzdanost.

policies-not-ready = Ova zaštita još nije spremna.

policies-no-rules = Za pregled je potrebno barem jedno pravilo.

policies-no-domains = Jedno od tvojih pravila nema nijednu domenu.

policies-no-words = Jedno od tvojih pravila nema nijednu riječ.

policies-invalid = Ova zaštita nije ispravno podešena.

policies-save-failed = Zaštita nije sačuvana

policies-builtin = Vectorove zadane postavke

policies-builtin-running = Pazi na raidove · aktivno

policies-builtin-replaced = Zamijenjeno tvojom verzijom ispod.

policies-inspect = Pogledaj pravila

policies-active = { $count ->
    [one] { $count } pravilo · aktivno
    [few] { $count } pravila · aktivno
   *[other] { $count } pravila · aktivno
}

policies-paused = { $count ->
    [one] { $count } pravilo · pauzirano
    [few] { $count } pravila · pauzirano
   *[other] { $count } pravila · pauzirano
}

policies-not-running = Ne radi: { $reason }

policies-not-running-invalid = Ne radi: neispravno

policies-templates = Kreni od šablona

policies-catches = Hvata: { $example }

policies-after-another = samo ako se prije toga aktivira drugo pravilo

policies-no-channels = Ova zajednica nema kanala.

policies-loading-channels = Učitavanje kanala…

policies-words-placeholder = po jedna riječ u redu

policies-spoiler-placeholder = Filter za spojlere

policies-preview-failed = Nije spremno: { $reason }

policies-preview-head = U posljednjih 7 dana ovo bi označilo { $count ->
    [one] <b>{ $count }</b> člana
    [few] <b>{ $count }</b> člana
   *[other] <b>{ $count }</b> članova
} i izdvojilo { $cited ->
    [one] <b>{ $cited }</b> poruku
    [few] <b>{ $cited }</b> poruke
   *[other] <b>{ $cited }</b> poruka
}.

policies-preview-nothing = { $count ->
    [one] Provjerena je { $count } poruka i nijedna nije aktivirala ovo pravilo. To je obično dobra vijest, ali znači i da pregled ne može pokazati radi li pravilo. Probaj s riječju za koju znaš da ju je neko napisao.
    [few] Provjerene su { $count } poruke i nijedna nije aktivirala ovo pravilo. To je obično dobra vijest, ali znači i da pregled ne može pokazati radi li pravilo. Probaj s riječju za koju znaš da ju je neko napisao.
   *[other] Provjereno je { $count } poruka i nijedna nije aktivirala ovo pravilo. To je obično dobra vijest, ali znači i da pregled ne može pokazati radi li pravilo. Probaj s riječju za koju znaš da ju je neko napisao.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } poruka)
    [few] { $name } ({ $count } poruke)
   *[other] { $name } ({ $count } poruka)
}

policies-shielded = { $count ->
    [one] Ovo pravilo hvata i { $count } pouzdanog člana, kojeg štiti samo njegov status: { $names }. Ako je pravilo namijenjeno raiderima, hvata i obične razgovore.
    [few] Ovo pravilo hvata i { $count } pouzdana člana, koje štiti samo njihov status: { $names }. Ako je pravilo namijenjeno raiderima, hvata i obične razgovore.
   *[other] Ovo pravilo hvata i { $count } pouzdanih članova, koje štiti samo njihov status: { $names }. Ako je pravilo namijenjeno raiderima, hvata i obične razgovore.
}

policies-unchecked = Ovdje nije provjereno: { $rules }

policies-suspected = { $score } · sumnjivo

policies-provable = { $score } · dokazivo

policies-checking = Provjeravamo stvarnu historiju…

policies-preview = Pregled na stvarnoj historiji

policies-enable = Uključi ovu zaštitu

policies-preview-first = Prvo pogledaj pregled
