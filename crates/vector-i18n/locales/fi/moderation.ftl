### Moderointikonsoli: jäsenet, ryöstövaroitus sekä poisto- ja porttikieltotoiminnot.

## Otsikko ja välilehdet

moderation-title = Moderointi
moderation-unnamed = Yhteisö
moderation-epoch = Epookki { $epoch }
moderation-close = Sulje
moderation-tab-members = Jäsenet
moderation-tab-policies = Käytännöt
moderation-search = Hae jäseniä...

## Ajanjaksot lyhyesti: 5 s, 3 min, 2 t, 4 pv, 1,5 v

moderation-ago-unknown = tuntematon
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } t
moderation-ago-days = { $count } pv
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } v

## Ryöstövaroitus

moderation-raid = { $count ->
    [one] Ryöstö: { $count } tili merkitty.
   *[other] Ryöstö: { $count } tiliä merkitty.
}
moderation-raid-cohort = { $count } julkaisi “{ $sample }”.
moderation-raid-burst = { $count } liittyi { $span } sisällä.
moderation-raid-unticked = Ne ovat aluksi ilman valintaa, joten juuri ne poistetaan.
moderation-publishing = Julkaistaan. Pidä tämä auki, kunnes valmis.

## Luvut ylhäällä, näytetään isoilla kirjaimilla

moderation-stat-members = Jäsenet
moderation-stat-trusted = Luotetut
moderation-stat-staff = Henkilökunta
moderation-stat-flagged = Merkityt

## Jäsenluettelo

moderation-filter-all = Kaikki
moderation-filter-removing = Poistetaan
moderation-filter-staying = Jäävät
moderation-kept-note = Kaikki säilytetään oletuksena. Poista valinta jäseneltä, niin hänet suljetaan ulos seuraavassa kierrätyksessä.
moderation-no-match = Ei täsmääviä jäseniä.
moderation-protected = Suojattu
moderation-badge-owner = Omistaja
moderation-badge-you = Sinä
moderation-badge-staff = Henkilökunta
moderation-badge-regular = Vakiojäsen
moderation-badge-check = Tarkista
moderation-meta-here = täällä <b>{ $age }</b>
moderation-meta-age-unknown = ikä tuntematon
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> viesti
   *[other] <b>{ $count }</b> viestiä
}
moderation-meta-distinct = <b>{ $count }</b> erilaista
moderation-meta-via = kutsulinkki: { $label }

## Alatunniste

moderation-staying = <b>{ $count }</b> jää
moderation-removing = <b>{ $count }</b> poistetaan
moderation-banlist = porttikiellot { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Mitätöi { $count } kutsu
   *[other] Mitätöi { $count } kutsua
}
moderation-no-invites = Ei kutsulinkkejä
moderation-remove-rotate = Poista { $count } ja kierrätä
moderation-rotate = Kierrätä avaimet
moderation-ban-rotate-count = Anna { $count } porttikielto ja kierrätä
moderation-ban-rotate = Anna porttikielto ja kierrätä
moderation-banlist-full = { $room ->
    [one] Porttikieltolistalle mahtuu { $max }; vain { $room } paikka on vapaana. Kierrätä sen sijaan: sillä ei ole kattoa.
   *[other] Porttikieltolistalle mahtuu { $max }; vain { $room } paikkaa on vapaana. Kierrätä sen sijaan: sillä ei ole kattoa.
}

## Toiminnon vahvistus

moderation-revoke-title = Mitätöi kaikki kutsulinkit
moderation-revoke-text = { $count ->
    [one] Poistetaanko julkinen kutsulinkki käytöstä? Linkin omaavat eivät voi enää liittyä. Nykyisiin jäseniin se ei vaikuta.
   *[other] Poistetaanko kaikki { $count } julkista kutsulinkkiä käytöstä? Linkin omaavat eivät voi enää liittyä. Nykyisiin jäseniin se ei vaikuta.
}
moderation-remove-title = Poista jäsenet ja kierrätä
moderation-remove-text = { $count ->
    [one] Poista { $count } jäsen yhteisöstä ja luo sitten uusi epookki, jota vain { $kept } jäljelle jäävää voi seurata. Hänet poistetaan kaikkien jäsenluettelosta ja hän menettää pääsyn, mutta ei saa porttikieltoa.
   *[other] Poista { $count } jäsentä yhteisöstä ja luo sitten uusi epookki, jota vain { $kept } jäljelle jäävää voi seurata. Heidät poistetaan kaikkien jäsenluettelosta ja he menettävät pääsyn, mutta eivät saa porttikieltoa.
}
moderation-remove-slow = Tämä julkaisee yhden poiston jäsentä kohden, joten { $count } vie jonkin aikaa.
moderation-rotate-title = Kierrätä avaimet
moderation-rotate-text = Luo uusi epookki kaikille yhteisössä tällä hetkellä oleville. Käytä tätä, kun kutsulinkki on vuotanut mutta jäsenet ovat kaikki aitoja.
moderation-links-live = { $count ->
    [one] 1 kutsulinkki on vielä käytössä. Linkin omaavat voivat liittyä uudelleen heti tämän jälkeen. Mitätöi se ensin.
   *[other] { $count } kutsulinkkiä on vielä käytössä. Linkin omaavat voivat liittyä uudelleen heti tämän jälkeen. Mitätöi ne ensin.
}
moderation-ban-title = Porttikielto ja kierrätys
moderation-ban-text = { $count ->
    [one] Anna { $count } jäsenelle porttikielto ja kierrätä avaimet hänen ympärillään. Hänet lisätään porttikieltolistalle, kaikki roolit poistetaan, eikä hän voi liittyä uudelleen ennen kiellon poistoa.
   *[other] Anna { $count } jäsenelle porttikielto ja kierrätä avaimet heidän ympärillään. Heidät lisätään porttikieltolistalle, kaikki roolit poistetaan, eivätkä he voi liittyä uudelleen ennen kiellon poistoa.
}

## Edistyminen ja tulokset

moderation-revoking = Mitätöidään kutsulinkkejä…
moderation-revoked = { $count ->
    [one] { $count } kutsulinkki mitätöity
   *[other] { $count } kutsulinkkiä mitätöity
}
moderation-revoked-some = Mitätöity { $count }, { $failed } epäonnistui
moderation-revoke-failed = Mitätöinti epäonnistui
moderation-banning = Annetaan porttikielto: { $count }…
moderation-removing-progress = Poistetaan { $done }/{ $total }
moderation-removing-percent = { $percent } % — pidä tämä auki, kunnes valmis.
moderation-rotating = Kierrätetään avaimia…
moderation-banned = Porttikielto annettu: { $count }, avaimet kierrätetty.
moderation-removed = Poistettu: { $count }, avaimet kierrätetty.
moderation-removed-refused = Poistettu: { $count }, avaimet kierrätetty. Kieltäytyneitä: { $refused }.
moderation-rotated = Avaimet kierrätetty.
moderation-ban-failed = Porttikiellon antaminen epäonnistui
moderation-ban-unrotated = Porttikielto annettu, mutta avaimia EI kierrätetty
moderation-ban-unrotated-text = { $count ->
    [one] { $count } tili on porttikiellossa eikä voi kirjoittaa. Sillä on yhä nykyinen avain ja se voi LUKEA, kunnes kierrätys on suoritettu. Viimeistele käyttämällä Kierrätä avaimet.
   *[other] { $count } tiliä on porttikiellossa eivätkä ne voi kirjoittaa. Niillä on yhä nykyinen avain ja ne voivat LUKEA, kunnes kierrätys on suoritettu. Viimeistele käyttämällä Kierrätä avaimet.
}
moderation-remove-failed = Poistoa ei voitu suorittaa loppuun
moderation-no-data = Ei moderointitietoja.
