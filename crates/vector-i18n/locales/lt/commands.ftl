### lt: machine-drafted, awaiting review by native speakers.

command-text-arg = Žinutė, kurią nori nuspalvinti

command-message-arg = Ką parašyti prieš veiduką

command-rainbow = Išsiųsti žinutę vaivorykštės spalvomis

command-gradient = Išsiųsti žinutę, kurios viena spalva pereina į kitą

command-gradient-from = Pradinė spalva: pavadinimas arba #hex

command-gradient-to = Galutinė spalva: pavadinimas arba #hex

command-colour = Išsiųsti vienspalvę žinutę

command-colour-arg = Spalva: pavadinimas arba #hex

command-time = Laikas, kurį kiekvienas mato pagal savo laiko juostą

command-time-arg = Pavyzdžiui, „friday 8pm“ arba „in 2 hours“

command-face = Pridėti prie žinutės { $face }

command-coinflip = Mesti monetą: herbas ar skaičius

command-coinflip-heads = 🪙 Moneta: **herbas**

command-coinflip-tails = 🪙 Moneta: **skaičius**

command-translate = Išversti žinutę ir pataisyti ją prieš išsiunčiant

command-translate-language = Kalba arba jos kodas, pavyzdžiui, „ja“ arba „German“

command-translate-text = Ką išversti

command-translate-unknown = /translate: Vector nemoka versti į kalbą „{ $language }“

command-arg-too-long = „{ $name }“ reikšmė per ilga (daugiausia 1024 simboliai)

command-arg-whole-number = „{ $name }“ turi būti sveikasis skaičius

command-arg-number = „{ $name }“ turi būti skaičius

command-arg-bool = „{ $name }“ turi būti true arba false

command-arg-user = „{ $name }“ turi būti naudotojas (npub)

command-arg-choice = „{ $name }“ turi būti viena iš šių reikšmių: { $choices }

command-arg-colour = „{ $name }“ turi būti spalvos pavadinimas arba #hex

command-arg-missing = Trūksta privalomo argumento „{ $name }“

command-unclosed-quote = Komandoje /{ $command } neuždarytos kabutės

command-error = /{ $command }: { $error }

command-loading-bots = { $count ->
    [one] Įkeliamas { $count } botas…
    [few] Įkeliami { $count } botai…
    [many] Įkeliama { $count } boto…
   *[other] Įkeliama { $count } botų…
}

command-finding-bots = Ieškoma botų…

command-recent = Neseniai naudota

command-checking-updates = Ieškoma naujinimų

command-using = Komanda <b>{ $command }</b>, botas <bot>{ $bot }</bot>
