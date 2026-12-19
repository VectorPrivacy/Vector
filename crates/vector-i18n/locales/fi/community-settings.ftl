### Yhteisön asetukset: sen sivut ja niiden osiot.

## Sivut

community-settings-page-overview = Yleiskatsaus
community-settings-page-relays = Releet
community-settings-page-roles = Roolit
community-settings-page-bans = Porttikiellot
community-settings-page-audit = Auditointiloki

## Sivujen osiot. Kunkin osion .keys ovat sanat, joilla haku löytää sen, välilyönnillä erotettuina.

community-settings-section-identity = Kuvake ja nimi
    .keys = kuvake avatar logo kuva nimi otsikko nimeä uudelleen
community-settings-section-banner = Banneri
    .keys = banneri kansi yläosa taide tausta kuva
community-settings-section-description = Kuvaus
    .keys = kuvaus tietoja bio yhteenveto
community-settings-section-system-messages = Järjestelmäviestit
    .keys = järjestelmäviestit liittyi poistui tervetuloa kanava
community-settings-section-landing-channel = Aloituskanava
    .keys = aloituskanava ensimmäinen alku uudet jäsenet säännöt tervetuloa vahvista captcha perehdytys
community-settings-section-relay-list = Isännöintireleet
    .keys = releet palvelimet isännöinti verkko nostr
community-settings-section-voice-relays = Ääni-releet
    .keys = ääni releet iroh puhelut audio
community-settings-section-ban-list = Porttikiellossa olevat jäsenet
    .keys = porttikielto estetty poista porttikielto poistettu
community-settings-section-audit-list = Auditointiloki
    .keys = auditointi loki historia muutokset toimet kuka milloin tiedot

## Releen osoitteen tarkistus lisäyksen yhteydessä

community-settings-relay-invalid = Tuo ei ole releen osoite.
community-settings-relay-scheme = Käytä wss://-alkua tai ws://-alkua .onion- tai .i2p-osoitteelle.
community-settings-relay-listed = Tuo rele on jo listalla.
community-settings-voice-relay-scheme = Ääni-rele on https://-osoite.
community-settings-voice-relays-max = { $count ->
    [one] Enintään { $count } ääni-rele.
   *[other] Enintään { $count } ääni-relettä.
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
community-settings-icon-hint = Kuvake näkyy sivupalkissa ja jokaisen kutsun vieressä. Neliönmuotoiset kuvat rajautuvat parhaiten.
community-settings-description-hint = Mistä tämä yhteisö kertoo
community-settings-system-messages = Liittymis- ja poistumisviestit
community-settings-system-messages-hint = Yksityisellä kanavalla ne näkevät vain jäsenet, jotka voivat lukea sitä.
community-settings-landing = Mistä uudet jäsenet aloittavat
community-settings-landing-hint = Se aukeaa ensimmäisenä liittymisen jälkeen, kunnes he valitsevat toisen kanavan.
community-settings-landing-first = Ensimmäinen kanava, jota he voivat lukea
community-settings-system-messages-off = Pois

## Releet

community-settings-auth-tip = Mitä AUTH tarkoittaa
community-settings-add = Lisää
community-settings-no-relays = Tälle yhteisölle ei ole tallennettu releitä.
community-settings-iroh-relays = Käytetään irohin julkisia releitä, joita ylläpitää n0.
community-settings-learn-more = Lue lisää
community-settings-relays-lede = Jokainen tämän yhteisön viesti, kanava ja jäsenluettelo on näillä releillä päästä päähän salattuna.
community-settings-relays-hint = Uusi rele tarkistetaan ja sille annetaan koko yhteisön historia ennen kuin kukaan siirtyy sinne, ja vanhat releet kertovat jäsenille, minne kaikki menivät.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = Äänikanavat yhdistyvät näiden releiden kautta päästä päähän salattuina. Jokainen rele näkee, mistä soittajat yhdistävät.

## Porttikiellot

community-settings-no-matches = Ei osumia.
community-settings-no-bans = Kukaan ei ole porttikiellossa tässä yhteisössä.
community-settings-select-all = Valitse kaikki ({ $count })
community-settings-deselect-all = Poista kaikkien valinta ({ $count })
community-settings-select-matches = Valitse osumat ({ $count })
community-settings-deselect-matches = Poista osumien valinta ({ $count })
community-settings-bans-lede = Porttikiellossa oleva jäsen on hiljennetty kaikkialla tässä yhteisössä, eikä hän voi liittyä uudelleen ennen kiellon poistoa.
community-settings-bans-count = { $count } / { $max }
community-settings-unban-all = Poista kaikki porttikiellot
community-settings-unban = Poista porttikielto ({ $count })
community-settings-unbanning = Poistetaan porttikieltoja: { $count }...
community-settings-selected = { $count ->
    [one] { $count } jäsen valittu
   *[other] { $count } jäsentä valittu
}
community-settings-clear = Tyhjennä

## Auditointiloki

community-settings-audit-reading = Luetaan yhteisön historiaa…
community-settings-audit-empty = Täällä ei ole vielä tapahtunut mitään.
community-settings-show-more = Näytä lisää
community-settings-audit-compacted = Osaa historiasta avainkierrätyksen ajalta, jota tämä laite ei ollut mukana kokemassa, ei voi lukea takaisin.
community-settings-sync-report = Synkronointiraportti
community-settings-refresh = Päivitä
community-settings-audit-lede = Jokainen yhteisön muutos, allekirjoitettuna sen tekijän toimesta.

## Tallennuspalkki

community-settings-saving-progress = Tallennetaan { $percent } %
community-settings-saving = Tallennetaan...
community-settings-save-before-closing = Tallenna tai nollaa muutoksesi ennen sulkemista
community-settings-unsaved = Sinulla on tallentamattomia muutoksia
community-settings-reset = Nollaa
community-settings-save = Tallenna muutokset

community-settings-unnamed = Yhteisö

## Synkronointiraportti, Lisäasetustilan diagnostiikka. Sen havainnot pysyvät englanniksi, kuten kopioidussa raportissa.

community-settings-report-reading = Luetaan ohjaustasoa…
community-settings-report-flagged = Tarkistamisen arvoista
community-settings-report-full = Koko raportti
community-settings-report-lede = Miten tämä laite lukee yhteisön. Vain versioita ja lyhyitä tunnuksia, turvallista jakaa.
community-settings-report-close = Sulje
community-settings-report-copy = Kopioi raportti

## Yhteisöstä poistuminen tai sen poisto

community-settings-not-deleted = Ei poistettu
community-settings-not-deleted-text = Nimi ei täsmännyt, joten mitään ei muutettu.
community-settings-delete-failed = Poisto epäonnistui
community-settings-leave-failed = Poistuminen epäonnistui

## Releet

community-settings-auth-title = Tämä rele käyttää AUTH-todennusta
community-settings-auth-text = AUTH-releet pyytävät jokaista sovellusta kirjautumaan Nostr-avaimellaan. Vector kirjautuu sinuna, joten rele voi yhdistää npubisi tähän yhteisöön joka kerta, kun yhdistät. Ilman AUTH-todennusta rele näkee tämän yhteisön vain Concordin anonyymien avainten kautta.

    Nopeampiin yhteyksiin ja parempaan yksityisyyteen käytä releitä ilman AUTH-todennusta.
community-settings-relays-max = Enintään { $max } relettä.
community-settings-relays-checking = Tarkistetaan uusia releitä
community-settings-relay-refused = Tämä rele ei voi isännöidä yhteisöä
community-settings-relay-cant-hold = Rele { $relay } ei voi säilyttää tätä yhteisöä.
community-settings-move-title = Ennen yhteisön siirtoa
community-settings-move-text = { $cautions }<br><br>Siirretäänkö silti?
community-settings-move-anyway = Siirrä silti
community-settings-moving = Siirrytään uusille releille
community-settings-moved = Kaikki seuraavat yhteisöä sen uusille releille
community-settings-moved-gaps = Siirretty, muutamin aukoin
community-settings-unban-failed = Porttikiellon poisto epäonnistui
community-settings-report-copied = Synkronointiraportti kopioitu
community-settings-report-unread = Raporttia ei voitu lukea.
community-settings-audit-unread = Auditointilokia ei voitu lukea.

## Mikä voi mennä pieleen siirrettäessä näille releille. $relays on lista releiden osoitteista ja
## $count niiden lukumäärä.

community-settings-caution-throttled = Releet: { $relays } hidastivat lyhyttä testitapahtumien purskahdusta. Nopeusrajoitetulla releellä oleva yhteisö voi pudottaa julkaisuja ja mennä epäsynkroniaan, kun siellä on vilkasta.
community-settings-caution-tor = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain Torin kautta. Vectoria Standard- tai I2P-yhteydellä käyttävät jäsenet eivät tavoita sitä.
   *[other] Releet { $relays } ovat tavoitettavissa vain Torin kautta. Vectoria Standard- tai I2P-yhteydellä käyttävät jäsenet eivät tavoita niitä.
}
community-settings-caution-tor-last = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain Torin kautta. Vectoria Standard- tai I2P-yhteydellä käyttävät jäsenet eivät tavoita sitä, ja ilman muuta relettä he menettäisivät tämän yhteisön.
   *[other] Releet { $relays } ovat tavoitettavissa vain Torin kautta. Vectoria Standard- tai I2P-yhteydellä käyttävät jäsenet eivät tavoita niitä, ja ilman muuta relettä he menettäisivät tämän yhteisön.
}
community-settings-caution-i2p = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain I2P:n kautta. Vectoria Standard- tai Tor-yhteydellä käyttävät jäsenet eivät tavoita sitä.
   *[other] Releet { $relays } ovat tavoitettavissa vain I2P:n kautta. Vectoria Standard- tai Tor-yhteydellä käyttävät jäsenet eivät tavoita niitä.
}
community-settings-caution-i2p-last = { $count ->
    [one] Rele { $relays } on tavoitettavissa vain I2P:n kautta. Vectoria Standard- tai Tor-yhteydellä käyttävät jäsenet eivät tavoita sitä, ja ilman muuta relettä he menettäisivät tämän yhteisön.
   *[other] Releet { $relays } ovat tavoitettavissa vain I2P:n kautta. Vectoria Standard- tai Tor-yhteydellä käyttävät jäsenet eivät tavoita niitä, ja ilman muuta relettä he menettäisivät tämän yhteisön.
}

## Yhteisön kuvakkeen tai bannerin vaihto

community-art-upload-stopped = Lähetys pysähtyi
community-art-icon-failed = Kuvakkeen päivitys epäonnistui
community-art-pick-icon = Valitse yhteisön kuvake
community-art-pick-image = Valitse kuva
community-art-unreadable = Tuota kuvaa ei voitu lukea
