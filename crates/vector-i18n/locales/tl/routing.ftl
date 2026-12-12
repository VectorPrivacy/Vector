### tl: machine-drafted, awaiting review by native speakers.

routing-standard = Standard
routing-in-use = Ginagamit
routing-choose = Piliin kung paano kumokonekta ang Vector.
routing-missing = Hindi kasama ang { $network } sa build na ito.
routing-direct-note = Direktang kumokonekta sa mga relay at server.
routing-connected = Nakakonekta.
routing-bootstrapping-at = Nagbo-bootstrap { $percent }%…
routing-bootstrapping = Nagbo-bootstrap…
routing-failed = Hindi nagsimula.
routing-starting = Nagsisimula…
routing-connected-inside = Nakakonekta sa loob lang ng I2P.
routing-finding-router = Hinahanap ang router mo…
routing-building-tunnels = Gumagawa ng mga tunnel…
routing-not-in-use = Hindi ginagamit.
routing-held-call = Tapusin ang tawag para magpalit ng network.
routing-held-tor = Hintaying matapos ang pagkonekta ng Tor.
routing-retrying-in = Susubukan ulit sa { $seconds }s.
routing-retry-now = Subukan ulit ngayon
routing-retry = Subukan ulit
routing-choose-title = Pumili ng Network
routing-tor-title = I-route ang traffic sa Tor
routing-direct-title = Direktang Koneksyon
routing-route-through = I-route ang traffic sa { $network }
routing-spoken-connected = Nakakonekta ang { $network }.
routing-spoken-failed = Hindi nagsimula ang { $network }.
routing-spoken-connecting = Kumokonekta ang { $network }.
routing-visit-tor = Bisitahin ang torproject.org
routing-use = Gamitin ang { $network }

## Tor

routing-tor-external = Gamitin ang Tumatakbong Tor
routing-save = I-save
routing-find = Hanapin
routing-port = Port
routing-found-tor-browser = Nakita ang Tor Browser sa port { $port }.
routing-found-tor = Nakita ang Tor sa port { $port }.
routing-no-tor = Walang nakitang Tor. Buksan ang Tor Browser o simulan ang tor.
routing-bridges = Gumamit ng mga Bridge
routing-multi-circuit = Multi-Circuit
routing-bridges-none = Walang naka-configure na bridge.
routing-bridges-count = { $count ->
    [one] { $count } bridge ang naka-configure
   *[other] { $count } bridge ang naka-configure
}
routing-obfs4-missing = Kailangan ng naka-install na obfs4proxy ang mga obfs4 bridge. Mabibigo ang pag-save hangga't hindi ito available.
routing-bridges-hint = Isang bridge kada linya. Inirerekomenda ang obfs4 (nalulusutan ang DPI). Gumagana rin ang vanilla na IP:port fingerprint para sa mga pribadong bridge.
routing-bridges-get = Kumuha ng mga bridge sa bridges.torproject.org.
routing-apply-reconnect = I-apply at Kumonekta Ulit
routing-circuit-new-tip = Gumawa ng bagong circuit
routing-circuit-new = Bago
routing-circuits = Mga Circuit
routing-circuit-active = Aktibong Circuit
routing-circuits-external = Ang Tor na iyon ang gumagawa ng mga circuit. Ang Bago ay nagbibigay ng panibago sa bawat server.
routing-circuits-active = { $count ->
    [one] aktibong circuit
   *[other] aktibong circuit
}
routing-circuits-across = { $hosts ->
    [one] sa { $hosts } host. Nasa info ng bawat isa ang circuit nito.
   *[other] sa { $hosts } relay at server. Nasa info ng bawat isa ang circuit nito.
}
routing-circuit-building = Gumagawa ng circuit…
routing-circuit-failed = Nabigo: { $error }
routing-circuit-none = Walang aktibong circuit.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Bridge

## I2P

routing-connection = Koneksyon
routing-test = Subukan
routing-router = Router
routing-signs-in-as = Nagsa-sign in bilang { $user }.
routing-remove = Alisin
routing-sam-password = SAM Password
routing-username = Username
routing-password = Password
routing-add-sam-password = Magdagdag ng SAM Password
routing-address = Address
routing-address-account = mga relay mo
routing-address-shared = ibang server
routing-new-address = Bagong Address
routing-renew = I-renew
routing-i2p-only = I2P-Only
routing-stranded = Walang relay mo na nasa I2P.
routing-open-network = Open Network
routing-only-note = Mga I2P server at I2P address na idinagdag mo lang.
routing-outproxies = Mga Outproxy
routing-reset = I-reset
routing-move-up = Ilipat pataas
routing-move-down = Ilipat pababa
routing-stale = Huling alam. Hindi nakakonekta ang I2P.
routing-on = Naka-on
routing-off = Naka-off
routing-name = Pangalan
routing-add-outproxy = Magdagdag ng Outproxy
routing-outproxies-max = Maaari kang magdagdag ng hanggang { $count } outproxy.
routing-foot = Gumagana sa i2pd o Java I2P na naka-on ang SAM.
routing-health-untried = Hindi pa nasusubukan
routing-health-resting = Nagpapahinga { $minutes }m
routing-health-failing = Pumapalya
routing-health-ok = OK
routing-health-ok-except = OK, maliban sa port { $ports }
routing-health-refuses = Tinatanggihan ang port { $ports }
routing-health-unreached = Hindi pa naaabot

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = Hindi sumasagot ang I2P router.
routing-notice-sam-refused = Hindi I2P router ang port na iyon.
routing-notice-sam-too-old = Masyadong luma ang I2P router para sa Vector.
routing-notice-sam-auth-required = Humihingi ng password ang I2P router.
routing-notice-sam-auth-failed = Tinanggihan ng I2P router ang password.
routing-notice-session-failed = Hindi nakapagbukas ng session ang I2P router.
routing-notice-session-lost = Kumokonekta ulit sa I2P.
routing-notice-tor-failed = Hindi nakakonekta ang Tor.
routing-notice-not-starting = Hindi nagsisimula ang { $network }.
routing-notice-unnamed-not-starting = Hindi nagsisimula ang network.
routing-notice-stranded = Naka-on ang I2P-Only at walang relay mo na nasa I2P.
routing-notice-no-outproxy = Walang maabot na outproxy ngayon.

## Routing's popups, toasts and notes

routing-new-address-toast = Ginagamit na ang bagong I2P address.
routing-port-auto = Auto
routing-i2p-only-ask = I-on ang I2P-Only?
routing-i2p-only-ask-text = Walang relay mo na nasa I2P. I-on pa rin ang I2P-Only?
routing-i2p-only-ask-confirm = I-on
routing-outproxy-remove-ask = Alisin ang { $name }?
routing-outproxy-remove-text = Titigil ang Vector sa paggamit ng outproxy na ito.
routing-outproxies-reset-ask = Gamitin ang mga built-in na outproxy?
routing-outproxies-reset-own = Aalisin ang sarili mong mga outproxy.
routing-outproxies-reset-order = Babalik ang built-in na ayos.
routing-address-copied = Nakopya ang address
routing-no-router = Walang I2P router na sumagot sa port { $port }.
routing-switch-i2p-ask = Lumipat sa I2P?
routing-switch-i2p-text = { $reason } Lumipat pa rin?
routing-switch = Lumipat
routing-keep-realtime-ask = Panatilihin ang Mini App session mo?
routing-keep-realtime-text = Direkta itong kumokonekta, sa labas ng { $network }.
routing-keep-realtime-end = Tapusin ito para manatili ang lahat sa { $network }.
routing-keep = Panatilihin
routing-end = Tapusin
routing-bridges-add-apply = Magdagdag ng mga bridge line, saka I-apply.
routing-bridges-add-save = Magdagdag ng mga bridge line, saka I-save.
routing-bridges-enabling = In-e-enable ang mga bridge, kumokonekta ulit…
routing-bridges-disabling = Di-di-sable ang mga bridge, kumokonekta ulit…
routing-bridges-applying = Nag-a-apply at kumokonekta ulit…
routing-bridges-saving = Sine-save…
routing-bridges-enabled = Naka-enable ang mga bridge. Nakakonekta ulit ang Tor.
routing-bridges-disabled = Naka-disable ang mga bridge. Direktang nakakonekta ulit ang Tor.
routing-bridges-on = Naka-on ang mga bridge. Kokonekta ang Tor sa pamamagitan nila.
routing-bridges-off = Naka-off ang mga bridge. Direktang kokonekta ang Tor.
routing-bridges-saved = Na-save ang mga bridge. Gagamitin sila ng Tor.
routing-bridges-applied = Na-apply ang mga bridge. Nakakonekta ulit ang Tor.
routing-port-range = Maglagay ng port mula 1 hanggang 65535.

## Why a network change was refused

routing-pref-not-loaded = Hindi pa na-load ang network preference.
routing-change-before-login = Mapapalitan lang ang network dito bago mag-sign in.
routing-finish-signer = Tapusin o kanselahin muna ang koneksyon ng signer.
routing-end-call = Tapusin ang tawag para magpalit ng network.
routing-save-failed = Hindi ma-save ang napiling network. Magagamit ito hanggang mag-restart ang Vector.
routing-alias-needs-network = Gumamit ng Tor o I2P para suriin ang address na ito.
routing-alias-own-relays = Hinahanap lang ito ng Vector para sa sarili mong mga relay.
routing-tor-before-login = Mapapalitan lang ang Tor dito bago mag-sign in.
routing-circuit-timeout = Nag-time out sa paggawa/pagbasa ng circuit (20s)
