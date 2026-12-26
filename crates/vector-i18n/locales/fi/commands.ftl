### fi: machine-drafted, awaiting review by native speakers.
### / -komentovalitsin ja Vectoriin sisäänrakennetut komennot.

## Mitä kukin sisäänrakennettu komento tekee.

command-text-arg = Viesti, joka väritetään
command-message-arg = Teksti sen eteen
command-rainbow = Lähetä viestisi sateenkaaren väreissä
command-gradient = Liu’uta viestisi väri sävystä toiseen
command-gradient-from = Alkuväri: värin nimi tai #hex
command-gradient-to = Loppuväri: värin nimi tai #hex
command-colour = Lähetä viestisi yhdellä värillä
command-colour-arg = Väri: värin nimi tai #hex
command-time = Aika, jonka jokainen näkee omassa aikavyöhykkeessään
command-time-arg = Kirjoita englanniksi, esim. ”friday 8pm” tai ”in 2 hours”
command-face = Lisää { $face } viestiisi
command-coinflip = Heitä kolikkoa: kruuna vai klaava
command-coinflip-heads = 🪙 Kolikonheitto: **Kruuna**
command-coinflip-tails = 🪙 Kolikonheitto: **Klaava**
command-translate = Käännä viestisi ja muokkaa sitä ennen lähettämistä
command-translate-language = Kieli englanniksi tai kielikoodi, esim. ”ja” tai ”German”
command-translate-text = Mitä käännetään
command-translate-unknown = /translate: Vector ei osaa kääntää kielelle ”{ $language }”

## Kun komennon argumentit eivät kelpaa. $name on argumentin nimi.

command-arg-too-long = ”{ $name }” on liian pitkä (enintään 1024 merkkiä)
command-arg-whole-number = ”{ $name }” on oltava kokonaisluku
command-arg-number = ”{ $name }” on oltava luku
command-arg-bool = ”{ $name }” on oltava true tai false
command-arg-user = ”{ $name }” on oltava käyttäjä (npub)
command-arg-choice = ”{ $name }” on oltava jokin näistä: { $choices }
command-arg-colour = ”{ $name }” on oltava värin nimi tai #hex
command-arg-missing = Pakollinen argumentti ”{ $name }” puuttuu
command-unclosed-quote = Lainausmerkki jäi sulkematta komennossa /{ $command }
command-error = /{ $command }: { $error }

## Valitsin

command-loading-bots = { $count ->
    [one] Ladataan { $count } botti…
   *[other] Ladataan { $count } bottia…
}
command-finding-bots = Etsitään botteja…
command-recent = Viimeksi käytetyt
command-checking-updates = Etsitään päivityksiä
command-using = Komento <b>{ $command }</b> botille <bot>{ $bot }</bot>
