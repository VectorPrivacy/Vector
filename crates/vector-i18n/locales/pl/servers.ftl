### pl: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector nie mógł niedawno połączyć się z tym serwerem. Przesyłanie jest kierowane gdzie indziej, dopóki nie odpowie.
server-notice-maxed = Limit na tym serwerze został wykorzystany. Przesyłanie jest kierowane gdzie indziej, dopóki się nie zwolni.
server-notice-no-access = Ten serwer nie przyjmie przesyłania z twojego konta.
server-notice-disabled = Wyłączony — przesyłanie nie jest tu kierowane.
server-remove = Usuń
server-add-failed = Nie udało się dodać serwera
server-disable = Wyłącz
server-enable = Włącz
server-latency = Opóźnienie
server-upload = Przesyłanie
server-best = Najlepszy
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } przesłanie
    [few] { $count } przesłania
    [many] { $count } przesłań
   *[other] { $count } przesłania
}
server-speed-of-last = { $count ->
    [one] Prędkość ostatniego przesłania
    [few] Prędkość ostatnich { $count } przesłań
    [many] Prędkość ostatnich { $count } przesłań
   *[other] Prędkość ostatnich { $count } przesłań
}
server-meter-of = z { $size }
server-accepts-up-to = Przyjmuje pliki do { $size }.
server-no-access = Brak dostępu
server-member = Członek
server-your-plan = Twój plan
server-per-file = na plik
server-storage = Miejsce
server-files = { $count ->
    [one] { $count } plik
    [few] { $count } pliki
    [many] { $count } plików
   *[other] { $count } pliku
}
server-today = Dziś
server-resets = zeruje się o 00:00 UTC
server-caps-title = Czego się nauczyliśmy
server-caps-blurb = Ten serwer nie mówi, co przyjmuje, więc Vector uczy się podczas wysyłania: największy plik każdego typu, który przyjął, i typy, które odrzucił. Przesyłanie jest automatycznie kierowane na najlepiej dopasowany serwer.
server-caps-loading = Wczytywanie…
server-caps-error = Nie udało się wczytać danych o możliwościach.
server-caps-none = Brak danych o możliwościach. Vector uczy się limitów typów i rozmiarów plików każdego serwera, gdy wysyłasz pliki.
server-caps-accepts = Przyjmuje
server-caps-limited = Z limitem rozmiaru
server-caps-rejects = Odrzuca
server-cap-encrypted = Szyfrowane
    .tip = Sprawdzone na zaszyfrowanych danych czatu
server-cap-public = Publiczne
    .tip = Sprawdzone na publicznych przesłaniach (awatar, baner itp.)
server-cap-max = maks. { $size }
server-cap-rejects-from = odrzuca ≥ { $size }

## Why a media server couldn't be added or changed

server-exists = Serwer już istnieje
server-not-found = Nie znaleziono serwera
server-is-default = Nie można dodać serwera domyślnego jako własnego
