### es: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Comprimiendo... { $percent }%
preview-compressing = Comprimiendo...
preview-compress-saving = ~{ $size } ({ $percent }% menos)
preview-compress-no-savings = Sin ahorro significativo
preview-compress-failed = No se pudo comprimir este archivo
preview-compress-image = Comprimir imagen
preview-compress-video = Comprimir vídeo
preview-keep-metadata = Conservar metadatos
preview-keep-metadata-hint = Incluye ubicación, cámara y fecha

preview-zip-files = { $size } ({ $files ->
    [one] { $files } archivo
    [many] { $files } de archivos
   *[other] { $files } archivos
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } archivo
    [many] { $files } de archivos
   *[other] { $files } archivos
}, { $folders ->
    [one] { $folders } carpeta
    [many] { $folders } de carpetas
   *[other] { $folders } carpetas
})
preview-zip-too-large = { $size } — Demasiado grande
preview-zip-more = ...y { $count } más
preview-zip-deep = Anidado en exceso...

preview-spoiler = Spoiler
preview-spoiler-remove = Quitar spoiler
preview-spoiler-mark = Marcar como spoiler
preview-crop = Recortar
preview-publish = Publicar
preview-send = Enviar
preview-done = Listo
preview-remove = Quitar
preview-too-large = Demasiado grande
preview-sending-when-ready = Se enviará cuando esté listo

preview-zip-name = Archivo
preview-zip-folder = carpeta
preview-zip-empty = El directorio está vacío
preview-zip-nothing = Nada que comprimir
preview-zip-too-deep = Directorios anidados en exceso (>128 niveles)
preview-zip-read-dir-failed = No se pudo leer el directorio { $path }: { $error }
preview-zip-read-entry-failed = No se pudo leer la entrada: { $error }
preview-zip-create-failed = No se pudo crear el archivo zip: { $error }
preview-zip-add-dir-failed = No se pudo añadir el directorio: { $error }
preview-zip-start-file-failed = No se pudo iniciar el archivo en el zip: { $error }
preview-zip-read-file-failed = No se pudo leer el archivo { $path }: { $error }
preview-zip-write-failed = No se pudo escribir en el zip: { $error }
preview-zip-finish-failed = No se pudo finalizar el zip: { $error }
