### tl: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Kino-compress... { $percent }%
preview-compressing = Kino-compress...
preview-compress-saving = ~{ $size } ({ $percent }% na mas maliit)
preview-compress-no-savings = Walang malaking natipid
preview-compress-failed = Hindi ma-compress ang file na ito
preview-compress-image = I-compress ang Larawan
preview-compress-video = I-compress ang Video
preview-keep-metadata = Panatilihin ang Metadata
preview-keep-metadata-hint = Kasama ang lokasyon, camera at petsa

preview-zip-files = { $size } ({ $files ->
    [one] { $files } file
   *[other] { $files } mga file
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } file
   *[other] { $files } mga file
}, { $folders ->
    [one] { $folders } folder
   *[other] { $folders } mga folder
})
preview-zip-too-large = { $size } — Masyadong Malaki
preview-zip-more = ...at { $count } pa
preview-zip-deep = Masyadong malalim ang pagkaka-nest...

preview-spoiler = Spoiler
preview-spoiler-remove = Alisin ang spoiler
preview-spoiler-mark = Markahan bilang spoiler
preview-crop = I-crop
preview-publish = I-publish
preview-send = Ipadala
preview-done = Tapos na
preview-remove = Alisin
preview-too-large = Masyadong Malaki
preview-sending-when-ready = Ipapadala kapag handa na

preview-zip-name = Archive
preview-zip-folder = folder
preview-zip-empty = Walang laman ang directory
preview-zip-nothing = Walang i-zip
preview-zip-too-deep = Masyadong malalim ang nesting ng directory (>128 level)
preview-zip-read-dir-failed = Hindi nabasa ang directory { $path }: { $error }
preview-zip-read-entry-failed = Hindi nabasa ang entry: { $error }
preview-zip-create-failed = Hindi nagawa ang zip file: { $error }
preview-zip-add-dir-failed = Hindi naidagdag ang directory: { $error }
preview-zip-start-file-failed = Hindi masimulan ang file sa zip: { $error }
preview-zip-read-file-failed = Hindi nabasa ang file { $path }: { $error }
preview-zip-write-failed = Hindi makasulat sa zip: { $error }
preview-zip-finish-failed = Hindi natapos ang zip: { $error }
