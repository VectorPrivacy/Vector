### fi: machine-drafted, awaiting review by native speakers.
### Moderointikonsolin Käytännöt-välilehti: automaattiset säännöt, niiden mallit ja esikatselu.

## Herkkyys, kuinka paljon säännön laukeamiseen tarvitaan

policies-relaxed = Väljä
    .desc = Reagoi vasta kahteen osumaan yhdessä viestissä, ja tulos on epävarmempi.
policies-balanced = Tasapainoinen
    .desc = Yksi osuma riittää, varmuus on mallin oma.
policies-strict = Tiukka
    .desc = Yksi osuma riittää, ja tulos on varmempi.
policies-sensitivity = Herkkyys
policies-sensitivity-intro = Herkkyys määrää, kuinka paljon säännön laukeamiseen tarvitaan ja kuinka varma tulos on.
policies-sensitivity-relaxed = Väljä: kaksi osumaa yhdessä viestissä, tulos on epävarmempi.
policies-sensitivity-balanced = Tasapainoinen: yksi osuma, varmuus on mallin oma.
policies-sensitivity-strict = Tiukka: yksi osuma, tulos on varmempi.

## Miksi käytäntöä ei voi vielä esikatsella

policies-not-ready = Tämä käytäntö ei ole vielä valmis.
policies-no-rules = Lisää vähintään yksi sääntö ennen esikatselua.
policies-no-domains = Yhdestä säännöstä puuttuvat verkkotunnukset.
policies-no-words = Yhdestä säännöstä puuttuvat sanat.
policies-invalid = Tämä käytäntö ei kelpaa.
policies-save-failed = Käytäntöä ei voitu tallentaa

## Käytäntölista

policies-builtin = Vectorin oletukset
policies-builtin-running = Tarkkailee hyökkäyksiä · käynnissä
policies-builtin-replaced = Korvattu omalla versiollasi, joka on alla.
policies-inspect = Näytä säännöt
policies-active = { $count ->
    [one] { $count } sääntö · käytössä
   *[other] { $count } sääntöä · käytössä
}
policies-paused = { $count ->
    [one] { $count } sääntö · tauolla
   *[other] { $count } sääntöä · tauolla
}
policies-not-running = Ei käytössä: { $reason }
policies-not-running-invalid = Ei käytössä: virheellinen

## Mallit ja editori

policies-templates = Aloita mallipohjasta
policies-catches = Tunnistaa: { $example }
policies-after-another = vasta kun toinen sääntö laukeaa
policies-no-channels = Yhteisössä ei ole kanavia.
policies-loading-channels = Ladataan kanavia…
policies-words-placeholder = yksi sana per rivi
policies-spoiler-placeholder = Spoilerisuodatin

## Esikatselu

policies-preview-failed = Ei valmis: { $reason }
policies-preview-head = Viimeisten 7 päivän aikana tämä olisi merkinnyt { $count ->
    [one] <b>{ $count }</b> jäsenen
   *[other] <b>{ $count }</b> jäsentä
} ja perusteena olisi ollut { $cited ->
    [one] <b>{ $cited }</b> viesti
   *[other] <b>{ $cited }</b> viestiä
}.
policies-preview-nothing = { $count ->
    [one] Tarkistettiin { $count } viesti, eikä sääntö lauennut.
   *[other] Tarkistettiin { $count } viestiä, eikä sääntö lauennut kertaakaan.
} Yleensä se on hyvä uutinen, mutta silloin esikatselu ei myöskään kerro, toimiiko sääntö. Kokeile sanaa, jota tiedät jonkun käyttäneen.
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } viesti)
   *[other] { $name } ({ $count } viestiä)
}
policies-shielded = { $count ->
    [one] Sääntö osui myös { $count } luotettuun jäseneen, joka jäi merkitsemättä vain asemansa ansiosta: { $names }.
   *[other] Sääntö osui myös { $count } luotettuun jäseneen, jotka jäivät merkitsemättä vain asemansa ansiosta: { $names }.
} Jos sääntö on tarkoitettu hyökkääjille, se tarttuu nyt tavalliseen keskusteluun.
policies-unchecked = Ei tarkisteta täällä: { $rules }
policies-suspected = { $score } · epäily
policies-provable = { $score } · todennettavissa
policies-checking = Tarkistetaan oikeaa viestihistoriaa…
policies-preview = Esikatsele oikealla viestihistorialla
policies-enable = Ota käytäntö käyttöön
policies-preview-first = Esikatsele ennen käyttöönottoa
