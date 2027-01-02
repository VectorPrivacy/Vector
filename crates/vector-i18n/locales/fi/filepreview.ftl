### fi: machine-drafted, awaiting review by native speakers.
### Tiedoston esikatselu ennen lähetystä: pakkaus, metatiedot ja .zip-tiedostona lähetettävä kansio.

## Pakkaus

preview-compressing-percent = Pakataan… { $percent } %
preview-compressing = Pakataan…
preview-compress-saving = ~{ $size } ({ $percent } % pienempi)
preview-compress-no-savings = Ei sanottavaa säästöä
preview-compress-failed = Tiedostoa ei voitu pakata
preview-compress-image = Pakkaa kuva
preview-compress-video = Pakkaa video
preview-keep-metadata = Säilytä metatiedot
preview-keep-metadata-hint = Sisältää sijainnin, kameran tiedot ja päivämäärän

## Pakattu kansio

preview-zip-files = { $size } ({ $files ->
    [one] { $files } tiedosto
   *[other] { $files } tiedostoa
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } tiedosto
   *[other] { $files } tiedostoa
}, { $folders ->
    [one] { $folders } kansio
   *[other] { $folders } kansiota
})
preview-zip-too-large = { $size } – liian suuri
preview-zip-more = …ja { $count } muuta
preview-zip-deep = Monta sisäkkäistä tasoa…

## Spoilerit ja painikkeet

preview-spoiler = Spoileri
preview-spoiler-remove = Poista spoileri
preview-spoiler-mark = Merkitse spoileriksi
preview-crop = Rajaa
preview-publish = Julkaise
preview-send = Lähetä
preview-done = Valmis
preview-remove = Poista
preview-too-large = Liian suuri
preview-sending-when-ready = Lähetetään heti, kun valmis

## Kansio, jota ei voitu pakata

preview-zip-name = Arkisto
preview-zip-folder = kansio
preview-zip-empty = Kansio on tyhjä
preview-zip-nothing = Ei mitään pakattavaa
preview-zip-too-deep = Kansiossa on liikaa sisäkkäisiä tasoja (yli 128)
preview-zip-read-dir-failed = Kansiota { $path } ei voitu lukea: { $error }
preview-zip-read-entry-failed = Kohdetta ei voitu lukea: { $error }
preview-zip-create-failed = Zip-tiedostoa ei voitu luoda: { $error }
preview-zip-add-dir-failed = Kansiota ei voitu lisätä: { $error }
preview-zip-start-file-failed = Tiedostoa ei voitu lisätä zipiin: { $error }
preview-zip-read-file-failed = Tiedostoa { $path } ei voitu lukea: { $error }
preview-zip-write-failed = Zip-tiedostoon ei voitu kirjoittaa: { $error }
preview-zip-finish-failed = Zip-tiedostoa ei voitu viimeistellä: { $error }
