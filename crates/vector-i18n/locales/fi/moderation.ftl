### fi: machine-drafted, awaiting review by native speakers.
### Moderointikonsoli: jäsenet, ryöstövaroitus sekä poisto- ja porttikieltotoiminnot.

## Otsikko ja välilehdet

moderation-title = Moderointi
moderation-unnamed = Yhteisö
moderation-epoch = Avainjakso { $epoch }
moderation-close = Sulje
moderation-tab-members = Jäsenet
moderation-tab-policies = Käytännöt
moderation-search = Hae jäseniä…

## Ajanjaksot lyhyesti: 5 s, 3 min, 2 t, 4 pv, 1,5 v

moderation-ago-unknown = tuntematon
moderation-ago-seconds = { $count } s
moderation-ago-minutes = { $count } min
moderation-ago-hours = { $count } t
moderation-ago-days = { $count } pv
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) } v

## Ryöstövaroitus

moderation-raid = { $count ->
    [one] Hyökkäys: { $count } tili merkitty.
   *[other] Hyökkäys: { $count } tiliä merkitty.
}
moderation-raid-cohort = { $count } tiliä lähetti viestin ”{ $sample }”.
moderation-raid-burst = { $count } tiliä liittyi lyhyen ajan sisällä ({ $span }).
moderation-raid-unticked = Niitä ei ole valmiiksi valittu, joten juuri ne poistetaan.
moderation-publishing = Julkaistaan. Pidä tämä auki, kunnes se on valmis.

## Luvut ylhäällä, näytetään isoilla kirjaimilla

moderation-stat-members = Jäsenet
moderation-stat-trusted = Luotetut
moderation-stat-staff = Ylläpito
moderation-stat-flagged = Merkityt

## Jäsenluettelo

moderation-filter-all = Kaikki
moderation-filter-removing = Poistettavat
moderation-filter-staying = Jäävät
moderation-kept-note = Oletuksena kaikki jäävät. Poista jäsenen valinta, jos haluat sulkea hänet ulos seuraavassa avainten vaihdossa.
moderation-no-match = Jäseniä ei löytynyt.
moderation-protected = Suojattu
moderation-badge-owner = Omistaja
moderation-badge-you = Sinä
moderation-badge-staff = Ylläpito
moderation-badge-regular = Vakituinen
moderation-badge-check = Tarkista
moderation-meta-here = täällä <b>{ $age }</b>
moderation-meta-age-unknown = liittymisaika ei tiedossa
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> viesti
   *[other] <b>{ $count }</b> viestiä
}
moderation-meta-distinct = <b>{ $count }</b> erilaista
moderation-meta-via = linkillä { $label }

## Alatunniste

moderation-staying = <b>{ $count }</b> jää
moderation-removing = <b>{ $count }</b> poistetaan
moderation-banlist = porttikieltoja { $count }/{ $max }
moderation-revoke = { $count ->
    [one] Mitätöi { $count } kutsu
   *[other] Mitätöi { $count } kutsua
}
moderation-no-invites = Ei kutsulinkkejä
moderation-remove-rotate = Poista { $count } ja vaihda avaimet
moderation-rotate = Vaihda avaimet
moderation-ban-rotate-count = Anna porttikielto ({ $count }) ja vaihda avaimet
moderation-ban-rotate = Anna porttikielto ja vaihda avaimet
moderation-banlist-full = { $room ->
    [one] Porttikieltoja voi olla enintään { $max }, ja vain { $room } paikka on vapaana. Vaihda sen sijaan avaimet, siinä ei ole ylärajaa.
   *[other] Porttikieltoja voi olla enintään { $max }, ja vain { $room } paikkaa on vapaana. Vaihda sen sijaan avaimet, siinä ei ole ylärajaa.
}

## Toiminnon vahvistus

moderation-revoke-title = Mitätöi kaikki kutsulinkit
moderation-revoke-text = { $count ->
    [one] Poistetaanko julkinen kutsulinkki käytöstä? Sillä ei voi enää liittyä. Tämä ei vaikuta nykyisiin jäseniin.
   *[other] Poistetaanko kaikki { $count } julkista kutsulinkkiä käytöstä? Niillä ei voi enää liittyä. Tämä ei vaikuta nykyisiin jäseniin.
}
moderation-remove-title = Poista jäsenet ja vaihda avaimet
moderation-remove-text = { $count ->
    [one] { $count } jäsen poistetaan yhteisöstä ja avaimet vaihdetaan. Uudet avaimet saavat vain yhteisöön jäävät, joita on { $kept }. Poistettu katoaa kaikkien jäsenluettelosta ja menettää pääsyn, mutta ei saa porttikieltoa.
   *[other] { $count } jäsentä poistetaan yhteisöstä ja avaimet vaihdetaan. Uudet avaimet saavat vain yhteisöön jäävät, joita on { $kept }. Poistetut katoavat kaikkien jäsenluettelosta ja menettävät pääsyn, mutta eivät saa porttikieltoa.
}
moderation-remove-slow = Jokainen poisto julkaistaan erikseen, joten { $count } poistoa vie hetken.
moderation-rotate-title = Vaihda avaimet
moderation-rotate-text = Kaikki yhteisön nykyiset jäsenet saavat uudet avaimet. Käytä tätä, jos kutsulinkki on vuotanut mutta kaikki jäsenet ovat aitoja.
moderation-links-live = { $count ->
    [one] { $count } kutsulinkki on vielä voimassa. Sillä voi liittyä takaisin heti tämän jälkeen. Mitätöi se ensin.
   *[other] { $count } kutsulinkkiä on vielä voimassa. Niillä voi liittyä takaisin heti tämän jälkeen. Mitätöi ne ensin.
}
moderation-ban-title = Porttikielto ja avainten vaihto
moderation-ban-text = { $count ->
    [one] { $count } jäsenelle annetaan porttikielto ja avaimet vaihdetaan. Hän menettää kaikki roolinsa eikä voi liittyä takaisin, ellei porttikieltoa kumota.
   *[other] { $count } jäsenelle annetaan porttikielto ja avaimet vaihdetaan. He menettävät kaikki roolinsa eivätkä voi liittyä takaisin, ellei porttikieltoa kumota.
}

## Edistyminen ja tulokset

moderation-revoking = Mitätöidään kutsulinkkejä…
moderation-revoked = { $count ->
    [one] { $count } kutsulinkki mitätöity
   *[other] { $count } kutsulinkkiä mitätöity
}
moderation-revoked-some = Mitätöity: { $count }, ei onnistunut: { $failed }
moderation-revoke-failed = Mitätöinti ei onnistunut
moderation-banning = Annetaan porttikieltoja: { $count }…
moderation-removing-progress = Poistetaan { $done }/{ $total }
moderation-removing-percent = { $percent } % – pidä tämä auki, kunnes se on valmis.
moderation-rotating = Vaihdetaan avaimia…
moderation-banned = Porttikieltoja annettu: { $count }. Avaimet vaihdettu.
moderation-removed = Poistettu: { $count }. Avaimet vaihdettu.
moderation-removed-refused = Poistettu: { $count }. Avaimet vaihdettu. Hylätty: { $refused }.
moderation-rotated = Avaimet vaihdettu.
moderation-ban-failed = Porttikieltoa ei voitu antaa
moderation-ban-unrotated = Porttikielto annettu, mutta avaimia EI vaihdettu
moderation-ban-unrotated-text = { $count ->
    [one] { $count } tilillä on porttikielto, eikä se voi kirjoittaa. Sillä on kuitenkin vielä nykyinen avain, ja se voi LUKEA viestejä, kunnes avaimet vaihtuvat. Viimeistele valitsemalla ”Vaihda avaimet”.
   *[other] { $count } tilillä on porttikielto, eivätkä ne voi kirjoittaa. Niillä on kuitenkin vielä nykyinen avain, ja ne voivat LUKEA viestejä, kunnes avaimet vaihtuvat. Viimeistele valitsemalla ”Vaihda avaimet”.
}
moderation-remove-failed = Poistoa ei voitu viedä loppuun
moderation-no-data = Ei moderointitietoja.
