### fi: machine-drafted, awaiting review by native speakers.
### Yhteisön roolit: roolilista ja yksittäisen roolin sivut.

## Osiot. Kunkin osion .keys ovat sanat, joilla haku löytää sen, välilyönnillä erotettuina.

roles-section-role-list = Roolilista
    .keys = roolit rooli luettelo järjestys taso luo oikeudet
roles-section-everyone-permissions = Oikeudet
    .keys = kaikki everyone rooli oikeudet porttikielto poista hallinta
roles-section-role-display = Näkyvyys
    .keys = rooli nimi väri pääsy kanava laajuus
roles-section-role-permissions = Oikeudet
    .keys = rooli oikeudet porttikielto poista hallinta
roles-section-role-members = Jäsenet
    .keys = rooli jäsenet anna lisää

## Roolin oikeudet. Jokaisella on nimi ja .desc-kentässä kuvaus siitä, mitä se sallii.

roles-perm-manage-community = Hallitse yhteisöä
    .desc = Yhteisön nimen, kuvakkeen ja kuvauksen muuttaminen.
roles-perm-manage-channels = Hallitse kanavia
    .desc = Kanavien luominen, nimeäminen ja poistaminen.
roles-perm-manage-roles = Hallitse rooleja
    .desc = Oman roolin alapuolella olevien roolien luominen ja muokkaaminen sekä niiden antaminen jäsenille.
roles-perm-create-invites = Luo kutsuja
    .desc = Kutsulinkkien luominen ja ihmisten kutsuminen suoraan.
roles-perm-view-audit-log = Näytä valvontaloki
    .desc = Moderointi- ja hallintatoimien näkeminen lokista.
roles-perm-kick = Poista jäseniä yhteisöstä
    .desc = Alempana olevien jäsenten poistaminen. Poistettu jäsen voi liittyä takaisin.
roles-perm-ban = Anna jäsenille porttikielto
    .desc = Porttikiellon antaminen alempana oleville jäsenille. He eivät voi enää kirjoittaa eivätkä palata.
roles-perm-manage-messages = Hallitse viestejä
    .desc = Alempana olevien jäsenten viestien piilottaminen.
roles-perm-pin = Kiinnitä viestejä
    .desc = Viestien kiinnittäminen kanavalle kaikkien nähtäväksi.
roles-perm-manage-threads = Hallitse ketjuja
    .desc = Julkaisujen lukitseminen sekä kaikkien julkaisujen otsikoiden ja tunnisteiden muokkaaminen.
roles-perm-timeout = Anna jäsenille jäähy
    .desc = Alempana olevien jäsenten hiljentäminen joksikin aikaa.
roles-perm-manage-nicknames = Hallitse lempinimiä
    .desc = Alempana olevien jäsenten lempinimien muuttaminen.
roles-perm-view-channels = Näytä kanavat
    .desc = Kanavien näkeminen ja viestien lukeminen.
roles-perm-view-channels-locks = Kun tämä on pois päältä, kanavista tulee yksityisiä: niitä voivat lukea vain kanavan sallimat roolit ja jäsenet.
roles-perm-send = Lähetä viestejä
    .desc = Kanaville kirjoittaminen.
roles-perm-threads = Lähetä ketjuihin
    .desc = Ketjuihin vastaaminen.
roles-perm-attach = Liitä tiedostoja
    .desc = Kuvien, videoiden ja tiedostojen jakaminen.
roles-perm-react = Lisää reaktioita
    .desc = Viesteihin reagoiminen.
roles-perm-history = Lue viestihistoriaa
    .desc = Sellaisten viestien lukeminen, jotka on lähetetty ennen kuin pääsi kanavalle.
roles-perm-connect = Yhdistä
    .desc = Puheluihin liittyminen.
roles-perm-speak = Puhu
    .desc = Puhuminen puheluissa.
roles-perm-video = Video
    .desc = Kamerakuvan tai näytön jakaminen puheluissa.
roles-perm-priority = Etusija puhujana
    .desc = Oma puhe kuuluu muiden yli.
roles-perm-mute = Mykistä jäseniä
    .desc = Alempana olevien jäsenten mykistäminen puheluissa.
roles-perm-deafen = Katkaise äänet jäseniltä
    .desc = Estää alempana olevia jäseniä kuulemasta puheluita.
roles-perm-move = Siirrä jäseniä
    .desc = Alempana olevien jäsenten siirtäminen puhelusta toiseen.
roles-perm-mention-everyone = Mainitse @everyone
    .desc = Ilmoituksen lähettäminen kaikille kerralla ja minkä tahansa roolin mainitseminen.
roles-perm-change-nickname = Vaihda lempinimi
    .desc = Oman lempinimen valitseminen tässä yhteisössä.

## Ryhmät, joiden alla oikeudet luetellaan

roles-group-community = Yhteisö
roles-group-moderation = Moderointi
roles-group-channels = Kanavat
roles-group-voice = Ääni
roles-group-chat = Keskustelu

## Roolilista

roles-title = Roolit
roles-loading = Ladataan…
roles-private-channel = yksityinen kanava
roles-owner = Omistaja
roles-none = Ei vielä rooleja. Luo rooli, niin voit antaa jäsenille oikeuksia.
roles-unnamed = Nimetön rooli
roles-held = { $count ->
    [one] { $count } jäsen
   *[other] { $count } jäsentä
}
roles-held-everyone = kaikki jäsenet
roles-upgrade-title = Uudet roolit ovat saatavilla
roles-upgrade-text = Saat käyttöön @everyone-roolin, kanava- ja äänioikeudet sekä mahdollisuuden poistaa rooleja. Kaikki roolit siirtyvät mukana, ja yksityisiä kanavia voivat lukea samat jäsenet kuin ennenkin.
roles-upgrade = Ota käyttöön
roles-create = Luo rooli
roles-lede = Jäsen saa kaikkien rooliensa oikeudet. Roolilla voi hallita vain sen alapuolella olevia rooleja, joten järjestyksellä on väliä. Muuta järjestystä vetämällä.
roles-count = { $max ->
   *[other] { $count } / { $max } roolia
}

## Yksittäisen roolin sivut

roles-back = Kaikki roolit
roles-everyone-lede = Oikeudet, jotka jokaisella jäsenellä on ilman mitään rooleja. Rooli voi lisätä niihin, mutta ei poistaa niistä.
roles-custom-colour = Oma väri
roles-preview-unnamed = uusi rooli
roles-new = Uusi rooli
roles-read-only = Rooli on vähintään yhtä korkealla kuin omasi, joten voit katsoa sitä mutta et muuttaa.
roles-name = Roolin nimi
roles-colour = Roolin väri
roles-display-separately = Näytä jäsenet erikseen
    .desc = Roolin jäsenet näkyvät jäsenluettelossa roolin nimen alla.
roles-mentionable = Kuka tahansa voi mainita tämän roolin
    .desc = Muuten roolille voivat lähettää ilmoituksen vain jäsenet, joilla on oikeus mainita @everyone.
roles-access = Pääsy
roles-access-every-channel = Kaikki kanavat
roles-access-only = Vain #{ $channel }
roles-access-hint = Yksityiseen kanavaan rajattu rooli määrää, ketkä pääsevät kanavalle: vain roolin jäsenet voivat lukea sitä. Tätä ei voi muuttaa roolin luomisen jälkeen.
roles-access-scoped = Vain #{ $channel }. Tämän roolin jäsenet voivat lukea kanavaa.
roles-access-everywhere = Kaikki kanavat.
roles-permissions-lede = Voit ottaa käyttöön vain oikeuksia, jotka sinulla itselläsi on.
roles-all-hold = Kaikilla on jo tämä rooli.
roles-no-matches = Ei osumia.
roles-cancel = Peruuta
roles-adding = Lisätään…
roles-add = Lisää
roles-add-count = Lisää ({ $count })
roles-nobody = Kenelläkään ei ole vielä tätä roolia.
roles-remove = Poista roolista
roles-members = Jäsenet
roles-add-members = Lisää jäseniä
roles-delete = Poista rooli

## Roolin poisto ja yhteisön vaihto uusiin rooleihin

roles-new-name = uusi rooli
roles-this-role = tämä rooli
roles-delete-title = Poista rooli
roles-delete-text = { $holders ->
    [0] Poistetaanko rooli { $name }? Tätä ei voi perua.
    [one] Poistetaanko rooli { $name }? Jäsen, jolla se on, menettää sen antamat oikeudet. Tätä ei voi perua.
   *[other] Poistetaanko rooli { $name }? Sen { $holders } jäsentä menettävät roolin antamat oikeudet. Tätä ei voi perua.
}
roles-switch-title = Ota uudet roolit käyttöön
roles-switch-text = Tuo @everyone-roolin, kanavaoikeudet ja mahdollisuuden poistaa rooleja. Kaikki roolit siirtyvät mukana. Jos jäsenellä on vanhempi Vector, hänellä säilyvät vaihtoa edeltäneet roolit, eikä hän näe myöhempiä muutoksia ennen kuin päivittää.
roles-switch = Ota käyttöön
roles-name-required = Rooli tarvitsee nimen
roles-change-failed = Rooleja ei voitu muuttaa
roles-holders-failed = Roolin jäseniä ei voitu muuttaa
