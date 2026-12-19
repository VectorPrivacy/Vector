### Tiedoston esikatselu ennen lähetystä: pakkaus, metatiedot ja .zip-tiedostona lähetettävä kansio.

## Pakkaus

preview-compressing-percent = Pakataan... { $percent } %
preview-compressing = Pakataan...
preview-compress-saving = ~{ $size } ({ $percent } % pienempi)
preview-compress-no-savings = Ei merkittävää säästöä
preview-compress-failed = Tämän tiedoston pakkaus ei onnistunut
preview-compress-image = Pakkaa kuva
preview-compress-video = Pakkaa video
preview-keep-metadata = Säilytä metatiedot
preview-keep-metadata-hint = Sisältää sijainnin, kameran ja päivämäärän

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
preview-zip-too-large = { $size } — liian suuri
preview-zip-more = ...ja { $count } lisää
preview-zip-deep = Syvälle sisäkkäinen...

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
preview-sending-when-ready = Lähetetään, kun valmis

## Kansio, jota ei voitu pakata

preview-zip-name = Arkisto
preview-zip-folder = kansio
preview-zip-empty = Hakemisto on tyhjä
preview-zip-nothing = Ei mitään pakattavaa
preview-zip-too-deep = Hakemiston sisäkkäisyys on liian syvä (yli 128 tasoa)
preview-zip-read-dir-failed = Hakemiston { $path } luku epäonnistui: { $error }
preview-zip-read-entry-failed = Merkinnän luku epäonnistui: { $error }
preview-zip-create-failed = Zip-tiedoston luonti epäonnistui: { $error }
preview-zip-add-dir-failed = Hakemiston lisääminen epäonnistui: { $error }
preview-zip-start-file-failed = Tiedoston aloitus zipissä epäonnistui: { $error }
preview-zip-read-file-failed = Tiedoston { $path } luku epäonnistui: { $error }
preview-zip-write-failed = Zipiin kirjoitus epäonnistui: { $error }
preview-zip-finish-failed = Zipin viimeistely epäonnistui: { $error }
