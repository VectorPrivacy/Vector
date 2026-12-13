### Emoji-paketit: paketin valikko sekä paketin luonti ja muokkaus.

## Paketin valikko emoji-valitsimessa

packs-share = Jaa paketti
packs-edit = Muokkaa pakettia
packs-remove = Poista paketti

## Emojin valikko paketin luonnin aikana

packs-emoji-rename = Nimeä emoji uudelleen
packs-emoji-delete = Poista emoji

## Pakettien lisäys ja poisto

packs-remove-failed = Paketin poisto epäonnistui
packs-add-failed = Paketin lisäys epäonnistui
packs-equipped = Paketti otettu käyttöön
packs-full-title = Pakettipaikat täynnä!
packs-full-text = Vector tukee enintään { $max } käytössä olevaa pakettia. Poista yksi lisätäksesi toisen.
packs-full-hint = Poista ensin paketti.

## Paketin luonti tai muokkaus. Virhe näyttää pienen rivin otsikon yläpuolella, sitten otsikon,
## sitten tiedot. Painikkeet näytetään isoilla kirjaimilla.

packs-name-placeholder = Paketin nimi
packs-save = Tallenna paketti
packs-upload = Lähetä emoji
packs-upload-full = Enimmäismäärä { $max } täynnä
packs-icon-gone = Tämä paketin kuvake ei ole enää saatavilla (se on voitu poistaa).
packs-emoji-gone = Tämä emoji ei ole enää saatavilla (se on voitu poistaa).
packs-got-it = Selvä
packs-try-again = Yritä uudelleen
packs-error-title = Yritä uudelleen.
packs-skip = Ohita
packs-discard = Hylkää
packs-delete = Poista

## Emojin nimeäminen

packs-name-title = Nimeä tämä emoji
packs-shortcode-rules = Vain kirjaimia, numeroita ja alaviivoja.
packs-name-progress = { $done } / { $total }
packs-shortcode-used = :{ $shortcode }: on jo käytössä tässä paketissa.
packs-shortcode-taken = Hups! Nimi on jo käytössä!
packs-shortcode-taken-text = :{ $shortcode }: on jo toisen emojin käytössä tässä paketissa. Valitse toinen nimi.
packs-shortcode-taken-title = Päällekkäinen lyhytkoodi.

## Kuvien lisäys

packs-crop-failed = Hups! Rajaus ei onnistunut!
packs-too-big = Hups! Tiedosto on liian suuri!
packs-too-big-text = Tätä kuvaa ei saatu pienennettyä alle 256 kt:n. Kokeile pienempää tai yksinkertaisempaa kuvaa.
packs-crop-too-big = Hups! Liian suuri rajauksen jälkeen!
packs-crop-too-big-text = Neliöksi rajaaminen koodasi kuvan uudelleen yli 256 kt:n rajan. Kokeile valmiiksi neliönmuotoista versiota tai pienennä kuvaa vähän ennen lisäystä.
packs-crop-too-big-title = Rajaus ylitti rajan.
packs-bad-format = Hups! Tiedostomuotoa ei tueta!
packs-bad-format-text = Käytä PNG-, JPG-, GIF- tai WebP-muotoa.
packs-unreadable = Hups! Tiedostoa ei voitu lukea!
packs-unreadable-text = { $count ->
    [one] Tuota kuvaa ei voitu tuoda. Kokeile PNG-, JPG-, GIF- tai WebP-muotoa.
   *[other] { $count } kuvaa ei voitu tuoda. Kokeile PNG-, JPG-, GIF- tai WebP-muotoa.
}
packs-unreadable-title = Kuvaa ei tueta.

## Emoji, jota ei voi enää käyttää

packs-emoji-large = Hups! Emoji on liian suuri!
packs-emoji-large-text = Tämä emoji ylittää 1 Mt:n kokorajan, joten sitä ei voi käyttää. Pakkaa se alle 1 Mt:n, poista tämä ja lähetä pienempi versio.
packs-emoji-large-title = Pakkaa ja lähetä uudelleen.
packs-emoji-unavailable = Hups! Emoji ei ole saatavilla!
packs-emoji-unavailable-text = Emojin isäntä on poistanut tämän emojin. Uudelleenlähetys korjaa asian: poista tämä emoji ja lähetä se uudelleen.
packs-emoji-unavailable-title = Poista ja lähetä uudelleen.

## Tallennus

packs-need-emoji = Hups! Lisää ensin emoji!
packs-need-emoji-text = Paketissa täytyy olla vähintään yksi emoji. Lisää yksi tallentaaksesi, tai poista paketti hylätäksesi luonnoksen.
packs-need-name = Hups! Anna paketille ensin nimi!
packs-need-name-text = Anna sille nimi tallentaaksesi, tai poista se hylätäksesi luonnoksen.
packs-need-shortcodes = Hups! Emojit tarvitsevat nimet!
packs-need-shortcodes-text = Anna jokaiselle emojille nimi ja tallenna sitten.
packs-save-failed = Paketin tallennus epäonnistui
packs-save-failed-text = Emojisi ovat turvassa, mitään ei menetetty. Lähetys ei valmistunut (yleensä ohimenevä verkkohäiriö). Yritä uudelleen napauttamalla Valmis.
packs-save-failed-title = Edistymisesi on turvassa.

## Paketin hylkäys tai poisto

packs-discard-title = Hylätäänkö tämä paketti?
packs-discard-text = Tätä pakettia ei koskaan tallennettu. Lisäämäsi emojit menetetään.
packs-delete-title = Poistetaanko tämä paketti?
packs-delete-text = Tämä poistaa pysyvästi emoji-tiedostot mediapalvelimiltasi ja paketin Nostrista. Toimintoa ei voi perua.
packs-deleting = Poistetaan pakettia
packs-deleting-files = { $count ->
    [one] Poistetaan { $count } tiedosto mediapalvelimilta…
   *[other] Poistetaan { $count } tiedostoa mediapalvelimilta…
}
packs-deleting-nostr = Poistetaan Nostrista…
packs-deleting-emoji = Poistetaan emojia { $done } / { $total } mediapalvelimilta…
packs-deleting-icon = Poistetaan paketin kuvaketta ({ $done } / { $total })…
packs-deleting-orphans = { $count ->
    [one] Siivotaan { $count } orpo tiedosto…
   *[other] Siivotaan { $count } orpoa tiedostoa…
}
packs-deleting-pack = Poistetaan pakettia Nostrista…

## Paketin kortti ja tiedot

packs-loading = Ladataan pakettia…
packs-unavailable = Paketti ei ole saatavilla
packs-fetch-failed = Haku epäonnistui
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
packs-file-too-large = Tiedosto on { $size } kt, enintään { $max } kt.
packs-file-empty = Tiedosto on tyhjä.
packs-no-media-servers = Blossom-palvelimia ei ole määritetty.
packs-needs-emoji = Paketissa täytyy olla vähintään yksi emoji.
