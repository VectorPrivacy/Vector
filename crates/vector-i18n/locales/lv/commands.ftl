### lv: machine-drafted, awaiting review by native speakers.

command-text-arg = Ziņa, ko izkrāsot

command-message-arg = Teksts, kas būs pirms tā

command-rainbow = Nosūtīt ziņu varavīksnes krāsās

command-gradient = Nosūtīt ziņu ar pāreju no vienas krāsas citā

command-gradient-from = Sākuma krāsa: nosaukums vai #hex

command-gradient-to = Beigu krāsa: nosaukums vai #hex

command-colour = Nosūtīt ziņu vienā krāsā

command-colour-arg = Krāsa: nosaukums vai #hex

command-time = Laiks, ko katrs redz savā laika joslā

command-time-arg = Piemēram, „friday 8pm” vai „in 2 hours”

command-face = Pievienot ziņai { $face }

command-coinflip = Mest monētu: cipars vai ģerbonis

command-coinflip-heads = 🪙 Monētas metiens: **ģerbonis**

command-coinflip-tails = 🪙 Monētas metiens: **cipars**

command-translate = Iztulkot ziņu un pirms sūtīšanas to rediģēt

command-translate-language = Valoda vai tās kods, piemēram, „ja” vai „German”

command-translate-text = Ko tulkot

command-translate-unknown = /translate: Vector neprot tulkot šajā valodā: „{ $language }”

command-arg-too-long = „{ $name }” ir par garu (ne vairāk kā 1024 rakstzīmes)

command-arg-whole-number = „{ $name }” jābūt veselam skaitlim

command-arg-number = „{ $name }” jābūt skaitlim

command-arg-bool = „{ $name }” jābūt true vai false

command-arg-user = „{ $name }” jābūt lietotājam (npub)

command-arg-choice = „{ $name }” jābūt kādai no šīm vērtībām: { $choices }

command-arg-colour = „{ $name }” jābūt krāsas nosaukumam vai #hex

command-arg-missing = Trūkst obligātā argumenta „{ $name }”

command-unclosed-quote = Komandā /{ $command } nav aizvērtas pēdiņas

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [zero] Ielādē { $count } botus…
    [one] Ielādē { $count } botu…
   *[other] Ielādē { $count } botus…
}

command-finding-bots = Meklē botus…

command-recent = Nesen lietotās

command-checking-updates = Meklē atjauninājumus

command-using = Komanda <b>{ $command }</b>, bots <bot>{ $bot }</bot>
