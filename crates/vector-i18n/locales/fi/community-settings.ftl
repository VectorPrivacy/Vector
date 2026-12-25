### fi: machine-drafted, awaiting review by native speakers.
### Yhteisön asetukset: sen sivut ja niiden osiot.

## Sivut

community-settings-page-overview = Yleiskatsaus
community-settings-page-relays = Releet
community-settings-page-roles = Roolit
community-settings-page-bans = Porttikiellot
community-settings-page-audit = Valvontaloki

## Sivujen osiot. Kunkin osion .keys ovat sanat, joilla haku löytää sen, välilyönnillä erotettuina.

community-settings-section-identity = Kuvake ja nimi
    .keys = kuvake ikoni avatar logo kuva nimi otsikko nimeä uudelleen
community-settings-section-banner = Banneri
    .keys = banneri kansikuva yläosa tausta kuva
community-settings-section-description = Kuvaus
    .keys = kuvaus tietoja esittely yhteenveto
community-settings-section-system-messages = Järjestelmäviestit
    .keys = järjestelmäviestit liittyminen poistuminen liittyi poistui tervetuloa kanava
community-settings-section-landing-channel = Aloituskanava
    .keys = aloituskanava ensimmäinen alku uudet jäsenet säännöt tervetuloa vahvistus captcha perehdytys
community-settings-section-relay-list = Yhteisön releet
    .keys = releet palvelimet isännöinti verkko nostr
community-settings-section-voice-relays = Äänireleet
    .keys = äänireleet releet iroh puhelut ääni
community-settings-section-ban-list = Porttikiellon saaneet
    .keys = porttikielto porttikiellot bannit bännätty estetty kumoa poistettu
community-settings-section-audit-list = Valvontaloki
    .keys = valvontaloki loki lokit historia muutokset toimet kuka milloin audit

## Releen osoitteen tarkistus lisäyksen yhteydessä

community-settings-relay-invalid = Tuo ei ole releen osoite.
community-settings-relay-scheme = Osoitteen alussa on oltava wss:// (tai ws://, jos osoite on .onion tai .i2p).
community-settings-relay-listed = Rele on jo listalla.
community-settings-voice-relay-scheme = Äänireleen osoitteen alussa on https://.
community-settings-voice-relays-max = { $count ->
    [one] Enintään { $count } äänirele.
   *[other] Enintään { $count } äänirelettä.
}

## Yleiskatsaus

community-settings-new = Uusi
community-settings-add-banner = Lisää banneri
community-settings-no-banner = Ei banneria
community-settings-change-icon = Vaihda kuvake
community-settings-change-banner = Vaihda banneri
community-settings-remove = Poista
community-settings-remove-banner = Poista banneri
community-settings-name = Yhteisön nimi
community-settings-icon-hint = Kuvake näkyy sivupalkissa ja jokaisen kutsun vieressä. Neliön muotoinen kuva rajautuu parhaiten.
community-settings-description-hint = Mistä yhteisössä on kyse
community-settings-system-messages = Liittymis- ja poistumisviestit
community-settings-system-messages-hint = Yksityisellä kanavalla viestit näkyvät vain niille, jotka voivat lukea kanavaa.
community-settings-landing = Mihin uudet jäsenet saapuvat
community-settings-landing-hint = Kanava avautuu ensimmäisenä liittymisen jälkeen, kunnes jäsen valitsee toisen kanavan.
community-settings-landing-first = Ensimmäinen kanava, jota jäsen voi lukea
community-settings-system-messages-off = Pois

## Releet

community-settings-auth-tip = Mitä AUTH tarkoittaa
community-settings-add = Lisää
community-settings-no-relays = Yhteisölle ei ole tallennettu releitä.
community-settings-iroh-relays = Käytössä ovat irohin julkiset releet, joita ylläpitää n0.
community-settings-learn-more = Lue lisää
community-settings-relays-lede = Kaikki yhteisön viestit, kanavat ja jäsenluettelot ovat näillä releillä päästä päähän salattuina.
community-settings-relays-hint = Uusi rele tarkistetaan ja sille kopioidaan yhteisön koko historia ennen kuin kukaan siirtyy sille. Vanhat releet kertovat jäsenille, minne yhteisö muutti.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Äänikanavien yhteydet kulkevat näiden releiden kautta päästä päähän salattuina. Kukin rele näkee, mistä osoitteesta osallistujat yhdistävät.

## Porttikiellot

community-settings-no-matches = Ei osumia.
community-settings-no-bans = Kenelläkään ei ole porttikieltoa tähän yhteisöön.
community-settings-select-all = Valitse kaikki ({ $count })
community-settings-deselect-all = Poista kaikki valinnat ({ $count })
community-settings-select-matches = Valitse osumat ({ $count })
community-settings-deselect-matches = Poista osumien valinta ({ $count })
community-settings-bans-lede = Porttikiellon saanut jäsen ei voi kirjoittaa missään yhteisön kanavalla eikä liittyä uudelleen ennen kuin porttikielto kumotaan.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = Kumoa kaikki porttikiellot
community-settings-unban = Kumoa porttikielto ({ $count })
community-settings-unbanning = Kumotaan porttikieltoja: { $count }…
community-settings-selected = { $count ->
    [one] { $count } jäsen valittu
   *[other] { $count } jäsentä valittu
}
community-settings-clear = Tyhjennä

## Auditointiloki

community-settings-audit-reading = Luetaan yhteisön historiaa…
community-settings-audit-empty = Täällä ei ole vielä tapahtunut mitään.
community-settings-show-more = Näytä lisää
community-settings-audit-compacted = Osa historiasta on ajalta ennen avainten vaihtoa, jossa tämä laite ei ollut mukana, eikä sitä voi enää lukea.
community-settings-sync-report = Synkronointiraportti
community-settings-refresh = Päivitä
community-settings-audit-lede = Kaikki yhteisöön tehdyt muutokset tekijänsä allekirjoittamina.

## Tallennuspalkki

community-settings-saving-progress = Tallennetaan { $percent } %
community-settings-saving = Tallennetaan…
community-settings-save-before-closing = Tallenna tai kumoa muutokset ennen sulkemista
community-settings-unsaved = Sinulla on tallentamattomia muutoksia
community-settings-reset = Kumoa
community-settings-save = Tallenna muutokset

community-settings-unnamed = Yhteisö

## Synkronointiraportti, Lisäasetustilan diagnostiikka. Sen havainnot pysyvät englanniksi, kuten kopioidussa raportissa.

community-settings-report-reading = Luetaan hallintatietoja…
community-settings-report-flagged = Kannattaa tarkistaa
community-settings-report-full = Koko raportti
community-settings-report-lede = Miten tämä laite lukee yhteisöä. Sisältää vain versionumeroita ja lyhyitä tunnisteita, joten sen voi jakaa huoletta.
community-settings-report-close = Sulje
community-settings-report-copy = Kopioi raportti

## Yhteisöstä poistuminen tai sen poisto

community-settings-not-deleted = Yhteisöä ei poistettu
community-settings-not-deleted-text = Nimi ei täsmännyt, joten mitään ei muutettu.
community-settings-delete-failed = Poistaminen ei onnistunut
community-settings-leave-failed = Poistuminen ei onnistunut

## Releet

community-settings-auth-title = Rele vaatii AUTH-tunnistautumisen
community-settings-auth-text = AUTH-releet pyytävät jokaista sovellusta kirjautumaan Nostr-avaimellaan. Vector kirjautuu sinun nimissäsi, joten rele voi yhdistää npubisi tähän yhteisöön aina, kun otat yhteyden. Ilman AUTH-tunnistautumista rele näkee yhteisöstä vain Concordin nimettömät avaimet.

    Nopeampiin yhteyksiin ja parempaan yksityisyyteen käytä releitä ilman AUTH-todennusta.
community-settings-relays-max = Enintään { $max } relettä.
community-settings-relays-checking = Tarkistetaan uusia releitä
community-settings-relay-refused = Yhteisöä ei voi siirtää tälle releelle
community-settings-relay-cant-hold = Rele { $relay } ei pysty säilyttämään tätä yhteisöä.
community-settings-move-title = Ennen yhteisön siirtoa
community-settings-move-text = { $cautions }<br><br>Siirretäänkö silti?
community-settings-move-anyway = Siirrä silti
community-settings-moving = Siirretään uusille releille
community-settings-moved = Kaikki siirtyvät yhteisön mukana uusille releille
community-settings-moved-gaps = Siirretty, mutta jotain jäi puuttumaan
community-settings-unban-failed = Porttikiellon kumoaminen ei onnistunut
community-settings-report-copied = Synkronointiraportti kopioitu
community-settings-report-unread = Raporttia ei voitu lukea.
community-settings-audit-unread = Valvontalokia ei voitu lukea.

## Mikä voi mennä pieleen siirrettäessä näille releille. $relays on lista releiden osoitteista ja
## $count niiden lukumäärä.

community-settings-caution-throttled = Releet: { $relays }. Yhteyttä hidastettiin, kun lähetettiin lyhyt sarja testitapahtumia. Jos rele rajoittaa nopeutta, yhteisöltä voi ruuhka-aikana kadota viestejä ja synkronointi voi katketa.
community-settings-caution-tor = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain Torin kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai I2P-yhteydellä, eivät saa siihen yhteyttä.
   *[other] Releet { $relays } ovat tavoitettavissa vain Torin kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai I2P-yhteydellä, eivät saa niihin yhteyttä.
}
community-settings-caution-tor-last = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain Torin kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai I2P-yhteydellä, eivät saa siihen yhteyttä. Koska muita releitä ei jäisi, he menettäisivät koko yhteisön.
   *[other] Releet { $relays } ovat tavoitettavissa vain Torin kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai I2P-yhteydellä, eivät saa niihin yhteyttä. Koska muita releitä ei jäisi, he menettäisivät koko yhteisön.
}
community-settings-caution-i2p = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain I2P:n kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai Tor-yhteydellä, eivät saa siihen yhteyttä.
   *[other] Releet { $relays } ovat tavoitettavissa vain I2P:n kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai Tor-yhteydellä, eivät saa niihin yhteyttä.
}
community-settings-caution-i2p-last = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain I2P:n kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai Tor-yhteydellä, eivät saa siihen yhteyttä. Koska muita releitä ei jäisi, he menettäisivät koko yhteisön.
   *[other] Releet { $relays } ovat tavoitettavissa vain I2P:n kautta. Jäsenet, jotka käyttävät Vectoria tavallisella tai Tor-yhteydellä, eivät saa niihin yhteyttä. Koska muita releitä ei jäisi, he menettäisivät koko yhteisön.
}

## Yhteisön kuvakkeen tai bannerin vaihto

community-art-upload-stopped = Lähetys keskeytyi
community-art-icon-failed = Kuvaketta ei voitu päivittää
community-art-pick-icon = Valitse yhteisön kuvake
community-art-pick-image = Valitse kuva
community-art-unreadable = Kuvaa ei voitu lukea
