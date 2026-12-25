### nl: machine-drafted, awaiting review by native speakers.

routing-standard = Standaard
routing-in-use = In gebruik
routing-choose = Kies hoe Vector verbinding maakt.
routing-missing = Deze versie van Vector ondersteunt { $network } niet.
routing-direct-note = Maakt rechtstreeks verbinding met relays en servers.
routing-connected = Verbonden.
routing-bootstrapping-at = Opstarten: { $percent }%…
routing-bootstrapping = Opstarten…
routing-failed = Starten mislukt.
routing-starting = Starten…
routing-connected-inside = Alleen binnen I2P verbonden.
routing-finding-router = Je router zoeken…
routing-building-tunnels = Tunnels bouwen…
routing-not-in-use = Niet in gebruik.
routing-held-call = Beëindig het gesprek om van netwerk te wisselen.
routing-held-tor = Wacht tot Tor verbonden is.
routing-retrying-in = Nieuwe poging over { $seconds } s.
routing-retry-now = Nu opnieuw proberen
routing-retry = Opnieuw proberen
routing-choose-title = Kies een netwerk
routing-tor-title = Verkeer via Tor sturen
routing-direct-title = Rechtstreekse verbinding
routing-route-through = Verkeer via { $network } sturen
routing-spoken-connected = { $network } verbonden.
routing-spoken-failed = { $network } kan niet starten.
routing-spoken-connecting = Verbinden met { $network }.
routing-visit-tor = Bezoek torproject.org
routing-use = { $network } gebruiken

## Tor

routing-tor-external = Actieve Tor gebruiken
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
routing-obfs4-missing = Voor obfs4-bridges moet obfs4proxy geïnstalleerd zijn. Tot die tijd lukt opslaan niet.
routing-bridges-hint = Eén bridge per regel. obfs4 is aanbevolen (omzeilt DPI). Voor privébridges werkt ook een gewone regel met IP:poort en vingerafdruk.
routing-bridges-get = Haal bridges op via bridges.torproject.org.
routing-apply-reconnect = Toepassen en opnieuw verbinden
routing-circuit-new-tip = Nieuw circuit opbouwen
routing-circuit-new = Nieuw
routing-circuits = Circuits
routing-circuit-active = Actief circuit
routing-circuits-external = Die Tor bouwt de circuits. Met Nieuw krijgt elke server een nieuw circuit.
routing-circuits-active = { $count ->
    [one] actief circuit
   *[other] actieve circuits
}
routing-circuits-across = { $hosts ->
    [one] naar { $hosts } server. Je vindt het circuit bij de info.
   *[other] naar { $hosts } relays en servers. Je vindt elk circuit bij de info.
}
routing-circuit-building = Circuit opbouwen…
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
routing-only-note = Alleen I2P-servers en I2P-adressen die je zelf hebt toegevoegd.
routing-outproxies = Outproxy's
routing-reset = Terugzetten
routing-move-up = Omhoog
routing-move-down = Omlaag
routing-stale = Laatst bekend. I2P is niet verbonden.
routing-on = Aan
routing-off = Uit
routing-name = Naam
routing-add-outproxy = Outproxy toevoegen
routing-outproxies-max = Je kunt maximaal { $count } outproxy's toevoegen.
routing-foot = Werkt met i2pd of Java I2P met SAM ingeschakeld.
routing-health-untried = Niet geprobeerd
routing-health-resting = Pauze van { $minutes } m
routing-health-failing = Werkt niet
routing-health-ok = OK
routing-health-ok-except = OK, behalve poort { $ports }
routing-health-refuses = Weigert poort { $ports }
routing-health-unreached = Nog niet bereikt

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = De I2P-router reageert niet.
routing-notice-sam-refused = Die poort is geen I2P-router.
routing-notice-sam-too-old = De I2P-router is te oud voor Vector.
routing-notice-sam-auth-required = De I2P-router vraagt om een wachtwoord.
routing-notice-sam-auth-failed = De I2P-router accepteert het wachtwoord niet.
routing-notice-session-failed = De I2P-router kan geen sessie openen.
routing-notice-session-lost = Opnieuw verbinden met I2P.
routing-notice-tor-failed = Tor kan geen verbinding maken.
routing-notice-not-starting = { $network } start niet op.
routing-notice-unnamed-not-starting = Het netwerk start niet op.
routing-notice-stranded = ‘Alleen I2P’ staat aan en geen van je relays zit op I2P.
routing-notice-no-outproxy = Er is nu geen outproxy bereikbaar.

## Routing's popups, toasts and notes

routing-new-address-toast = Nieuw I2P-adres in gebruik.
routing-port-auto = Auto
routing-i2p-only-ask = ‘Alleen I2P’ aanzetten?
routing-i2p-only-ask-text = Geen van je relays zit op I2P. ‘Alleen I2P’ toch aanzetten?
routing-i2p-only-ask-confirm = Aanzetten
routing-outproxy-remove-ask = { $name } verwijderen?
routing-outproxy-remove-text = Vector gebruikt deze outproxy dan niet meer.
routing-outproxies-reset-ask = De ingebouwde outproxy's gebruiken?
routing-outproxies-reset-own = Je eigen outproxy's worden verwijderd.
routing-outproxies-reset-order = De standaardvolgorde komt terug.
routing-address-copied = Adres gekopieerd
routing-no-router = Er reageert geen I2P-router op poort { $port }.
routing-switch-i2p-ask = Overschakelen naar I2P?
routing-switch-i2p-text = { $reason } Toch overschakelen?
routing-switch = Overschakelen
routing-keep-realtime-ask = Je mini-appsessie behouden?
routing-keep-realtime-text = De mini-app maakt rechtstreeks verbinding, buiten { $network } om.
routing-keep-realtime-end = Beëindig de sessie om alles via { $network } te laten lopen.
routing-keep = Behouden
routing-end = Beëindigen
routing-bridges-add-apply = Voeg bridges toe en kies daarna Toepassen.
routing-bridges-add-save = Voeg bridges toe en kies daarna Opslaan.
routing-bridges-enabling = Bridges inschakelen, opnieuw verbinden…
routing-bridges-disabling = Bridges uitschakelen, opnieuw verbinden…
routing-bridges-applying = Toepassen en opnieuw verbinden…
routing-bridges-saving = Opslaan…
routing-bridges-enabled = Bridges aangezet. Tor is opnieuw verbonden.
routing-bridges-disabled = Bridges uitgezet. Tor is rechtstreeks opnieuw verbonden.
routing-bridges-on = Bridges staan aan. Tor maakt via de bridges verbinding.
routing-bridges-off = Bridges staan uit. Tor maakt rechtstreeks verbinding.
routing-bridges-saved = Bridges opgeslagen. Tor gaat ze gebruiken.
routing-bridges-applied = Bridges toegepast. Tor is opnieuw verbonden.
routing-port-range = Voer een poort van 1 tot 65535 in.

## Why a network change was refused

routing-pref-not-loaded = Je netwerkkeuze is niet geladen.
routing-change-before-login = Het netwerk kun je hier alleen wijzigen voordat je inlogt.
routing-finish-signer = Rond eerst de verbinding met je ondertekenapp af, of annuleer die.
routing-end-call = Beëindig het gesprek om van netwerk te wisselen.
routing-save-failed = Netwerkkeuze opslaan mislukt. De keuze geldt tot je Vector opnieuw start.
routing-alias-needs-network = Gebruik Tor of I2P om dit adres te controleren.
routing-alias-own-relays = Vector zoekt deze alleen op voor je eigen relays.
routing-tor-before-login = Tor kun je hier alleen aan- of uitzetten voordat je inlogt.
routing-circuit-timeout = Het opbouwen van het circuit duurde te lang (20 s)
