### nl: machine-drafted, awaiting review by native speakers.

routing-standard = Standaard
routing-in-use = In gebruik
routing-choose = Kies hoe Vector verbinding maakt.
routing-missing = Deze build bevat { $network } niet.
routing-direct-note = Maakt rechtstreeks verbinding met relays en servers.
routing-connected = Verbonden.
routing-bootstrapping-at = Opstarten { $percent }%…
routing-bootstrapping = Opstarten…
routing-failed = Starten mislukt.
routing-starting = Starten…
routing-connected-inside = Alleen binnen I2P verbonden.
routing-finding-router = Je router zoeken…
routing-building-tunnels = Tunnels bouwen…
routing-not-in-use = Niet in gebruik.
routing-held-call = Beëindig het gesprek om van netwerk te wisselen.
routing-held-tor = Wacht tot Tor klaar is met verbinden.
routing-retrying-in = Opnieuw proberen over { $seconds }s.
routing-retry-now = Nu opnieuw proberen
routing-retry = Opnieuw proberen
routing-choose-title = Kies een netwerk
routing-tor-title = Verkeer via Tor sturen
routing-direct-title = Directe verbinding
routing-route-through = Verkeer via { $network } sturen
routing-spoken-connected = { $network } verbonden.
routing-spoken-failed = { $network } kon niet starten.
routing-spoken-connecting = { $network } maakt verbinding.
routing-visit-tor = Bezoek torproject.org
routing-use = { $network } gebruiken

## Tor

routing-tor-external = Draaiende Tor gebruiken
routing-save = Opslaan
routing-find = Zoeken
routing-port = Poort
routing-found-tor-browser = Tor Browser gevonden op poort { $port }.
routing-found-tor = Tor gevonden op poort { $port }.
routing-no-tor = Geen Tor gevonden. Open Tor Browser of start tor.
routing-bridges = Bridges gebruiken
routing-multi-circuit = Meerdere circuits
routing-bridges-none = Geen bridges ingesteld.
routing-bridges-count = { $count ->
    [one] { $count } bridge ingesteld
   *[other] { $count } bridges ingesteld
}
routing-obfs4-missing = obfs4-bridges vereisen dat obfs4proxy is geïnstalleerd. Opslaan mislukt tot het beschikbaar is.
routing-bridges-hint = Eén bridge per regel. obfs4 aanbevolen (omzeilt DPI). Gewone IP:poort-vingerafdruk werkt ook voor privébridges.
routing-bridges-get = Haal bridges op via bridges.torproject.org.
routing-apply-reconnect = Toepassen en opnieuw verbinden
routing-circuit-new-tip = Een nieuw circuit bouwen
routing-circuit-new = Nieuw
routing-circuits = Circuits
routing-circuit-active = Actief circuit
routing-circuits-external = Die Tor bouwt de circuits. Met Nieuw krijgt elke server een nieuw circuit.
routing-circuits-active = { $count ->
    [one] actief circuit
   *[other] actieve circuits
}
routing-circuits-across = { $hosts ->
    [one] over { $hosts } host. Het circuit van elk staat in de info.
   *[other] over { $hosts } relays en servers. Het circuit van elk staat in de info.
}
routing-circuit-building = Circuit bouwen…
routing-circuit-failed = Mislukt: { $error }
routing-circuit-none = Geen actief circuit.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Bridge

## I2P

routing-connection = Verbinding
routing-test = Testen
routing-router = Router
routing-signs-in-as = Logt in als { $user }.
routing-remove = Verwijderen
routing-sam-password = SAM-wachtwoord
routing-username = Gebruikersnaam
routing-password = Wachtwoord
routing-add-sam-password = SAM-wachtwoord toevoegen
routing-address = Adres
routing-address-account = je relays
routing-address-shared = andere servers
routing-new-address = Nieuw adres
routing-renew = Vernieuwen
routing-i2p-only = Alleen I2P
routing-stranded = Geen van je relays zit op I2P.
routing-open-network = Open netwerk
routing-only-note = Alleen I2P-servers en I2P-adressen die je hebt toegevoegd.
routing-outproxies = Outproxy's
routing-reset = Terugzetten
routing-move-up = Omhoog
routing-move-down = Omlaag
routing-stale = Laatst bekend. I2P is niet verbonden.
routing-on = Aan
routing-off = Uit
routing-name = Naam
routing-add-outproxy = Outproxy toevoegen
routing-outproxies-max = Je kunt tot { $count } outproxy's toevoegen.
routing-foot = Werkt met i2pd of Java I2P met SAM ingeschakeld.
routing-health-untried = Niet geprobeerd
routing-health-resting = Rust { $minutes }m
routing-health-failing = Mislukt
routing-health-ok = OK
routing-health-ok-except = OK, niet poort { $ports }
routing-health-refuses = Weigert poort { $ports }
routing-health-unreached = Nog niet bereikt

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P-router antwoordt niet.
routing-notice-sam-refused = Die poort is geen I2P-router.
routing-notice-sam-too-old = I2P-router is te oud voor Vector.
routing-notice-sam-auth-required = I2P-router vraagt om een wachtwoord.
routing-notice-sam-auth-failed = I2P-router weigerde het wachtwoord.
routing-notice-session-failed = I2P-router kon geen sessie openen.
routing-notice-session-lost = Opnieuw verbinden met I2P.
routing-notice-tor-failed = Tor kon geen verbinding maken.
routing-notice-not-starting = { $network } start niet.
routing-notice-unnamed-not-starting = Het netwerk start niet.
routing-notice-stranded = Alleen I2P staat aan en geen van je relays zit op I2P.
routing-notice-no-outproxy = Er is nu geen outproxy bereikbaar.

## Routing's popups, toasts and notes

routing-new-address-toast = Nieuw I2P-adres in gebruik.
routing-port-auto = Auto
routing-i2p-only-ask = Alleen I2P aanzetten?
routing-i2p-only-ask-text = Geen van je relays zit op I2P. Alleen I2P toch aanzetten?
routing-i2p-only-ask-confirm = Aanzetten
routing-outproxy-remove-ask = { $name } verwijderen?
routing-outproxy-remove-text = Vector stopt met het gebruik van deze outproxy.
routing-outproxies-reset-ask = De ingebouwde outproxy's gebruiken?
routing-outproxies-reset-own = Je eigen outproxy's worden verwijderd.
routing-outproxies-reset-order = De ingebouwde volgorde komt terug.
routing-address-copied = Adres gekopieerd
routing-no-router = Geen I2P-router antwoordde op poort { $port }.
routing-switch-i2p-ask = Overschakelen naar I2P?
routing-switch-i2p-text = { $reason } Toch overschakelen?
routing-switch = Overschakelen
routing-keep-realtime-ask = Je mini-appsessie behouden?
routing-keep-realtime-text = Die verbindt rechtstreeks, buiten { $network } om.
routing-keep-realtime-end = Beëindig hem om alles op { $network } te houden.
routing-keep = Behouden
routing-end = Beëindigen
routing-bridges-add-apply = Voeg bridge-regels toe en kies dan Toepassen.
routing-bridges-add-save = Voeg bridge-regels toe en kies dan Opslaan.
routing-bridges-enabling = Bridges inschakelen, opnieuw verbinden…
routing-bridges-disabling = Bridges uitschakelen, opnieuw verbinden…
routing-bridges-applying = Toepassen en opnieuw verbinden…
routing-bridges-saving = Opslaan…
routing-bridges-enabled = Bridges ingeschakeld. Tor heeft opnieuw verbonden.
routing-bridges-disabled = Bridges uitgeschakeld. Tor heeft rechtstreeks opnieuw verbonden.
routing-bridges-on = Bridges aan. Tor verbindt erdoorheen.
routing-bridges-off = Bridges uit. Tor verbindt rechtstreeks.
routing-bridges-saved = Bridges opgeslagen. Tor gebruikt ze.
routing-bridges-applied = Bridges toegepast. Tor heeft opnieuw verbonden.
routing-port-range = Voer een poort van 1 tot 65535 in.

## Why a network change was refused

routing-pref-not-loaded = De netwerkvoorkeur is niet geladen.
routing-change-before-login = Het netwerk kan hier alleen vóór het inloggen worden gewijzigd.
routing-finish-signer = Rond eerst de verbinding met de ondertekenaar af of annuleer die.
routing-end-call = Beëindig het gesprek om van netwerk te wisselen.
routing-save-failed = Kon de netwerkkeuze niet opslaan. Ze geldt tot Vector opnieuw start.
routing-alias-needs-network = Gebruik Tor of I2P om dit adres te controleren.
routing-alias-own-relays = Vector zoekt deze alleen op voor je eigen relays.
routing-tor-before-login = Tor kan hier alleen vóór het inloggen worden ingeschakeld.
routing-circuit-timeout = Time-out bij bouwen/lezen van circuit (20s)
