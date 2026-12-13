### Ihmisten kutsuminen yhteisöön: sen linkit ja yhteisön tekeminen yksityiseksi.

## Uuden kutsulinkin nimeäminen

invite-label-title = Nimeä tämä linkki
invite-label-text = Valinnainen. Nimen avulla näet, minkä linkin kautta ihmiset liittyvät (esim. "Reddit", "Twitter"). Jätä tyhjäksi, jos haluat ohittaa.
invite-label-create = Luo linkki
invite-label-placeholder = Nimi (valinnainen)

## Edistyminen

invite-creating = Luodaan linkkiä...
invite-revoking = Perutaan…
invite-privatizing = Tehdään yhteisöstä yksityinen
invite-privatized = Yhteisö on nyt yksityinen
invite-privatize-failed = Yksityiseksi tekeminen ei onnistunut

## Yhteisön tekeminen julkiseksi tai yksityiseksi sen linkkien kautta

invite-public-title = Tehdäänkö yhteisöstä julkinen?
invite-public-text = Kutsulinkin luominen tekee tästä yhteisöstä <b>julkisen</b>: kuka tahansa, jolla on linkki, voi liittyä. Voit tehdä siitä taas yksityisen myöhemmin peruuttamalla kaikki linkit.
invite-public-confirm = Tee julkiseksi
invite-private-title = Tehdäänkö yhteisöstä yksityinen?
invite-private-text = Viimeisen kutsulinkin peruuttaminen tekee tästä yhteisöstä taas <b>yksityisen</b>. Tämä voi kestää muutaman sekunnin.
invite-private-confirm = Tee yksityiseksi

## Ihmisten kutsuminen suoraan

invite-sending = { $count ->
    [one] Kutsutaan { $count } henkilöä…
   *[other] Kutsutaan { $count } henkilöä…
}
invite-sent = { $count ->
    [one] { $count } henkilö kutsuttu!
   *[other] { $count } henkilöä kutsuttu!
}
invite-partial = Kutsuttu: { $ok }, epäonnistui: { $failed }.

## Yhteisön linkin näkyvyystunniste. Näytetään isoilla kirjaimilla.

invite-public = Julkinen
invite-private = Yksityinen

## Kutsunäyttö

invite-public-tip = Kuka tahansa linkin saanut voi liittyä
invite-private-tip = Vain kutsulla — ei julkisia linkkejä
invite-view-others = { $count ->
    [one] Näytä { $count } muu kutsu
   *[other] Näytä { $count } muuta kutsua
}
invite-member-links = { $count ->
    [one] Käyttäjällä { $name } on { $count } aktiivinen kutsulinkki
   *[other] Käyttäjällä { $name } on { $count } aktiivista kutsulinkkiä
}
invite-none-yet = Ei vielä aktiivisia linkkejä. Luo yksi aloittaaksesi kutsumisen.
invite-none-own = Sinulla ei ole vielä omia linkkejä. Luo yksi aloittaaksesi kutsumisen.
invite-links-title = Kutsulinkit
invite-links-text = Kuka tahansa linkin saanut voi liittyä. Peruuta kaikki linkit tehdäksesi yhteisöstä taas yksityisen.
invite-link-unlabelled = Kutsu · { $tail }
invite-link-joins = { $count ->
    [one] { $count } jäsen liittyi tämän linkin kautta
   *[other] { $count } jäsentä liittyi tämän linkin kautta
}
invite-copy-link = Kopioi linkki
invite-revoke-link = Peruuta linkki
invite-creating-short = Luodaan…
invite-create-link = Luo kutsulinkki
invite-title = Kutsu yhteisöön: { $name }
invite-lead = Tuo ihmisiä yhteisöösi.
invite-direct-title = Suorat kutsut
invite-direct-text = Valitse kutsuttavat yhteystiedot tai liitä npub lisätäksesi uuden henkilön.
invite-send = Kutsu { $count }
invite-done = Valmis
