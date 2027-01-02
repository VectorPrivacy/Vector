### fi: machine-drafted, awaiting review by native speakers.
### Ihmisten kutsuminen yhteisöön: sen linkit ja yhteisön tekeminen yksityiseksi.

## Uuden kutsulinkin nimeäminen

invite-label-title = Nimeä tämä linkki
invite-label-text = Valinnainen. Nimestä näet, minkä linkin kautta ihmiset liittyvät (esim. ”Reddit”, ”Twitter”). Voit myös jättää kentän tyhjäksi.
invite-label-create = Luo linkki
invite-label-placeholder = Nimi (valinnainen)

## Edistyminen

invite-creating = Luodaan linkkiä…
invite-revoking = Mitätöidään…
invite-privatizing = Muutetaan yhteisö yksityiseksi
invite-privatized = Yhteisö on nyt yksityinen
invite-privatize-failed = Muuttaminen yksityiseksi ei onnistunut

## Yhteisön tekeminen julkiseksi tai yksityiseksi sen linkkien kautta

invite-public-title = Muutetaanko yhteisö julkiseksi?
invite-public-text = Kutsulinkin luominen tekee yhteisöstä <b>julkisen</b>: kuka tahansa voi liittyä linkillä. Voit muuttaa sen myöhemmin takaisin yksityiseksi mitätöimällä kaikki linkit.
invite-public-confirm = Muuta julkiseksi
invite-private-title = Muutetaanko yhteisö yksityiseksi?
invite-private-text = Kun viimeinen kutsulinkki mitätöidään, yhteisöstä tulee taas <b>yksityinen</b>. Tämä voi kestää muutaman sekunnin.
invite-private-confirm = Muuta yksityiseksi

## Ihmisten kutsuminen suoraan

invite-sending = { $count ->
    [one] Kutsutaan { $count } henkilö…
   *[other] Kutsutaan { $count } henkilöä…
}
invite-sent = { $count ->
    [one] { $count } henkilö kutsuttu!
   *[other] { $count } henkilöä kutsuttu!
}
invite-partial = Kutsuttu: { $ok }, ei onnistunut: { $failed }.

## Yhteisön linkin näkyvyystunniste. Näytetään isoilla kirjaimilla.

invite-public = Julkinen
invite-private = Yksityinen

## Kutsunäyttö

invite-public-tip = Kuka tahansa voi liittyä linkillä
invite-private-tip = Vain kutsulla, ei julkisia linkkejä
invite-view-others = { $count ->
    [one] Näytä { $count } muu kutsu
   *[other] Näytä { $count } muuta kutsua
}
invite-member-links = { $count ->
    [one] { $name }: { $count } aktiivinen kutsulinkki
   *[other] { $name }: { $count } aktiivista kutsulinkkiä
}
invite-none-yet = Ei vielä aktiivisia linkkejä. Luo linkki, niin voit alkaa kutsua.
invite-none-own = Sinulla ei ole vielä omia linkkejä. Luo linkki, niin voit alkaa kutsua.
invite-links-title = Kutsulinkit
invite-links-text = Kuka tahansa voi liittyä linkillä. Jos haluat yhteisöstä taas yksityisen, mitätöi kaikki linkit.
invite-link-unlabelled = Kutsu · { $tail }
invite-link-joins = { $count ->
    [one] { $count } jäsen liittyi tällä linkillä
   *[other] { $count } jäsentä liittyi tällä linkillä
}
invite-copy-link = Kopioi linkki
invite-revoke-link = Mitätöi linkki
invite-creating-short = Luodaan…
invite-create-link = Luo kutsulinkki
invite-title = Kutsu yhteisöön { $name }
invite-lead = Tuo ihmisiä yhteisöösi.
invite-direct-title = Suorat kutsut
invite-direct-text = Valitse kutsuttavat yhteystiedoistasi tai liitä uuden henkilön npub.
invite-send = Kutsu ({ $count })
invite-done = Valmis
