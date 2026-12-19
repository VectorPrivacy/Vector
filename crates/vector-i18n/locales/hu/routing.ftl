### hu: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = Használatban

routing-choose = Válaszd ki, hogyan csatlakozzon a Vector.

routing-missing = Ez a build nem tartalmazza ezt: { $network }.

routing-direct-note = Közvetlenül csatlakozik a relékhez és szerverekhez.

routing-connected = Csatlakozva.

routing-bootstrapping-at = Indítás { $percent }%…

routing-bootstrapping = Indítás…

routing-failed = Az indítás nem sikerült.

routing-starting = Indul…

routing-connected-inside = Csak az I2P-n belül csatlakozva.

routing-finding-router = Az útválasztód keresése…

routing-building-tunnels = Alagutak építése…

routing-not-in-use = Nincs használatban.

routing-held-call = Fejezd be a hívást a hálózatváltáshoz.

routing-held-tor = Várd meg, amíg a Tor csatlakozik.

routing-retrying-in = Újrapróbálás { $seconds } mp múlva.

routing-retry-now = Újrapróbálás most

routing-retry = Újra

routing-choose-title = Hálózat kiválasztása

routing-tor-title = Forgalom Toron át

routing-direct-title = Közvetlen kapcsolat

routing-route-through = Forgalom ezen át: { $network }

routing-spoken-connected = { $network } csatlakozva.

routing-spoken-failed = A(z) { $network } indítása nem sikerült.

routing-spoken-connecting = { $network } csatlakozik.

routing-visit-tor = torproject.org megnyitása

routing-use = { $network } használata

routing-tor-external = Futó Tor használata

routing-save = Mentés

routing-find = Keresés

routing-port = Port

routing-found-tor-browser = Tor Browser található a(z) { $port } porton.

routing-found-tor = Tor található a(z) { $port } porton.

routing-no-tor = Nem található Tor. Nyisd meg a Tor Browsert, vagy indítsd el a tor-t.

routing-bridges = Hidak használata

routing-multi-circuit = Többáramkörös

routing-bridges-none = Nincs beállított híd.

routing-bridges-count = { $count ->
    [one] { $count } híd beállítva
   *[other] { $count } híd beállítva
}

routing-obfs4-missing = Az obfs4 hidakhoz telepíteni kell az obfs4proxy-t. A mentés addig nem sikerül, amíg nem érhető el.

routing-bridges-hint = Soronként egy híd. Az obfs4 ajánlott (megkerüli a DPI-t). A sima IP:port ujjlenyomat is működik privát hidaknál.

routing-bridges-get = Hidak beszerzése: bridges.torproject.org.

routing-apply-reconnect = Alkalmazás és újracsatlakozás

routing-circuit-new-tip = Új áramkör építése

routing-circuit-new = Új

routing-circuits = Áramkörök

routing-circuit-active = Aktív áramkör

routing-circuits-external = Az a Tor építi az áramköröket. Az Új minden szervernek újat ad.

routing-circuits-active = { $count ->
    [one] aktív áramkör
   *[other] aktív áramkör
}

routing-circuits-across = { $hosts ->
    [one] { $hosts } gazdán át. Mindegyik áramköre az információiban van.
   *[other] { $hosts } relén és szerveren át. Mindegyik áramköre az információiban van.
}

routing-circuit-building = Áramkör építése…

routing-circuit-failed = Sikertelen: { $error }

routing-circuit-none = Nincs aktív áramkör.

routing-hop-guard = Guard

routing-hop-middle = Middle

routing-hop-exit = Exit

routing-hop-onion = Onion

routing-hop-rendezvous = Rendezvous

routing-hop-bridge = { $position } · Híd

routing-connection = Kapcsolat

routing-test = Teszt

routing-router = Útválasztó

routing-signs-in-as = Bejelentkezik mint { $user }.

routing-remove = Eltávolítás

routing-sam-password = SAM-jelszó

routing-username = Felhasználónév

routing-password = Jelszó

routing-add-sam-password = SAM-jelszó hozzáadása

routing-address = Cím

routing-address-account = a reléid

routing-address-shared = más szerverek

routing-new-address = Új cím

routing-renew = Megújítás

routing-i2p-only = Csak I2P

routing-stranded = A reléid egyike sincs I2P-n.

routing-open-network = Nyílt hálózat

routing-only-note = Csak I2P szerverek és az általad hozzáadott I2P címek.

routing-outproxies = Kimenő proxyk

routing-reset = Visszaállítás

routing-move-up = Fel

routing-move-down = Le

routing-stale = Utoljára ismert. Az I2P nincs csatlakoztatva.

routing-on = Be

routing-off = Ki

routing-name = Név

routing-add-outproxy = Kimenő proxy hozzáadása

routing-outproxies-max = Legfeljebb { $count } kimenő proxyt adhatsz hozzá.

routing-foot = Működik az i2pd-vel vagy a Java I2P-vel, bekapcsolt SAM mellett.

routing-health-untried = Nem próbálva

routing-health-resting = Pihen { $minutes } p

routing-health-failing = Hibás

routing-health-ok = OK

routing-health-ok-except = OK, kivéve a(z) { $ports } portot

routing-health-refuses = Elutasítja a(z) { $ports } portot

routing-health-unreached = Még nem elérve

routing-notice-router-unreachable = Az I2P útválasztó nem válaszol.

routing-notice-sam-refused = Ez a port nem I2P útválasztó.

routing-notice-sam-too-old = Az I2P útválasztó túl régi a Vectorhoz.

routing-notice-sam-auth-required = Az I2P útválasztó jelszót kér.

routing-notice-sam-auth-failed = Az I2P útválasztó elutasította a jelszót.

routing-notice-session-failed = Az I2P útválasztó nem tudott munkamenetet nyitni.

routing-notice-session-lost = Újracsatlakozás az I2P-hez.

routing-notice-tor-failed = A Tor nem tudott csatlakozni.

routing-notice-not-starting = A(z) { $network } nem indul.

routing-notice-unnamed-not-starting = A hálózat nem indul.

routing-notice-stranded = A Csak I2P be van kapcsolva, de a reléid egyike sincs I2P-n.

routing-notice-no-outproxy = Jelenleg egy kimenő proxy sem érhető el.

routing-new-address-toast = Új I2P cím használatban.

routing-port-auto = Auto

routing-i2p-only-ask = Bekapcsolod a Csak I2P módot?

routing-i2p-only-ask-text = A reléid egyike sincs I2P-n. Mégis bekapcsolod a Csak I2P módot?

routing-i2p-only-ask-confirm = Bekapcsolás

routing-outproxy-remove-ask = Eltávolítod: { $name }?

routing-outproxy-remove-text = A Vector nem használja tovább ezt a kimenő proxyt.

routing-outproxies-reset-ask = A beépített kimenő proxykat használod?

routing-outproxies-reset-own = A saját kimenő proxyid el lesznek távolítva.

routing-outproxies-reset-order = A beépített sorrend visszatér.

routing-address-copied = Cím másolva

routing-no-router = Egy I2P útválasztó sem válaszolt a(z) { $port } porton.

routing-switch-i2p-ask = Átváltasz I2P-re?

routing-switch-i2p-text = { $reason } Mégis átváltasz?

routing-switch = Váltás

routing-keep-realtime-ask = Megtartod a Mini App munkamenetedet?

routing-keep-realtime-text = Közvetlenül csatlakozik, a(z) { $network } hálózaton kívül.

routing-keep-realtime-end = Fejezd be, hogy minden a(z) { $network } hálózaton maradjon.

routing-keep = Megtartás

routing-end = Befejezés

routing-bridges-add-apply = Adj hozzá hídsorokat, majd Alkalmazás.

routing-bridges-add-save = Adj hozzá hídsorokat, majd Mentés.

routing-bridges-enabling = Hidak bekapcsolása, újracsatlakozás…

routing-bridges-disabling = Hidak kikapcsolása, újracsatlakozás…

routing-bridges-applying = Alkalmazás és újracsatlakozás…

routing-bridges-saving = Mentés…

routing-bridges-enabled = Hidak bekapcsolva. A Tor újracsatlakozott.

routing-bridges-disabled = Hidak kikapcsolva. A Tor közvetlenül csatlakozott újra.

routing-bridges-on = Hidak bekapcsolva. A Tor ezeken át csatlakozik.

routing-bridges-off = Hidak kikapcsolva. A Tor közvetlenül csatlakozik.

routing-bridges-saved = Hidak mentve. A Tor használni fogja őket.

routing-bridges-applied = Hidak alkalmazva. A Tor újracsatlakozott.

routing-port-range = Adj meg egy portot 1 és 65535 között.

routing-pref-not-loaded = A hálózati beállítás nincs betöltve.

routing-change-before-login = A hálózat itt csak bejelentkezés előtt módosítható.

routing-finish-signer = Előbb fejezd be vagy szakítsd meg az aláírókapcsolatot.

routing-end-call = Fejezd be a hívást a hálózatváltáshoz.

routing-save-failed = Nem sikerült menteni a hálózatválasztást. A Vector újraindításáig érvényes.

routing-alias-needs-network = Használj Tort vagy I2P-t a cím ellenőrzéséhez.

routing-alias-own-relays = A Vector ezeket csak a saját reléidhez keresi ki.

routing-tor-before-login = A Tor itt csak bejelentkezés előtt váltható.

routing-circuit-timeout = Időtúllépés az áramkör építésekor/olvasásakor (20 mp)
