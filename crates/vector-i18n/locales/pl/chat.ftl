### pl: machine-drafted, awaiting review by native speakers.

day-today = Dzisiaj
day-yesterday = Wczoraj

typing-dm = Pisze...

typing-group = { $count ->
    [1] { $first } pisze...
    [2] { $first } i { $second } piszą...
    [3] { $first }, { $second } i { $third } piszą...
   *[other] Kilka osób pisze...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> pisze
    [2] <b>{ $first }</b> i <b>{ $second }</b> piszą
    [3] <b>{ $first }</b>, <b>{ $second }</b> i <b>{ $third }</b> piszą
    [few] { $count } osoby piszą
    [many] { $count } osób pisze
   *[other] { $count } osoby pisze
}
doing-recording = <b>{ $name }</b> nagrywa wiadomość głosową
doing-recording-short = <b>{ $name }</b> nagrywa
doing-sending-file = <b>{ $name }</b> wysyła plik
doing-sending-image = <b>{ $name }</b> wysyła zdjęcie
doing-sending-video = <b>{ $name }</b> wysyła film
doing-sending-audio = <b>{ $name }</b> wysyła plik audio
doing-sending-voice = <b>{ $name }</b> wysyła wiadomość głosową
doing-and-others = { $said }, { $count ->
    [one] jeszcze { $count } osoba pisze
    [few] jeszcze { $count } osoby piszą
    [many] jeszcze { $count } osób pisze
   *[other] jeszcze { $count } osoby pisze
}
doing-as-yapping = <b>{ $name }</b> nawija
doing-as-scribing = <b>{ $name }</b> skrobie piórem
doing-as-pondering = <b>{ $name }</b> duma
doing-as-waffling = <b>{ $name }</b> leje wodę
doing-as-spilling-tea = <b>{ $name }</b> sypie ploty
doing-as-ranting = <b>{ $name }</b> marudzi
doing-as-cooking = <b>{ $name }</b> coś pichci
doing-as-scheming = <b>{ $name }</b> knuje
doing-as-strongly-debating = <b>{ $name }</b> ostro się spiera
doing-as-daydreaming = <b>{ $name }</b> buja w obłokach
doing-as-overthinking = <b>{ $name }</b> rozkminia
doing-as-typing-with-paws = <b>{ $name }</b> stuka łapkami
doing-words-typing = pisze
doing-words-yapping = nawija
doing-words-scribing = skrobie piórem
doing-words-pondering = duma
doing-words-waffling = leje wodę
doing-words-spilling-tea = sypie ploty
doing-words-ranting = marudzi
doing-words-cooking = coś pichci
doing-words-scheming = knuje
doing-words-strongly-debating = ostro się spiera
doing-words-daydreaming = buja w obłokach
doing-words-overthinking = rozkminia
doing-words-typing-with-paws = stuka łapkami
doing-own-hint = obmyśla zemstę
doing-preview-recording = Nagrywanie wiadomości głosowej...
doing-preview-file = Wysyłanie pliku...
doing-preview-image = Wysyłanie zdjęcia...
doing-preview-video = Wysyłanie filmu...
doing-preview-audio = Wysyłanie pliku audio...
doing-preview-voice = Wysyłanie wiadomości głosowej...

hidden-blocked = Zablokowana wiadomość
hidden-unauthorized = Nieuprawniony nadawca
hidden-no-send = Wysłano tam, gdzie nie można pisać
hidden-timed-out = Wysłano podczas zawieszenia
hidden-blocked-run = { $count ->
    [one] { $count } zablokowana wiadomość
    [few] { $count } zablokowane wiadomości
    [many] { $count } zablokowanych wiadomości
   *[other] { $count } zablokowanej wiadomości
}
hidden-hide = { $what } · Ukryj

system-left = <b>{ $name }</b> opuszcza czat
system-joined = <b>{ $name }</b> dołącza
system-joined-via = <b>{ $name }</b> dołącza przez { $link }
system-removed = <b>{ $name }</b> – usunięto
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> – zmiana tapety
    [few] <b>{ $name }</b> – zmiana tapety { $count } razy
    [many] <b>{ $name }</b> – zmiana tapety { $count } razy
   *[other] <b>{ $name }</b> – zmiana tapety { $count } razy
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> – usunięcie tapety
    [few] <b>{ $name }</b> – usunięcie tapety { $count } razy
    [many] <b>{ $name }</b> – usunięcie tapety { $count } razy
   *[other] <b>{ $name }</b> – usunięcie tapety { $count } razy
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> – zmiana przypięć
    [few] <b>{ $name }</b> – zmiana przypięć { $count } razy
    [many] <b>{ $name }</b> – zmiana przypięć { $count } razy
   *[other] <b>{ $name }</b> – zmiana przypięć { $count } razy
}
system-hide-title = { $count ->
    [one] Ukryć tę wiadomość systemową?
    [few] Ukryć te { $count } wiadomości systemowe?
    [many] Ukryć te { $count } wiadomości systemowych?
   *[other] Ukryć te { $count } wiadomości systemowej?
}
system-hide-text = { $count ->
    [one] Trwale ukryje tę wiadomość systemową dla wszystkich w społeczności. Tego nie można cofnąć.
   *[other] Trwale ukryje te wiadomości systemowe dla wszystkich w społeczności. Tego nie można cofnąć.
}
system-timer-set = <b>{ $name }</b> – Czasomierz samozniszczenia ustawiono na { $duration }
system-timer-off = <b>{ $name }</b> – wyłączenie Czasomierza samozniszczenia
system-via-tip = Link zapraszający: { $name }

compose-lock-blocked = Odblokuj, aby wysyłać wiadomości
compose-lock-dissolved = Ta społeczność została rozwiązana.
compose-lock-no-permission = Nie możesz wysyłać wiadomości na tym kanale
compose-lock-key-pending = Klucz do pisania tutaj jest w drodze
compose-lock-timed-out = Masz zawieszenie do { $until }

chat-end-blocked = Zablokowano: nie będziesz otrzymywać od tej osoby nowych wiadomości
chat-end-dissolved = Ta społeczność została rozwiązana przez właściciela.
chat-end-dissolved-named = Społeczność { $name } została rozwiązana przez właściciela.

wallpaper-remove-title = Usunąć tapetę?
wallpaper-remove-text = Tapeta zostanie usunięta, a czat wróci do domyślnego motywu. Ta zmiana synchronizuje się z twoim kontaktem i innymi urządzeniami.
wallpaper-uploading = Przesyłanie…
wallpaper-uploading-percent = Przesyłanie… { $percent }%

block-user-title = Zablokuj użytkownika
block-user-text = Czy na pewno chcesz zablokować tego użytkownika? Nie będziesz już otrzymywać od niego wiadomości prywatnych.

chat-notify-failed = Ustawienia powiadomień
chat-mute-failed = Wyciszenie

unread-jump-syncing = Synchronizacja…
unread-jump-syncing-percent = Synchronizacja… { $percent }%
unread-jump-unreachable = Nie udało się dotrzeć do pierwszej nieprzeczytanej wiadomości.

emoji-unavailable-title = Emoji niedostępne
emoji-unavailable-text = Nie udało się wczytać tego emoji (host może być offline lub plik został usunięty).
emoji-unavailable-why = Nie udało się wczytać tego emoji ({ $why }).

block-user-done = Użytkownik zablokowany
unblock-user-done = Użytkownik odblokowany
unblock-user-title = Odblokuj użytkownika
unblock-user-text = Czy na pewno chcesz odblokować: { $name }?
request-accept-failed = Nie udało się zaakceptować
wallpaper-remove-failed = Nie usunięto tapety
self-destruct-share-failed = Nie zmieniono czasomierza samozniszczenia
self-destruct-unshared = { $name }: najnowsza wiadomość nie ma ustawionego znikania. Być może aplikacja tej osoby jeszcze nie udostępnia czasomierza.
wallpaper-processing = Przetwarzanie obrazu...
wallpaper-bad-image = Nie można użyć tego obrazu
wallpaper-edit-mode = Tryb edycji jest włączony.
wallpaper-static-title = Tylko statyczne tapety
wallpaper-static-text = Tapety w Vector nie są animowane. Użyto pierwszej klatki twojego obrazu.
wallpaper-hidden-title = Tapeta w tle
wallpaper-hidden-text = Tapeta jest ustawiona. Aby ją zobaczyć, włącz <b>Ustawienia → Wyświetlanie → Tapeta w tle</b>.
wallpaper-not-sent = Nie wysłano tapety

chat-notes = Notatki
chat-notes-subtitle = Zaszyfrowane notatki dla siebie
chat-call = Zadzwoń
chat-options = Opcje czatu
chat-menu-self-destruct = Czasomierz samozniszczenia
chat-menu-auto-translate = Tłumaczenie automatyczne
chat-menu-edit-channel = Edytuj kanał
chat-menu-wallpaper-change = Zmień tapetę
chat-menu-wallpaper-remove = Usuń tapetę

self-destruct-permanent = Na stałe
self-destruct-channel = Czasomierz kanału ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } rok
    [few] { $count } lata
    [many] { $count } lat
   *[other] { $count } roku
}
self-destruct-weeks = { $count ->
    [one] { $count } tydzień
    [few] { $count } tygodnie
    [many] { $count } tygodni
   *[other] { $count } tygodnia
}
self-destruct-days = { $count ->
    [one] { $count } dzień
    [few] { $count } dni
    [many] { $count } dni
   *[other] { $count } dnia
}
self-destruct-hours = { $count ->
    [one] { $count } godzina
    [few] { $count } godziny
    [many] { $count } godzin
   *[other] { $count } godziny
}
self-destruct-minutes = { $count ->
    [one] { $count } minuta
    [few] { $count } minuty
    [many] { $count } minut
   *[other] { $count } minuty
}
self-destruct-seconds = { $count ->
    [one] { $count } sekunda
    [few] { $count } sekundy
    [many] { $count } sekund
   *[other] { $count } sekundy
}

chat-timeline = Wiadomości
day-divider = <b>{ $day }</b>, { $time }
history-loading = Wczytywanie starszych wiadomości…
history-failed = Nie udało się wczytać starszych wiadomości
history-retry = Ponów
chat-unread-divider = Nowe
chat-start-channel-title = Witaj na #{ $name }
chat-start-channel = To początek kanału.
chat-start-channel-alone = To sam początek kanału, przywitaj się! 👋
chat-start-limited = To początek twojej historii.
chat-start-notes = To początek twoich notatek.
chat-start-dm = To początek Waszej rozmowy.
unread-jump-lots = Dużo nieprzeczytanej historii: wczytywać dalej?
unread-jump-count = { NUMBER($count) }+ nowych wiadomości

request-title = Prośba o wiadomość
request-load-pictures = Zaakceptuj, aby wczytać multimedia i profil
request-load = Zaakceptuj, aby wczytać multimedia
request-block = Zablokuj
request-accept = Zaakceptuj
emoji-why-cancelled = Anulowano
emoji-why-not-found = Nie znaleziono
emoji-why-invalid = Nieprawidłowy obraz
emoji-why-too-large = Obraz jest za duży
emoji-why-no-cache = Brak katalogu pamięci podręcznej
emoji-why-bad-url = Nieprawidłowy adres URL emoji
emoji-why-integrity = Obraz nie przeszedł kontroli integralności
wallpaper-blur = Rozmycie
wallpaper-brightness = Jasność

react-by-1 = reakcja: { $a }
react-by-2 = reakcja: { $a } i { $b }
react-by-3 = reakcja: { $a }, { $b } i { $c }
react-by-more = { $count ->
    [one] reakcja: { $a }, { $b }, { $c } i { $count } inna osoba
    [few] reakcja: { $a }, { $b }, { $c } i { $count } inne osoby
    [many] reakcja: { $a }, { $b }, { $c } i { $count } innych osób
   *[other] reakcja: { $a }, { $b }, { $c } i { $count } innej osoby
}
react-details = Kliknij prawym przyciskiem, aby zobaczyć szczegóły

jump-present = Przejdź do najnowszych
jump-new = { $count ->
    [one] { $count } nowa wiadomość
    [few] { $count } nowe wiadomości
    [many] { $count } nowych wiadomości
   *[other] { $count } nowej wiadomości
}
jump-new-many = 99+ nowych wiadomości
share-choose-chat = Wybierz czat, do którego przekazać
