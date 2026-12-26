### sr-Latn: machine-drafted, awaiting review by native speakers.

policies-relaxed = Blago
    .desc = Javlja se tek posle dva pogotka u jednoj poruci, uz nižu pouzdanost.

policies-balanced = Uravnoteženo
    .desc = Dovoljan je jedan pogodak, uz pouzdanost koju predviđa šablon.

policies-strict = Strogo
    .desc = Dovoljan je jedan pogodak, uz višu pouzdanost.

policies-sensitivity = Osetljivost

policies-sensitivity-intro = Osetljivost određuje koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.

policies-sensitivity-relaxed = Blago: dva pogotka u jednoj poruci, uz nižu pouzdanost.

policies-sensitivity-balanced = Uravnoteženo: jedan pogodak, uz pouzdanost koju predviđa šablon.

policies-sensitivity-strict = Strogo: jedan pogodak, uz višu pouzdanost.

policies-not-ready = Ovo pravilo moderacije još nije spremno.

policies-no-rules = Za pregled je potreban bar jedan uslov.

policies-no-domains = Jedan od uslova nema nijedan domen.

policies-no-words = Jedan od uslova nema nijednu reč.

policies-invalid = Ovo pravilo moderacije nije ispravno.

policies-save-failed = Pravilo moderacije nije sačuvano

policies-builtin = Podrazumevana zaštita

policies-builtin-running = Pazi na talase rejdova · aktivno

policies-builtin-replaced = Zamenjeno tvojom verzijom ispod.

policies-inspect = Pogledaj uslove

policies-active = { $count ->
    [one] { $count } uslov · aktivno
    [few] { $count } uslova · aktivno
   *[other] { $count } uslova · aktivno
}

policies-paused = { $count ->
    [one] { $count } uslov · pauzirano
    [few] { $count } uslova · pauzirano
   *[other] { $count } uslova · pauzirano
}

policies-not-running = Ne radi: { $reason }

policies-not-running-invalid = Ne radi: neispravno

policies-templates = Kreni od šablona

policies-catches = Hvata: { $example }

policies-after-another = samo ako se pre toga aktivira drugi uslov

policies-no-channels = Ova zajednica nema kanala.

policies-loading-channels = Učitavanje kanala…

policies-words-placeholder = po jedna reč u redu

policies-spoiler-placeholder = Filter za spojlere

policies-preview-failed = Nije spremno: { $reason }

policies-preview-head = U poslednjih 7 dana ovo bi označilo { $count ->
    [one] <b>{ $count }</b> člana
    [few] <b>{ $count }</b> člana
   *[other] <b>{ $count }</b> članova
} i izdvojilo { $cited ->
    [one] <b>{ $cited }</b> poruku
    [few] <b>{ $cited }</b> poruke
   *[other] <b>{ $cited }</b> poruka
}.

policies-preview-nothing = { $count ->
    [one] Proverena je { $count } poruka i ništa nije aktiviralo ovo pravilo. To je obično dobra vest, ali znači i da pregled ne može da pokaže da li pravilo radi. Probaj s rečju koja se sigurno već pojavila u zajednici.
    [few] Proverene su { $count } poruke i ništa nije aktiviralo ovo pravilo. To je obično dobra vest, ali znači i da pregled ne može da pokaže da li pravilo radi. Probaj s rečju koja se sigurno već pojavila u zajednici.
   *[other] Provereno je { $count } poruka i ništa nije aktiviralo ovo pravilo. To je obično dobra vest, ali znači i da pregled ne može da pokaže da li pravilo radi. Probaj s rečju koja se sigurno već pojavila u zajednici.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } poruka)
    [few] { $name } ({ $count } poruke)
   *[other] { $name } ({ $count } poruka)
}

policies-shielded = { $count ->
    [one] Ovo pravilo hvata i { $count } pouzdanog člana, kojeg štiti samo njegov status: { $names }. Ako je pravilo namenjeno rejderima, hvata i obične razgovore.
    [few] Ovo pravilo hvata i { $count } pouzdana člana, koje štiti samo njihov status: { $names }. Ako je pravilo namenjeno rejderima, hvata i obične razgovore.
   *[other] Ovo pravilo hvata i { $count } pouzdanih članova, koje štiti samo njihov status: { $names }. Ako je pravilo namenjeno rejderima, hvata i obične razgovore.
}

policies-unchecked = Ovde nije provereno: { $rules }

policies-suspected = { $score } · sumnjivo

policies-provable = { $score } · dokazivo

policies-checking = Provera na stvarnoj istoriji…

policies-preview = Pregled na stvarnoj istoriji

policies-enable = Uključi ovo pravilo

policies-preview-first = Pregled pre uključivanja
