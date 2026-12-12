### fr: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Compression... { $percent }%
preview-compressing = Compression...
preview-compress-saving = ~{ $size } ({ $percent }% plus léger)
preview-compress-no-savings = Gain négligeable
preview-compress-failed = Impossible de compresser ce fichier
preview-compress-image = Compresser l’image
preview-compress-video = Compresser la vidéo
preview-keep-metadata = Conserver les métadonnées
preview-keep-metadata-hint = Inclut la position, l’appareil photo et la date

preview-zip-files = { $size } ({ $files ->
    [one] { $files } fichier
    [many] { $files } de fichiers
   *[other] { $files } fichiers
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } fichier
    [many] { $files } de fichiers
   *[other] { $files } fichiers
}, { $folders ->
    [one] { $folders } dossier
    [many] { $folders } de dossiers
   *[other] { $folders } dossiers
})
preview-zip-too-large = { $size } — Trop volumineux
preview-zip-more = ...et { $count } de plus
preview-zip-deep = Imbrication profonde...

preview-spoiler = Divulgâcheur
preview-spoiler-remove = Retirer le divulgâcheur
preview-spoiler-mark = Marquer comme divulgâcheur
preview-crop = Recadrer
preview-publish = Publier
preview-send = Envoyer
preview-done = Terminé
preview-remove = Retirer
preview-too-large = Trop volumineux
preview-sending-when-ready = Envoi dès que prêt

preview-zip-name = Archive
preview-zip-folder = dossier
preview-zip-empty = Le dossier est vide
preview-zip-nothing = Rien à compresser
preview-zip-too-deep = Imbrication des dossiers trop profonde (>128 niveaux)
preview-zip-read-dir-failed = Échec de la lecture du dossier { $path } : { $error }
preview-zip-read-entry-failed = Échec de la lecture de l’entrée : { $error }
preview-zip-create-failed = Échec de la création du fichier zip : { $error }
preview-zip-add-dir-failed = Échec de l’ajout du dossier : { $error }
preview-zip-start-file-failed = Échec du démarrage du fichier dans le zip : { $error }
preview-zip-read-file-failed = Échec de la lecture du fichier { $path } : { $error }
preview-zip-write-failed = Échec de l’écriture dans le zip : { $error }
preview-zip-finish-failed = Échec de la finalisation du zip : { $error }
