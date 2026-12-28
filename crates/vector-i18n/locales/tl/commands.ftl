### tl: machine-drafted, awaiting review by native speakers.

command-text-arg = Ang mensaheng lalagyan ng kulay
command-message-arg = Ang sasabihin bago nito
command-rainbow = Ipadala ang mensahe mo sa mga kulay ng bahaghari
command-gradient = I-fade ang mensahe mo mula sa isang kulay papunta sa isa pa
command-gradient-from = Ang kulay na pinagsisimulan: pangalan o #hex
command-gradient-to = Ang kulay na patutunguhan: pangalan o #hex
command-colour = Ipadala ang mensahe mo sa isang kulay
command-colour-arg = Ang kulay nito: pangalan o #hex
command-time = Oras na nakikita ng lahat sa sarili nilang time zone
command-time-arg = Gaya ng “friday 8pm” o “in 2 hours”
command-face = Magdagdag ng { $face } sa mensahe mo
command-coinflip = Mag-flip ng barya: ulo o buntot
command-coinflip-heads = 🪙 Coin flip: **Ulo**
command-coinflip-tails = 🪙 Coin flip: **Buntot**
command-translate = I-translate ang mensahe mo, tapos i-edit bago ipadala
command-translate-language = Wika o code nito, gaya ng “ja” o “German”
command-translate-text = Ano ang isasalin
command-translate-unknown = /translate: hindi maisasalin ng Vector sa “{ $language }”

command-arg-too-long = Masyadong mahaba ang "{ $name }" (hanggang 1024 character)
command-arg-whole-number = Dapat buong numero ang "{ $name }"
command-arg-number = Dapat numero ang "{ $name }"
command-arg-bool = Dapat true o false ang "{ $name }"
command-arg-user = Dapat user (npub) ang "{ $name }"
command-arg-choice = Dapat isa sa mga ito ang "{ $name }": { $choices }
command-arg-colour = Dapat pangalan ng kulay o #hex ang "{ $name }"
command-arg-missing = Kulang ang kinakailangang argument na "{ $name }"
command-unclosed-quote = Hindi sarado ang quote sa /{ $command }
command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Nilo-load ang { $count } bot…
   *[other] Nilo-load ang { $count } bot…
}
command-finding-bots = Naghahanap ng mga bot…
command-recent = Kamakailang Ginamit
command-checking-updates = Tinitingnan ang mga Update
command-using = Gamit ang <b>{ $command }</b> kasama si <bot>{ $bot }</bot>
