### La previsualització del fitxer abans d’enviar-lo: compressió, metadades i una carpeta enviada com a .zip.

## Comprimir

preview-compressing-percent = Comprimint... { $percent }%
preview-compressing = Comprimint...
preview-compress-saving = ~{ $size } ({ $percent }% més petit)
preview-compress-no-savings = Sense un estalvi significatiu
preview-compress-failed = No s’ha pogut comprimir aquest fitxer
preview-compress-image = Comprimeix la imatge
preview-compress-video = Comprimeix el vídeo
preview-keep-metadata = Conserva les metadades
preview-keep-metadata-hint = Inclou ubicació, càmera i data

## Una carpeta, en zip

preview-zip-files = { $size } ({ $files ->
    [one] { $files } fitxer
   *[other] { $files } fitxers
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } fitxer
   *[other] { $files } fitxers
}, { $folders ->
    [one] { $folders } carpeta
   *[other] { $folders } carpetes
})
preview-zip-too-large = { $size } — Massa gran
preview-zip-more = ...i { $count } més
preview-zip-deep = Massa subcarpetes...

## Espòilers i botons

preview-spoiler = Espòiler
preview-spoiler-remove = Treu l’espòiler
preview-spoiler-mark = Marca com a espòiler
preview-crop = Retalla
preview-publish = Publica
preview-send = Envia
preview-done = Fet
preview-remove = Treu
preview-too-large = Massa gran
preview-sending-when-ready = S’enviarà quan estigui a punt

## Una carpeta que no s’ha pogut comprimir en zip

preview-zip-name = Arxiu
preview-zip-folder = carpeta
preview-zip-empty = La carpeta és buida
preview-zip-nothing = No hi ha res per comprimir
preview-zip-too-deep = Massa subcarpetes (>128 nivells)
preview-zip-read-dir-failed = No s’ha pogut llegir la carpeta { $path }: { $error }
preview-zip-read-entry-failed = No s’ha pogut llegir l’entrada: { $error }
preview-zip-create-failed = No s’ha pogut crear el fitxer zip: { $error }
preview-zip-add-dir-failed = No s’ha pogut afegir la carpeta: { $error }
preview-zip-start-file-failed = No s’ha pogut iniciar el fitxer dins del zip: { $error }
preview-zip-read-file-failed = No s’ha pogut llegir el fitxer { $path }: { $error }
preview-zip-write-failed = No s’ha pogut escriure al zip: { $error }
preview-zip-finish-failed = No s’ha pogut finalitzar el zip: { $error }
