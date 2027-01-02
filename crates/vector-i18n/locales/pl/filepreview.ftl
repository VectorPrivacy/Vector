### pl: machine-drafted, awaiting review by native speakers.

preview-compressing-percent = Kompresowanie... { $percent }%
preview-compressing = Kompresowanie...
preview-compress-saving = ~{ $size } (mniej o { $percent }%)
preview-compress-no-savings = Brak istotnych oszczędności
preview-compress-failed = Nie udało się skompresować tego pliku
preview-compress-image = Kompresuj obraz
preview-compress-video = Kompresuj wideo
preview-keep-metadata = Zachowaj metadane
preview-keep-metadata-hint = Zawierają lokalizację, aparat i datę

preview-zip-files = { $size } ({ $files ->
    [one] { $files } plik
    [few] { $files } pliki
    [many] { $files } plików
   *[other] { $files } pliku
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } plik
    [few] { $files } pliki
    [many] { $files } plików
   *[other] { $files } pliku
}, { $folders ->
    [one] { $folders } folder
    [few] { $folders } foldery
    [many] { $folders } folderów
   *[other] { $folders } folderu
})
preview-zip-too-large = { $size } — za duży
preview-zip-more = ...i { $count } więcej
preview-zip-deep = Głęboko zagnieżdżone...

preview-spoiler = Spoiler
preview-spoiler-remove = Usuń spoiler
preview-spoiler-mark = Oznacz jako spoiler
preview-crop = Przytnij
preview-publish = Opublikuj
preview-send = Wyślij
preview-done = Gotowe
preview-remove = Usuń
preview-too-large = Za duży
preview-sending-when-ready = Wyślemy, gdy będzie gotowy

preview-zip-name = Archiwum
preview-zip-folder = folder
preview-zip-empty = Katalog jest pusty
preview-zip-nothing = Nie ma nic do spakowania
preview-zip-too-deep = Zbyt głębokie zagnieżdżenie katalogów (>128 poziomów)
preview-zip-read-dir-failed = Nie udało się odczytać katalogu { $path }: { $error }
preview-zip-read-entry-failed = Nie udało się odczytać wpisu: { $error }
preview-zip-create-failed = Nie udało się utworzyć pliku zip: { $error }
preview-zip-add-dir-failed = Nie udało się dodać katalogu: { $error }
preview-zip-start-file-failed = Nie udało się rozpocząć pliku w zipie: { $error }
preview-zip-read-file-failed = Nie udało się odczytać pliku { $path }: { $error }
preview-zip-write-failed = Nie udało się zapisać do zipa: { $error }
preview-zip-finish-failed = Nie udało się sfinalizować zipa: { $error }
