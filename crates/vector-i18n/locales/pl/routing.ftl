### pl: machine-drafted, awaiting review by native speakers.

routing-standard = Standardowa
routing-in-use = W użyciu
routing-choose = Wybierz, jak Vector się łączy.
routing-missing = Ta wersja nie zawiera { $network }.
routing-direct-note = Łączy się bezpośrednio z przekaźnikami i serwerami.
routing-connected = Połączono.
routing-bootstrapping-at = Uruchamianie { $percent }%…
routing-bootstrapping = Uruchamianie…
routing-failed = Nie udało się uruchomić.
routing-starting = Uruchamianie…
routing-connected-inside = Połączono tylko wewnątrz I2P.
routing-finding-router = Szukanie twojego routera…
routing-building-tunnels = Budowanie tuneli…
routing-not-in-use = Nieużywana.
routing-held-call = Zakończ połączenie, aby zmienić sieć.
routing-held-tor = Poczekaj, aż Tor skończy się łączyć.
routing-retrying-in = Ponowna próba za { $seconds } s.
routing-retry-now = Ponów teraz
routing-retry = Ponów
routing-choose-title = Wybierz sieć
routing-tor-title = Kieruj ruch przez Tor
routing-direct-title = Połączenie bezpośrednie
routing-route-through = Kieruj ruch przez { $network }
routing-spoken-connected = { $network }: połączono.
routing-spoken-failed = { $network }: nie udało się uruchomić.
routing-spoken-connecting = { $network }: łączenie.
routing-visit-tor = Odwiedź torproject.org
routing-use = Użyj: { $network }

## Tor

routing-tor-external = Użyj działającego Tora
routing-save = Zapisz
routing-find = Znajdź
routing-port = Port
routing-found-tor-browser = Znaleziono Tor Browser na porcie { $port }.
routing-found-tor = Znaleziono Tor na porcie { $port }.
routing-no-tor = Nie znaleziono Tora. Otwórz Tor Browser lub uruchom tor.
routing-bridges = Używaj mostków
routing-multi-circuit = Wiele obwodów
routing-bridges-none = Nie skonfigurowano mostków.
routing-bridges-count = { $count ->
    [one] Skonfigurowano { $count } mostek
    [few] Skonfigurowano { $count } mostki
    [many] Skonfigurowano { $count } mostków
   *[other] Skonfigurowano { $count } mostka
}
routing-obfs4-missing = Mostki obfs4 wymagają zainstalowanego obfs4proxy. Zapis się nie powiedzie, dopóki nie będzie dostępny.
routing-bridges-hint = Jeden mostek w wierszu. Zalecany obfs4 (omija DPI). Dla prywatnych mostków działa też zwykły IP:port z odciskiem.
routing-bridges-get = Pobierz mostki na bridges.torproject.org.
routing-apply-reconnect = Zastosuj i połącz ponownie
routing-circuit-new-tip = Zbuduj nowy obwód
routing-circuit-new = Nowy
routing-circuits = Obwody
routing-circuit-active = Aktywny obwód
routing-circuits-external = Obwody buduje ten Tor. Nowy daje każdemu serwerowi świeży obwód.
routing-circuits-active = { $count ->
    [one] aktywny obwód
    [few] aktywne obwody
    [many] aktywnych obwodów
   *[other] aktywnego obwodu
}
routing-circuits-across = { $hosts ->
    [one] dla { $hosts } hosta. Obwód każdego jest w jego informacjach.
    [few] dla { $hosts } przekaźników i serwerów. Obwód każdego jest w jego informacjach.
    [many] dla { $hosts } przekaźników i serwerów. Obwód każdego jest w jego informacjach.
   *[other] dla { $hosts } przekaźników i serwerów. Obwód każdego jest w jego informacjach.
}
routing-circuit-building = Budowanie obwodu…
routing-circuit-failed = Niepowodzenie: { $error }
routing-circuit-none = Brak aktywnego obwodu.
routing-hop-guard = Strażnik
routing-hop-middle = Środkowy
routing-hop-exit = Wyjściowy
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Mostek

## I2P

routing-connection = Połączenie
routing-test = Testuj
routing-router = Router
routing-signs-in-as = Loguje się jako { $user }.
routing-remove = Usuń
routing-sam-password = Hasło SAM
routing-username = Nazwa użytkownika
routing-password = Hasło
routing-add-sam-password = Dodaj hasło SAM
routing-address = Adres
routing-address-account = twoje przekaźniki
routing-address-shared = inne serwery
routing-new-address = Nowy adres
routing-renew = Odnów
routing-i2p-only = Tylko I2P
routing-stranded = Żaden z twoich przekaźników nie jest w I2P.
routing-open-network = Otwarta sieć
routing-only-note = Tylko serwery I2P i dodane przez ciebie adresy I2P.
routing-outproxies = Outproxy
routing-reset = Resetuj
routing-move-up = Przesuń w górę
routing-move-down = Przesuń w dół
routing-stale = Ostatnio znane. I2P nie jest połączone.
routing-on = Wł.
routing-off = Wył.
routing-name = Nazwa
routing-add-outproxy = Dodaj outproxy
routing-outproxies-max = Możesz dodać do { $count } outproxy.
routing-foot = Działa z i2pd lub Java I2P z włączonym SAM.
routing-health-untried = Nie próbowano
routing-health-resting = Odpoczynek { $minutes } min
routing-health-failing = Zawodzi
routing-health-ok = OK
routing-health-ok-except = OK, oprócz portu { $ports }
routing-health-refuses = Odrzuca port { $ports }
routing-health-unreached = Jeszcze nie osiągnięto

## The line over the chat list while the network holds traffic back. The pane is narrow, so
## these are short.

routing-notice-router-unreachable = Router I2P nie odpowiada.
routing-notice-sam-refused = Ten port nie jest routerem I2P.
routing-notice-sam-too-old = Router I2P za stary dla Vectora.
routing-notice-sam-auth-required = Router I2P prosi o hasło.
routing-notice-sam-auth-failed = Router I2P odrzucił hasło.
routing-notice-session-failed = Router I2P nie mógł otworzyć sesji.
routing-notice-session-lost = Ponowne łączenie z I2P.
routing-notice-tor-failed = Tor nie mógł się połączyć.
routing-notice-not-starting = { $network } się nie uruchamia.
routing-notice-unnamed-not-starting = Sieć się nie uruchamia.
routing-notice-stranded = Tryb tylko I2P jest włączony, a żaden z twoich przekaźników nie jest w I2P.
routing-notice-no-outproxy = Żaden outproxy nie jest teraz osiągalny.

## Routing's popups, toasts and notes

routing-new-address-toast = Używany jest nowy adres I2P.
routing-port-auto = Auto
routing-i2p-only-ask = Włączyć tryb tylko I2P?
routing-i2p-only-ask-text = Żaden z twoich przekaźników nie jest w I2P. Włączyć tryb tylko I2P mimo to?
routing-i2p-only-ask-confirm = Włącz
routing-outproxy-remove-ask = Usunąć { $name }?
routing-outproxy-remove-text = Vector przestanie używać tego outproxy.
routing-outproxies-reset-ask = Użyć wbudowanych outproxy?
routing-outproxies-reset-own = Twoje własne outproxy zostaną usunięte.
routing-outproxies-reset-order = Wraca wbudowana kolejność.
routing-address-copied = Adres skopiowany
routing-no-router = Żaden router I2P nie odpowiedział na porcie { $port }.
routing-switch-i2p-ask = Przełączyć na I2P?
routing-switch-i2p-text = { $reason } Przełączyć mimo to?
routing-switch = Przełącz
routing-keep-realtime-ask = Zachować sesję Mini aplikacji?
routing-keep-realtime-text = Łączy się bezpośrednio, poza { $network }.
routing-keep-realtime-end = Zakończ ją, aby cały ruch został w { $network }.
routing-keep = Zachowaj
routing-end = Zakończ
routing-bridges-add-apply = Dodaj linie mostków, potem Zastosuj.
routing-bridges-add-save = Dodaj linie mostków, potem Zapisz.
routing-bridges-enabling = Włączanie mostków, ponowne łączenie…
routing-bridges-disabling = Wyłączanie mostków, ponowne łączenie…
routing-bridges-applying = Stosowanie i ponowne łączenie…
routing-bridges-saving = Zapisywanie…
routing-bridges-enabled = Mostki włączone. Tor połączył się ponownie.
routing-bridges-disabled = Mostki wyłączone. Tor połączył się ponownie bezpośrednio.
routing-bridges-on = Mostki włączone. Tor połączy się przez nie.
routing-bridges-off = Mostki wyłączone. Tor połączy się bezpośrednio.
routing-bridges-saved = Mostki zapisane. Tor będzie ich używać.
routing-bridges-applied = Mostki zastosowane. Tor połączył się ponownie.
routing-port-range = Podaj port od 1 do 65535.

## Why a network change was refused

routing-pref-not-loaded = Preferencja sieci nie jest wczytana.
routing-change-before-login = Sieć można tu zmienić tylko przed zalogowaniem.
routing-finish-signer = Najpierw dokończ lub anuluj połączenie z aplikacją podpisującą.
routing-end-call = Zakończ połączenie, aby zmienić sieć.
routing-save-failed = Nie udało się zapisać wyboru sieci. Obowiązuje do ponownego uruchomienia Vectora.
routing-alias-needs-network = Użyj Tor lub I2P, aby sprawdzić ten adres.
routing-alias-own-relays = Vector sprawdza to tylko dla twoich własnych przekaźników.
routing-tor-before-login = Tor można tu przełączyć tylko przed zalogowaniem.
routing-circuit-timeout = Przekroczono czas budowania/odczytu obwodu (20 s)
