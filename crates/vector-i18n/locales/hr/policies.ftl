### Kartica Pravila u konzoli za moderiranje: automatska pravila, njihovi predlošci i pretpregled.

## Osjetljivost, koliko je potrebno da se pravilo aktivira

policies-relaxed = Opuštena
    .desc = Dva pogotka u jednoj poruci prije nego išta kaže, uz manju pouzdanost.
policies-balanced = Uravnotežena
    .desc = Jedan pogodak je dovoljan, uz pouzdanost samog predloška.
policies-strict = Stroga
    .desc = Jedan pogodak je dovoljan, uz veću pouzdanost.
policies-sensitivity = Osjetljivost
policies-sensitivity-intro = Osjetljivost određuje koliko je potrebno da se pravilo aktivira i koliko je rezultat pouzdan.
policies-sensitivity-relaxed = Opuštena: dva pogotka u jednoj poruci, uz manju pouzdanost.
policies-sensitivity-balanced = Uravnotežena: jedan pogodak, uz pouzdanost samog predloška.
policies-sensitivity-strict = Stroga: jedan pogodak, uz veću pouzdanost.

## Zašto se pravilo još ne može pregledati

policies-not-ready = Ovo pravilo još nije spremno.
policies-no-rules = Dodaj barem jedno pravilo prije pretpregleda.
policies-no-domains = Jedno od tvojih pravila nema nijednu domenu.
policies-no-words = Jedno od tvojih pravila nema nijednu riječ.
policies-invalid = Ovo pravilo nije ispravno.
policies-save-failed = Pravilo se nije moglo spremiti

## Popis pravila

policies-builtin = Vectorove zadane postavke
policies-builtin-running = Prati valove napada · radi
policies-builtin-replaced = Zamijenjeno tvojom vlastitom verzijom ispod.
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

## Predlošci i uređivač

policies-templates = Počni od predloška
policies-catches = Hvata: { $example }
policies-after-another = tek nakon što se aktivira drugo pravilo
policies-no-channels = Ova zajednica nema kanala.
policies-loading-channels = Učitavanje kanala…
policies-words-placeholder = jedna riječ po retku
policies-spoiler-placeholder = Filtar spoilera

## Pretpregled

policies-preview-failed = Nije spremno: { $reason }
policies-preview-head = U zadnjih 7 dana ovo bi označilo { $count ->
    [one] <b>{ $count }</b> člana
    [few] <b>{ $count }</b> člana
   *[other] <b>{ $count }</b> članova
} i navelo { $cited ->
    [one] <b>{ $cited }</b> poruku
    [few] <b>{ $cited }</b> poruke
   *[other] <b>{ $cited }</b> poruka
}.
policies-preview-nothing = { $count ->
    [one] Provjereno prema { $count } poruci i ništa nije aktiviralo ovo pravilo. Obično dobra vijest, ali to također znači da pretpregled ne može reći radi li pravilo. Probaj riječ za koju znaš da ju je netko upotrijebio.
    [few] Provjereno prema { $count } poruke i ništa nije aktiviralo ovo pravilo. Obično dobra vijest, ali to također znači da pretpregled ne može reći radi li pravilo. Probaj riječ za koju znaš da ju je netko upotrijebio.
   *[other] Provjereno prema { $count } poruka i ništa nije aktiviralo ovo pravilo. Obično dobra vijest, ali to također znači da pretpregled ne može reći radi li pravilo. Probaj riječ za koju znaš da ju je netko upotrijebio.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } por.)
    [few] { $name } ({ $count } por.)
   *[other] { $name } ({ $count } por.)
}
policies-shielded = { $count ->
    [one] { $count } pouzdani član također se podudarao s ovim pravilom i poštedjen je samo zbog svog ugleda: { $names }. Ako je ovo pravilo namijenjeno napadačima, hvata običan razgovor.
    [few] { $count } pouzdana člana također su se podudarala s ovim pravilom i poštedjena su samo zbog svog ugleda: { $names }. Ako je ovo pravilo namijenjeno napadačima, hvata običan razgovor.
   *[other] { $count } pouzdanih članova također se podudaralo s ovim pravilom i poštedjeno je samo zbog svog ugleda: { $names }. Ako je ovo pravilo namijenjeno napadačima, hvata običan razgovor.
}
policies-unchecked = Ovdje nije provjereno: { $rules }
policies-suspected = { $score } · sumnjivo
policies-provable = { $score } · dokazivo
policies-checking = Provjera stvarne povijesti…
policies-preview = Pretpregled na stvarnoj povijesti
policies-enable = Omogući ovo pravilo
policies-preview-first = Pretpregledaj prije omogućavanja
