### hu: machine-drafted, awaiting review by native speakers.

routing-standard = Normál

routing-in-use = Használatban

routing-choose = Válaszd ki, hogyan csatlakozzon a Vector.

routing-missing = Ebből a verzióból hiányzik: { $network }

routing-direct-note = Közvetlenül csatlakozik a relékhez és a szerverekhez.

routing-connected = Csatlakozva.

routing-bootstrapping-at = Indítás { $percent }%…

routing-bootstrapping = Indítás…

routing-failed = Nem sikerült elindítani.

routing-starting = Indítás…

routing-connected-inside = Csak az I2P-n belül van kapcsolat.

routing-finding-router = A router keresése…

routing-building-tunnels = Alagutak építése…

routing-not-in-use = Nincs használatban.

routing-held-call = Hálózatváltáshoz előbb fejezd be a hívást.

routing-held-tor = Várd meg, amíg a Tor csatlakozik.

routing-retrying-in = Újrapróbálás { $seconds } mp múlva.

routing-retry-now = Újrapróbálás most

routing-retry = Újra

routing-choose-title = Hálózat kiválasztása

routing-tor-title = Forgalom irányítása Toron át

routing-direct-title = Közvetlen kapcsolat

routing-route-through = Forgalom irányítása ezen át: { $network }

routing-spoken-connected = Csatlakozva: { $network }.

routing-spoken-failed = Nem sikerült elindítani: { $network }.

routing-spoken-connecting = Csatlakozás: { $network }.

routing-visit-tor = A torproject.org megnyitása

routing-use = Használat: { $network }

routing-tor-external = Már futó Tor használata

routing-save = Mentés

routing-find = Keresés

routing-port = Port

routing-found-tor-browser = Megvan a Tor Browser, port: { $port }.

routing-found-tor = Megvan a Tor, port: { $port }.

routing-no-tor = Nem található a Tor. Nyisd meg a Tor Browsert, vagy indítsd el a tor programot.

routing-bridges = Hidak használata

routing-multi-circuit = Több áramkör

routing-bridges-none = Nincs beállítva híd.

routing-bridges-count = { $count ->
    [one] { $count } híd beállítva
   *[other] { $count } híd beállítva
}

routing-obfs4-missing = Az obfs4-hidakhoz telepítened kell az obfs4proxyt. Amíg nincs meg, nem lehet menteni.

routing-bridges-hint = Soronként egy híd. Az obfs4-et ajánljuk (megkerüli a DPI-t). Privát hidaknál a sima IP:port ujjlenyomat forma is működik.

routing-bridges-get = Hidakat itt kérhetsz: bridges.torproject.org.

routing-apply-reconnect = Alkalmazás és újracsatlakozás

routing-circuit-new-tip = Új áramkör építése

routing-circuit-new = Új

routing-circuits = Áramkörök

routing-circuit-active = Aktív áramkör

routing-circuits-external = Az áramköröket az a már futó Tor építi. Az „Új” gombbal minden szerver újat kap.

routing-circuits-active = { $count ->
    [one] aktív áramkör
   *[other] aktív áramkör
}

routing-circuits-across = { $hosts ->
    [one] { $hosts } szerverhez. Az áramkörét az adatainál látod.
   *[other] { $hosts } reléhez és szerverhez. Az áramkörüket az adataiknál látod.
}

routing-circuit-building = Áramkör építése…

routing-circuit-failed = Sikertelen: { $error }

routing-circuit-none = Nincs aktív áramkör.

routing-hop-guard = Belépő

routing-hop-middle = Középső

routing-hop-exit = Kilépő

routing-hop-onion = Onion

routing-hop-rendezvous = Találkozópont

routing-hop-bridge = { $position } · Híd

routing-connection = Kapcsolat

routing-test = Teszt

routing-router = Router

routing-signs-in-as = Bejelentkezési név: { $user }.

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

routing-stranded = Egyik reléd sincs az I2P-n.

routing-open-network = Nyílt hálózat

routing-only-note = Csak I2P-szerverek és az általad hozzáadott I2P-címek.

routing-outproxies = Outproxyk

routing-reset = Visszaállítás

routing-move-up = Fel

routing-move-down = Le

routing-stale = Utolsó ismert adat. Az I2P nem csatlakozik.

routing-on = Be

routing-off = Ki

routing-name = Név

routing-add-outproxy = Outproxy hozzáadása

routing-outproxies-max = Legfeljebb { $count } outproxyt adhatsz hozzá.

routing-foot = i2pd-vel vagy Java I2P-vel működik, bekapcsolt SAM mellett.

routing-health-untried = Még nem próbáltuk

routing-health-resting = Pihen: { $minutes } perc

routing-health-failing = Hibázik

routing-health-ok = OK

routing-health-ok-except = OK, kivéve ezt a portot: { $ports }

routing-health-refuses = Elutasított port: { $ports }

routing-health-unreached = Még nem értük el

routing-notice-router-unreachable = Az I2P-router nem válaszol.

routing-notice-sam-refused = Ezen a porton nem I2P-router fut.

routing-notice-sam-too-old = Az I2P-router túl régi a Vectorhoz.

routing-notice-sam-auth-required = Az I2P-router jelszót kér.

routing-notice-sam-auth-failed = Az I2P-router elutasította a jelszót.

routing-notice-session-failed = Az I2P-router nem tudott munkamenetet nyitni.

routing-notice-session-lost = Újracsatlakozás az I2P-hez.

routing-notice-tor-failed = A Tor nem tudott csatlakozni.

routing-notice-not-starting = Nem indul: { $network }.

routing-notice-unnamed-not-starting = A hálózat nem indul.

routing-notice-stranded = A „Csak I2P” be van kapcsolva, de egyik reléd sincs az I2P-n.

routing-notice-no-outproxy = Most egyetlen outproxy sem érhető el.

routing-new-address-toast = Új I2P-cím van használatban.

routing-port-auto = Auto

routing-i2p-only-ask = Bekapcsolod a „Csak I2P” módot?

routing-i2p-only-ask-text = Egyik reléd sincs az I2P-n. Így is bekapcsolod a „Csak I2P” módot?

routing-i2p-only-ask-confirm = Bekapcsolás

routing-outproxy-remove-ask = Eltávolítod ezt: { $name }?

routing-outproxy-remove-text = A Vector többé nem használja ezt az outproxyt.

routing-outproxies-reset-ask = Visszatérsz a beépített outproxykhoz?

routing-outproxies-reset-own = A saját outproxyid törlődnek.

routing-outproxies-reset-order = Visszaáll a beépített sorrend.

routing-address-copied = Cím másolva

routing-no-router = Nem válaszolt I2P-router ezen a porton: { $port }.

routing-switch-i2p-ask = Átváltasz I2P-re?

routing-switch-i2p-text = { $reason } Így is átváltasz?

routing-switch = Váltás

routing-keep-realtime-ask = Megtartod a miniapp kapcsolatát?

routing-keep-realtime-text = Közvetlenül csatlakozik, ezen a hálózaton kívül: { $network }.

routing-keep-realtime-end = Fejezd be, ha azt szeretnéd, hogy minden itt maradjon: { $network }.

routing-keep = Megtartás

routing-end = Befejezés

routing-bridges-add-apply = Adj hozzá hidakat, majd nyomd meg az „Alkalmazás” gombot.

routing-bridges-add-save = Adj hozzá hidakat, majd nyomd meg a „Mentés” gombot.

routing-bridges-enabling = Hidak bekapcsolása, újracsatlakozás…

routing-bridges-disabling = Hidak kikapcsolása, újracsatlakozás…

routing-bridges-applying = Alkalmazás és újracsatlakozás…

routing-bridges-saving = Mentés…

routing-bridges-enabled = A hidak be vannak kapcsolva. A Tor újra csatlakozott.

routing-bridges-disabled = A hidak ki vannak kapcsolva. A Tor közvetlenül csatlakozott újra.

routing-bridges-on = A hidak be vannak kapcsolva. A Tor rajtuk át csatlakozik.

routing-bridges-off = A hidak ki vannak kapcsolva. A Tor közvetlenül csatlakozik.

routing-bridges-saved = Hidak mentve. A Tor ezeket fogja használni.

routing-bridges-applied = Hidak alkalmazva. A Tor újra csatlakozott.

routing-port-range = 1 és 65535 közötti portot adj meg.

routing-pref-not-loaded = A hálózati beállítás még nem töltődött be.

routing-change-before-login = Itt csak bejelentkezés előtt válthatsz hálózatot.

routing-finish-signer = Előbb fejezd be vagy szakítsd meg az aláíró csatlakoztatását.

routing-end-call = Hálózatváltáshoz előbb fejezd be a hívást.

routing-save-failed = Nem sikerült menteni a hálózatot. A Vector újraindításáig lesz érvényben.

routing-alias-needs-network = A cím ellenőrzéséhez Tor vagy I2P kell.

routing-alias-own-relays = A Vector csak a saját reléidhez keres ilyen címet.

routing-tor-before-login = A Tort itt csak bejelentkezés előtt kapcsolhatod be vagy ki.

routing-circuit-timeout = Az áramkör felépítése vagy lekérése túl sokáig tartott (20 mp)
