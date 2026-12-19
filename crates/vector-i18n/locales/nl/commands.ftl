### nl: machine-drafted, awaiting review by native speakers.

### The / command picker, and the commands built into Vector.

## What each built-in command does.

command-text-arg = Het bericht om een kleur te geven
command-message-arg = Wat je ervoor wilt zeggen
command-rainbow = Verstuur je bericht in regenboogkleuren
command-gradient = Laat je bericht overlopen van de ene kleur naar de andere
command-gradient-from = De kleur waarmee het begint: een naam of #hex
command-gradient-to = De kleur waarmee het eindigt: een naam of #hex
command-colour = Verstuur je bericht in één kleur
command-colour-arg = De kleur: een naam of #hex
command-time = Een tijdstip dat iedereen in zijn eigen tijdzone ziet
command-time-arg = Zoals “friday 8pm” of “in 2 hours”
command-face = Voeg { $face } toe aan je bericht
command-coinflip = Gooi een munt op: kop of munt
command-coinflip-heads = 🪙 Munt opgooien: **Kop**
command-coinflip-tails = 🪙 Munt opgooien: **Munt**

## When a command's arguments don't fit.

command-arg-too-long = "{ $name }" is te lang (max. 1024 tekens)
command-arg-whole-number = "{ $name }" moet een geheel getal zijn
command-arg-number = "{ $name }" moet een getal zijn
command-arg-bool = "{ $name }" moet true of false zijn
command-arg-user = "{ $name }" moet een gebruiker zijn (npub)
command-arg-choice = "{ $name }" moet een van deze zijn: { $choices }
command-arg-colour = "{ $name }" moet een kleurnaam of #hex zijn
command-arg-missing = Verplicht argument "{ $name }" ontbreekt
command-unclosed-quote = Niet gesloten aanhalingsteken in /{ $command }
command-error = /{ $command }: { $error }

## The picker

command-loading-bots = { $count ->
    [one] { $count } bot laden…
   *[other] { $count } bots laden…
}
command-finding-bots = Bots zoeken…
command-recent = Recent gebruikt
command-checking-updates = Controleren op updates
command-using = <b>{ $command }</b> gebruiken met <bot>{ $bot }</bot>
