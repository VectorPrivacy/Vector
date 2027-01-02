### cs: machine-drafted, awaiting review by native speakers.

routing-standard = Standardní

routing-in-use = Používá se

routing-choose = Vyber, jak se Vector připojuje.

routing-missing = Tato verze neobsahuje { $network }.

routing-direct-note = Připojuje se přímo k relayům a serverům.

routing-connected = Připojeno.

routing-bootstrapping-at = Spouštění { $percent } %…

routing-bootstrapping = Spouštění…

routing-failed = Spuštění se nezdařilo.

routing-starting = Spouští se…

routing-connected-inside = Připojeno jen uvnitř I2P.

routing-finding-router = Hledám tvůj router…

routing-building-tunnels = Vytvářím tunely…

routing-not-in-use = Nepoužívá se.

routing-held-call = Pro změnu sítě ukonči hovor.

routing-held-tor = Počkej, až se Tor připojí.

routing-retrying-in = Další pokus za { $seconds } s.

routing-retry-now = Zkusit hned

routing-retry = Zkusit znovu

routing-choose-title = Vyber síť

routing-tor-title = Směrovat provoz přes Tor

routing-direct-title = Přímé připojení

routing-route-through = Směrovat provoz přes { $network }

routing-spoken-connected = { $network } připojeno.

routing-spoken-failed = { $network } se nepodařilo spustit.

routing-spoken-connecting = { $network } se připojuje.

routing-visit-tor = Otevřít torproject.org

routing-use = Použít { $network }

routing-tor-external = Použít běžící Tor

routing-save = Uložit

routing-find = Najít

routing-port = Port

routing-found-tor-browser = Tor Browser nalezen na portu { $port }.

routing-found-tor = Tor nalezen na portu { $port }.

routing-no-tor = Tor nenalezen. Otevři Tor Browser nebo spusť tor.

routing-bridges = Použít bridge

routing-multi-circuit = Více okruhů

routing-bridges-none = Žádné bridge nejsou nastaveny.

routing-bridges-count = { $count ->
    [one] { $count } nastavený bridge
    [few] { $count } nastavené bridge
    [many] { $count } nastaveného bridge
   *[other] { $count } nastavených bridge
}

routing-obfs4-missing = Bridge obfs4 vyžadují nainstalovaný obfs4proxy. Do té doby se ukládání nezdaří.

routing-bridges-hint = Jeden bridge na řádek. Doporučujeme obfs4 (obchází DPI). Pro soukromé bridge funguje i prosté IP:port otisk.

routing-bridges-get = Bridge získáš na bridges.torproject.org.

routing-apply-reconnect = Použít a znovu připojit

routing-circuit-new-tip = Vytvořit nový okruh

routing-circuit-new = Nový

routing-circuits = Okruhy

routing-circuit-active = Aktivní okruh

routing-circuits-external = Okruhy vytváří ten Tor. Tlačítko Nový dá každému serveru nový okruh.

routing-circuits-active = { $count ->
    [one] aktivní okruh
    [few] aktivní okruhy
    [many] aktivního okruhu
   *[other] aktivních okruhů
}

routing-circuits-across = { $hosts ->
    [one] přes { $hosts } hostitele. Okruh každého je v jeho informacích.
    [few] přes { $hosts } relaye a servery. Okruh každého je v jeho informacích.
    [many] přes { $hosts } relaye a serveru. Okruh každého je v jeho informacích.
   *[other] přes { $hosts } relayů a serverů. Okruh každého je v jeho informacích.
}

routing-circuit-building = Vytvářím okruh…

routing-circuit-failed = Selhalo: { $error }

routing-circuit-none = Žádný aktivní okruh.

routing-hop-guard = Guard

routing-hop-middle = Middle

routing-hop-exit = Exit

routing-hop-onion = Onion

routing-hop-rendezvous = Rendezvous

routing-hop-bridge = { $position } · Bridge

routing-connection = Připojení

routing-test = Test

routing-router = Router

routing-signs-in-as = Přihlašuje se jako { $user }.

routing-remove = Odebrat

routing-sam-password = Heslo SAM

routing-username = Uživatelské jméno

routing-password = Heslo

routing-add-sam-password = Přidat heslo SAM

routing-address = Adresa

routing-address-account = tvé relaye

routing-address-shared = ostatní servery

routing-new-address = Nová adresa

routing-renew = Obnovit

routing-i2p-only = Jen I2P

routing-stranded = Žádný z tvých relayů není na I2P.

routing-open-network = Otevřená síť

routing-only-note = Jen servery I2P a adresy I2P, které jsi přidal(a).

routing-outproxies = Outproxy

routing-reset = Obnovit

routing-move-up = Posunout nahoru

routing-move-down = Posunout dolů

routing-stale = Naposledy známé. I2P není připojeno.

routing-on = Zap.

routing-off = Vyp.

routing-name = Název

routing-add-outproxy = Přidat outproxy

routing-outproxies-max = Můžeš přidat nejvýše { $count } outproxy.

routing-foot = Funguje s i2pd nebo Java I2P se zapnutým SAM.

routing-health-untried = Nezkoušeno

routing-health-resting = Odpočívá { $minutes } min

routing-health-failing = Selhává

routing-health-ok = OK

routing-health-ok-except = OK, kromě portu { $ports }

routing-health-refuses = Odmítá port { $ports }

routing-health-unreached = Zatím nedosaženo

routing-notice-router-unreachable = Router I2P neodpovídá.

routing-notice-sam-refused = Tento port není router I2P.

routing-notice-sam-too-old = Router I2P je pro Vector příliš starý.

routing-notice-sam-auth-required = Router I2P žádá heslo.

routing-notice-sam-auth-failed = Router I2P odmítl heslo.

routing-notice-session-failed = Router I2P nemohl otevřít relaci.

routing-notice-session-lost = Znovu se připojuji k I2P.

routing-notice-tor-failed = Tor se nepodařilo připojit.

routing-notice-not-starting = { $network } se nespouští.

routing-notice-unnamed-not-starting = Síť se nespouští.

routing-notice-stranded = Režim Jen I2P je zapnutý a žádný z tvých relayů není na I2P.

routing-notice-no-outproxy = Žádný outproxy teď není dostupný.

routing-new-address-toast = Používá se nová adresa I2P.

routing-port-auto = Auto

routing-i2p-only-ask = Zapnout Jen I2P?

routing-i2p-only-ask-text = Žádný z tvých relayů není na I2P. Přesto zapnout Jen I2P?

routing-i2p-only-ask-confirm = Zapnout

routing-outproxy-remove-ask = Odebrat { $name }?

routing-outproxy-remove-text = Vector přestane tento outproxy používat.

routing-outproxies-reset-ask = Použít vestavěné outproxy?

routing-outproxies-reset-own = Tvé vlastní outproxy budou odebrány.

routing-outproxies-reset-order = Vrátí se vestavěné pořadí.

routing-address-copied = Adresa zkopírována

routing-no-router = Na portu { $port } neodpověděl žádný router I2P.

routing-switch-i2p-ask = Přepnout na I2P?

routing-switch-i2p-text = { $reason } Přesto přepnout?

routing-switch = Přepnout

routing-keep-realtime-ask = Ponechat relaci Mini App?

routing-keep-realtime-text = Připojuje se přímo, mimo { $network }.

routing-keep-realtime-end = Ukonči ji, aby vše zůstalo v { $network }.

routing-keep = Ponechat

routing-end = Ukončit

routing-bridges-add-apply = Přidej řádky bridge a pak klepni na Použít.

routing-bridges-add-save = Přidej řádky bridge a pak klepni na Uložit.

routing-bridges-enabling = Zapínám bridge, připojuji znovu…

routing-bridges-disabling = Vypínám bridge, připojuji znovu…

routing-bridges-applying = Používám a připojuji znovu…

routing-bridges-saving = Ukládám…

routing-bridges-enabled = Bridge zapnuty. Tor se znovu připojil.

routing-bridges-disabled = Bridge vypnuty. Tor se znovu připojil přímo.

routing-bridges-on = Bridge zapnuty. Tor se připojí přes ně.

routing-bridges-off = Bridge vypnuty. Tor se připojí přímo.

routing-bridges-saved = Bridge uloženy. Tor je použije.

routing-bridges-applied = Bridge použity. Tor se znovu připojil.

routing-port-range = Zadej port od 1 do 65535.

routing-pref-not-loaded = Nastavení sítě není načteno.

routing-change-before-login = Síť lze zde změnit jen před přihlášením.

routing-finish-signer = Nejdřív dokonči nebo zruš připojení podepisovatele.

routing-end-call = Pro změnu sítě ukonči hovor.

routing-save-failed = Volbu sítě se nepodařilo uložit. Platí do restartu Vectoru.

routing-alias-needs-network = K ověření této adresy použij Tor nebo I2P.

routing-alias-own-relays = Vector je vyhledává jen pro tvé vlastní relaye.

routing-tor-before-login = Tor lze zde přepnout jen před přihlášením.

routing-circuit-timeout = Vypršel čas při vytváření/čtení okruhu (20 s)
