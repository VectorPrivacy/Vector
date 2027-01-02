### nn: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = I bruk

routing-choose = Vel korleis Vector koplar til.

routing-missing = Denne utgåva av Vector har ikkje { $network }.

routing-direct-note = Koplar rett til relé og tenarar.

routing-connected = Tilkopla.

routing-bootstrapping-at = Startar opp, { $percent } %…

routing-bootstrapping = Startar opp…

routing-failed = Klarte ikkje å starte.

routing-starting = Startar…

routing-connected-inside = Tilkopla berre inne i I2P.

routing-finding-router = Ser etter ruteren din…

routing-building-tunnels = Byggjer tunnelar…

routing-not-in-use = Ikkje i bruk.

routing-held-call = Legg på før du byter nettverk.

routing-held-tor = Vent til Tor er ferdig med å kople til.

routing-retrying-in = Prøver igjen om { $seconds } s.

routing-retry-now = Prøv igjen no

routing-retry = Prøv igjen

routing-choose-title = Vel nettverk

routing-tor-title = Send trafikken gjennom Tor

routing-direct-title = Direkte tilkopling

routing-route-through = Send trafikken gjennom { $network }

routing-spoken-connected = { $network } er tilkopla.

routing-spoken-failed = { $network } klarte ikkje å starte.

routing-spoken-connecting = { $network } koplar til.

routing-visit-tor = Gå til torproject.org

routing-use = Bruk { $network }

routing-tor-external = Bruk Tor som alt køyrer

routing-save = Lagre

routing-find = Finn

routing-port = Port

routing-found-tor-browser = Fann Tor Browser på port { $port }.

routing-found-tor = Fann Tor på port { $port }.

routing-no-tor = Fann ikkje Tor. Opne Tor Browser eller start tor.

routing-bridges = Bruk bruer

routing-multi-circuit = Fleire krinsar

routing-bridges-none = Ingen bruer er sette opp.

routing-bridges-count = { $count ->
    [one] { $count } bru er sett opp
   *[other] { $count } bruer er sette opp
}

routing-obfs4-missing = obfs4-bruer krev at obfs4proxy er installert. Du kan ikkje lagre før programmet er på plass.

routing-bridges-hint = Éi bru per linje. Vi tilrår obfs4 (kjem forbi DPI). Vanleg IP:port og fingeravtrykk fungerer òg for private bruer.

routing-bridges-get = Skaff deg bruer på bridges.torproject.org.

routing-apply-reconnect = Bruk og kople til på nytt

routing-circuit-new-tip = Byggj ein ny krins

routing-circuit-new = Ny

routing-circuits = Krinsar

routing-circuit-active = Aktiv krins

routing-circuits-external = Det er Tor-programmet ditt som byggjer krinsane. Trykk Ny for å gi kvar tenar ein ny krins.

routing-circuits-active = { $count ->
    [one] aktiv krins
   *[other] aktive krinsar
}

routing-circuits-across = { $hosts ->
    [one] til { $hosts } vert. Krinsen til kvar av dei står i detaljane.
   *[other] til { $hosts } relé og tenarar. Krinsen til kvar av dei står i detaljane.
}

routing-circuit-building = Byggjer krinsen…

routing-circuit-failed = Feil: { $error }

routing-circuit-none = Ingen aktiv krins.

routing-hop-guard = Vakt

routing-hop-middle = Mellomledd

routing-hop-exit = Utgang

routing-hop-onion = Onion

routing-hop-rendezvous = Møtepunkt

routing-hop-bridge = { $position } · Bru

routing-connection = Tilkopling

routing-test = Test

routing-router = Ruter

routing-signs-in-as = Loggar inn som { $user }.

routing-remove = Fjern

routing-sam-password = SAM-passord

routing-username = Brukarnamn

routing-password = Passord

routing-add-sam-password = Legg til SAM-passord

routing-address = Adresse

routing-address-account = reléa dine

routing-address-shared = andre tenarar

routing-new-address = Ny adresse

routing-renew = Forny

routing-i2p-only = Berre I2P

routing-stranded = Ingen av reléa dine er på I2P.

routing-open-network = Opne Nettverk

routing-only-note = Berre I2P-tenarar og I2P-adresser du har lagt til.

routing-outproxies = Utgangsproxyar

routing-reset = Nullstill

routing-move-up = Flytt opp

routing-move-down = Flytt ned

routing-stale = Sist kjende status. I2P er ikkje tilkopla.

routing-on = På

routing-off = Av

routing-name = Namn

routing-add-outproxy = Legg til utgangsproxy

routing-outproxies-max = Du kan legge til opptil { $count } utgangsproxyar.

routing-foot = Fungerer med i2pd eller Java I2P når SAM er slått på.

routing-health-untried = Ikkje prøvd

routing-health-resting = Pause i { $minutes } min

routing-health-failing = Sviktar

routing-health-ok = OK

routing-health-ok-except = OK, men ikkje port { $ports }

routing-health-refuses = Avviser port { $ports }

routing-health-unreached = Ikkje kontakt enno

routing-notice-router-unreachable = I2P-ruteren svarar ikkje.

routing-notice-sam-refused = Porten høyrer ikkje til ein I2P-ruter.

routing-notice-sam-too-old = I2P-ruteren er for gammal for Vector.

routing-notice-sam-auth-required = I2P-ruteren krev passord.

routing-notice-sam-auth-failed = I2P-ruteren avviste passordet.

routing-notice-session-failed = I2P-ruteren fekk ikkje opna ei økt.

routing-notice-session-lost = Koplar til I2P på nytt.

routing-notice-tor-failed = Tor klarte ikkje å kople til.

routing-notice-not-starting = { $network } startar ikkje.

routing-notice-unnamed-not-starting = Nettverket startar ikkje.

routing-notice-stranded = Berre I2P er på, og ingen av reléa dine er på I2P.

routing-notice-no-outproxy = Får ikkje kontakt med nokon utgangsproxy no.

routing-new-address-toast = Ny I2P-adresse er i bruk.

routing-port-auto = Automatisk

routing-i2p-only-ask = Slå på Berre I2P?

routing-i2p-only-ask-text = Ingen av reléa dine er på I2P. Vil du slå på Berre I2P likevel?

routing-i2p-only-ask-confirm = Slå på

routing-outproxy-remove-ask = Fjerne { $name }?

routing-outproxy-remove-text = Vector sluttar å bruke denne utgangsproxyen.

routing-outproxies-reset-ask = Bruke dei innebygde utgangsproxyane?

routing-outproxies-reset-own = Dine eigne utgangsproxyar blir fjerna.

routing-outproxies-reset-order = Den innebygde rekkjefølgja kjem tilbake.

routing-address-copied = Adressa er kopiert

routing-no-router = Ingen I2P-ruter svara på port { $port }.

routing-switch-i2p-ask = Byte til I2P?

routing-switch-i2p-text = { $reason } Vil du byte likevel?

routing-switch = Byt

routing-keep-realtime-ask = Behalde miniapp-økta?

routing-keep-realtime-text = Ho koplar til direkte, utanfor { $network }.

routing-keep-realtime-end = Avslutt ho for å halde all trafikk på { $network }.

routing-keep = Behald

routing-end = Avslutt

routing-bridges-add-apply = Legg til brulinjer, og trykk Bruk.

routing-bridges-add-save = Legg til brulinjer, og trykk Lagre.

routing-bridges-enabling = Slår på bruer og koplar til på nytt…

routing-bridges-disabling = Slår av bruer og koplar til på nytt…

routing-bridges-applying = Tek i bruk endringane og koplar til på nytt…

routing-bridges-saving = Lagrar…

routing-bridges-enabled = Bruer er slått på. Tor er tilkopla igjen.

routing-bridges-disabled = Bruer er slått av. Tor er tilkopla igjen utan bruer.

routing-bridges-on = Bruer er på. Tor koplar til gjennom dei.

routing-bridges-off = Bruer er av. Tor koplar til direkte.

routing-bridges-saved = Bruene er lagra. Tor kjem til å bruke dei.

routing-bridges-applied = Bruene er tekne i bruk. Tor er tilkopla igjen.

routing-port-range = Skriv inn ein port frå 1 til 65535.

routing-pref-not-loaded = Nettverksvalet er ikkje lasta.

routing-change-before-login = Her kan du berre endre nettverket før du loggar inn.

routing-finish-signer = Fullfør eller avbryt tilkoplinga til signeringsappen først.

routing-end-call = Legg på før du byter nettverk.

routing-save-failed = Klarte ikkje å lagre nettverksvalet. Det gjeld til Vector startar på nytt.

routing-alias-needs-network = Bruk Tor eller I2P for å sjekke denne adressa.

routing-alias-own-relays = Vector finn desse adressene berre for dine eigne relé.

routing-tor-before-login = Her kan du berre slå Tor av og på før du loggar inn.

routing-circuit-timeout = Det tok for lang tid å byggje eller lese krinsen (20 s)
