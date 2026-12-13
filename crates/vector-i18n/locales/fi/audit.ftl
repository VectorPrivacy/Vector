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
audit-community-update = { $actor } päivitti yhteisöä
audit-roles-activate = { $actor } vaihtoi yhteisön uusiin rooleihin
audit-everyone-update = { $actor } muutti, mitä { $role } saa tehdä
audit-role-create = { $actor } loi roolin { $role }
audit-role-update = { $actor } päivitti roolia { $role }
audit-role-delete = { $actor } poisti roolin { $role }
audit-member-role-give = { $actor } antoi jäsenelle { $member } roolin { $role }
audit-member-role-take = { $actor } otti roolin { $role } pois jäseneltä { $member }
audit-member-roles-update = { $actor } muutti jäsenen { $member } rooleja
audit-member-ban = { $actor } antoi jäsenelle { $member } porttikiellon
audit-member-unban = { $actor } poisti jäsenen { $member } porttikiellon
audit-banlist-update = { $actor } päivitti porttikieltolistaa
audit-member-kick = { $actor } poisti jäsenen { $member } yhteisöstä
audit-member-timeout = { $actor } antoi jäsenelle { $member } jäähyn
audit-member-timeout-until = { $actor } antoi jäsenelle { $member } jäähyn, joka päättyy: { $until }
audit-member-timeout-remove = { $actor } poisti jäsenen { $member } jäähyn
audit-nick-set-own = { $actor } asetti lempinimekseen { $nick }
audit-nick-set = { $actor } asetti jäsenen { $member } lempinimeksi { $nick }
audit-nick-remove-own = { $actor } poisti lempinimensä
audit-nick-remove = { $actor } poisti jäsenen { $member } lempinimen
audit-channel-create = { $actor } loi kanavan { $channel }
audit-channel-create-private = { $actor } loi yksityisen kanavan { $channel }
audit-channel-create-voice = { $actor } loi äänikanavan { $channel }
audit-channel-create-private-voice = { $actor } loi yksityisen äänikanavan { $channel }
audit-channel-update = { $actor } päivitti kanavaa { $channel }
audit-channel-delete = { $actor } poisti kanavan { $channel }
audit-category-create = { $actor } loi kategorian { $category }
audit-category-update = { $actor } päivitti kategoriaa { $category }
audit-category-delete = { $actor } poisti kategorian { $category }
audit-overwrite-create = { $actor } asetti oikeudet kohteelle { $target } kanavalla { $channel }
audit-overwrite-update = { $actor } muutti kohteen { $target } oikeuksia kanavalla { $channel }
audit-overwrite-delete = { $actor } tyhjensi kohteen { $target } oikeudet kanavalla { $channel }
audit-channel-sync = { $actor } synkronoi kanavan { $channel } kategoriaan { $category }
audit-channel-unsync = { $actor } lopetti kanavan { $channel } synkronoinnin kategoriaansa
audit-message-pin = { $actor } kiinnitti käyttäjän { $author } viestin kanavalla { $channel }
audit-message-unpin = { $actor } poisti käyttäjän { $author } viestin kiinnityksen kanavalla { $channel }
audit-pins-update = { $actor } muutti kiinnityksiä kanavalla { $channel }
audit-message-delete = { $actor } poisti käyttäjän { $author } viestin kanavalla { $channel }
audit-invite-create = { $count ->
    [one] { $actor } loi kutsulinkin
   *[other] { $actor } loi { $count } kutsulinkkiä
}
audit-invite-delete = { $count ->
    [one] { $actor } mitätöi kutsulinkin
   *[other] { $actor } mitätöi { $count } kutsulinkkiä
}
audit-keys-lockdown = { $actor } lukitsi yhteisön ja kierrätti sen avaimet
audit-keys-rotate = { $actor } kierrätti yhteisön avaimet
audit-voice-mute = { $actor } mykisti jäsenen { $member } kanavalla { $channel }
audit-voice-unmute = { $actor } poisti jäsenen { $member } mykistyksen kanavalla { $channel }
audit-voice-deafen = { $actor } mykisti jäsenen { $member } kuulokkeen kanavalla { $channel }
audit-voice-undeafen = { $actor } palautti jäsenen { $member } kuulokkeen kanavalla { $channel }
audit-voice-move = { $actor } siirsi jäsenen { $member } kanavalle { $channel }
audit-voice-disconnect = { $actor } katkaisi jäsenen { $member } yhteyden kanavalta { $channel }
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
audit-detail-system-off = Poisti liittymis- ja poistumisviestit käytöstä
audit-detail-system = Liittymis- ja poistumisviestit menevät kanavalle { $channel }
audit-detail-system-default = Liittymis- ja poistumisviestit menevät oletuskanavalle
audit-detail-relay-added = Lisäsi releen { $relay }
audit-detail-relay-removed = Poisti releen { $relay }
audit-detail-voice-relay-added = Lisäsi ääni-releen { $relay }
audit-detail-voice-relay-removed = Poisti ääni-releen { $relay }
audit-detail-recolour = Väri: { $old } → { $new }
audit-detail-colour = Väri: { $new }
audit-detail-permissions = Oikeudet: { $list }
audit-detail-granted = Myönnetty: { $list }
audit-detail-revoked = Peruttu: { $list }
audit-detail-allowed = Sallittu: { $list }
audit-detail-unallowed = Ei enää sallittu: { $list }
audit-detail-denied = Kielletty: { $list }
audit-detail-undenied = Ei enää kielletty: { $list }
audit-detail-position = Siirsi sen listassa
audit-detail-display = Näytetään erikseen jäsenluettelossa
audit-detail-display-off = Ei enää näytetä erikseen jäsenluettelossa
audit-detail-mentionable = Kuka tahansa voi mainita sen
audit-detail-mentionable-off = Kaikki eivät enää voi mainita sitä
audit-detail-view = Tyyppi: { $old } → { $new }
audit-detail-private = Teki siitä yksityisen
audit-detail-moved = Siirretty kategoriaan { $category }
audit-detail-uncategorised = Siirretty pois kategoriastaan
audit-detail-role-added = Lisäsi roolin { $role }
audit-detail-role-removed = Poisti roolin { $role }
audit-detail-no-roles = Ei rooleja
audit-detail-roles = Roolit: { $roles }
audit-detail-renick = Lempinimi: { $old } → { $new }
audit-detail-nick-removed = Aiempi: { $old }
audit-detail-no-bans = Kukaan ei ole porttikiellossa
audit-detail-bans = Porttikiellossa: { $members }
audit-detail-partial = Tätä edeltänyt tieto tiivistettiin yhteisön avainten kierrätyksessä, joten sen muutoksia ei tiedetä.

## Milloin merkintä tapahtui

audit-just-now = Juuri nyt
audit-minutes-ago = { $count ->
    [one] Minuutti sitten
   *[other] { $count } minuuttia sitten
}
audit-today-at = Tänään klo { $time }
audit-yesterday-at = Eilen klo { $time }
