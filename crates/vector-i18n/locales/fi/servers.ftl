### fi: machine-drafted, awaiting review by native speakers.
## Mediapalvelimen ikkuna: sen tila, tämän laitteen nopeudet siihen, tilisuunnitelma, jolle se
## tilisi asettaa, ja mitä lähetykset ovat opettaneet Vectorille sen hyväksyvän.

server-notice-offline = Vector ei ole äskettäin saanut yhteyttä tähän palvelimeen. Tiedostot lähetetään muualle, kunnes se vastaa taas.
server-notice-maxed = Palvelimen kiintiö on käytetty. Tiedostot lähetetään muualle, kunnes tilaa vapautuu.
server-notice-no-access = Palvelin ei hyväksy lähetyksiä tililtäsi.
server-notice-disabled = Pois käytöstä, tiedostoja ei lähetetä tänne.
server-remove = Poista
server-add-failed = Palvelinta ei voitu lisätä
server-disable = Poista käytöstä
server-enable = Ota käyttöön
server-latency = Viive
server-upload = Lähetys
server-best = Paras
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } lähetys
   *[other] { $count } lähetystä
}
server-speed-of-last = { $count ->
    [one] Viimeisimmän lähetyksesi nopeus
   *[other] { $count } viimeisimmän lähetyksesi nopeus
}
server-meter-of = / { $size }
server-accepts-up-to = Hyväksyy enintään tämänkokoiset tiedostot: { $size }.
server-no-access = Ei pääsyä
server-member = Jäsen
server-your-plan = Tilauksesi
server-per-file = per tiedosto
server-storage = Tallennustila
server-files = { $count ->
    [one] { $count } tiedosto
   *[other] { $count } tiedostoa
}
server-today = Tänään
server-resets = nollautuu klo 0.00 UTC
server-caps-title = Mitä palvelimesta tiedetään
server-caps-blurb = Palvelin ei kerro, mitä se hyväksyy, joten Vector oppii sen lähetystesi perusteella: suurimman hyväksytyn tiedoston kutakin tyyppiä ja tyypit, jotka palvelin on hylännyt. Tiedostot lähetetään automaattisesti niille parhaiten sopivalle palvelimelle.
server-caps-loading = Ladataan…
server-caps-error = Palvelimen tietoja ei voitu ladata.
server-caps-none = Ei vielä tietoja. Vector oppii kunkin palvelimen hyväksymät tiedostotyypit ja kokorajat, kun lähetät tiedostoja.
server-caps-accepts = Hyväksyy
server-caps-limited = Kokoraja
server-caps-rejects = Hylkää
server-cap-encrypted = Salattu
    .tip = Kokeiltu salatuilla keskustelutiedostoilla
server-cap-public = Julkinen
    .tip = Kokeiltu julkisilla tiedostoilla (profiilikuva, banneri jne.)
server-cap-max = enintään { $size }
server-cap-rejects-from = hylkää, jos ≥ { $size }

## Miksi mediapalvelinta ei voitu lisätä tai muuttaa

server-exists = Palvelin on jo luettelossa
server-not-found = Palvelinta ei löytynyt
server-is-default = Oletuspalvelinta ei voi lisätä omaksi palvelimeksi
