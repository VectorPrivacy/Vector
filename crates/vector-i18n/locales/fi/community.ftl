### Yhteisön oma näkymä: banneri, kanavalista ja jäsenluettelo.

community-hide-banner = Piilota banneri
community-show-banner = Näytä banneri

## Yhteisön valikko

community-invite = Kutsu ihmisiä
community-nickname = Vaihda lempinimi
community-settings = Yhteisön asetukset
community-moderation = Moderointi
community-flagged = { $count } merkitty
community-delete = Poista yhteisö
community-leave = Poistu yhteisöstä

## Kanavan tai kategorian valikko

channel-menu-delete = Poista kanava
channel-menu-edit-category = Muokkaa kategoriaa
channel-menu-delete-category = Poista kategoria

## Yhteisöstä poistuminen tai sen poisto

community-delete-title = Poistetaanko tämä yhteisö?
community-delete-text = Tämä lopettaa yhteisön "<b>{ $name }</b>" pysyvästi kaikilta, myös sinulta. Uusia viestejä ei voi lähettää eikä kukaan voi liittyä uudelleen. Ihmiset voivat yhä poistaa omia aiempia viestejään. Tätä ei voi perua.<br><br>Vahvista kirjoittamalla yhteisön nimi:
community-leave-text = Poistutaanko yhteisöstä "<b>{ $name }</b>"? Tarvitset uuden kutsun liittyäksesi uudelleen.

## Jäsen kirjoittaa ilman jäsenyystietoa, kun hänen merkkiään napsautetaan

community-departed-title = Poistunut jäsen
community-departed-text = Hän poistui tai poistettiin, mutta kirjoittaa yhä. Tämä voi olla epäilyttävää, pidä häntä silmällä.
community-unannounced-title = Ilmoittamaton jäsen
community-unannounced-text = Hän liittyi ja kirjoittaa julkaisematta koskaan liittymistapahtumaa. Tämä voi olla epäilyttävää, pidä häntä silmällä.

community-private-channel = yksityinen kanava
community-name-placeholder = Yhteisön nimi
community-description-placeholder = Kerro ihmisille, mikä kokoaa kaikki tänne

## Lempinimen asetus yhteisössä

community-nickname-title = Vaihda lempinimi
community-nickname-title-other = Vaihda lempinimi: { $name }
community-nickname-placeholder = Lempinimi
community-nickname-text-mine = Kaikki tämän yhteisön jäsenet näkevät sen. Jätä tyhjäksi käyttääksesi omaa nimeäsi.
community-nickname-text-theirs = Kaikki tämän yhteisön jäsenet näkevät sen. Jätä tyhjäksi, niin käytetään heidän omaa nimeään.
community-nickname-failed = Lempinimeä ei voitu asettaa

## Liittyminen

community-invalid-invite = Virheellinen kutsu
community-invalid-invite-text = Tätä kutsulinkkiä ei voitu ladata.
community-invalid-invite-why = Tätä kutsulinkkiä ei voitu ladata.

    { $error }
community-invite-loading = Ladataan yhteisön kutsua…
community-join-title = Liitytäänkö yhteisöön { $name }?
community-join-text = Sinut on kutsuttu liittymään yhteisöön { $name }.
community-joining = Liitytään yhteisöön { $name }…
community-join-failed = Liittyminen epäonnistui
community-join-refused = Liittyminen ei onnistunut
community-removed-by-admin = Ylläpitäjä poisti sinut tästä yhteisöstä
community-move-failed = Siirto ei onnistunut

## Go-linkin avaaminen

go-broken = Tuo linkki on rikki
go-not-member = Et ole tässä yhteisössä
go-channel-unavailable = Tuo kanava ei ole sinun käytettävissäsi
go-message-deleted = Tuo viesti on poistettu
go-message-not-yet = Tuota viestiä ei ole vielä tällä laitteella
go-message-missing = Tuota viestiä ei ole tällä laitteella

## Kanavarivin ja otsikon painikkeet

community-channel-invite = Kutsu ihmisiä
community-channel-edit = Muokkaa kanavaa
community-channel-chat = Avaa keskustelu
community-add-channel-to = Lisää kanava kategoriaan { $category }
community-chat-options = Keskusteluasetukset
community-details-hide = Piilota tiedot
community-details-show = Näytä tiedot
community-member-count = { $count ->
    [one] { $count } jäsen
   *[other] { $count } jäsentä
}

## Hiljainen vihje kanavalistan ylä- tai alareunassa: lukemattomia kanavia on vierittynyt
## näkymän ulkopuolelle (tai suljetun kategorian sisään). Napautus vierittää seuraavaan.

community-unread-messages = Lukemattomia viestejä
community-unread-mentions = Lukemattomia mainintoja

## Jäsenluettelo. Osioiden otsikot näytetään isoilla kirjaimilla.

community-section-admin = Ylläpitäjä
community-section-members = Jäsenet
community-owner = Omistaja
community-bot = Botti
community-departed = Kirjoittaa poistuttuaan
community-unannounced = Ei koskaan ilmoittanut liittymisestä
community-members-loading = Ladataan jäseniä…
community-members-quiet = Kukaan ei ole vielä puhunut. Jäsenet näkyvät täällä, kun he kirjoittavat.
community-members-no-matches = Ei osumia.

## Kutsu yhteisöön

community-invite-card = Yhteisön kutsu
community-invite-accept = Hyväksy kutsu
community-invite-decline = Hylkää kutsu
community-invite-from = Lähettäjä
community-invite-owner = Omistaja
community-invite-sent = Lähetetty
community-invite-received = Vastaanotettu
community-invite-expires = Vanhenee
community-invite-accept-short = Hyväksy
community-invite-decline-short = Hylkää

## Miksi yhteisön vaihe epäonnistui

community-not-found = Yhteisöä ei löytynyt
community-unknown-channel = Tuntematon yhteisön kanava
community-channel-not-found = Kanavaa ei löytynyt yhteisöstä
community-channel-needs-name = Kanavalla täytyy olla nimi
community-no-relays = Yhteisön isännöintiin ei ole releitä saatavilla
community-no-media-servers = Blossom-palvelimia ei ole määritetty.
community-first-channel = Yhteisön ensimmäistä kanavaa ei voi poistaa
community-empty-attachment = Tyhjä liite
community-signer-unavailable = Allekirjoittaja ei ole käytettävissä: { $error }
community-upload-failed = Lähetys epäonnistui: { $error }
