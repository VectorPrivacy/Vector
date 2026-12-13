### Pretpregled datoteke prije slanja: kompresija, metapodaci i mapa poslana kao .zip.

## Kompresija

preview-compressing-percent = Kompresija... { $percent }%
preview-compressing = Kompresija...
preview-compress-saving = ~{ $size } ({ $percent }% manje)
preview-compress-no-savings = Nema značajne uštede
preview-compress-failed = Ova se datoteka nije mogla komprimirati
preview-compress-image = Komprimiraj sliku
preview-compress-video = Komprimiraj video
preview-keep-metadata = Zadrži metapodatke
preview-keep-metadata-hint = Uključuje lokaciju, kameru i datum

## Mapa, zipana

preview-zip-files = { $size } ({ $files ->
    [one] { $files } datoteka
    [few] { $files } datoteke
   *[other] { $files } datoteka
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } datoteka
    [few] { $files } datoteke
   *[other] { $files } datoteka
}, { $folders ->
    [one] { $folders } mapa
    [few] { $folders } mape
   *[other] { $folders } mapa
})
preview-zip-too-large = { $size } — Prevelika
preview-zip-more = ...i još { $count }
preview-zip-deep = Duboko ugniježđeno...

## Spoileri i gumbi

preview-spoiler = Spoiler
preview-spoiler-remove = Ukloni spoiler
preview-spoiler-mark = Označi kao spoiler
preview-crop = Obreži
preview-publish = Objavi
preview-send = Pošalji
preview-done = Gotovo
preview-remove = Ukloni
preview-too-large = Prevelika
preview-sending-when-ready = Šalje se kad bude spremno

## Mapa koja se nije mogla zipati

preview-zip-name = Arhiva
preview-zip-folder = mapa
preview-zip-empty = Direktorij je prazan
preview-zip-nothing = Nema se što zipati
preview-zip-too-deep = Ugniježđenje direktorija je preduboko (>128 razina)
preview-zip-read-dir-failed = Čitanje direktorija { $path } nije uspjelo: { $error }
preview-zip-read-entry-failed = Čitanje stavke nije uspjelo: { $error }
preview-zip-create-failed = Izrada zip datoteke nije uspjela: { $error }
preview-zip-add-dir-failed = Dodavanje direktorija nije uspjelo: { $error }
preview-zip-start-file-failed = Pokretanje datoteke u zipu nije uspjelo: { $error }
preview-zip-read-file-failed = Čitanje datoteke { $path } nije uspjelo: { $error }
preview-zip-write-failed = Pisanje u zip nije uspjelo: { $error }
preview-zip-finish-failed = Dovršavanje zipa nije uspjelo: { $error }
