### Yhteisön roolit: roolilista ja yksittäisen roolin sivut.

## Osiot. Kunkin osion .keys ovat sanat, joilla haku löytää sen, välilyönnillä erotettuina.

roles-section-role-list = Roolilista
    .keys = roolit rooli lista järjestys taso luo oikeudet
roles-section-everyone-permissions = Oikeudet
    .keys = kaikki rooli oikeudet porttikielto poista hallinta
roles-section-role-display = Näkyvyys
    .keys = rooli nimi väri pääsy kanava laajuus
roles-section-role-permissions = Oikeudet
    .keys = rooli oikeudet porttikielto poista hallinta
roles-section-role-members = Jäsenet
    .keys = rooli jäsenet kantajat anna lisää

## Roolin oikeudet. Jokaisella on nimi ja .desc-kentässä kuvaus siitä, mitä se sallii.

roles-perm-manage-community = Hallitse yhteisöä
    .desc = Muuta yhteisön nimeä, kuvaketta ja kuvausta.
roles-perm-manage-channels = Hallitse kanavia
    .desc = Luo, nimeä uudelleen ja poista kanavia.
roles-perm-manage-roles = Hallitse rooleja
    .desc = Luo ja muokkaa omansa alapuolella olevia rooleja ja anna niitä jäsenille.
roles-perm-create-invites = Luo kutsuja
    .desc = Tee kutsulinkkejä ja kutsu ihmisiä suoraan.
roles-perm-view-audit-log = Näytä auditointiloki
    .desc = Näe moderointi- ja hallintatoimien tiedot.
roles-perm-kick = Poista jäseniä yhteisöstä
    .desc = Poista omansa alapuolella olevia jäseniä. Poistettu jäsen voi liittyä uudelleen.
roles-perm-ban = Anna jäsenille porttikielto
    .desc = Anna porttikielto omansa alapuolella oleville jäsenille: heidät hiljennetään ja suljetaan pysyvästi ulos.
roles-perm-manage-messages = Hallitse viestejä
    .desc = Piilota omansa alapuolella olevien jäsenten viestejä.
roles-perm-pin = Kiinnitä viestejä
    .desc = Kiinnitä viestejä kanavalle kaikkien nähtäväksi.
roles-perm-timeout = Anna jäsenille jäähy
    .desc = Hiljennä omansa alapuolella olevia jäseniä joksikin aikaa.
roles-perm-manage-nicknames = Hallitse lempinimiä
    .desc = Muuta omansa alapuolella olevien jäsenten lempinimiä.
roles-perm-view-channels = Näe kanavat
    .desc = Näe kanavat ja lue, mitä niihin kirjoitetaan.
roles-perm-send = Lähetä viestejä
    .desc = Kirjoita kanaville.
roles-perm-threads = Lähetä ketjuihin
    .desc = Vastaa ketjuissa.
roles-perm-attach = Liitä tiedostoja
    .desc = Jaa kuvia, videoita ja tiedostoja.
roles-perm-react = Lisää reaktioita
    .desc = Reagoi viesteihin.
roles-perm-history = Lue viestihistoria
    .desc = Lue, mitä kirjoitettiin ennen kuin he näkivät kanavan.
roles-perm-connect = Yhdistä
    .desc = Liity puheluihin.
roles-perm-speak = Puhu
    .desc = Puhu puheluissa.
roles-perm-video = Video
    .desc = Jaa kameransa tai näyttönsä puheluissa.
roles-perm-priority = Etusijapuhuja
    .desc = Tule kuulluksi muiden yli, kun he puhuvat.
roles-perm-mute = Mykistä jäseniä
    .desc = Mykistä omansa alapuolella olevia jäseniä puheluissa.
roles-perm-deafen = Mykistä jäsenten kuulokkeet
    .desc = Mykistä omansa alapuolella olevien jäsenten kuulokkeet puheluissa.
roles-perm-move = Siirrä jäseniä
    .desc = Siirrä omansa alapuolella olevia jäseniä puhelusta toiseen.
roles-perm-mention-everyone = Mainitse @everyone
    .desc = Ilmoita kaikille kerralla ja mainitse mikä tahansa rooli.
roles-perm-change-nickname = Vaihda lempinimi
    .desc = Valitse, millä nimellä heidät tunnetaan tässä yhteisössä.

## Ryhmät, joiden alla oikeudet luetellaan

roles-group-community = Yhteisö
roles-group-moderation = Moderointi
roles-group-channels = Kanavat
roles-group-voice = Ääni
roles-group-chat = Keskustelu

## Roolilista

roles-title = Roolit
roles-loading = Ladataan...
roles-private-channel = yksityinen kanava
roles-owner = Omistaja
roles-none = Ei vielä rooleja. Luo yksi aloittaaksesi oikeuksien antamisen jäsenille.
roles-unnamed = Nimetön rooli
roles-held = { $count ->
    [one] { $count } jäsen
   *[other] { $count } jäsentä
}
roles-held-everyone = kaikki jäsenet
roles-upgrade-title = Uudet roolit ovat saatavilla
roles-upgrade-text = @everyone-, kanava- ja ääniluvat sekä poistettavat roolit. Jokainen rooli siirtyy mukana, ja yksityisillä kanavilla säilyy tieto siitä, ketkä voivat lukea niitä.
roles-upgrade = Vaihda
roles-create = Luo rooli
roles-lede = Jäsenet saavat kaikkien omistamiensa roolien oikeudet. Rooli voi hallita vain alapuolellaan olevia rooleja, joten järjestyksellä on väliä: järjestä vetämällä.
roles-count = { $max ->
   *[other] { $count } / { $max } roolia
}

## Yksittäisen roolin sivut

roles-back = Kaikki roolit
roles-everyone-lede = Mitä jokaisella jäsenellä on ennen mitään rooleja. Rooli voi lisätä siihen, mutta ei koskaan poistaa.
roles-custom-colour = Oma väri
roles-preview-unnamed = uusi rooli
roles-new = Uusi rooli
roles-read-only = Tämä rooli on omasi tasolla tai sen yläpuolella, joten voit katsoa sitä mutta et muuttaa sitä.
roles-name = Roolin nimi
roles-colour = Roolin väri
roles-display-separately = Näytä jäsenet erikseen
    .desc = Listaa sen jäsenet roolin nimen alla jäsenluettelossa.
roles-mentionable = Salli kenen tahansa mainita tämä rooli
    .desc = Muuten vain @everyone-maininnan oikeudella olevat jäsenet voivat ilmoittaa sille.
roles-access = Pääsy
roles-access-every-channel = Kaikki kanavat
roles-access-only = Vain #{ $channel }
roles-access-hint = Yksityiseen kanavaan rajattu rooli on kyseisen kanavan pääsylista: roolin kantaja voi lukea siellä. Tätä ei voi muuttaa roolin luonnin jälkeen.
roles-access-scoped = Vain #{ $channel }. Tämän roolin kantaja voi lukea kyseistä kanavaa.
roles-access-everywhere = Kaikki kanavat.
roles-permissions-lede = Voit ottaa käyttöön vain oikeuksia, jotka sinulla itselläsi on.
roles-all-hold = Kaikilla on jo tämä rooli.
roles-no-matches = Ei osumia.
roles-cancel = Peruuta
roles-adding = Lisätään...
roles-add = Lisää
roles-add-count = Lisää { $count }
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
    [one] Poistetaanko rooli { $name }? Sen kantaja menettää roolin oikeudet. Tätä ei voi perua.
   *[other] Poistetaanko rooli { $name }? Sen { $holders } kantajaa menettävät roolin oikeudet. Tätä ei voi perua.
}
roles-switch-title = Vaihda uusiin rooleihin
roles-switch-text = Lisää @everyone-roolin, kanavaoikeudet ja roolien poiston. Jokainen rooli siirtyy mukana. Vanhemmalla Vectorin versiolla olevat jäsenet pitävät ennen vaihtoa olleet roolit eivätkä näe myöhempiä muutoksia ennen kuin päivittävät.
roles-switch = Vaihda
roles-name-required = Roolilla täytyy olla nimi
roles-change-failed = Rooleja ei voitu muuttaa
roles-holders-failed = Roolin kantajia ei voitu muuttaa
