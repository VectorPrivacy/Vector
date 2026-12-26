### fi: machine-drafted, awaiting review by native speakers.
### Emoji-paketit: paketin valikko sekä paketin luonti ja muokkaus.

## Paketin valikko emoji-valitsimessa

packs-share = Jaa paketti
packs-edit = Muokkaa pakettia
packs-remove = Poista paketti

## Emojin valikko paketin luonnin aikana

packs-emoji-rename = Nimeä emoji uudelleen
packs-emoji-delete = Poista emoji

## Pakettien lisäys ja poisto

packs-remove-failed = Pakettia ei voitu poistaa
packs-add-failed = Pakettia ei voitu lisätä
packs-equipped = Paketti otettu käyttöön
packs-full-title = Pakettipaikat täynnä!
packs-full-text = Vectorissa voi olla käytössä enintään { $max } pakettia. Poista yksi, niin voit lisätä toisen.
packs-full-hint = Poista ensin paketti.

## Paketin luonti tai muokkaus. Virhe näyttää pienen rivin otsikon yläpuolella, sitten otsikon,
## sitten tiedot. Painikkeet näytetään isoilla kirjaimilla.

packs-name-placeholder = Paketin nimi
packs-save = Tallenna paketti
packs-upload = Lähetä emoji
packs-upload-drop = tai pudota tähän tiedostoja, kansio tai zip
packs-upload-many = valitse useita tai zip
packs-upload-full = Enimmäismäärä ({ $max }) täynnä
packs-icon-gone = Paketin kuvake ei ole enää saatavilla (se on ehkä poistettu).
packs-emoji-gone = Emoji ei ole enää saatavilla (se on ehkä poistettu).
packs-got-it = Selvä
packs-try-again = Yritä uudelleen
packs-error-title = Yritä uudelleen.
packs-skip = Ohita
packs-discard = Hylkää
packs-delete = Poista

## Emojin nimeäminen

packs-name-title = Nimeä emoji
packs-shortcode-rules = Vain kirjaimia, numeroita ja alaviivoja.
packs-name-progress = { $done } / { $total }
packs-shortcode-used = :{ $shortcode }: on jo käytössä tässä paketissa.
packs-shortcode-taken = Hups! Nimi on jo käytössä!
packs-shortcode-taken-text = :{ $shortcode }: on jo käytössä toisella tämän paketin emojilla. Valitse toinen nimi.
packs-shortcode-taken-title = Päällekkäinen lyhytkoodi.

## Kuvien lisäys

packs-crop-failed = Hups! Rajaus ei onnistunut!
packs-too-big = Hups! Tiedosto on liian suuri!
packs-too-big-text = Kuvaa ei saatu pienennettyä alle 256 kilotavuun. Kokeile pienempää tai yksinkertaisempaa kuvaa.
packs-crop-too-big = Hups! Liian suuri rajauksen jälkeen!
packs-crop-too-big-text = Neliöksi rajattuna kuva ylitti 256 kt:n rajan. Kokeile valmiiksi neliön muotoista kuvaa tai pienennä kuvaa hieman ennen lisäämistä.
packs-crop-too-big-title = Rajaus kasvatti kokoa liikaa.
packs-bad-format = Hups! Tiedostomuotoa ei tueta!
packs-bad-format-text = Käytä PNG-, JPG-, GIF- tai WebP-muotoa.
packs-unreadable = Hups! Tiedostoa ei voitu lukea!
packs-unreadable-text = { $count ->
    [one] Kuvaa ei voitu tuoda. Kokeile PNG-, JPG-, GIF- tai WebP-muotoa.
   *[other] { $count } kuvaa ei voitu tuoda. Kokeile PNG-, JPG-, GIF- tai WebP-muotoa.
}
packs-unreadable-title = Kuvaa ei tueta.

## Emoji, jota ei voi enää käyttää

packs-emoji-large = Hups! Emoji on liian suuri!
packs-emoji-large-text = Emoji ylittää 1 Mt:n kokorajan, joten sitä ei voi käyttää. Pakkaa kuva pienemmäksi, poista tämä emoji ja lähetä uusi versio tilalle.
packs-emoji-large-title = Pakkaa ja lähetä uudelleen.
packs-emoji-unavailable = Hups! Emoji ei ole saatavilla!
packs-emoji-unavailable-text = Palvelin on poistanut tämän emojin. Asia korjaantuu lähettämällä se uudelleen: poista tämä emoji ja lähetä se sitten uudestaan.
packs-emoji-unavailable-title = Poista ja lähetä uudelleen.

## Tallennus

packs-need-emoji = Hups! Lisää ensin emoji!
packs-need-emoji-text = Paketissa on oltava vähintään yksi emoji. Lisää emoji, niin voit tallentaa, tai hylkää luonnos poistamalla paketti.
packs-need-name = Hups! Anna paketille ensin nimi!
packs-need-name-text = Anna paketille nimi, niin voit tallentaa sen, tai hylkää luonnos poistamalla paketti.
packs-need-shortcodes = Hups! Emojit tarvitsevat nimet!
packs-need-shortcodes-text = Anna jokaiselle emojille nimi ja tallenna sitten.
packs-save-failed = Pakettia ei voitu tallentaa
packs-save-failed-text = Emojisi ovat tallessa eikä mitään kadonnut. Yksi lähetys jäi kesken (yleensä syynä on hetkellinen verkkohäiriö). Yritä uudelleen napauttamalla Valmis.
packs-save-failed-title = Kaikki on tallessa.

## Paketin hylkäys tai poisto

packs-discard-title = Hylätäänkö paketti?
packs-discard-text = Pakettia ei ole tallennettu. Lisäämäsi emojit menetetään.
packs-delete-title = Poistetaanko paketti?
packs-delete-text = Emojitiedostot poistetaan pysyvästi mediapalvelimiltasi ja paketti Nostrista. Tätä ei voi perua.
packs-deleting = Poistetaan pakettia
packs-deleting-files = { $count ->
    [one] Poistetaan { $count } tiedosto mediapalvelimilta…
   *[other] Poistetaan { $count } tiedostoa mediapalvelimilta…
}
packs-deleting-nostr = Poistetaan Nostrista…
packs-deleting-emoji = Poistetaan emojeja mediapalvelimilta ({ $done } / { $total })…
packs-deleting-icon = Poistetaan paketin kuvaketta ({ $done } / { $total })…
packs-deleting-orphans = { $count ->
    [one] Siivotaan { $count } orpo tiedosto…
   *[other] Siivotaan { $count } orpoa tiedostoa…
}
packs-deleting-pack = Poistetaan pakettia Nostrista…

## Paketin kortti ja tiedot

packs-loading = Ladataan pakettia…
packs-unavailable = Paketti ei ole saatavilla
packs-fetch-failed = Haku ei onnistunut
packs-untitled = Nimetön
packs-empty = Tyhjä paketti
packs-removing = Poistetaan…
packs-adding = Lisätään…
packs-card-remove = Poista
packs-add-pack = Lisää paketti
packs-copy-share-link = Kopioi jakolinkki
packs-details-count = { $count ->
    [one] <b>{ $count }</b> emoji
   *[other] <b>{ $count }</b> emojia
}
packs-emoji-count = { $count ->
    [one] { $count } emoji
   *[other] { $count } emojia
}

## Miksi emojia tai pakettia ei voitu lähettää

packs-image-unreadable = Kuvaa ei voitu lukea (tiedostoa ei tueta tai se on vioittunut)
packs-file-too-large = Tiedoston koko on { $size } kt, enimmäiskoko on { $max } kt.
packs-file-empty = Tiedosto on tyhjä.
packs-no-media-servers = Blossom-palvelimia ei ole määritetty.
packs-needs-emoji = Paketissa täytyy olla vähintään yksi emoji.
packs-import-title = Tuo emojeja
packs-import-reading = Luetaan kuvia…
packs-import-count = Valittu { $count }, vapaita paikkoja { $room }
packs-import-fill = Täytä neliö
packs-import-keep = Säilytä rajaus
packs-import-upload = { $count ->
    [one] Lähetä { $count } emoji
   *[other] Lähetä { $count } emojia
}
packs-import-over = { $over ->
    [one] { $over } emoji liikaa tähän pakettiin.
   *[other] { $over } emojia liikaa tähän pakettiin.
}
packs-import-trim = Jätä ylimääräiset pois
packs-import-skipped = { $count ->
    [one] Ohitettiin { $count } tiedosto, joka ei ole kuva.
   *[other] Ohitettiin { $count } tiedostoa, jotka eivät ole kuvia.
}
packs-import-cut = Vain ensimmäiset { $max } kuvaa otettiin mukaan.
packs-import-bad-zip = Zip-tiedostoa ei voitu avata tai se on liian suuri.
packs-import-empty = Kuvia ei löytynyt.
packs-import-hint = Valitse emoji, niin voit nimetä tai rajata sen.
packs-import-crop = Rajaa
packs-import-uncrop = Kumoa rajaus
packs-import-remove = Poista
packs-import-renamed = Nimi oli jo käytössä, joten perään lisättiin numero.
packs-import-wide = Kuva on hyvin leveä tai korkea, joten se voi näyttää pieneltä.
packs-import-duplicate = Kahdella emojilla ei voi olla samaa nimeä.
packs-import-unreadable = Kuvaa ei voitu lukea.
packs-import-too-large = Kuva on liian suuri.
packs-import-too-long = Animaatiossa on liikaa ruutuja.
packs-import-too-big = Yli 256 kt pienentämisenkin jälkeen. Kokeile rajata kuvaa.
packs-import-left-out = { $count ->
    [one] { $count } kuvaa ei voi käyttää, joten se jätetään pois.
   *[other] { $count } kuvaa ei voi käyttää, joten ne jätetään pois.
}
packs-retry = { $count ->
    [one] Yritä { $count } lähetystä uudelleen
   *[other] Yritä { $count } lähetystä uudelleen
}
packs-upload-partial = { $failed } / { $total } emojista jäi lähettämättä. Loput on tallennettu tänne. Yritä uudelleen, niin saat paketin valmiiksi.
