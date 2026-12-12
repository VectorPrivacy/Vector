### it: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Compressione... { $percent }%
preview-compressing = Compressione...
preview-compress-saving = ~{ $size } ({ $percent }% in meno)
preview-compress-no-savings = Nessun risparmio significativo
preview-compress-failed = Impossibile comprimere questo file
preview-compress-image = Comprimi immagine
preview-compress-video = Comprimi video
preview-keep-metadata = Mantieni metadati
preview-keep-metadata-hint = Include posizione, fotocamera e data

preview-zip-files = { $size } ({ $files ->
    [one] { $files } file
    [many] { $files } di file
   *[other] { $files } file
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } file
    [many] { $files } di file
   *[other] { $files } file
}, { $folders ->
    [one] { $folders } cartella
    [many] { $folders } di cartelle
   *[other] { $folders } cartelle
})
preview-zip-too-large = { $size } — Troppo grande
preview-zip-more = ...e altri { $count }
preview-zip-deep = Annidamento profondo...

preview-spoiler = Spoiler
preview-spoiler-remove = Rimuovi spoiler
preview-spoiler-mark = Segna come spoiler
preview-crop = Ritaglia
preview-publish = Pubblica
preview-send = Invia
preview-done = Fatto
preview-remove = Rimuovi
preview-too-large = Troppo grande
preview-sending-when-ready = Invio quando è pronto

preview-zip-name = Archivio
preview-zip-folder = cartella
preview-zip-empty = La cartella è vuota
preview-zip-nothing = Niente da comprimere
preview-zip-too-deep = Annidamento delle cartelle troppo profondo (>128 livelli)
preview-zip-read-dir-failed = Impossibile leggere la cartella { $path }: { $error }
preview-zip-read-entry-failed = Impossibile leggere la voce: { $error }
preview-zip-create-failed = Impossibile creare il file zip: { $error }
preview-zip-add-dir-failed = Impossibile aggiungere la cartella: { $error }
preview-zip-start-file-failed = Impossibile avviare il file nello zip: { $error }
preview-zip-read-file-failed = Impossibile leggere il file { $path }: { $error }
preview-zip-write-failed = Impossibile scrivere nello zip: { $error }
preview-zip-finish-failed = Impossibile finalizzare lo zip: { $error }
