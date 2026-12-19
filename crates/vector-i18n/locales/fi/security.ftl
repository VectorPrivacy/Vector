### Paikallinen salaus (PIN-koodi tai salasana) ja yksityisten avainten näyttäminen.

## Kaksi tapaa suojata paikallista dataa. PIN-koodi ja Salasana ovat ruutujen otsikot;
## kuvaukset ovat niiden alla.

security-pin = PIN-koodi
security-password = Salasana
security-pin-desc = 6-numeroinen koodi. Nopea ja kätevä.
security-password-desc = Tekstisalasana. Turvallisempi, mutta hitaampi syöttää.
security-continue = Jatka

## Annetun PIN-koodin tai salasanan tarkistus.

security-checking-pin = Tarkistetaan PIN-koodia…
security-checking-password = Tarkistetaan salasanaa…
security-incorrect-pin = Väärä PIN-koodi, yritä uudelleen.
security-incorrect-password = Väärä salasana, yritä uudelleen.
security-locked-minutes = Liian monta väärää yritystä. Yritä uudelleen { $count } min kuluttua.
security-locked-seconds = Liian monta väärää yritystä. Yritä uudelleen { $count } s kuluttua.
security-verify-failed = Vahvistus ei onnistunut

## Uuden PIN-koodin tai salasanan valinta

security-pin-rules = Anna 6-numeroinen PIN-koodi.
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
security-enable-text = Valitse, miten paikallinen datasi suojataan. Unohtuneelle ei ole palautusta!
security-enabling = Otetaan salausta käyttöön
security-enabled = Salaus käytössä
security-enable-failed = Salaus epäonnistui
security-enable-failed-text = Salauksen käyttöönotto epäonnistui: { $error }

## Salauksen poisto

security-disable-title = Poistetaanko salaus käytöstä?
security-disable-text = Tämä purkaa kaiken paikallisen datasi salauksen ja poistaa PIN-suojauksen.<br><br><b>Viestisi ja avaimesi tallennetaan selkotekstinä.</b><br><br>Tämä nopeuttaa sovelluksen käynnistystä omilla laitteilla, mutta heikentää turvallisuutta, jos laite katoaa tai varastetaan.
security-disable-enter-pin = Anna PIN-koodi
security-disable-enter-password = Anna salasana
security-disable-lead-pin = Anna PIN-koodisi poistaaksesi Paikallisen salauksen käytöstä.
security-disable-lead-password = Anna salasanasi poistaaksesi Paikallisen salauksen käytöstä.
security-disabling = Poistetaan salausta käytöstä
security-disabled = Salaus pois käytöstä
security-disable-failed = Salauksen purku epäonnistui
security-disable-failed-text = Salauksen poisto käytöstä epäonnistui: { $error }

## PIN-koodin tai salasanan vaihto

security-current-pin = Anna nykyinen PIN-koodi
security-current-password = Anna nykyinen salasana
security-current-lead-pin = Anna nykyinen PIN-koodisi jatkaaksesi.
security-current-lead-password = Anna nykyinen salasanasi jatkaaksesi.
security-change-pin = Vaihda PIN-koodi
security-change-password = Vaihda salasana
security-change-text = Valitse uusi suojaustyyppi ja tunnistetieto.
security-changing = Vaihdetaan tunnistetietoa
security-changed = Avaustapa päivitetty
security-change-failed = Avaimen vaihto epäonnistui
security-change-failed-text = Tunnistetiedon vaihto epäonnistui: { $error }

## Kun dataa salataan tai puretaan

security-preparing = Valmistellaan...
security-phase-decrypting = Puretaan viestejä... { $done } / { $total }
security-phase-encrypting = Salataan viestejä... { $done } / { $total }
security-phase-rekeying = Salataan viestejä uudelleen... { $done } / { $total }
security-phase-finalizing = Viimeistellään...
security-dont-close = Älä sulje sovellusta tämän aikana

## Yksityisten avainten näyttäminen

security-keys-ask = Näytetäänkö yksityiset avaimet?
security-keys-title = Avaimesi
security-keys-enter = Näytä yksityiset avaimet
security-keys-lead-pin = Anna PIN-koodisi nähdäksesi avaimesi.
security-keys-lead-password = Anna salasanasi nähdäksesi avaimesi.
security-keys-transfer = Kirjaudu sisään toisella laitteella
security-keys-transfer-hint = Jos haluat käyttää Vectoria toisella laitteella, käytä sen sijaan toimintoa <b>{ $button }</b>. Se on nopeampi, eivätkä avaimesi koskaan poistu tältä laitteelta muodossa, jonka kuka tahansa voisi lukea.
security-keys-warning = Näytä avaimesi vain varmuuskopioidaksesi ne offline-tilassa tai käyttääksesi niitä toisessa Nostr-sovelluksessa. Jokainen, joka näkee ne, voi lukea viestisi ja toimia nimissäsi.
security-keys-proceed = Näytä avaimet silti
security-keys-lead = Avaimesi ovat tilisi. Jokainen, jolla ne on, voi lukea viestisi ja puhua nimissäsi. <b>Kirjoita ne muistiin offline-tilassa äläkä jaa niitä koskaan.</b>
security-keys-seed = Palautuslause
security-keys-nsec = Yksityinen avain
security-keys-copy = Kopioi
security-keys-reveal = Napauta paljastaaksesi
security-keys-done = Valmis
security-keys-moving = Siirrytkö toiselle laitteelle? Kirjaudu siellä koodilla
security-export-failed = Vienti epäonnistui

## Miksi salauksen muutos tai avainten vienti evättiin

security-migration-running = Siirto on jo käynnissä
security-wait-for-change = Odota, että salauksen muutos valmistuu
security-not-enabled = Paikallinen salaus ei ole käytössä
security-already-enabled = Salaus on jo käytössä
security-account-changed = Tili vaihtui, mitään ei muutettu
security-export-external = Tämä on ulkoisen allekirjoittajan tili. Identiteettiavaimesi on allekirjoitussovelluksessasi, ei koskaan tällä laitteella, joten täällä ei ole mitään vietävää.
security-export-account-changed = Tili vaihtui, joten mitään ei viety

## Tilin salaustavan vaihto

security-rekey-starting = Aloitetaan...
security-rekey-keep-open = Älä sulje sovellusta tämän aikana

## Puhelimen sormenjälki tai näytön lukitus ainoana tunnistetietona

security-biometric-offer-title = Suojataanko biometrialla?
security-biometric-offer-text = Avaa Vector sormenjäljellä, kasvoilla tai laitteen PIN-koodilla. Ei Vectorin omaa PIN-koodia muistettavaksi.<br><br>Valitse Peruuta, jos haluat asettaa PIN-koodin tai salasanan.
security-use-biometrics = Käytä biometriaa
security-biometric-warning-title = Ennen kuin jatkat
security-biometric-warning-text = Vector suojataan laitteesi näytön lukituksella: sormenjäljellä, kasvoilla tai laitteen PIN-koodilla.<br><br><b>Älä poista puhelimen näytön lukitusta ennen kuin olet poistanut Paikallisen salauksen käytöstä Vectorissa</b>, tai tämä laite menettää pääsyn salattuun dataansa ja sinun täytyy kirjautua avaimillasi uudelleen.<br><br>PIN-koodin vaihtaminen tai sormenjälkien lisääminen on aina turvallista.
security-biometric-rejected = Biometrinen laitteisto hylkäsi avaimen, yritä uudelleen
security-biometric-failed = Biometriaa ei voitu ottaa käyttöön
security-switch-credential-title = Vaihda PIN-koodiin tai salasanaan
security-switch-credential-text = Valitse tunnistetieto, jolla Vector avataan tästä lähtien. Unohtuneelle ei ole palautusta!
security-switch-biometric-lead-pin = Anna nykyinen PIN-koodisi vaihtaaksesi biometriseen avaukseen.
security-switch-biometric-lead-password = Anna nykyinen salasanasi vaihtaaksesi biometriseen avaukseen.
security-now-biometric = Avaus tapahtuu nyt biometrialla
security-switch-failed = Vaihto ei onnistunut
