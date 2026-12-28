### pl: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = Przesyłanie utknęło: { $server } nie przyjmuje danych od { $seconds } s (wysłano { $sent } z { $total } bajtów)
core-upload-stalled-received-all-bytes = Przesyłanie utknęło: { $server } odebrał wszystkie { $total } bajtów, ale nie odpowiedział w ciągu { $seconds } s
core-upload-request-failed = Żądanie przesłania nie powiodło się: { $error }
core-upload-no-upload-attempts-were = Nie podjęto żadnej próby przesłania
core-upload-accepted-upload-but-blob = { $server } przyjął plik, ale nie można go pobrać
core-upload-no-media-server-configured = Nie skonfigurowano serwera multimediów.
core-upload-accept-files = { $host } nie przyjmuje plików typu { $kind }.
core-upload-refused-files-before = { $host } wcześniej odrzucił pliki o rozmiarze { $size }.
core-upload-today-upload-allowance-used = Dzisiejszy limit przesyłania { $limit } na { $host } został wyczerpany (przesłano dotąd { $used }). Limit odnawia się o północy UTC.
core-upload-today-s-upload-allowance-on-is = Dzisiejszy limit przesyłania na { $host } został wyczerpany. Limit odnawia się o północy UTC.
core-upload-storage-full-delete-some = Twoje miejsce na { $host } jest pełne ({ $used } z { $limit }). Usuń tam część plików lub użyj innego serwera.
core-upload-storage-full = Twoje miejsce na { $host } jest pełne.
core-upload-allows-files-up-account = { $host } dopuszcza pliki do { $limit } dla twojego konta.
core-upload-accept-file-large = { $host } nie przyjmie tak dużego pliku.
core-upload-accept-kind-file = { $host } nie przyjmuje tego typu plików.
core-upload-only-takes-uploads-from = { $host } przyjmuje pliki tylko z kont Vector, które rozpoznaje. { $detail }
core-upload-rate-limiting-try-again = { $host } ogranicza liczbę żądań; spróbuj ponownie za { $seconds } s.
core-upload-is-rate-limiting-you-try-again = { $host } ogranicza liczbę żądań; spróbuj ponownie za chwilę.
core-upload-out-space = { $host } nie ma już miejsca.
core-upload-blocked-file = { $host } zablokował ten plik.
core-upload-vector-checking-time-relays = Vector sprawdza czas na twoich przekaźnikach; spróbuj ponownie za chwilę.
core-upload-turn-decentralised-clock-settings = Włącz Zdecentralizowany zegar w Ustawieniach lub ustaw zegar urządzenia na automatyczną aktualizację.
core-upload-rejected-upload-signature-timestamp = { $host } odrzucił znacznik czasu podpisu przesyłania — zegar tego urządzenia może być błędny.
core-upload-rejected-upload-authorization = { $host } odrzucił autoryzację przesyłania ({ $detail }).
core-upload-hit-internal-error = { $host } napotkał błąd wewnętrzny.
core-upload-refused-vector-upload-signature = { $host } odrzucił podpis przesyłania Vector ({ $detail }).
core-upload-having-trouble-http = { $host } ma problemy (HTTP { $status }).
core-upload-request-failed-short = Żądanie przesłania nie powiodło się
core-upload-cancelled = Przesyłanie anulowane
core-upload-stalled = Przesyłanie utknęło
core-upload-stopped-accepting-file-mid = { $host } przestał przyjmować plik w trakcie przesyłania.
core-upload-could-not-reached = Nie można połączyć się z { $host }.
core-upload-altered-file-instead-storing = { $host } zmienił plik zamiast go zapisać.
core-upload-no-media-server-is-configured-add = Nie skonfigurowano serwera multimediów. Dodaj go w Ustawienia → Sieć.
core-upload-no-media-server-accepted = Żaden serwer multimediów nie przyjął pliku:
core-upload-i2p-only-media-servers = Tryb tylko I2P jest włączony, więc serwery multimediów są wyłączone.
core-upload-take-uploads-from-account = { $host } nie przyjmie plików z tego konta.
core-upload-allows-files-up = { $host } dopuszcza pliki do { $bytes }.
core-upload-invalid-server-url = Nieprawidłowy adres serwera: { $error }
core-upload-clock-slow = { $host } wskazuje, że zegar tego urządzenia spóźnia się o około { $span }. { $hint }
core-upload-clock-fast = { $host } wskazuje, że zegar tego urządzenia śpieszy się o około { $span }. { $hint }
core-span-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekundy
    [many] { $count } sekund
   *[other] { $count } sekundy
}
core-span-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minuty
    [many] { $count } minut
   *[other] { $count } minuty
}
core-span-hours = { $count ->
    [one] { $count } godzina
    [few] { $count } godziny
    [many] { $count } godzin
   *[other] { $count } godziny
}
core-span-days = { $count ->
    [one] { $count } dzień
    [few] { $count } dni
    [many] { $count } dni
   *[other] { $count } dnia
}

## Adding a media server.

core-media-server-url-cannot-empty = Adres URL nie może być pusty
core-media-server-url-must-use-https = Adres URL musi zaczynać się od https:// lub http://
core-media-server-url-must-include-host = Adres URL musi zawierać host
core-media-server-invalid-url = Nieprawidłowy adres URL: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = Ta wiadomość osiągnęła limit reakcji
core-reaction-used-all-new-reactions = Wykorzystano wszystkie nowe reakcje na tej wiadomości

## One-to-one calls.

core-call-calls-not-available = Połączenia są niedostępne
core-call-voice-available-platform-yet = Połączenia głosowe nie są jeszcze dostępne na tej platformie
core-call-not-available-platform = Niedostępne na tej platformie
core-call-not-valid-npub = To nie jest prawidłowy npub
core-call-leave-voice-channel-first = Najpierw opuść kanał głosowy
core-call-already-call = Trwa już połączenie
core-call-no-incoming-call-accept = Brak połączenia przychodzącego do odebrania
core-call-no-call = Brak połączenia
core-call-they-cannot-receive-video = Ta osoba nie może odbierać wideo
core-call-their-vector-cannot-play = Vector rozmówcy nie może odtworzyć twojego obrazu. Nowsza wersja to potrafi.
core-call-screen-recording-off-vector = Nagrywanie ekranu jest wyłączone dla Vector w Ustawieniach systemu

## Voice channels in a community.

core-voice-not-call = Nie jesteś w tym połączeniu
core-voice-unavailable = Połączenie głosowe niedostępne: { $error }
core-voice-end-call-first = Najpierw zakończ swoje połączenie
core-voice-channel = To nie jest kanał głosowy
core-voice-channel-key-hasn-arrived = Klucz tego kanału jeszcze nie dotarł
core-voice-connect-channel = Nie możesz połączyć się z tym kanałem
core-voice-share-video-channel = Nie możesz udostępniać wideo na tym kanale
core-voice-not-in-that-call = Nie jesteś w tym połączeniu
core-voice-moderator-muted-call = Moderator wyciszył cię w tym połączeniu
core-voice-moderator-deafened-call = Moderator wyłączył ci dźwięk w tym połączeniu
core-voice-video-ready-call-yet = Wideo nie jest jeszcze gotowe w tym połączeniu
core-voice-they-share-video-here = Ta osoba nie może tu udostępniać wideo
core-voice-no-such-channel = Nie ma takiego kanału

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = { $count ->
    [one] { $count } trafienie
    [few] { $count } trafienia
    [many] { $count } trafień
   *[other] { $count } trafienia
} w jednej wiadomości
core-preset-window = { $count ->
    [one] { $count } trafienie
    [few] { $count } trafienia
    [many] { $count } trafień
   *[other] { $count } trafienia
} w oknie czasowym
core-preset-trips = Uruchamia się przy: { $thresholds }.
core-preset-list-matched-whole-words = { $count ->
    [one] { $count } słowo
    [few] { $count } słowa
    [many] { $count } słów
   *[other] { $count } słowa
} na liście, dopasowywane jako całe słowa, chyba że otoczysz je znakami *.
core-preset-link-domains = Domeny linków
core-preset-blocked-subdomains-included = Zablokowane domeny: { $count }, wraz z subdomenami.
core-preset-same-message-repeated = Powtarzana ta sama wiadomość
core-preset-one-account-posting-same = Jedno konto wielokrotnie publikuje to samo w ciągu { $minutes ->
    [one] { $minutes } minuty
    [few] { $minutes } minut
    [many] { $minutes } minut
   *[other] { $minutes } minuty
}. Wielkość liter, interpunkcja i cyfry są ignorowane, więc ich zmiana nie pomaga.
core-preset-one-account-posting-the-same-thing = Jedno konto wielokrotnie publikuje to samo. Wielkość liter, interpunkcja i cyfry są ignorowane, więc ich zmiana nie pomaga.
core-preset-posting-too-fast = Zbyt szybkie pisanie
core-preset-one-account-messages-counted = Wiadomości jednego konta liczone w dowolnym przedziale { $seconds ->
    [one] { $seconds } sekundy
    [few] { $seconds } sekund
    [many] { $seconds } sekund
   *[other] { $seconds } sekundy
}, bez względu na treść.
core-preset-mass-tagging = Masowe oznaczanie
core-preset-how-many-distinct-people = Ile RÓŻNYCH osób wymienia jedna wiadomość. Wielokrotne oznaczenie tej samej osoby liczy się raz.
core-preset-many-accounts-one-line = Wiele kont, jedna linijka
core-preset-more-separate-accounts-posting = { $count } lub więcej oddzielnych kont publikuje tę samą linijkę w tym samym czasie. Tak wygląda rajd.
core-preset-join-flood = Zalew dołączeń
core-preset-more-joins-within-minutes = { $count } lub więcej dołączeń w ciągu { $minutes ->
    [one] { $minutes } minuty
    [few] { $minutes } minut
    [many] { $minutes } minut
   *[other] { $minutes } minuty
}.
core-preset-new-account = Nowe konto
core-preset-joined-less-than-hours = Dołączenie mniej niż { $hours ->
    [one] { $hours } godzinę
    [few] { $hours } godziny
    [many] { $hours } godzin
   *[other] { $hours } godziny
} temu.
core-preset-barely-posted = Prawie nic nie pisze
core-preset-posted-most = Opublikowano najwyżej { $count ->
    [one] { $count } wiadomość
    [few] { $count } wiadomości
    [many] { $count } wiadomości
   *[other] { $count } wiadomości
}.
core-preset-someone-posts-word-from = Ktoś publikuje słowo z twojej listy.
core-preset-words-catch = Słowa do wychwycenia
core-preset-one-per-line-use = Jedno w wierszu. Użyj *słowo*, aby dopasować wewnątrz dłuższych słów.
core-preset-someone-posts-link-domain = Ktoś publikuje link do domeny z twojej listy.
core-preset-domains-block = Domeny do zablokowania
core-preset-one-per-line-matches = Jedna w wierszu. Dopasowuje domenę i jej subdomeny.
core-preset-one-account-posting-same-thing-over-over = Jedno konto wielokrotnie publikuje to samo w ciągu pół godziny. Wielkość liter, interpunkcja i cyfry są ignorowane, więc ich zmiana nie pomaga.
core-preset-one-message-naming-crowd = Jedna wiadomość wymieniająca tłum. Liczy się różne osoby, więc dwadzieścia pingów do jednej osoby to jedna osoba — irytujące, ale to nie rajd.
core-preset-one-account-posting-faster = Jedno konto pisze szybciej, niż człowiek jest w stanie pisać, bez względu na treść. Wychwytuje spamera, który zmienia tekst na tyle, by za każdym razem wyglądał inaczej.
core-preset-over-how-many-seconds = W ciągu ilu sekund
core-preset-span-counts-within-10 = Przedział, w którym liczy. 10 wychwytuje serię; 60 wychwytuje długotrwały zalew.
core-preset-separate-accounts-posting-same = Oddzielne konta publikują tę samą linijkę w tym samym czasie. Tak wygląda rajd.
core-preset-vector-defaults = Ustawienia domyślne Vector
core-preset-raid-detection-running-here = Wykrywanie rajdów, już tu działa. Otwórz, aby przeczytać każdą regułę, lub zapisz własną wersję.
core-preset-swarm-fresh-accounts-posting = Rój świeżych kont publikujących jedną linijkę
core-preset-built-anti-raid-policy = Wbudowana polityka antyrajdowa: wykrywa rajdy z wyprzedzeniem i alarmuje cię listą podejrzanych do szybkiej obsługi.
core-preset-what-these-rules-do = Co robią te reguły
core-preset-every-rule-runs-here = Każda reguła, która tu działa, po kolei.
core-preset-how-much-takes-trip = Ile potrzeba, aby uruchomić regułę, i jak pewny jest wynik.
core-preset-scam-links = Linki oszustw
core-preset-blocks-link-shorteners-redirectors = Blokuje skracacze linków i przekierowania, za którymi chowają się oszustwa.
core-preset-claim-airdrop-bit-ly = Odbierz swój airdrop na bit.ly/…
core-preset-only-catches-shorteners-bundled = Wychwytuje tylko skracacze z wbudowanej listy oraz każdą dodaną domenę.
core-preset-also-block-these-domains = Blokuj także te domeny
core-preset-one-per-line-bundled = Jedna w wierszu. Wbudowana lista skracaczy jest zawsze uwzględniona.
core-preset-never-flag-these-domains = Nigdy nie oznaczaj tych domen
core-preset-own-links-docs-anything = Twoje własne linki, dokumenty, wszystko, czemu ufasz.
core-preset-no-spam = Bez spamu
core-preset-same-message-over-over = Ta sama wiadomość raz za razem, z jednego konta lub z wielu.
core-preset-same-pitch-twelve-times = Ta sama oferta, dwanaście razy
core-preset-counts-shapes-not-words = Liczy kształty, nie słowa: zmiana wielkości liter, interpunkcji lub cyfr nie pomoże spamerowi.
core-preset-word-filter = Filtr słów
core-preset-any-list-words-choose = Dowolna lista słów, z wyjątkami dla poszczególnych kanałów.
core-preset-spoilers-slurs-scam-phrase = Spoilery, obelgi lub fraza oszustwa
core-preset-whole-words-default-filtering = Domyślnie całe słowa, więc filtrowanie „art” nie dotknie „start”.
core-preset-allowed-these-channels = Dozwolone na tych kanałach
core-preset-filter-ignores-these-channels = Filtr całkowicie pomija te kanały.
core-preset-mass-tagging-name = Masowe oznaczanie
core-preset-one-message-names-crowd = Jedna wiadomość wymieniająca tłum, a nie jedną osobę.
core-preset-post-tagging-twelve-people = Wpis oznaczający dwanaście osób naraz
core-preset-counts-distinct-people-per = Liczy różne osoby w wiadomości: dwudziestokrotne pingowanie jednej osoby liczy się jako jedna, bo tak jest.
core-preset-announcement-channels-where-tagging = Kanały ogłoszeń, gdzie oznaczanie wszystkich jest celem.
core-preset-rate-limit = Limit szybkości
core-preset-too-many-messages-too = Zbyt wiele wiadomości zbyt szybko z jednego konta, bez względu na treść.
core-preset-twelve-messages-ten-seconds = Dwanaście wiadomości w dziesięć sekund
core-preset-counts-messages-not-content = Liczy wiadomości, nie treść: szybko piszący na ruchliwym kanale może go uruchomić, więc obejrzyj podgląd przed włączeniem.
core-preset-start-from-scratch = Zacznij od zera
core-preset-empty-policy-name-add = Pusta polityka. Nazwij ją, dodaj potrzebne reguły, przed uruchomieniem obejrzyj podgląd.
core-preset-whatever-community-actually-needs = Cokolwiek ta społeczność naprawdę potrzebuje
core-preset-policy-no-rules-catches = Polityka bez reguł niczego nie wychwyci, a podgląd ci to powie.
core-preset-policy-name = Nazwa polityki
core-preset-what-will-see-list = To zobaczysz na liście.
core-preset-add-many-like-any = Dodaj ile chcesz. Każda z nich może samodzielnie uznać winę.
core-preset-these-channels-ignored-entirely = Te kanały są całkowicie pomijane.
core-preset-new-policy = Nowa polityka
core-preset-words = Słowa
core-preset-patterns = Wzorce
core-preset-rules = Reguły
core-preset-expressions = { $count ->
    [one] { $count } wyrażenie
    [few] { $count } wyrażenia
    [many] { $count } wyrażeń
   *[other] { $count } wyrażenia
} dopasowywane do każdej wiadomości.
core-preset-hits = { $count ->
    [one] { $count } trafienie
    [few] { $count } trafienia
    [many] { $count } trafień
   *[other] { $count } trafienia
}
core-preset-then = { $first }, następnie { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = Ta sama wiadomość co u { $count ->
    [one] { $count } innego członka
    [few] { $count } innych członków
    [many] { $count } innych członków
   *[other] { $count } innych członków
} — „{ $quoted }”
core-policy-joined-burst = Dołączenie w fali: { $count }
core-policy-barely-posted = Prawie nic nie pisze
core-policy-repeated-one-message-times = Powtórzono jedną wiadomość { $count ->
    [one] raz
    [few] { $count } razy
    [many] { $count } razy
   *[other] { $count } razy
}
core-policy-posted-flagged-link = Opublikowano { $count ->
    [one] { $count } oznaczony link
    [few] { $count } oznaczone linki
    [many] { $count } oznaczonych linków
   *[other] { $count } oznaczonego linku
}
core-policy-posted-flagged-link-s = Opublikowano { $count ->
    [one] { $count } oznaczony link
    [few] { $count } oznaczone linki
    [many] { $count } oznaczonych linków
   *[other] { $count } oznaczonego linku
}: { $domains }
core-policy-used-time = Użyto { $name } { $count ->
    [one] (raz)
    [few] ({ $count } razy)
    [many] ({ $count } razy)
   *[other] ({ $count } razy)
}
core-policy-matched-rule = Pasuje do reguły { $rule }
core-policy-long-standing-member = Wieloletni członek
core-policy-sent-messages = Wysłano { $count ->
    [one] { $count } wiadomość
    [few] { $count } wiadomości
    [many] { $count } wiadomości
   *[other] { $count } wiadomości
} w { $seconds } s

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = Właściciel społeczności
core-raid-holds-role = Ma rolę
core-raid-posted-same-message-other = Ta sama wiadomość co u { $count ->
    [one] { $count } innego członka
    [few] { $count } innych członków
    [many] { $count } innych członków
   *[other] { $count } innych członków
}
core-raid-joined-last-24h = Dołączenie w ciągu ostatnich 24 godz.
core-raid-never-posted = Nigdy nic nie napisano
core-raid-only-message = Tylko { $count ->
    [one] { $count } wiadomość
    [few] { $count } wiadomości
    [many] { $count } wiadomości
   *[other] { $count } wiadomości
}
core-raid-repeats-one-message = Powtarza jedną wiadomość
core-raid-long-standing-active-member = Wieloletni, aktywny członek
core-raid-varied-conversation-history = Zróżnicowana historia rozmów

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = SVG nie jest obsługiwany dla ikon i banerów społeczności
core-community-relay-stopped-answering = Przekaźnik przestał odpowiadać
core-community-still-connecting-wait-moment = { $network } wciąż się łączy. Poczekaj chwilę i spróbuj ponownie.
core-community-none-community-relays-reachable = Żaden z przekaźników tej społeczności nie jest osiągalny przez { $network }.
core-community-no-relay-accepted-event = Żaden przekaźnik nie przyjął zdarzenia
core-community-no-relay-accepted-the-event-within = Żaden przekaźnik nie przyjął zdarzenia w ciągu { $seconds } s
core-community-only-community-staff-hold = Klucz zapisu tej społeczności mają tylko jej administratorzy; poproś administratora o ponowne wysłanie awansu
core-community-already-invite-link-labeled = Masz już link zaproszenia z etykietą „{ $label }”. Wybierz inną etykietę.
core-community-needs-permission = { $action } wymaga uprawnienia { $permission }
core-community-category-needs-name = Kategoria wymaga nazwy
core-community-holds-most-categories = Społeczność może mieć najwyżej { $max } kategorii
core-community-no-room-another-category = Brak miejsca na kolejną kategorię
core-community-no-room-between-those = Brak miejsca między tymi kategoriami
core-community-no-room-between-those-channels = Brak miejsca między tymi kanałami
core-community-category-sets-own-permissions = Ta kategoria ma własne uprawnienia, więc kanał w niej potrzebuje uprawnienia Zarządzanie rolami, aby je zmieniać
core-community-duplicate-private-channel-read = Nie możesz powielić kanału prywatnego, którego nie możesz czytać
core-community-channel-permissions-set-above = Ten kanał ma uprawnienia ustawione ponad twoimi rolami, więc powielić go może tylko ktoś wyżej od ciebie
core-community-channel-made-but-not = Kanał utworzono, ale nie wszystko na niego skopiowano: { $error }
core-community-no-room-order-these = Brak miejsca na uporządkowanie tych elementów
core-community-making-channel-private-needs = Uczynienie kanału prywatnym wymaga, aby społeczność korzystała z nowych ról
core-community-only-edit-private-channel = Możesz edytować tylko kanał prywatny, który możesz czytać
core-community-turn-view-channel-back = Zanim upublicznisz ten kanał, włącz ponownie „Wyświetlanie kanału” dla wszystkich
core-community-channel-public-every-member = Kanał jest publiczny: każdy członek już go czyta
core-community-channel-is-public-every-member-already = Kanał jest publiczny — każdy członek już go czyta
core-community-not-authorized-manage-channel = Brak uprawnień do zarządzania dostępem do tego kanału
core-community-channel-no-permission-less = Kanał nie ma roli dostępu bez uprawnień do przyznania
core-community-channel-public-there-no = Kanał jest publiczny — nie ma dostępu do cofnięcia
core-community-owner-supreme-cannot-removed = Właściciel jest najwyższy i nie można go usunąć
core-community-channel-access-role-not = Rola dostępu tego kanału nie została jeszcze złożona — spróbuj ponownie, gdy płaszczyzna kontrolna ją udostępni
core-community-we-hold-no-key = Nie mamy klucza do tego kanału, więc nie możemy go zmienić
core-community-roster-read-whole-no = Nie udało się wczytać całej listy członków, więc żaden kanał nie został jeszcze zmieniony
core-community-the-roster-couldn-t-be-read = Nie udało się wczytać całej listy członków, więc żaden kanał nie został jeszcze zmieniony; ponowna próba przy następnej obserwacji
core-community-too-many-invite-links = Zbyt wiele linków zaproszeń do synchronizacji: najpierw unieważnij część lub poczekaj, aż wygasną
core-community-private-channel-key-not = Klucz tego kanału prywatnego jeszcze nie dotarł
core-community-copy-invite-list-read = Nie udało się wczytać kopii twojej listy zaproszeń, więc nie zostanie nadpisana: { $error }
core-community-channel-pins-sealed-under = Przypięcia tego kanału są zapieczętowane kluczem, którego nie masz; przypinanie by je skasowało
core-community-channel-already-holds-pins = Ten kanał ma już { $max } przypięć; najpierw odepnij jedno
core-dm-already-holds-pins = Na tym czacie przypięto już maksymalną liczbę wiadomości ({ $max }). Najpierw odepnij jedną.
core-community-message-not-found-device = Nie znaleziono wiadomości w historii tego urządzenia
core-community-message-wrap-no-longer = Opakowanie wiadomości nie jest już udostępniane przez przekaźniki tej społeczności
core-community-message-from-key-epoch = Ta wiadomość pochodzi z epoki klucza, której to urządzenie już nie ma
core-community-message-seal-form-cannot = Pieczęci tej wiadomości nie można przypiąć
core-community-message-proof-did-not = Dowód tej wiadomości nie został zweryfikowany
core-community-message-from-root-epoch = Ta wiadomość pochodzi z epoki głównej, której to urządzenie już nie ma
core-community-no-invite-list-found = Nie znaleziono listy zaproszeń do unieważnienia
core-community-control-plane-read-whole = Nie udało się wczytać całej płaszczyzny kontrolnej
core-community-invite-expired = To zaproszenie wygasło
core-community-invite-link-been-revoked = Ten link zaproszenia został unieważniony
core-community-invite-bundle-not-found = Nie znaleziono pakietu zaproszenia na przekaźnikach
core-community-timed-out-here-until = Masz tu zawieszenie do { $time }
core-community-not-authorized-kick-member = Brak uprawnień do wyrzucenia tego członka
core-community-only-time-out-members = Możesz zawieszać tylko członków poniżej siebie, z uprawnieniem Zawieszanie członków
core-community-nickname-hold-line-breaks = Pseudonim nie może zawierać podziałów wiersza ani znaków sterujących
core-community-nickname-most-characters = Pseudonim może mieć najwyżej { $max } znaków
core-community-change-nickname-here = Nie możesz tu zmienić pseudonimu
core-community-only-change-nicknames-members = Możesz zmieniać pseudonimy tylko członków poniżej siebie, z uprawnieniem Zarządzanie pseudonimami
core-community-do-not-outrank-member = Nie stoisz wyżej od tego członka
core-community-rescuing-stranded-members-requires = Ratowanie członków bez dostępu wymaga uprawnienia do rotacji (właściciel lub uprawnienie Banowanie członków)
core-community-rescue-requires-split-community = Ratowanie wymaga podzielonej społeczności (brak posiadanego control pk)
core-community-dissolved-accepts-no-new = Ta społeczność została rozwiązana — nie przyjmuje nowych działań moderacyjnych
core-community-hide-message-channel = Nie możesz ukryć tej wiadomości na tym kanale
core-community-hide-system-channel = Na tym kanale nie możesz ukrywać wiadomości systemowych
core-community-only-owner-dissolve-community = Tylko właściciel może rozwiązać społeczność
core-community-been-dissolved-cannot-founded = Ta społeczność została rozwiązana; nie można jej założyć ponownie
core-community-founding-requires-ban-permission = Ponowne założenie wymaga uprawnienia Banowanie członków i bycia wyżej od każdego usuniętego członka
core-community-control-plane-too-deep = Płaszczyzna kontrolna społeczności jest teraz zbyt głęboka, by wczytać ją w całości; ponowne założenie wstrzymano, aby żaden członek nie został pominięty.
core-community-do-member = Nie możesz tego zrobić temu członkowi
core-community-move-them-voice-channel = Przenieś go na kanał głosowy
core-community-banned-from-community = Masz bana w tej społeczności
core-community-fragment-would-not-open = Fragment nie chciał się otworzyć i może być najnowszą kopią — odmowa zapisu
core-community-no-relay-we-write = Żaden przekaźnik, na który zapisujemy, nie odpowiedział na odczyt
core-community-hold-fragments-refusing-rewrite = Mamy { $count } z { $total } fragmentów — odmowa nadpisania zestawu, którego nie wczytano w całości
core-community-tombstone-published-but-relays = Znacznik usunięcia (tombstone) opublikowano, ale nie ma go na przekaźnikach
core-community-admin-rights-synced-device = Twoje uprawnienia administratora nie są jeszcze zsynchronizowane na tym urządzeniu — otwórz społeczność ponownie i spróbuj jeszcze raz
core-community-founded-mid-action-epoch = Społeczność została założona ponownie w trakcie działania (epoka { $old } -> { $new }); spróbuj ponownie
core-community-hold-community-staff-write = Nie masz klucza zapisu administratorów tej społeczności, więc nie możesz jeszcze awansować na administratora
core-community-held-staff-write-key = Posiadany klucz zapisu administratorów tej społeczności jest uszkodzony; zsynchronizuj ponownie przed awansem
core-community-only-community-owner-grant = Tylko właściciel społeczności może nadać @admin
core-community-only-community-owner-revoke = Tylko właściciel społeczności może odebrać @admin
core-community-managing-roles-needs-manage = Zarządzanie rolami wymaga uprawnienia Zarządzanie rolami
core-community-role-current-state-could = Nie udało się pobrać bieżącego stanu tej roli; spróbuj ponownie, gdy przekaźniki udostępnią płaszczyznę kontrolną
core-community-holds-most-roles = Społeczność może mieć najwyżej { $max } ról
core-community-there-no-room-beneath = Poniżej twojej roli nie ma miejsca na nową; najpierw zmień kolejność ról
core-community-give-role-permissions-hold = Nie możesz nadać roli uprawnień, których nie masz
core-community-only-edit-roles-beneath = Możesz edytować tylko role poniżej własnej
core-community-role-channel-changed-once = Po utworzeniu nie można zmienić kanału roli
core-community-move-permissions-hold = Nie możesz przenieść „{ $role }”: ma uprawnienia, których nie masz
core-community-still-uses-legacy-roster = Ta społeczność wciąż używa starej listy członków
core-community-roles-read-try-again = Nie udało się wczytać ról społeczności; spróbuj ponownie
core-community-no-room-left-bottom = Brak miejsca na dole; najpierw zmień kolejność ról
core-community-only-move-roles-beneath = Możesz przenosić tylko role poniżej własnej, w miejsce poniżej własnej
core-community-no-room-between-those-roles-move = Brak miejsca między tymi rolami; najpierw przenieś sąsiednią
core-community-moving-there-would-take = Przeniesienie „{ $role }” tam odebrałoby ją członkom, którym nie możesz jej nadać
core-community-only-delete-roles-beneath = Możesz usuwać tylko role poniżej własnej
core-community-give-everyone-permissions-hold = Nie możesz nadać wszystkim uprawnień, których nie masz
core-community-only-channel-permissions-set = Dla pojedynczego kanału można ustawić tylko uprawnienia kanału
core-community-no-such-channel-category = Nie ma takiego kanału ani kategorii
core-community-owner-holds-every-permission = Właściciel ma wszystkie uprawnienia wszędzie
core-community-only-set-permissions-hold = Możesz ustawiać tylko uprawnienia, które masz, dla ról i członków poniżej siebie
core-community-syncing-swaps-permissions-set = Synchronizacja zamienia uprawnienia, których nie możesz ustawić; poproś kogoś, kto może
core-community-change-who-see-private = Nie możesz zmienić, kto widzi ten kanał prywatny: sam nie masz do niego dostępu.
core-community-device-hold-channel-key = To urządzenie nie ma klucza tego kanału
core-community-active-signer-account = Aktywna aplikacja podpisująca nie jest tym kontem
core-community-roster-read-whole-no-key-delivered = Nie udało się wczytać całej listy członków; nie dostarczono klucza
core-community-only-owner-moves-community = Tylko właściciel może przenieść społeczność na nowe role
core-community-already-uses-new-roles = Ta społeczność już używa nowych ról
core-community-moves-new-roles-most = Społeczność można przenieść na nowe role, mając najwyżej { $max } kanałów
core-community-too-many-roles-carry = Zbyt wiele ról do przeniesienia
core-community-the-control-plane-couldn-t-be = Nie udało się wczytać całej płaszczyzny kontrolnej; nic nie zmieniono
core-community-member-holds-permissions-their = Ten członek ma uprawnienia, których ty nie masz, więc jego decyzji nie można zachować; poproś kogoś, kto je ma
core-community-member-decided-more-than = Ten członek podjął więcej decyzji, niż zmieści jeden rekord; nic nie zmieniono
core-community-member-earlier-record-being = Wcześniejszy rekord tego członka nie jest udostępniany; nic nie zmieniono, spróbuj ponownie za chwilę
core-community-only-owner-sets-owner = Tylko właściciel ustawia role właściciela
core-community-owner-holds-roles-only = Właściciel ma role tylko w nowych rolach
core-community-only-change-roles-members = Możesz zmieniać role tylko członków poniżej siebie
core-community-grant-beneath-own-role = Nie możesz nadać „{ $role }”: nie jest poniżej twojej roli
core-community-remove-beneath-own-role = Nie możesz odebrać „{ $role }”: nie jest poniżej twojej roli
core-community-member-holds-most-roles = Członek może mieć najwyżej { $max } ról
core-community-give-opens-access-someone = Nie możesz nadać: { $what }. Otwiera to dostęp do: { $channels }, do czego nie masz dostępu. Musi to zrobić ktoś z dostępem albo najpierw uzyskaj dostęp.
core-community-member-current-grant-could = Nie udało się pobrać bieżącego nadania tego członka; spróbuj ponownie, gdy przekaźniki udostępnią płaszczyznę kontrolną
core-community-editing-banlist-needs-ban = Edycja listy banów wymaga uprawnienia Banowanie członków
core-community-you-do-not-outrank-a-member = Nie stoisz wyżej od członka, którego dotyczy ten ban
core-community-private-channel-details-sealed = Szczegóły tego kanału prywatnego są zapieczętowane kluczem, którego to urządzenie nie ma
core-community-history-read-full-try = Nie udało się wczytać pełnej historii tej społeczności; spróbuj ponownie za chwilę

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } nie jest adresem przekaźnika
core-move-community-needs-least-one = Społeczność wymaga co najmniej jednego przekaźnika
core-move-community-lists-most-relays = Społeczność może wymieniać najwyżej { $max } przekaźników
core-move-answer = { $relay } nie odpowiedział
core-move-account-changed-during-move = Konto zmieniło się w trakcie przenoszenia
core-move-accept-which-concord-community = { $relay } nie przyjmuje: { $what }, czego wymaga społeczność Concord, więc nic nie zmieniono. Odpowiedź: { $error }
core-move-rate-limiting-check-relay = Ograniczał liczbę żądań sprawdzenia, a przekaźnik, który pod obciążeniem gubi to, co przyjął, straciłby wpisy tej społeczności w godzinach szczytu.
core-move-said-saved-test-but = { $relay } twierdzi, że zapisał testowe { $what }, ale nie udostępnia go z powrotem, więc nic nie zmieniono.{ $load }
core-move-only-reached-over-device = { $relay } jest osiągalny tylko przez { $kind }, a to urządzenie obecnie nie używa { $kind }, więc nie dało się go sprawdzić i nic nie zmieniono.
core-move-checking = Sprawdzanie { $relay }
core-move-checking-relays = Sprawdzanie { $count ->
    [one] { $count } przekaźnika
    [few] { $count } przekaźników
    [many] { $count } przekaźników
   *[other] { $count } przekaźnika
}
core-move-copying-message-history-far = Kopiowanie historii wiadomości (dotąd: { $count })
core-move-refused-some-message-history = { $relay } odrzucił część historii wiadomości ({ $error })
core-move-catching-up-anything-posted = Nadrabianie wszystkiego, co opublikowano w międzyczasie
core-move-channel-histories-read-whole = Historii kanałów, których nie udało się wczytać w całości ze starych przekaźników: { $count }, więc na nowych może brakować części starych wpisów
core-move-reading-community-from-relays = Wczytywanie społeczności z jej przekaźników
core-move-none-relays-could-read = Nie udało się odczytać żadnego z jej przekaźników
core-move-read-end = Nie udało się wczytać { $relay } do końca
core-move-read-whole = Nie udało się wczytać w całości
core-move-community-rules-read-full = Nie udało się wczytać pełnych zasad tej społeczności ({ $error }), więc nic nie zmieniono.
core-move-parts-community-history-read = Części historii społeczności, których nie udało się wczytać w całości ze starych przekaźników: { $count }
core-move-copying-community-structure = Kopiowanie struktury społeczności
core-move-accept-all-community-events = { $relay } nie przyjął wszystkich zdarzeń społeczności, więc nic nie zmieniono. Odpowiedź: { $error }
core-move-confirming-holds = Potwierdzanie, że { $relay } to ma
core-move-accepted-community-events-but = { $relay } przyjął zdarzenia społeczności, ale nie udostępnia ich wszystkich z powrotem, więc nic nie zmieniono.
core-move-announcing-move = Ogłaszanie przeniesienia
core-move-community-no-longer-held = Ta społeczność nie jest już przechowywana
core-move-community-relays-changed-while = Przekaźniki społeczności zmieniły się w trakcie przenoszenia, więc nic nie ogłoszono; spróbuj ponownie
core-move-none-current-relays-took = Żaden z obecnych przekaźników nie przyjął ogłoszenia, więc członkowie nie dowiedzą się o przeniesieniu i nic nie zmieniono ({ $error })
core-move-take-announcement = { $relay } nie przyjął ogłoszenia ({ $error })
core-move-updating-community-list = Aktualizowanie twojej listy społeczności

## Posting in a community channel.

core-channel-join-calls-channel = Nie możesz dołączać do połączeń na tym kanale
core-channel-only-channel-writers-post = Tylko autorzy tego kanału mogą tu pisać

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = Konto zmieniło się przed tym zapisem; jego klucz nie jest już odblokowany
core-crypto-decryption-failed-wrong-key = Odszyfrowanie nie powiodło się (zły klucz lub uszkodzone dane)
core-crypto-account-key-derivation-from = Wyprowadzanie klucza tego konta pochodzi z nowszej wersji Vector; zaktualizuj, aby je odblokować
core-crypto-account-key-derivation-record = Rekord wyprowadzania klucza tego konta jest uszkodzony
core-crypto-account-encryption-changed-while = Szyfrowanie tego konta zmieniło się podczas odblokowywania; wpisz PIN ponownie
core-crypto-incorrect-password = Nieprawidłowe hasło
core-crypto-encryption-failed = Szyfrowanie nie powiodło się: { $error }
core-crypto-file-too-large-encrypt = Plik zbyt duży, aby zaszyfrować go jako jeden załącznik (ponad 64 GiB)
core-crypto-refusing-download-name-outside = Odmowa nazwy pobierania spoza folderu pobierania
core-crypto-file-changed-while-being = Plik zmienił się w trakcie wysyłania. Załącz go ponownie, aby wysłać.

## Deleting messages.

core-delete-account-changed-before-deletion = Konto zmieniło się przed podpisaniem usunięcia

## Emoji packs.

core-emoji-pack-not-found-any = Nie znaleziono paczki na żadnym przekaźniku
core-emoji-equip-most-packs-remove = Możesz wyposażyć najwyżej { $max } paczek. Usuń jedną, aby dodać kolejną.
core-emoji-pack-hold-most-emojis = Paczka może zawierać najwyżej { $max } emoji.
core-emoji-cannot-delete-pack-own = Nie można usunąć paczki, której nie jesteś właścicielem
core-emoji-account-swapped-during-reorder = Konto zmieniło się podczas zmiany kolejności — przerwano

## Sending messages and files.

core-send-too-large-send-once = Zbyt duże do wysłania: { $size } po zaszyfrowaniu, przekaźniki przyjmują najwyżej 64 KB
core-send-read-file = Nie udało się odczytać pliku: { $error }
core-send-upload-failed = Przesyłanie nie powiodło się:
core-send-upload-failed-error = Przesyłanie nie powiodło się: { $error }
core-send-no-relay-accepted-message = Żaden przekaźnik nie przyjął wiadomości.
core-send-failed-send-dm-after = Nie udało się wysłać wiadomości prywatnej po { $max } próbach (żaden przekaźnik nie przyjął gift-wrap)
core-send-invalid-npub = Nieprawidłowy npub: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = Usługa na porcie { $port } nie jest mostem I2P SAM.
core-i2p-sam-port = SAM { $version } na porcie { $port }
core-i2p-not-answering = Nie odpowiada
core-i2p-building = Budowanie… { $seconds } s
core-i2p-off-i2p-only = Wyłączone (tylko I2P)
core-i2p-no-outproxy-answering = Żaden outproxy nie odpowiada
core-i2p-through = Przez { $name }
core-i2p-not-used-yet = Jeszcze nieużywane
core-i2p-reach-i2p-router-127 = Nie można połączyć się z routerem I2P pod 127.0.0.1:{ $port }.
core-i2p-router-open-session = Twój router nie mógł otworzyć sesji: { $error }
core-i2p-lost-i2p-session-reconnecting = Utracono sesję I2P. Ponowne łączenie.
core-i2p-refused-port = Odrzucono port { $port } ({ $code })
core-i2p-busy = Zajęty ({ $code })
core-i2p-router-closed-session = Router zamknął sesję
core-i2p-router-closed-connection = Router zamknął połączenie
core-i2p-no-router-answered-port = Żaden router nie odpowiedział na porcie { $port }
core-i2p-found-router-sam = Znaleziono router. SAM { $version }.
core-i2p-no-router-answered-on-this-port = Żaden router nie odpowiedział na tym porcie.
core-i2p-port-sam-bridge = Ten port nie jest mostem SAM.
core-i2p-router-asks-sam-username = Twój router wymaga nazwy użytkownika i hasła SAM.
core-i2p-router-turned-down-sam = Twój router odrzucił nazwę użytkownika lub hasło SAM.
core-i2p-router-sam-too-old = SAM twojego routera jest zbyt stary. Vector wymaga wersji 3.2 lub nowszej.
core-i2p-router-speaks-sam-vector = Twój router używa SAM { $version }. Vector wymaga wersji 3.2 lub nowszej.
core-i2p-looking = Szukanie…
core-i2p-tunnels = Tunele
core-i2p-ready = Gotowe
core-i2p-waiting = Oczekiwanie…

## Preparing an image to send.

core-image-svg-images-supported-use = Obrazy SVG nie są obsługiwane; użyj PNG, JPEG, GIF lub WebP
core-image-not-image-vector-read = To nie jest obraz, który Vector potrafi odczytać (PNG, JPEG, GIF lub WebP)
core-image-read-strip-metadata = Nie udało się odczytać tego pliku { $format }, aby usunąć metadane
core-image-x-too-many-pixels = Ten obraz ma { $width }x{ $height }: zbyt wiele pikseli do ponownego zakodowania
core-image-brought-under-kb = Nie można zmniejszyć tego obrazu poniżej { $size } KB
core-image-gif-declares-x-canvas = Ten GIF deklaruje płótno { $width }x{ $height }; maksymalnie 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = Tryb tylko I2P jest włączony, więc ich przekaźniki skrzynki odbiorczej są wyłączone.
core-inbox-their-inbox-relays-only = Ich przekaźniki skrzynki odbiorczej są osiągalne tylko przez { $network }.
core-inbox-none-their-inbox-relays = Żaden z ich przekaźników skrzynki odbiorczej nie jest osiągalny w tej sieci.
core-inbox-i2p-only-vector-find = Tryb tylko I2P jest włączony, więc Vector nie może znaleźć ich przekaźników skrzynki odbiorczej.
core-inbox-vector-find-their-inbox = Vector nie może znaleźć ich przekaźników skrzynki odbiorczej w tej sieci.

## Communities, files and messages.

core-app-dms-no-per-message = Wiadomości prywatne nie mają wygasania dla pojedynczych wiadomości
core-app-only-own-author-withdraw = Reakcję może wycofać tylko jej autor
core-app-empty-image-file = Pusty plik obrazu
core-app-no-blossom-servers-configured = Nie skonfigurowano serwerów Blossom
core-app-not-vector-invite-link = To nie jest link zaproszenia Vector
core-app-community-been-dissolved-invite = Ta społeczność została rozwiązana — zaproszenie usunięto
core-app-npub-hex-pubkey = { $bot } nie jest npub ani kluczem publicznym hex
core-app-empty-file = Pusty plik
core-app-community-been-dissolved = Ta społeczność została rozwiązana
core-app-reacted-message-not-found = Nie znaleziono wiadomości, na którą zareagowano
core-app-message-not-found-already = Nie znaleziono wiadomości (już usunięta?)
core-app-no-such-channel-community = Nie ma takiego kanału w tej społeczności
core-app-private-channel-no-key = Ten kanał prywatny nie ma jeszcze klucza (oczekiwanie na dostarczenie nowego klucza)
core-app-moderation-tools-require-concord = Narzędzia moderacji wymagają społeczności Concord v2
core-app-policies-require-concord-v2 = Polityki wymagają społeczności Concord v2
core-app-policy-exceeds-maximum-document = Polityka przekracza maksymalny rozmiar dokumentu
core-app-none-relays-answered = Żaden z twoich przekaźników nie odpowiedział
core-app-founding-requires-concord-v2 = Ponowne założenie wymaga społeczności Concord v2
core-app-kicking-requires-concord-v2 = Wyrzucanie wymaga społeczności Concord v2
core-app-pins-only-available-concord = Przypięcia są dostępne tylko w społecznościach Concord v2
core-app-message-not-pinned = Ta wiadomość nie jest przypięta
core-app-pin-carries-no-attachment = To przypięcie nie ma załącznika
core-app-roles-need-concord-v2 = Role wymagają społeczności Concord v2
core-app-new-roles-channel-access = W nowych rolach dostęp do kanału ustawia się na kanale
core-app-needs-concord-v2-community = To wymaga społeczności Concord v2
core-app-rescuing-requires-concord-v2 = Ratowanie wymaga społeczności Concord v2
core-app-community-image-url-refused = Odrzucono adres URL obrazu społeczności: { $error }
core-app-community-image-too-large = Obraz społeczności jest zbyt duży
core-app-community-image-failed-integrity = Obraz społeczności nie przeszedł kontroli integralności
core-app-relay-address = { $relay } nie jest adresem przekaźnika
core-app-voice-relay-https-address = { $relay }: przekaźnik głosowy to adres https://
core-app-most-voice-relays = Najwyżej { $max } przekaźników głosowych
core-app-join-leave-messages-go = Wiadomości o dołączeniu i wyjściu trafiają na kanał czatu
core-app-new-members-start-public = Nowi członkowie zaczynają na publicznym kanale tekstowym lub forum
core-app-send-uncompressed-share = { $error }; wyślij bez kompresji, aby udostępnić w oryginale
core-app-invalid-nsec = Nieprawidłowy nsec: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Plik zmienił się w trakcie przenoszenia
core-media-keep-file = Nie udało się zachować pliku: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = Dozwolone są tylko adresy HTTP(S)
core-net-private-internal-ip-addresses = Prywatne/wewnętrzne adresy IP są niedozwolone
core-net-local-hostnames-not-allowed = Nazwy hostów lokalnych są niedozwolone
core-net-vector-open-local-proxy = Vector nie mógł otworzyć swojego lokalnego proxy.
core-net-network-changed = Sieć uległa zmianie.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = To nie jest odwołanie do wpisu, artykułu ani wideo
core-embed-not-found-any-relay = Nie znaleziono na żadnym przekaźniku
core-embed-repost-say-what-reposted = Ten repost nie mówi, co udostępnia
core-embed-reposted-post-wasn-found = Nie znaleziono udostępnionego wpisu
core-embed-unsupported-nostr-event-kind = Nieobsługiwane zdarzenie Nostr (rodzaj { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = Wysłano wiadomość
core-notify-sent-you-a-message = Wysłano ci wiadomość
core-notify-new-message = Nowa wiadomość
core-notify-received-message = Otrzymano wiadomość

## Pinned chats.

core-pins-pin-up-chats-unpin = Możesz przypiąć do { $max } czatów — najpierw odepnij jeden
core-pins-chat-not-pinned = Ten czat nie jest przypięty

## Your profile.

core-profile-relays-one-vector-read = Twój profil na przekaźnikach nie jest w formacie, który Vector potrafi odczytać, więc pozostawiono go bez zmian
core-profile-find-profile-relays = Nie udało się znaleźć twojego profilu na twoich przekaźnikach
core-profile-read-profile-from-relays = Nie udało się odczytać twojego profilu z twoich przekaźników

## The community rail and its folders.

core-rail-arranged-newer-version-vector = Ten pasek został ułożony w nowszej wersji Vector
core-rail-holds-most-folders = Pasek może mieć najwyżej { $max } folderów
core-rail-no-such-folder = Nie ma takiego folderu
core-rail-no-such-row = Nie ma takiego wiersza
core-rail-no-such-community = Nie ma takiej społeczności

## Downloading files.

core-download-file-exceeds-maximum-download = Plik przekracza maksymalny rozmiar pobierania
core-download-cancelled = Pobieranie anulowane
core-download-failed-prepare-download = Nie udało się przygotować pobierania
core-download-failed-save-download = Nie udało się zapisać pobranego pliku

## Disappearing messages.

core-expiry-message-already-expired = Ta wiadomość już wygasła

## Remote signers.

core-signer-network-changed-try-again = Sieć uległa zmianie. Spróbuj ponownie.
core-signer-connected-yet = Twoja aplikacja podpisująca nie jest jeszcze połączona.
core-signer-invalid-bunker-url = Nieprawidłowy adres bunker: { $error }

## Start menu pins.

core-start-pinned = Tego nie można przypiąć
core-start-pins-were-arranged-newer = Twoje przypięcia ułożono w nowszej wersji Vector; zaktualizuj, aby je zmienić
core-start-holds-up-pins = Start mieści do { $max } przypięć

## Settings synced between your devices.

core-sync-archive-full-chats = Archiwum jest pełne ({ $max } czatów)
core-sync-still-syncing-settings-try = Wciąż synchronizowanie ustawień, spróbuj za chwilę
core-sync-list-full-would-no = Ta lista jest pełna: nie zmieściłaby się już w jednym zdarzeniu

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Węzeł wyjściowy Tor przekroczył czas łączenia z tym serwerem.
core-tor-timed-out-building-path = Tor przekroczył czas budowania ścieżki. Spróbuj ponownie.
core-tor-server-refused-connection-from = Ten serwer odrzucił połączenie z Tor.
core-tor-no-tor-exit-allows = Żaden węzeł wyjściowy Tor nie dopuszcza tego portu.
core-tor-exit-find-server = Węzeł wyjściowy Tor nie mógł znaleźć tego serwera.
core-tor-exit-reach-server = Węzeł wyjściowy Tor nie mógł połączyć się z tym serwerem.
core-tor-server-closed-connection = Ten serwer zamknął połączenie.
core-tor-relays-busy-try-again = Przekaźniki Tor są zajęte. Spróbuj ponownie.
core-tor-onion-service-found = Nie można znaleźć tej usługi onion.
core-tor-onion-service-online-right = Ta usługa onion nie jest teraz online.
core-tor-reach-onion-service = Nie udało się połączyć z tą usługą onion.
core-tor-onion-service-answered-incorrectly = Ta usługa onion odpowiedziała nieprawidłowo.
core-tor-onion-service-needs-key = Ta usługa onion wymaga klucza, którego Vector nie ma.
core-tor-onion-address-valid = Ten adres onion jest nieprawidłowy.
core-tor-reach-server = Tor nie mógł połączyć się z tym serwerem.
core-tor-needs-data-directories = Tor potrzebuje swoich katalogów danych.
core-tor-timed-out-after = Tor przekroczył limit czasu po { $seconds } s.
core-tor-closed-connection = Tor zamknął połączenie.
core-tor-program-port-tor = Program na tym porcie nie jest Tor.
core-tor-refused-vector-connection = Tor odrzucił połączenie Vector.
core-tor-answered-incorrectly = Tor odpowiedział nieprawidłowo.
core-tor-exit-policy-refused-connection = Polityka wyjścia Tor odrzuciła to połączenie.
core-tor-exit-reach-server-network = Węzeł wyjściowy Tor nie mógł połączyć się z siecią tego serwera.
core-tor-onion-service-descriptor-invalid = Deskryptor tej usługi onion jest nieprawidłowy.
core-tor-waiting-tor-port-open = Oczekiwanie na Tor na porcie { $port }. Otwórz Tor Browser lub uruchom tor.
core-tor-waiting-tor-open-tor = Oczekiwanie na Tor. Otwórz Tor Browser lub uruchom tor.
core-tor-vector-built-without-tor = Vector zbudowano bez funkcji `tor`.
core-tor-install-via-brew-install = Zainstaluj przez `brew install obfs4proxy`.
core-tor-install-via-apt-install = Zainstaluj przez `apt install obfs4proxy` (lub menedżer pakietów twojej dystrybucji).
core-tor-download-obfs4proxy-exe-from = Pobierz `obfs4proxy.exe` z torproject.org i dodaj do PATH.
core-tor-obfs4-supported-android-yet = Obfs4 nie jest jeszcze obsługiwany na Androidzie.
core-tor-install-obfs4proxy-platform-add = Zainstaluj `obfs4proxy` dla swojej platformy i dodaj do PATH.
core-tor-obfs4-bridges-configured-but = Skonfigurowano mosty Obfs4, ale nie znaleziono `obfs4proxy` (ani `lyrebird`). { $hint }
core-tor-not-running = Tor nie działa

## Moving your account to another device.

core-transfer-code-look-right-number = Ten kod wygląda nieprawidłowo. To liczba i trzy słowa, np. 7-orbit-lemon-stage.
core-transfer-one-code-words-check = „{ $word }” nie jest jednym ze słów kodu. Sprawdź pisownię.
core-transfer-account-no-key-device = To konto nie ma na tym urządzeniu klucza do przeniesienia
core-transfer-newer-transfer-replaced-one = Nowszy transfer zastąpił ten
core-transfer-no-transfer-running = Żaden transfer nie jest uruchomiony
core-transfer-codes-match-check-code = Kody się nie zgadzały. Sprawdź kod i spróbuj ponownie.
core-transfer-another-device-tried-use = Inne urządzenie próbowało użyć tego kodu, więc transfer zatrzymano. Zacznij od nowa z nowym kodem.
core-transfer-both-devices-signed-new = Oba urządzenia są zalogowane. Na nowym urządzeniu wybierz na ekranie logowania opcję Zaloguj się przez inne urządzenie.
core-transfer-neither-device-signed-signed = Żadne urządzenie nie jest zalogowane. Na zalogowanym urządzeniu otwórz Ustawienia i wybierz Zaloguj na innym urządzeniu.
core-transfer-other-device-running-different = Drugie urządzenie używa innej wersji Vector. Zaktualizuj oba i spróbuj ponownie.
core-transfer-declined-other-device = Transfer odrzucono na drugim urządzeniu.
core-transfer-account-arrive-intact-nothing = Konto nie dotarło w całości, więc nic nie zapisano. Spróbuj ponownie.
core-transfer-number-entered-wrong-too = Liczbę wpisano błędnie zbyt wiele razy. Zacznij od nowa.
core-transfer-something-went-wrong-between = Coś poszło nie tak między urządzeniami. Spróbuj ponownie.
core-transfer-both-devices-same-side = Oba urządzenia są po tej samej stronie transferu. Jedno musi być zalogowane, a drugie nowe.
core-transfer-the-number-was-entered-wrong-too = Liczbę wpisano błędnie zbyt wiele razy na drugim urządzeniu. Zacznij od nowa.
core-transfer-other-device-stopped-waiting = Drugie urządzenie przestało czekać. Zacznij od nowa.
core-transfer-cancelled-other-device = Transfer anulowano na drugim urządzeniu.
core-transfer-lost-connection-relays-check = Utracono połączenie z przekaźnikami. Sprawdź połączenie i czy zegar urządzenia jest poprawny.
core-transfer-nothing-happened-while-transfer = Przez jakiś czas nic się nie działo, więc transfer zatrzymano. Zacznij od nowa, gdy będziesz gotowy.
core-transfer-code-expired-start-again = Kod wygasł. Zacznij od nowa, aby dostać nowy.
core-transfer-reach-relays-check-connection = Nie udało się połączyć z przekaźnikami. Sprawdź połączenie i spróbuj ponownie.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = To nie jest prawidłowy adres serwera.
core-network-enter-b32-i2p-address = Wpisz adres .b32.i2p.
core-network-enter-onion-address = Wpisz adres .onion.
core-network-addresses-supported-yet = Adresy { $kind } nie są jeszcze obsługiwane.
core-network-already-running = Sieć jest już uruchomiona.
core-network-add-up-8-outproxies = Możesz dodać do 8 outproxy.
core-network-enter-name-up-32 = Wpisz nazwę do 32 znaków.
core-network-enter-b32-i2p-i2p = Wpisz adres .b32.i2p lub .i2p.
core-network-outproxy-already-list = Ten outproxy jest już na liście.
core-network-keep-one-outproxy-turn = Zostaw włączony jeden outproxy lub włącz tryb tylko I2P.
core-network-save-applies-until-vector = Nie udało się tego zapisać. Obowiązuje do restartu Vector.
core-network-vector-still-connecting = Vector wciąż się łączy.
core-network-still-connecting = { $network } wciąż się łączy.
core-network-cant-reach-tor = Nie można połączyć się z Tor pod 127.0.0.1:{ $port }.
core-network-i2p-name-router-address = Tej nazwy I2P nie ma w książce adresowej twojego routera. Użyj jej adresu .b32.i2p.
core-network-i2p-address-online-right = Ten adres I2P nie jest teraz online.
core-network-outproxy-reach-server = Outproxy { $name } nie mógł połączyć się z tym serwerem.
core-network-no-outproxy-here-allows = Żaden outproxy tutaj nie dopuszcza portu { $port }.
core-network-timed-out = Przekroczono limit czasu.
core-network-use-wss-ws-i2p = Użyj wss:// lub ws:// dla adresu .i2p albo .onion.
core-network-relay-url-must-include = Adres przekaźnika musi zawierać host
core-network-server-only-reachable-over = Ten serwer jest osiągalny tylko przez { $network }.
core-network-vector-reach-addresses-yet = Vector nie może jeszcze łączyć się z adresami { $network }.
core-network-i2p-only-server-off = Tryb tylko I2P jest włączony, więc ten serwer jest wyłączony.
core-network-i2p-reach-bare-ip = I2P nie może połączyć się z samym adresem IP.
core-network-local-addresses-reachable-over = Adresy lokalne nie są osiągalne przez I2P.
core-network-blocked = Zablokowano: { $detail }
core-network-inside = Wewnątrz { $network }
core-network-through-onion-address = Przez jego adres onion
core-network-through-i2p-address = Przez jego adres I2P
core-network-through-tor = Przez Tor
core-network-through-outproxy = Przez outproxy { $name }
core-network-through-an-outproxy = Przez outproxy
core-network-build-include = Ta wersja nie zawiera { $network }.
core-network-look-up-i2p-only = Nie można tego sprawdzić w trybie tylko I2P.
core-network-relay-no-onion-address = Ten przekaźnik nie podaje adresu onion.
core-network-relay-no-i2p-address = Ten przekaźnik nie podaje adresu I2P.
core-network-relay-onion-address = Ten przekaźnik podaje adres onion.
core-network-relay-i2p-address = Ten przekaźnik podaje adres I2P.
core-network-checked-serves = Sprawdzono. Obsługuje { $host }.
core-network-address-serve-vector-use = Ten adres nie obsługuje { $host }. Vector nie będzie z niego korzystać.
core-network-connect-check-address = Połącz się z { $network }, aby sprawdzić ten adres.
core-network-server-no-onion-address = Ten serwer nie ma jeszcze adresu onion.
core-network-server-no-i2p-address = Ten serwer nie ma jeszcze adresu I2P.
core-network-cancelled = Anulowano.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = Obraz jest zbyt duży ({ $size } MB). Tapety mogą mieć najwyżej { $max } MB.
core-wallpaper-wallpapers-must-image-files = Tapety muszą być plikami obrazów.
core-wallpaper-svg-too-complex-use = Ten SVG jest zbyt złożony, by użyć go jako tapety.
core-wallpaper-no-wallpaper-preview-publish = Brak podglądu tapety do opublikowania. Najpierw wybierz obraz.
core-wallpaper-upload-failed = Przesyłanie tapety nie powiodło się: { $error }
core-wallpaper-send-wallpaper-check-relays = Nie udało się wysłać tapety. Sprawdź, czy przekaźniki, które współdzielisz ze swoim kontaktem, są osiągalne, i spróbuj ponownie. ({ $error })
core-wallpaper-download-failed = Pobieranie tapety nie powiodło się: { $error }
core-wallpaper-remove-wallpaper-check-relays = Nie udało się usunąć tapety. Sprawdź, czy przekaźniki, które współdzielisz ze swoim kontaktem, są osiągalne, i spróbuj ponownie. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = Odczyt schowka
core-permission-write-clipboard = Zapis do schowka
core-permission-autoplay-media = Autoodtwarzanie multimediów
core-permission-screen-capture = Przechwytywanie ekranu
core-permission-midi-devices = Urządzenia MIDI
core-permission-keep-screen = Utrzymywanie włączonego ekranu
core-permission-speaker-selection = Wybór głośnika
core-permission-light-sensor = Czujnik światła
core-permission-access-microphone-voice-chat = Dostęp do mikrofonu na potrzeby rozmów głosowych lub nagrywania
core-permission-access-camera-video-calls = Dostęp do aparatu na potrzeby połączeń wideo lub zdjęć
core-permission-access-device-location = Dostęp do lokalizacji urządzenia
core-permission-read-text-from-clipboard = Odczyt tekstu ze schowka
core-permission-copy-text-clipboard = Kopiowanie tekstu do schowka
core-permission-enter-fullscreen-mode = Przejście do trybu pełnoekranowego
core-permission-automatically-play-audio-video = Automatyczne odtwarzanie dźwięku i wideo
core-permission-capture-screen-window = Przechwytywanie ekranu lub okna
core-permission-connect-midi-instruments-controllers = Łączenie z instrumentami i kontrolerami MIDI
core-permission-play-video-floating-window = Odtwarzanie wideo w pływającym oknie
core-permission-prevent-screen-from-sleeping = Zapobieganie usypianiu ekranu
core-permission-choose-which-speaker-use = Wybór głośnika do odtwarzania dźwięku
core-permission-detect-device-acceleration-movement = Wykrywanie przyspieszenia i ruchu urządzenia
core-permission-detect-device-rotation-orientation = Wykrywanie obrotu i orientacji urządzenia
core-permission-access-compass-magnetic-field = Dostęp do danych kompasu i pola magnetycznego
core-permission-detect-ambient-light-levels = Wykrywanie poziomu światła otoczenia
core-permission-connect-bluetooth-devices = Łączenie z urządzeniami Bluetooth
core-permission-camera = Aparat
core-permission-location = Lokalizacja
core-permission-fullscreen = Pełny ekran
core-permission-accelerometer = Akcelerometr
core-permission-gyroscope = Żyroskop
core-permission-magnetometer = Magnetometr
core-permission-bluetooth = Bluetooth

## Mini Apps.

core-miniapp-listing-keeps-app-id = Wpis zachowuje swój identyfikator aplikacji (App ID)
core-miniapp-only-publisher-edit-listing = Tylko jego wydawca może edytować ten wpis
core-miniapp-realtime-unavailable = Czas rzeczywisty niedostępny: { $error }
core-miniapp-not-community-channel = To nie jest kanał społeczności
core-miniapp-invalid-mini-app = Nieprawidłowa Mini aplikacja: { $error }
core-miniapp-invalid-manifest-too-large = Nieprawidłowy manifest: zbyt duży
core-miniapp-invalid-manifest = Nieprawidłowy manifest: { $error }
core-search-prepare-failed = Nie udało się przygotować zapytania wyszukiwania: { $error }
core-search-query-failed = Nie udało się wykonać zapytania wyszukiwania: { $error }
core-signer-not-answering = Aplikacja podpisująca nie odpowiada. Sprawdź, czy jest otwarta i online.
core-signer-undecided = Aplikacja podpisująca nie doczekała się odpowiedzi na czas. Zatwierdź w niej prośbę i spróbuj ponownie.
core-signer-relays-unreachable = Nie udało się połączyć z żadnym przekaźnikiem aplikacji podpisującej. Sprawdź połączenie.
core-signer-declined = Aplikacja podpisująca odrzuciła tę prośbę.
core-signer-dismissed = Aplikacja podpisująca została zamknięta, zanim odpowiedziała.
core-signer-needs-foreground = Aplikacja podpisująca wymaga twojej zgody. Otwórz Vector i spróbuj ponownie.
core-signer-missing = Aplikacja podpisująca nie jest już zainstalowana. Zainstaluj ją ponownie i spróbuj jeszcze raz.
