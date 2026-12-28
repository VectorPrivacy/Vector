### cs: machine-drafted, awaiting review by native speakers.

command-text-arg = Zpráva, která se obarví

command-message-arg = Co říct před ní

command-rainbow = Pošli zprávu v barvách duhy

command-gradient = Přelij zprávu z jedné barvy do druhé

command-gradient-from = Počáteční barva: název nebo #hex

command-gradient-to = Koncová barva: název nebo #hex

command-colour = Pošli zprávu jednou barvou

command-colour-arg = Její barva: název nebo #hex

command-time = Čas, který každý vidí ve svém časovém pásmu

command-time-arg = Například “friday 8pm” nebo “in 2 hours”

command-face = Přidá { $face } do tvé zprávy

command-coinflip = Hoď mincí: panna, nebo orel

command-coinflip-heads = 🪙 Hod mincí: **Panna**

command-coinflip-tails = 🪙 Hod mincí: **Orel**
command-translate = Přelož svou zprávu a před odesláním ji uprav
command-translate-language = Jazyk nebo jeho kód, třeba „ja“ nebo „German“
command-translate-text = Co přeložit
command-translate-unknown = /translate: „{ $language }“ není jazyk, do kterého Vector umí překládat

command-arg-too-long = „{ $name }“ je příliš dlouhé (max. 1024 znaků)

command-arg-whole-number = „{ $name }“ musí být celé číslo

command-arg-number = „{ $name }“ musí být číslo

command-arg-bool = „{ $name }“ musí být true nebo false

command-arg-user = „{ $name }“ musí být uživatel (npub)

command-arg-choice = „{ $name }“ musí být jedno z: { $choices }

command-arg-colour = „{ $name }“ musí být název barvy nebo #hex

command-arg-missing = Chybí povinný argument „{ $name }“

command-unclosed-quote = Neuzavřená uvozovka v /{ $command }

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Načítám { $count } bota…
    [few] Načítám { $count } boty…
    [many] Načítám { $count } bota…
   *[other] Načítám { $count } botů…
}

command-finding-bots = Hledám boty…

command-recent = Naposledy použité

command-checking-updates = Kontroluji aktualizace

command-using = Používáš <b>{ $command }</b> s botem <bot>{ $bot }</bot>
