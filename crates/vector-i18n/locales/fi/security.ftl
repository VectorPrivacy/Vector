### fi: machine-drafted, awaiting review by native speakers.
### Paikallinen salaus (PIN-koodi tai salasana) ja yksityisten avainten näyttäminen.

## Kaksi tapaa suojata paikallista dataa. PIN-koodi ja Salasana ovat ruutujen otsikot;
## kuvaukset ovat niiden alla.

security-pin = PIN-koodi
security-password = Salasana
security-pin-desc = Kuusinumeroinen koodi. Nopea ja kätevä.
security-password-desc = Salasana tekstinä. Turvallisempi, mutta hitaampi kirjoittaa.
security-continue = Jatka

## Annetun PIN-koodin tai salasanan tarkistus.

security-checking-pin = Tarkistetaan PIN-koodia…
security-checking-password = Tarkistetaan salasanaa…
security-incorrect-pin = Väärä PIN-koodi, yritä uudelleen.
security-incorrect-password = Väärä salasana, yritä uudelleen.
security-locked-minutes = Liian monta väärää yritystä. Yritä uudelleen { $count } min päästä.
security-locked-seconds = Liian monta väärää yritystä. Yritä uudelleen { $count } s päästä.
security-verify-failed = Tarkistus ei onnistunut

## Uuden PIN-koodin tai salasanan valinta

security-pin-rules = Anna kuusinumeroinen PIN-koodi.
security-password-rules = Anna salasana (vähintään 4 merkkiä).
security-password-short = Liian lyhyt. Käytä vähintään 4 merkkiä.
security-create-pin = Luo PIN-koodi
security-create-password = Luo salasana
security-confirm-pin = Vahvista PIN-koodi
security-confirm-password = Vahvista salasana
security-reenter-pin = Anna PIN-koodi uudelleen.
security-reenter-password = Anna salasana uudelleen.
security-mismatch-pin = PIN-koodit eivät täsmänneet. Yritä uudelleen.
security-mismatch-password = Salasanat eivät täsmänneet. Yritä uudelleen.

## Salauksen käyttöönotto

security-enable-title = Ota salaus käyttöön
security-enable-text = Valitse, miten tämän laitteen tiedot suojataan. Jos unohdat koodin tai salasanan, sitä ei voi palauttaa!
security-enabling = Otetaan salausta käyttöön
security-enabled = Salaus käytössä
security-enable-failed = Salaaminen ei onnistunut
security-enable-failed-text = Salausta ei voitu ottaa käyttöön: { $error }

## Salauksen poisto

security-disable-title = Poistetaanko salaus käytöstä?
security-disable-text = Kaikkien laitteella olevien tietojesi salaus puretaan ja PIN-suojaus poistetaan.<br><br><b>Viestisi ja avaimesi tallennetaan salaamattomina.</b><br><br>Sovellus käynnistyy nopeammin, mutta tietosi ovat huonommin suojassa, jos laite katoaa tai varastetaan.
security-disable-enter-pin = Anna PIN-koodi
security-disable-enter-password = Anna salasana
security-disable-lead-pin = Poista paikallinen salaus käytöstä antamalla PIN-koodi.
security-disable-lead-password = Poista paikallinen salaus käytöstä antamalla salasana.
security-disabling = Poistetaan salausta käytöstä
security-disabled = Salaus pois käytöstä
security-disable-failed = Salausta ei voitu purkaa
security-disable-failed-text = Salausta ei voitu poistaa käytöstä: { $error }

## PIN-koodin tai salasanan vaihto

security-current-pin = Anna nykyinen PIN-koodi
security-current-password = Anna nykyinen salasana
security-current-lead-pin = Jatka antamalla nykyinen PIN-koodi.
security-current-lead-password = Jatka antamalla nykyinen salasana.
security-change-pin = Vaihda PIN-koodi
security-change-password = Vaihda salasana
security-change-text = Valitse uusi suojaustapa ja sille uusi PIN-koodi tai salasana.
security-changing = Vaihdetaan avaustapaa
security-changed = Avaustapa vaihdettu
security-change-failed = Vaihto ei onnistunut
security-change-failed-text = PIN-koodia tai salasanaa ei voitu vaihtaa: { $error }

## Kun dataa salataan tai puretaan

security-preparing = Valmistellaan…
security-phase-decrypting = Puretaan viestien salausta… { $done } / { $total }
security-phase-encrypting = Salataan viestejä… { $done } / { $total }
security-phase-rekeying = Salataan viestejä uudelleen… { $done } / { $total }
security-phase-finalizing = Viimeistellään…
security-dont-close = Älä sulje sovellusta tämän aikana

## Yksityisten avainten näyttäminen

security-keys-ask = Näytetäänkö yksityiset avaimet?
security-keys-title = Avaimesi
security-keys-enter = Näytä yksityiset avaimet
security-keys-lead-pin = Näytä avaimet antamalla PIN-koodi.
security-keys-lead-password = Näytä avaimet antamalla salasana.
security-keys-transfer = Kirjaudu toisella laitteella
security-keys-transfer-hint = Jos haluat käyttää Vectoria toisella laitteella, valitse sen sijaan <b>{ $button }</b>. Se on nopeampaa, eikä kukaan muu voi missään vaiheessa lukea avaimiasi.
security-keys-warning = Näytä avaimet vain, kun kirjoitat ne talteen paperille tai otat ne käyttöön toisessa Nostr-sovelluksessa. Kuka tahansa, joka näkee ne, voi lukea viestisi ja esiintyä sinuna.
security-keys-proceed = Näytä avaimet silti
security-keys-lead = Avaimesi ovat yhtä kuin tilisi. Kuka tahansa, jolla ne on, voi lukea viestisi ja esiintyä sinuna. <b>Kirjoita ne talteen paperille äläkä jaa niitä kenellekään.</b>
security-keys-seed = Palautuslause
security-keys-nsec = Yksityinen avain
security-keys-copy = Kopioi
security-keys-reveal = Paljasta napauttamalla
security-keys-done = Valmis
security-keys-moving = Siirrytkö toiselle laitteelle? Kirjaudu siellä mieluummin koodilla
security-export-failed = Vienti ei onnistunut

## Miksi salauksen muutos tai avainten vienti evättiin

security-migration-running = Muunnos on jo käynnissä
security-wait-for-change = Odota, että salauksen muutos valmistuu
security-not-enabled = Paikallinen salaus ei ole käytössä
security-already-enabled = Salaus on jo käytössä
security-account-changed = Tili vaihtui, joten mitään ei muutettu
security-export-external = Tämä tili käyttää ulkoista allekirjoitussovellusta. Avaimesi on siellä eikä koskaan tällä laitteella, joten täällä ei ole mitään vietävää.
security-export-account-changed = Tili vaihtui, joten mitään ei viety

## Tilin salaustavan vaihto

security-rekey-starting = Aloitetaan…
security-rekey-keep-open = Älä sulje sovellusta tämän aikana

## Puhelimen sormenjälki tai näytön lukitus ainoana tunnistetietona

security-biometric-offer-title = Suojataanko biometrisesti?
security-biometric-offer-text = Avaa Vector sormenjäljellä, kasvoilla tai laitteen PIN-koodilla. Vectorille ei tarvitse muistaa omaa PIN-koodia.<br><br>Jos haluat mieluummin PIN-koodin tai salasanan, valitse Peruuta.
security-use-biometrics = Käytä biometriaa
security-biometric-warning-title = Ennen kuin jatkat
security-biometric-warning-text = Vector suojataan laitteen näytön lukituksella: sormenjäljellä, kasvoilla tai laitteen PIN-koodilla.<br><br><b>Älä poista puhelimen näytön lukitusta, ennen kuin olet poistanut paikallisen salauksen käytöstä Vectorissa.</b> Muuten tämän laitteen salattuja tietoja ei saa enää auki, ja sinun on kirjauduttava uudelleen avaimillasi.<br><br>PIN-koodin voi aina vaihtaa ja sormenjälkiä lisätä turvallisesti.
security-biometric-rejected = Laitteen turvapiiri ei hyväksynyt avainta, yritä uudelleen
security-biometric-failed = Biometristä avausta ei voitu ottaa käyttöön
security-switch-credential-title = Vaihda PIN-koodiin tai salasanaan
security-switch-credential-text = Valitse PIN-koodi tai salasana, jolla Vector avataan tästä lähtien. Jos unohdat sen, sitä ei voi palauttaa!
security-switch-biometric-lead-pin = Siirry biometriseen avaukseen antamalla nykyinen PIN-koodi.
security-switch-biometric-lead-password = Siirry biometriseen avaukseen antamalla nykyinen salasana.
security-now-biometric = Vector avataan nyt biometrisesti
security-switch-failed = Vaihto ei onnistunut
