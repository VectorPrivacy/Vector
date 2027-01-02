### nl: machine-drafted, awaiting review by native speakers.

## Compressing

preview-compressing-percent = Comprimeren... { $percent }%
preview-compressing = Comprimeren...
preview-compress-saving = ~{ $size } ({ $percent }% kleiner)
preview-compress-no-savings = Levert nauwelijks iets op
preview-compress-failed = Comprimeren mislukt
preview-compress-image = Afbeelding comprimeren
preview-compress-video = Video comprimeren
preview-keep-metadata = Metagegevens bewaren
preview-keep-metadata-hint = Zoals locatie, camera en datum

## A folder, zipped

preview-zip-files = { $size } ({ $files ->
    [one] { $files } bestand
   *[other] { $files } bestanden
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } bestand
   *[other] { $files } bestanden
}, { $folders ->
    [one] { $folders } map
   *[other] { $folders } mappen
})
preview-zip-too-large = { $size }: te groot
preview-zip-more = ...en nog { $count }
preview-zip-deep = Nog meer submappen...

## Spoilers and buttons

preview-spoiler = Spoiler
preview-spoiler-remove = Spoiler verwijderen
preview-spoiler-mark = Markeren als spoiler
preview-crop = Bijsnijden
preview-publish = Publiceren
preview-send = Versturen
preview-done = Klaar
preview-remove = Verwijderen
preview-too-large = Te groot
preview-sending-when-ready = Wordt verstuurd zodra het klaar is

## A folder that couldn't be zipped

preview-zip-name = Archief
preview-zip-folder = map
preview-zip-empty = Map is leeg
preview-zip-nothing = Niets om te zippen
preview-zip-too-deep = Te veel mappen in elkaar (meer dan 128 niveaus)
preview-zip-read-dir-failed = Kan map { $path } niet lezen: { $error }
preview-zip-read-entry-failed = Kan item niet lezen: { $error }
preview-zip-create-failed = Zipbestand maken mislukt: { $error }
preview-zip-add-dir-failed = Map toevoegen mislukt: { $error }
preview-zip-start-file-failed = Bestand toevoegen aan zip mislukt: { $error }
preview-zip-read-file-failed = Kan bestand { $path } niet lezen: { $error }
preview-zip-write-failed = Schrijven naar zip mislukt: { $error }
preview-zip-finish-failed = Zipbestand afronden mislukt: { $error }
