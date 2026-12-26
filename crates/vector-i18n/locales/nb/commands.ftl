### nb: machine-drafted, awaiting review by native speakers.
command-text-arg = Meldingen som skal få farge
command-message-arg = Hva du vil si før den
command-rainbow = Send meldingen din i regnbuefarger
command-gradient = La meldingen gli fra én farge til en annen
command-gradient-from = Fargen den starter i: et navn eller #hex
command-gradient-to = Fargen den slutter i: et navn eller #hex
command-colour = Send meldingen din i én farge
command-colour-arg = Fargen: et navn eller #hex
command-time = Et tidspunkt alle ser i sin egen tidssone
command-time-arg = Som «friday 8pm» eller «in 2 hours»
command-face = Legg til { $face } i meldingen din
command-coinflip = Kast mynt: kron eller mynt
command-coinflip-heads = 🪙 Myntkast: **Krone**
command-coinflip-tails = 🪙 Myntkast: **Mynt**
command-translate = Oversett meldingen din, og rediger den før du sender
command-translate-language = Et språk eller språkkoden, som «ja» eller «German»
command-translate-text = Teksten som skal oversettes
command-translate-unknown = /translate: Vector kan ikke oversette til «{ $language }»

command-arg-too-long = «{ $name }» er for lang (maks 1024 tegn)
command-arg-whole-number = «{ $name }» må være et heltall
command-arg-number = «{ $name }» må være et tall
command-arg-bool = «{ $name }» må være true eller false
command-arg-user = «{ $name }» må være en bruker (npub)
command-arg-choice = «{ $name }» må være ett av: { $choices }
command-arg-colour = «{ $name }» må være et fargenavn eller #hex
command-arg-missing = Argumentet «{ $name }» mangler
command-unclosed-quote = Anførselstegnet i /{ $command } er ikke lukket
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Laster { $count } bot …
   *[other] Laster { $count } boter …
}
command-finding-bots = Leter etter boter …
command-recent = Nylig brukt
command-checking-updates = Ser etter oppdateringer
command-using = Bruker <b>{ $command }</b> med <bot>{ $bot }</bot>
