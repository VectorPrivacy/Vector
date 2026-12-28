### Birač naredbi s / i naredbe ugrađene u Vector.

## Što radi svaka ugrađena naredba.

command-text-arg = Poruka koju treba obojiti
command-message-arg = Što reći prije toga
command-rainbow = Pošalji svoju poruku u duginim bojama
command-gradient = Prelij svoju poruku iz jedne boje u drugu
command-gradient-from = Boja kojom počinje: naziv ili #hex
command-gradient-to = Boja kojom završava: naziv ili #hex
command-colour = Pošalji svoju poruku u jednoj boji
command-colour-arg = Njezina boja: naziv ili #hex
command-time = Vrijeme koje svatko vidi u svojoj vremenskoj zoni
command-time-arg = Poput “friday 8pm” ili “in 2 hours”
command-face = Dodaj { $face } svojoj poruci
command-coinflip = Baci novčić: glava ili pismo
command-coinflip-heads = 🪙 Bacanje novčića: **Glava**
command-coinflip-tails = 🪙 Bacanje novčića: **Pismo**
command-translate = Prevedi svoju poruku pa je uredi prije slanja
command-translate-language = Jezik ili njegov kôd, npr. “ja” ili “German”
command-translate-text = Što prevesti
command-translate-unknown = /translate: „{ $language }” nije jezik na koji Vector zna prevoditi

## Kad se argumenti naredbe ne uklapaju. $name je naziv argumenta.

command-arg-too-long = „{ $name }” je predugačak (najviše 1024 znaka)
command-arg-whole-number = „{ $name }” mora biti cijeli broj
command-arg-number = „{ $name }” mora biti broj
command-arg-bool = „{ $name }” mora biti true ili false
command-arg-user = „{ $name }” mora biti korisnik (npub)
command-arg-choice = „{ $name }” mora biti jedno od: { $choices }
command-arg-colour = „{ $name }” mora biti naziv boje ili #hex
command-arg-missing = Nedostaje obavezni argument „{ $name }”
command-unclosed-quote = Nezatvoreni navodnik u /{ $command }
command-error = /{ $command }: { $error }

## Birač

command-loading-bots = { $count ->
    [one] Učitavanje { $count } bota…
    [few] Učitavanje { $count } bota…
   *[other] Učitavanje { $count } botova…
}
command-finding-bots = Tražim botove…
command-recent = Nedavno korišteno
command-checking-updates = Provjera ažuriranja
command-using = Koristim <b>{ $command }</b> s <bot>{ $bot }</bot>
