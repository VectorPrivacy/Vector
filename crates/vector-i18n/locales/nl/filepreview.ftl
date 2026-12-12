### nl: machine-drafted, awaiting review by native speakers.

## Compressing

preview-compressing-percent = Comprimeren... { $percent }%
preview-compressing = Comprimeren...
preview-compress-saving = ~{ $size } ({ $percent }% kleiner)
preview-compress-no-savings = Geen significante besparing
preview-compress-failed = Kon dit bestand niet comprimeren
preview-compress-image = Afbeelding comprimeren
preview-compress-video = Video comprimeren
preview-keep-metadata = Metadata behouden
preview-keep-metadata-hint = Bevat locatie, camera en datum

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
preview-zip-too-large = { $size } — Te groot
preview-zip-more = ...en { $count } meer
preview-zip-deep = Diep genest...

## Spoilers and buttons

preview-spoiler = Spoiler
preview-spoiler-remove = Spoiler verwijderen
preview-spoiler-mark = Markeren als spoiler
preview-crop = Bijsnijden
preview-publish = Publiceren
preview-send = Verzenden
preview-done = Klaar
preview-remove = Verwijderen
preview-too-large = Te groot
preview-sending-when-ready = Verzenden zodra het klaar is

## A folder that couldn't be zipped

preview-zip-name = Archief
preview-zip-folder = map
preview-zip-empty = Map is leeg
preview-zip-nothing = Niets om te zippen
preview-zip-too-deep = Map te diep genest (>128 niveaus)
preview-zip-read-dir-failed = Kon map { $path } niet lezen: { $error }
preview-zip-read-entry-failed = Kon item niet lezen: { $error }
preview-zip-create-failed = Kon zipbestand niet maken: { $error }
preview-zip-add-dir-failed = Kon map niet toevoegen: { $error }
preview-zip-start-file-failed = Kon bestand in zip niet starten: { $error }
preview-zip-read-file-failed = Kon bestand { $path } niet lezen: { $error }
preview-zip-write-failed = Kon niet naar zip schrijven: { $error }
preview-zip-finish-failed = Kon zip niet afronden: { $error }
