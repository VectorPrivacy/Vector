### ro: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = În uz

routing-choose = Alege cum se conectează Vector.

routing-missing = Această versiune nu include { $network }.

routing-direct-note = Se conectează direct la relee și servere.

routing-connected = Conectat.

routing-bootstrapping-at = Se inițializează { $percent }%…

routing-bootstrapping = Se inițializează…

routing-failed = Pornirea a eșuat.

routing-starting = Se pornește…

routing-connected-inside = Conectat doar în interiorul I2P.

routing-finding-router = Se caută routerul tău…

routing-building-tunnels = Se construiesc tuneluri…

routing-not-in-use = Nu este folosit.

routing-held-call = Încheie apelul pentru a schimba rețeaua.

routing-held-tor = Așteaptă până se termină conectarea Tor.

routing-retrying-in = Se reîncearcă în { $seconds } s.

routing-retry-now = Reîncearcă acum

routing-retry = Reîncearcă

routing-choose-title = Alege o rețea

routing-tor-title = Direcționează traficul prin Tor

routing-direct-title = Conexiune directă

routing-route-through = Direcționează traficul prin { $network }

routing-spoken-connected = { $network } conectat.

routing-spoken-failed = { $network } nu a putut porni.

routing-spoken-connecting = { $network } se conectează.

routing-visit-tor = Vizitează torproject.org

routing-use = Folosește { $network }

routing-tor-external = Folosește Tor-ul deja pornit

routing-save = Salvează

routing-find = Caută

routing-port = Port

routing-found-tor-browser = Tor Browser găsit pe portul { $port }.

routing-found-tor = Tor găsit pe portul { $port }.

routing-no-tor = Tor nu a fost găsit. Deschide Tor Browser sau pornește tor.

routing-bridges = Folosește punți

routing-multi-circuit = Circuite multiple

routing-bridges-none = Nicio punte configurată.

routing-bridges-count = { $count ->
    [one] { $count } punte configurată
    [few] { $count } punți configurate
   *[other] { $count } de punți configurate
}

routing-obfs4-missing = Punțile obfs4 necesită obfs4proxy instalat. Nu vei putea salva până nu este disponibil.

routing-bridges-hint = O punte pe linie. Se recomandă obfs4 (ocolește DPI). Formatul simplu IP:port amprentă funcționează și pentru punți private.

routing-bridges-get = Obține punți la bridges.torproject.org.

routing-apply-reconnect = Aplică și reconectează

routing-circuit-new-tip = Construiește un circuit nou

routing-circuit-new = Nou

routing-circuits = Circuite

routing-circuit-active = Circuit activ

routing-circuits-external = Acel Tor construiește circuitele. „Nou” îi dă fiecărui server unul nou.

routing-circuits-active = { $count ->
    [one] circuit activ
    [few] circuite active
   *[other] de circuite active
}

routing-circuits-across = { $hosts ->
    [one] pe { $hosts } server. Circuitul fiecăruia se află în informațiile lui.
    [few] pe { $hosts } relee și servere. Circuitul fiecăruia se află în informațiile lui.
   *[other] pe { $hosts } de relee și servere. Circuitul fiecăruia se află în informațiile lui.
}

routing-circuit-building = Se construiește circuitul…

routing-circuit-failed = Eșuat: { $error }

routing-circuit-none = Niciun circuit activ.

routing-hop-guard = Gardă

routing-hop-middle = Intermediar

routing-hop-exit = Ieșire

routing-hop-onion = Onion

routing-hop-rendezvous = Punct de întâlnire

routing-hop-bridge = { $position } · Punte

routing-connection = Conexiune

routing-test = Testează

routing-router = Router

routing-signs-in-as = Se autentifică ca { $user }.

routing-remove = Elimină

routing-sam-password = Parolă SAM

routing-username = Nume de utilizator

routing-password = Parolă

routing-add-sam-password = Adaugă parolă SAM

routing-address = Adresă

routing-address-account = releele tale

routing-address-shared = alte servere

routing-new-address = Adresă nouă

routing-renew = Reînnoiește

routing-i2p-only = Doar I2P

routing-stranded = Niciunul dintre releele tale nu este pe I2P.

routing-open-network = Rețea deschisă

routing-only-note = Doar servere I2P și adrese I2P pe care le-ai adăugat.

routing-outproxies = Outproxy-uri

routing-reset = Resetează

routing-move-up = Mută în sus

routing-move-down = Mută în jos

routing-stale = Ultima cunoscută. I2P nu este conectat.

routing-on = Pornit

routing-off = Oprit

routing-name = Nume

routing-add-outproxy = Adaugă outproxy

routing-outproxies-max = Poți adăuga cel mult { $count } outproxy-uri.

routing-foot = Funcționează cu i2pd sau Java I2P cu SAM activat.

routing-health-untried = Neîncercat

routing-health-resting = În pauză { $minutes } min

routing-health-failing = Eșuează

routing-health-ok = OK

routing-health-ok-except = OK, nu pe portul { $ports }

routing-health-refuses = Refuză portul { $ports }

routing-health-unreached = Încă necontactat

routing-notice-router-unreachable = Routerul I2P nu răspunde.

routing-notice-sam-refused = Acel port nu este un router I2P.

routing-notice-sam-too-old = Routerul I2P este prea vechi pentru Vector.

routing-notice-sam-auth-required = Routerul I2P cere o parolă.

routing-notice-sam-auth-failed = Routerul I2P a refuzat parola.

routing-notice-session-failed = Routerul I2P nu a putut deschide o sesiune.

routing-notice-session-lost = Se reconectează la I2P.

routing-notice-tor-failed = Tor nu s-a putut conecta.

routing-notice-not-starting = { $network } nu pornește.

routing-notice-unnamed-not-starting = Rețeaua nu pornește.

routing-notice-stranded = Modul Doar I2P este activ și niciunul dintre releele tale nu este pe I2P.

routing-notice-no-outproxy = Niciun outproxy nu este accesibil acum.

routing-new-address-toast = Se folosește o adresă I2P nouă.

routing-port-auto = Automat

routing-i2p-only-ask = Activezi Doar I2P?

routing-i2p-only-ask-text = Niciunul dintre releele tale nu este pe I2P. Activezi Doar I2P oricum?

routing-i2p-only-ask-confirm = Activează

routing-outproxy-remove-ask = Elimini { $name }?

routing-outproxy-remove-text = Vector nu va mai folosi acest outproxy.

routing-outproxies-reset-ask = Folosești outproxy-urile încorporate?

routing-outproxies-reset-own = Outproxy-urile tale vor fi eliminate.

routing-outproxies-reset-order = Revine ordinea încorporată.

routing-address-copied = Adresă copiată

routing-no-router = Niciun router I2P nu a răspuns pe portul { $port }.

routing-switch-i2p-ask = Treci la I2P?

routing-switch-i2p-text = { $reason } Treci oricum?

routing-switch = Treci

routing-keep-realtime-ask = Păstrezi sesiunea Mini App?

routing-keep-realtime-text = Se conectează direct, în afara { $network }.

routing-keep-realtime-end = Încheie-o pentru a păstra totul pe { $network }.

routing-keep = Păstrează

routing-end = Încheie

routing-bridges-add-apply = Adaugă linii de punți, apoi apasă Aplică.

routing-bridges-add-save = Adaugă linii de punți, apoi apasă Salvează.

routing-bridges-enabling = Se activează punțile, se reconectează…

routing-bridges-disabling = Se dezactivează punțile, se reconectează…

routing-bridges-applying = Se aplică și se reconectează…

routing-bridges-saving = Se salvează…

routing-bridges-enabled = Punți activate. Tor s-a reconectat.

routing-bridges-disabled = Punți dezactivate. Tor s-a reconectat direct.

routing-bridges-on = Punți activate. Tor se va conecta prin ele.

routing-bridges-off = Punți dezactivate. Tor se va conecta direct.

routing-bridges-saved = Punți salvate. Tor le va folosi.

routing-bridges-applied = Punți aplicate. Tor s-a reconectat.

routing-port-range = Introdu un port de la 1 la 65535.

routing-pref-not-loaded = Preferința de rețea nu este încărcată.

routing-change-before-login = Rețeaua poate fi schimbată aici doar înainte de autentificare.

routing-finish-signer = Termină sau anulează mai întâi conexiunea cu semnatarul.

routing-end-call = Încheie apelul pentru a schimba rețeaua.

routing-save-failed = Alegerea rețelei nu a putut fi salvată. Se aplică până la repornirea Vector.

routing-alias-needs-network = Folosește Tor sau I2P pentru a verifica această adresă.

routing-alias-own-relays = Vector le caută doar pentru releele tale.

routing-tor-before-login = Tor poate fi comutat aici doar înainte de autentificare.

routing-circuit-timeout = Timp expirat la construirea/citirea circuitului (20 s)
