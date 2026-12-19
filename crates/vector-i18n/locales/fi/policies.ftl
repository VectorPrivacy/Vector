### Moderointikonsolin Käytännöt-välilehti: automaattiset säännöt, niiden mallit ja esikatselu.

## Herkkyys, kuinka paljon säännön laukeamiseen tarvitaan

policies-relaxed = Rento
    .desc = Kaksi osumaa yhdessä viestissä ennen kuin se reagoi, alhaisemmalla varmuudella.
policies-balanced = Tasapainoinen
    .desc = Yksi osuma riittää, mallin oman varmuuden mukaan.
policies-strict = Tiukka
    .desc = Yksi osuma riittää, korkeammalla varmuudella.
policies-sensitivity = Herkkyys
policies-sensitivity-intro = Herkkyys määrää, kuinka paljon säännön laukeamiseen tarvitaan ja kuinka varma tulos on.
policies-sensitivity-relaxed = Rento: kaksi osumaa yhdessä viestissä, alhaisemmalla varmuudella.
policies-sensitivity-balanced = Tasapainoinen: yksi osuma, mallin oman varmuuden mukaan.
policies-sensitivity-strict = Tiukka: yksi osuma, korkeammalla varmuudella.

## Miksi käytäntöä ei voi vielä esikatsella

policies-not-ready = Tämä käytäntö ei ole vielä valmis.
policies-no-rules = Lisää vähintään yksi sääntö ennen esikatselua.
policies-no-domains = Yhdessä säännöistäsi ei ole yhtään verkkotunnusta.
policies-no-words = Yhdessä säännöistäsi ei ole yhtään sanaa.
policies-invalid = Tämä käytäntö ei kelpaa.
policies-save-failed = Käytännön tallennus epäonnistui

## Käytäntölista

policies-builtin = Vectorin oletukset
policies-builtin-running = Seurataan ryöstöaaltoja · käynnissä
policies-builtin-replaced = Korvattu alla olevalla omalla versiollasi.
policies-inspect = Näytä säännöt
policies-active = { $count ->
    [one] { $count } sääntö · aktiivinen
   *[other] { $count } sääntöä · aktiivista
}
policies-paused = { $count ->
    [one] { $count } sääntö · keskeytetty
   *[other] { $count } sääntöä · keskeytetty
}
policies-not-running = Ei käynnissä: { $reason }
policies-not-running-invalid = Ei käynnissä: virheellinen

## Mallit ja editori

policies-templates = Aloita mallista
policies-catches = Tunnistaa: { $example }
policies-after-another = vain toisen säännön laukeamisen jälkeen
policies-no-channels = Tässä yhteisössä ei ole kanavia.
policies-loading-channels = Ladataan kanavia…
policies-words-placeholder = yksi sana riviä kohden
policies-spoiler-placeholder = Spoilerisuodatin

## Esikatselu

policies-preview-failed = Ei valmis: { $reason }
policies-preview-head = Viimeisten 7 päivän aikana tämä olisi merkinnyt { $count ->
    [one] <b>{ $count }</b> jäsenen
   *[other] <b>{ $count }</b> jäsentä
} ja siteerannut { $cited ->
    [one] <b>{ $cited }</b> viestin
   *[other] <b>{ $cited }</b> viestiä
}.
policies-preview-nothing = { $count ->
    [one] Tarkistettu yksi viesti, eikä mikään laukaissut tätä sääntöä. Yleensä hyvä uutinen, mutta se tarkoittaa myös, ettei esikatselu voi kertoa, toimiiko sääntö. Kokeile sanaa, jonka tiedät jonkun käyttäneen.
   *[other] Tarkistettu { $count } viestiä vastaan, eikä mikään laukaissut tätä sääntöä. Yleensä hyvä uutinen, mutta se tarkoittaa myös, ettei esikatselu voi kertoa, toimiiko sääntö. Kokeile sanaa, jonka tiedät jonkun käyttäneen.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } viesti)
   *[other] { $name } ({ $count } viestiä)
}
policies-shielded = { $count ->
    [one] { $count } luotettu jäsen osui myös tähän sääntöön ja säästyi vain asemansa ansiosta: { $names }. Jos sääntö on tarkoitettu ryöstäjille, se tunnistaa tavallista keskustelua.
   *[other] { $count } luotettua jäsentä osui myös tähän sääntöön ja säästyi vain asemansa ansiosta: { $names }. Jos sääntö on tarkoitettu ryöstäjille, se tunnistaa tavallista keskustelua.
}
policies-unchecked = Ei tarkistettu täällä: { $rules }
policies-suspected = { $score } · epäilty
policies-provable = { $score } · todistettavissa
policies-checking = Tarkistetaan oikeaa historiaa…
policies-preview = Esikatsele oikealla historialla
policies-enable = Ota tämä käytäntö käyttöön
policies-preview-first = Esikatsele ennen käyttöönottoa
