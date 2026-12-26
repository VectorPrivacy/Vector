### fi: machine-drafted, awaiting review by native speakers.
### Yhteisön auditointiloki: jokainen merkintä lauseena, tiedot joihin se aukeaa sekä suodatin.
### Lauseen nimet ($actor, $member, $role, $channel jne.) näytetään lihavoituina.

## Suodatin

audit-family-all = Kaikki toimet
audit-family-community = Yhteisö
audit-family-roles = Roolit
audit-family-members = Jäsenet
audit-family-channels = Kanavat
audit-family-messages = Viestit
audit-family-voice = Ääni

## Nimet, jotka korvaavat nimeämättömän

audit-someone = Joku
audit-deleted-role = poistettu rooli
audit-private-channel = yksityinen kanava
audit-unknown-category = kategoria
audit-permission-unknown = Oikeus { $bit }

## Lauseet. $actor on tekijä.

audit-community-create = { $actor } loi yhteisön
audit-community-update = { $actor } päivitti yhteisön tietoja
audit-roles-activate = { $actor } otti yhteisössä käyttöön uudet roolit
audit-everyone-update = { $actor } muutti roolin { $role } oikeuksia
audit-role-create = { $actor } loi roolin { $role }
audit-role-update = { $actor } muokkasi roolia { $role }
audit-role-delete = { $actor } poisti roolin { $role }
audit-member-role-give = { $actor } antoi jäsenelle { $member } roolin { $role }
audit-member-role-take = { $actor } poisti roolin { $role } jäseneltä { $member }
audit-member-roles-update = { $actor } muutti jäsenen { $member } rooleja
audit-member-ban = { $actor } antoi jäsenelle { $member } porttikiellon
audit-member-unban = { $actor } kumosi jäsenen { $member } porttikiellon
audit-banlist-update = { $actor } muokkasi porttikieltojen listaa
audit-member-kick = { $actor } poisti jäsenen { $member } yhteisöstä
audit-member-timeout = { $actor } antoi jäsenelle { $member } jäähyn
audit-member-timeout-until = { $actor } antoi jäsenelle { $member } jäähyn, joka päättyy { $until }
audit-member-timeout-remove = { $actor } kumosi jäsenen { $member } jäähyn
audit-nick-set-own = { $actor } vaihtoi lempinimekseen { $nick }
audit-nick-set = { $actor } vaihtoi jäsenen { $member } lempinimeksi { $nick }
audit-nick-remove-own = { $actor } poisti oman lempinimensä
audit-nick-remove = { $actor } poisti jäsenen { $member } lempinimen
audit-channel-create = { $actor } loi kanavan { $channel }
audit-channel-create-private = { $actor } loi yksityisen kanavan { $channel }
audit-channel-create-voice = { $actor } loi äänikanavan { $channel }
audit-channel-create-private-voice = { $actor } loi yksityisen äänikanavan { $channel }
audit-channel-update = { $actor } muokkasi kanavaa { $channel }
audit-channel-delete = { $actor } poisti kanavan { $channel }
audit-category-create = { $actor } loi kategorian { $category }
audit-category-update = { $actor } muokkasi kategoriaa { $category }
audit-category-delete = { $actor } poisti kategorian { $category }
audit-overwrite-create = { $actor } asetti oikeudet kanavalle { $channel }, kohde: { $target }
audit-overwrite-update = { $actor } muutti oikeuksia kanavalla { $channel }, kohde: { $target }
audit-overwrite-delete = { $actor } poisti oikeusasetukset kanavalta { $channel }, kohde: { $target }
audit-channel-sync = { $actor } synkronoi kanavan { $channel } kategorian { $category } kanssa
audit-channel-unsync = { $actor } lopetti kanavan { $channel } synkronoinnin sen kategorian kanssa
audit-message-pin = { $actor } kiinnitti viestin kanavalla { $channel }, kirjoittaja: { $author }
audit-message-unpin = { $actor } poisti viestin kiinnityksen kanavalla { $channel }, kirjoittaja: { $author }
audit-pins-update = { $actor } muutti kiinnityksiä kanavalla { $channel }
audit-message-delete = { $actor } poisti viestin kanavalta { $channel }, kirjoittaja: { $author }
audit-invite-create = { $count ->
    [one] { $actor } loi kutsulinkin
   *[other] { $actor } loi { $count } kutsulinkkiä
}
audit-invite-delete = { $count ->
    [one] { $actor } mitätöi kutsulinkin
   *[other] { $actor } mitätöi { $count } kutsulinkkiä
}
audit-keys-lockdown = { $actor } lukitsi yhteisön ja vaihtoi sen avaimet
audit-keys-rotate = { $actor } vaihtoi yhteisön avaimet
audit-voice-mute = { $actor } mykisti jäsenen { $member } kanavalla { $channel }
audit-voice-unmute = { $actor } poisti jäsenen { $member } mykistyksen kanavalla { $channel }
audit-voice-deafen = { $actor } katkaisi äänet jäseneltä { $member } kanavalla { $channel }
audit-voice-undeafen = { $actor } palautti äänet jäsenelle { $member } kanavalla { $channel }
audit-voice-move = { $actor } siirsi jäsenen { $member } kanavalle { $channel }
audit-voice-disconnect = { $actor } katkaisi jäsenen { $member } yhteyden kanavaan { $channel }
audit-unknown = { $actor } teki muutoksen

## Tiedot, yksi rivi kullekin

audit-view-chat = Teksti
audit-view-voice = Ääni
audit-view-forum = Foorumi
audit-colour-none = ei mitään
audit-detail-rename = Nimi: { $old } → { $new }
audit-detail-name = Nimi: { $new }
audit-detail-description = Muutti kuvausta
audit-detail-description-removed = Poisti kuvauksen
audit-detail-topic = Aihe: { $topic }
audit-detail-topic-removed = Poisti aiheen
audit-detail-icon-added = Lisäsi kuvakkeen
audit-detail-icon-removed = Poisti kuvakkeen
audit-detail-icon-changed = Vaihtoi kuvakkeen
audit-detail-banner-added = Lisäsi bannerin
audit-detail-banner-removed = Poisti bannerin
audit-detail-banner-changed = Vaihtoi bannerin
audit-detail-landing = Uudet jäsenet aloittavat kanavalla { $channel }
audit-detail-landing-default = Uudet jäsenet aloittavat oletuskanavalla
audit-detail-system-off = Poisti käytöstä liittymis- ja poistumisviestit
audit-detail-system = Liittymis- ja poistumisviestit näkyvät kanavalla { $channel }
audit-detail-system-default = Liittymis- ja poistumisviestit näkyvät oletuskanavalla
audit-detail-relay-added = Lisäsi releen { $relay }
audit-detail-relay-removed = Poisti releen { $relay }
audit-detail-voice-relay-added = Lisäsi äänireleen { $relay }
audit-detail-voice-relay-removed = Poisti äänireleen { $relay }
audit-detail-recolour = Väri: { $old } → { $new }
audit-detail-colour = Väri: { $new }
audit-detail-permissions = Oikeudet: { $list }
audit-detail-granted = Myönnetty: { $list }
audit-detail-revoked = Poistettu: { $list }
audit-detail-allowed = Sallittu: { $list }
audit-detail-unallowed = Ei enää sallittu: { $list }
audit-detail-denied = Kielletty: { $list }
audit-detail-undenied = Ei enää kielletty: { $list }
audit-detail-position = Vaihtoi sen paikkaa listassa
audit-detail-display = Näytetään jäsenluettelossa omana ryhmänään
audit-detail-display-off = Ei enää näytetä jäsenluettelossa omana ryhmänään
audit-detail-mentionable = Kuka tahansa voi mainita roolin
audit-detail-mentionable-off = Kaikki eivät enää voi mainita roolia
audit-detail-view = Tyyppi: { $old } → { $new }
audit-detail-private = Teki kanavasta yksityisen
audit-detail-moved = Siirretty kategoriaan { $category }
audit-detail-uncategorised = Siirretty pois kategoriastaan
audit-detail-role-added = Lisäsi roolin { $role }
audit-detail-role-removed = Poisti roolin { $role }
audit-detail-no-roles = Ei rooleja
audit-detail-roles = Roolit: { $roles }
audit-detail-renick = Lempinimi: { $old } → { $new }
audit-detail-nick-removed = Aiempi: { $old }
audit-detail-no-bans = Kenelläkään ei ole porttikieltoa
audit-detail-bans = Porttikiellot: { $members }
audit-detail-partial = Aiemmat tiedot tiivistettiin, kun yhteisön avaimet vaihdettiin, joten ei tiedetä, mitä tässä muuttui.

## Milloin merkintä tapahtui

audit-just-now = Juuri nyt
audit-minutes-ago = { $count ->
    [one] Minuutti sitten
   *[other] { $count } minuuttia sitten
}
audit-today-at = Tänään klo { $time }
audit-yesterday-at = Eilen klo { $time }
