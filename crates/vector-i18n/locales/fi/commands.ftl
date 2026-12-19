### / -komentovalitsin ja Vectoriin sisäänrakennetut komennot.

## Mitä kukin sisäänrakennettu komento tekee.

command-text-arg = Väritettävä viesti
command-message-arg = Mitä sanoa sitä ennen
command-rainbow = Lähetä viestisi sateenkaaren väreissä
command-gradient = Häivytä viestisi väristä toiseen
command-gradient-from = Väri, josta se alkaa: nimi tai #hex
command-gradient-to = Väri, johon se päättyy: nimi tai #hex
command-colour = Lähetä viestisi yhdellä värillä
command-colour-arg = Sen väri: nimi tai #hex
command-time = Aika, jonka kaikki näkevät omalla aikavyöhykkeellään
command-time-arg = Esimerkiksi “friday 8pm” tai “in 2 hours”
command-face = Lisää { $face } viestiisi
command-coinflip = Heitä kolikkoa: kruuna vai klaava
command-coinflip-heads = 🪙 Kolikonheitto: **Kruuna**
command-coinflip-tails = 🪙 Kolikonheitto: **Klaava**

## Kun komennon argumentit eivät kelpaa. $name on argumentin nimi.

command-arg-too-long = "{ $name }" on liian pitkä (enintään 1024 merkkiä)
command-arg-whole-number = "{ $name }" on oltava kokonaisluku
command-arg-number = "{ $name }" on oltava luku
command-arg-bool = "{ $name }" on oltava true tai false
command-arg-user = "{ $name }" on oltava käyttäjä (npub)
command-arg-choice = "{ $name }" on oltava jokin näistä: { $choices }
command-arg-colour = "{ $name }" on oltava värin nimi tai #hex
command-arg-missing = Pakollinen argumentti "{ $name }" puuttuu
command-unclosed-quote = Sulkematon lainausmerkki komennossa /{ $command }
command-error = /{ $command }: { $error }

## Valitsin

command-loading-bots = { $count ->
    [one] Ladataan { $count } bottia…
   *[other] Ladataan { $count } bottia…
}
command-finding-bots = Etsitään botteja…
command-recent = Viimeksi käytetyt
command-checking-updates = Tarkistetaan päivityksiä
command-using = Komento <b>{ $command }</b>, botti: <bot>{ $bot }</bot>
