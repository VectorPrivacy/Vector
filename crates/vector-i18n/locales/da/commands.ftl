### da: machine-drafted, awaiting review by native speakers.
command-text-arg = Beskeden, der skal farves
command-message-arg = Hvad der skal stå før
command-rainbow = Send din besked i regnbuefarver
command-gradient = Lad din besked skifte gradvist fra én farve til en anden
command-gradient-from = Farven, den starter i: et navn eller #hex
command-gradient-to = Farven, den slutter i: et navn eller #hex
command-colour = Send din besked i én farve
command-colour-arg = Farven: et navn eller #hex
command-time = Et tidspunkt, som alle ser i deres egen tidszone
command-time-arg = Som ”friday 8pm” eller ”in 2 hours”
command-face = Føj { $face } til din besked
command-coinflip = Slå plat eller krone
command-coinflip-heads = 🪙 Plat eller krone: **Krone**
command-coinflip-tails = 🪙 Plat eller krone: **Plat**
command-translate = Oversæt din besked, og ret den til, før du sender
command-translate-language = Et sprog eller dets kode, fx ”ja” eller ”German”
command-translate-text = Det, der skal oversættes
command-translate-unknown = /translate: ”{ $language }” er ikke et sprog, Vector kan oversætte til

command-arg-too-long = ”{ $name }” er for langt (maks. 1024 tegn)
command-arg-whole-number = ”{ $name }” skal være et helt tal
command-arg-number = ”{ $name }” skal være et tal
command-arg-bool = ”{ $name }” skal være true eller false
command-arg-user = ”{ $name }” skal være en bruger (npub)
command-arg-choice = ”{ $name }” skal være en af: { $choices }
command-arg-colour = ”{ $name }” skal være et farvenavn eller #hex
command-arg-missing = Argumentet ”{ $name }” mangler
command-unclosed-quote = Citationstegnet i /{ $command } er ikke afsluttet
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Indlæser { $count } bot…
   *[other] Indlæser { $count } bots…
}
command-finding-bots = Leder efter bots…
command-recent = Senest brugt
command-checking-updates = Søger efter opdateringer
command-using = Bruger <b>{ $command }</b> med <bot>{ $bot }</bot>
