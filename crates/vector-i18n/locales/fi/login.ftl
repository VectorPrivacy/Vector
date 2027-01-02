### fi: machine-drafted, awaiting review by native speakers.
## Tervetulonäkymä: kirjautuminen, tilin luonti ja verkon valinta ennen niitä.
## Tor ja I2P ovat nimiä.

login-net = Verkko
login-net-about = Tietoja näistä verkoista
login-net-couldnt-connect = { $network }: yhteyttä ei saatu.
login-net-not-yet = { $network }: ei vielä yhteyttä. Yritä uudelleen tai valitse toinen verkko.
login-net-connecting = { $network }: yhdistetään…
login-net-keep-open = Älä sulje sovellusta.
login-net-change-port = Vaihda portti
login-net-sam-port = SAM-portti
login-net-sam-only-if = Vain, jos reititin pyytää.
login-net-sam-both = Anna sekä käyttäjänimi että salasana.
login-net-sam-chars = Käytä kirjaimia, numeroita ja merkkejä ilman välilyöntejä tai lainausmerkkejä.
login-net-use = Käytä

## Kirjautuminen

login-method-qr = QR-koodi
login-method-key = Yksityinen avain
login-method-signer = Etäallekirjoittaja
login-sign-in-with = Kirjautumistapa
login-sign-in-with-about = Tietoja kirjautumistavoista
login-key-placeholder = Anna nsec tai palautuslause…
login-password-placeholder = Anna salasana…
login-bunker-placeholder = bunker:// (esim. Amberista)
login-select-profile = Valitse profiili
login-create-account = Luo tili
login-login = Kirjaudu sisään
login-enter-key = Anna yksityinen avaimesi
login-with-qr = Kirjaudu QR-koodilla
login-another-device = Kirjaudu toisen laitteen avulla
login-back-changed-mind = Muutitko mielesi? <back>Takaisin</back>
login-back-change-accounts = Haluatko vaihtaa tiliä? <back>Takaisin kirjautumiseen</back>
login-continue = Jatka
login-show-password = Näytä salasana
login-hide-password = Piilota salasana

## Tällä laitteella olevien avainten salaus: PIN-koodi, salasana tai ei mitään

login-skip-encryption = Ohita salaus
login-create-password = Luo salasana
login-create-pin = Luo PIN-koodi
login-recommended = *Suositeltu
login-recommended-options = *Suositellut
login-setting-up = Valmistellaan tiliäsi…
login-decrypting = Puretaan avaintesi salausta…
login-encrypting = Salataan avaimiasi…
login-strengthening = Vahvistetaan salausta…
login-strengthening-at = Vahvistetaan salausta… { $percent } %
login-upgrading = Viestejäsi päivitetään…
login-upgrading-at = Viestejäsi päivitetään… { $percent } %
login-upgrading-note = Tämä tehdään vain kerran päivityksen jälkeen. Hitaammilla laitteilla se voi kestää muutaman minuutin, joten pidä Vector auki.
login-protecting = Suojataan tietojasi tällä laitteella…
login-protecting-at = Suojataan tietojasi tällä laitteella… { $percent } %
login-protect-failed = Tietoja ei voitu suojata
login-protect-failed-text = Vector ei voinut siirtää avaimiasi tämän laitteen avainnippuun, joten mikään ei muuttunut ja Vector toimii kuten ennenkin.<br><br>Kopioi lokit ja lähetä ne Vectorin kehittäjille, niin voimme korjata asian.
login-device-key-lost = Tiliä ei voi avata
login-device-key-lost-text = Tilin tiedot on salattu avaimella, joka oli järjestelmän avainnipussa, mutta sitä ei enää löydy sieltä. Näin käy, jos avainnippu nollataan tai Vectorin kansio on tuotu toiselta tietokoneelta.<br><br>Yritä uudelleen tai aloita alusta: silloin tilin tiedot poistetaan tältä laitteelta, ja voit kirjautua takaisin yksityisellä avaimellasi. Viestisi palautuvat releiltä.
login-device-keychain-unreachable-text = Tilin tiedot on salattu avaimella, joka on järjestelmän avainnipussa, mutta Vector ei saanut siihen yhteyttä. Tietosi ovat turvassa.<br><br>Varmista, että avainnippu on käynnissä ja lukitus avattu, ja yritä uudelleen. Jos se ei auta, sulje Vector ja avaa se uudelleen.
login-device-key-lost-afresh = Aloita alusta
login-device-key-lost-retry = Yritä uudelleen
login-enter-pin = Anna PIN-koodi
login-create-your-pin = Luo PIN-koodi
login-reenter-pin = Anna PIN-koodi uudelleen
login-enter-password = Anna salasanasi
login-create-your-password = Luo salasana
login-reenter-password = Anna salasana uudelleen
login-password-short = Salasanassa on oltava vähintään 4 merkkiä
login-pin-mismatch = PIN-koodit eivät täsmää, yritä uudelleen
login-password-mismatch = Salasanat eivät täsmää, yritä uudelleen
login-pin-incorrect = Väärä PIN-koodi, yritä uudelleen
login-password-incorrect = Väärä salasana, yritä uudelleen
login-wrong-pin = Hups! Annoit väärän PIN-koodin!
login-wrong-password = Hups! Annoit väärän salasanan!
login-correct-pin = Anna oikea PIN-koodi.
login-correct-password = Anna oikea salasana.
login-save-password-failed = Salasanaa ei voitu tallentaa
login-save-pin-failed = PIN-koodia ei voitu tallentaa

## Avaus puhelimen sormenjäljellä tai näytön lukituksella

login-biometric-unlock = Avaa biometrisesti
login-biometric-title = { $label }, niin Vector avautuu
login-biometric-changed-pin = Biometriset tiedot ovat muuttuneet. Anna PIN-koodi.
login-biometric-changed-password = Biometriset tiedot ovat muuttuneet. Anna salasana.
login-biometric-unavailable = Lukituksen avaaminen ei onnistu juuri nyt. Käynnistä Vector uudestaan ja yritä uudelleen.
login-biometric-recovery-state = Laitteen suojaus muuttui
login-biometric-recovery-title = Laitteen suojaus muuttui
login-biometric-recovery-text = Laitteen salattuja tietoja ei voi enää avata: sen laiteavain on mitätöity (näytön lukitus on poistettu tai tiedot on siirretty uudelle laitteelle).<br><br><b>Nollaa tämä laite ja kirjaudu avaimillasi, niin tiedot palautetaan verkosta.</b>

## Tervetulonäkymän alatunniste

login-link-website = Verkkosivusto
login-link-docs = Ohjeet
login-link-privacy = Tietosuojakäytäntö
login-link-donate = Lahjoita
login-show-background = Näytä tausta
login-hide-background = Piilota tausta

## Kirjautuminen etäallekirjoittajalla

login-signer-waiting-time = Odotetaan allekirjoitussovellusta… ({ $minutes }:{ $seconds })
login-signer-waiting = Odotetaan allekirjoitussovellusta…
login-signer-bunker = Alussa on oltava bunker://
login-signer-connecting = Yhdistetään allekirjoitussovellukseen…
login-signer-approve = Hyväksy allekirjoitussovelluksessasi…
login-signer-reconnected = Allekirjoitussovellus yhdistettiin uudelleen.
login-signer-connected = Yhdistetty. Valitaan suojaus…
login-signer-unreachable = Allekirjoitussovellukseen ei saada yhteyttä
login-signer-unreachable-text = Etäallekirjoittaja ei vastannut. Jos olet nollannut tai poistanut Vectorin oikeudet allekirjoitussovelluksessa, yhdistä se uudelleen alla. Tilisi tiedot säilyvät.
login-signer-reauthorize = Valtuuta allekirjoitussovellus uudelleen
login-signer-qr-tip = Yhdistä QR-koodilla
login-signer-connect = Yhdistä
login-signer-title = Kirjaudu etäallekirjoittajalla
login-signer-reconnect-title = Yhdistä etäallekirjoittaja uudelleen
login-signer-generating = Luodaan yhteyslinkkiä…
login-signer-copy-link = Kopioi linkki
login-signer-copied = Kopioitu

## Ohjeet ja ilmoitukset kirjautumisen ympärillä

login-methods-title = Kirjautumistavat
login-methods-text = <b>QR-koodi</b><br>Käytä laitetta, jolla olet jo kirjautuneena. Avaa siinä Asetukset, valitse ”Kirjaudu toisella laitteella” ja skannaa tämän laitteen näyttämä koodi tai kirjoita se. Vahvistat saman numeron molemmilla laitteilla, joten avaimesi siirtyvät laitteelta toiselle eikä kukaan muu voi lukea niitä.<br><br><b>Yksityinen avain</b><br>Liitä nsec tai kirjoita palautuslauseesi. Kätevä, kun avain on varmuuskopioitu eikä toista laitetta ole käsillä.<br><br><b>Etäallekirjoittaja</b><br>Pidä avaimesi allekirjoitussovelluksessa, kuten Amberissa tai nsec.appissa. Sovellus hyväksyy sen, mitä Vector allekirjoittaa. Liitä sen bunker://-linkki tai yhdistä skannaamalla Vectorin näyttämä koodi.
login-loading-error = Virhe ladattaessa
login-load-retrying = Keskustelujasi ei saatu vielä ladattua. Yritetään uudelleen…
login-signer-open-title = Hyväksy allekirjoitussovelluksessa
login-signer-open-text = Allekirjoitussovellus pyysi sinua avaamaan tämän sivun. Se avautuu selaimessa, yksityisen verkkosi ulkopuolella.<br><code>{ $link }</code>
login-signer-offline = Etäallekirjoittaja ei ole verkossa. Tarkista allekirjoitussovellus.
login-signer-online = Etäallekirjoittaja on taas verkossa.
login-signer-unpaired = Allekirjoitussovelluksesi ei enää tunne Vectoria. Valtuuta se uudelleen: Asetukset → Turvallisuus.
login-signer-permissions = Allekirjoitussovelluksesi täytyy sallia vielä muutama asia. Valtuuta se uudelleen: Asetukset → Turvallisuus.

## Miksi kirjautuminen tai tilin lisäys epäonnistui

login-invalid-nsec = Virheellinen nsec
login-invalid-seed = Virheellinen palautuslause
login-already-signed-in = Toisella tilillä on jo kirjauduttu sisään.
login-password-empty = Salasana ei saa olla tyhjä.
login-external-signer = Tämä tili käyttää ulkoista allekirjoitussovellusta, jota tämä Vector ei vielä tue.
login-nip55 = Kirjaudu Amberilla (offline)
login-nip07 = Kirjaudu selainlaajennuksella
login-extension-missing = Allekirjoituslaajennusta, joka tukee NIP-44:ää, ei löytynyt. Ota sellainen käyttöön (esim. Alby tai nos2x) ja lataa sivu uudelleen.
login-extension-timeout = Allekirjoituslaajennus ei vastannut ajoissa.
login-extension-refused = Allekirjoituslaajennus hylkäsi pyynnön. Avaa laajennus, salli Vector ja yritä uudelleen.
login-signer-app-missing = Yhteensopivaa allekirjoitussovellusta ei ole asennettu. Asenna Amber, niin voit kirjautua offline-tilassa.
login-signer-setup-lost = Offline-allekirjoituksen käyttöönotto jäi kesken. Valitse ”Kirjaudu Amberilla (offline)” uudelleen.
login-no-private-key = Yksityistä avainta ei löytynyt
login-invalid-stored-key = Virheellinen tallennettu avain
login-remove-failed = Tilin kansiota ei voitu poistaa: { $error }

## Miksi etäallekirjoittajaa ei voitu ottaa käyttöön. "Bunker" on etäallekirjoittajan linkki.

login-signer-gone = Yhteys allekirjoitussovellukseen katkesi ennen käyttöönottoa
login-signer-setup-failed = Bunkerin käyttöönotto ei onnistunut: { $error }
login-signer-no-pubkey-manual = Allekirjoitussovellus ei palauttanut julkista avaintasi. Jos hyväksyt pyynnöt käsin, katso, odottaako sovelluksessa hyväksyntäpyyntö. ({ $error })
login-signer-no-pubkey = Allekirjoitussovellus ei palauttanut julkista avaintasi. Katso, odottaako sovelluksessa hyväksyntäpyyntö. ({ $error })
login-signer-not-remote = Tämä tili ei käytä etäallekirjoittajaa.
login-signer-no-client-key = Yhteysavaimia ei ole ladattu. Palaa kirjautumisnäkymään ja yritä uudelleen
login-signer-other-identity = Allekirjoitussovellus palautti toisen tilin tiedot. Uudelleenvaltuutus toimii vain alkuperäisellä tilillä. Jos haluat vaihtaa tiliä, kirjaudu ulos.
login-signer-save-failed = Bunker-osoitetta ei voitu tallentaa: { $error }
login-signer-wrong-identity = Etäallekirjoittaja palautti toisen tilin tiedot. Valtuuta se uudelleen asetuksissa tai kirjaudu ulos ja lisää tili uudestaan.
