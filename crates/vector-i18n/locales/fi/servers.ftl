## Mediapalvelimen ikkuna: sen tila, tämän laitteen nopeudet siihen, tilisuunnitelma, jolle se
## tilisi asettaa, ja mitä lähetykset ovat opettaneet Vectorille sen hyväksyvän.

server-notice-offline = Vector ei tavoittanut tätä palvelinta äskettäin. Lähetykset ohjataan muualle, kunnes se vastaa taas.
server-notice-maxed = Tämän palvelimen kiintiö on käytetty loppuun. Lähetykset ohjataan muualle, kunnes tilaa vapautuu.
server-notice-no-access = Tämä palvelin ei ota lähetyksiä tililtäsi.
server-notice-disabled = Pois käytöstä — lähetyksiä ei ohjata tänne.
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
   *[other] Viimeisimmän { $count } lähetyksesi nopeus
}
server-meter-of = / { $size }
server-accepts-up-to = Hyväksyy tiedostoja kokoon { $size } asti.
server-no-access = Ei pääsyä
server-member = Jäsen
server-your-plan = Tilauksesi
server-per-file = tiedostoa kohden
server-storage = Tallennustila
server-files = { $count ->
    [one] { $count } tiedosto
   *[other] { $count } tiedostoa
}
server-today = Tänään
server-resets = nollautuu klo 00.00 UTC
server-caps-title = Mitä olemme oppineet
server-caps-blurb = Tämä palvelin ei kerro, mitä se hyväksyy, joten Vector oppii lähettäessäsi: suurimman kustakin tyypistä hyväksytyn tiedoston ja tyypit, jotka se on hylännyt. Lähetykset ohjataan automaattisesti parhaiten soveltuvalle palvelimelle.
server-caps-loading = Ladataan…
server-caps-error = Ominaisuustietoja ei voitu ladata.
server-caps-none = Ei vielä ominaisuustietoja. Vector oppii kunkin palvelimen tiedostotyypit ja kokorajat, kun lähetät tiedostoja.
server-caps-accepts = Hyväksyy
server-caps-limited = Kokorajoitettu
server-caps-rejects = Hylkää
server-cap-encrypted = Salattu
    .tip = Testattu salatulla keskusteludatalla
server-cap-public = Julkinen
    .tip = Testattu julkisilla lähetyksillä (avatar, banneri jne.)
server-cap-max = enintään { $size }
server-cap-rejects-from = hylkää ≥ { $size }

## Miksi mediapalvelinta ei voitu lisätä tai muuttaa

server-exists = Palvelin on jo olemassa
server-not-found = Palvelinta ei löytynyt
server-is-default = Oletuspalvelinta ei voi lisätä omana palvelimena
