### eo: machine-drafted, awaiting review by native speakers.

routing-standard = Norma

routing-in-use = Uzata

routing-choose = Elektu, kiel Vector konektiĝas.

routing-missing = Ĉi tiu versio ne enhavas subtenon por { $network }.

routing-direct-note = Konektiĝas rekte al relajsoj kaj serviloj.

routing-connected = Konektita.

routing-bootstrapping-at = Startado: { $percent }%…

routing-bootstrapping = Startado…

routing-failed = Ne eblis lanĉi.

routing-starting = Lanĉado…

routing-connected-inside = Konektita nur ene de I2P.

routing-finding-router = Serĉado de via enkursigilo…

routing-building-tunnels = Konstruado de tuneloj…

routing-not-in-use = Ne uzata.

routing-held-call = Finu la vokon por ŝanĝi la reton.

routing-held-tor = Atendu, ĝis Tor konektiĝos.

routing-retrying-in = Nova provo post { $seconds } s.

routing-retry-now = Provi nun

routing-retry = Provi denove

routing-choose-title = Elektu reton

routing-tor-title = Sendi trafikon tra Tor

routing-direct-title = Rekta konekto

routing-route-through = Sendi trafikon tra { $network }

routing-spoken-connected = { $network }: konektita.

routing-spoken-failed = { $network }: ne eblis lanĉi.

routing-spoken-connecting = { $network }: konektiĝas.

routing-visit-tor = Viziti torproject.org

routing-use = Uzi “{ $network }”

routing-tor-external = Uzi jam funkciantan Tor

routing-save = Konservi

routing-find = Trovi

routing-port = Pordo

routing-found-tor-browser = Trovis Tor Browser ĉe la pordo { $port }.

routing-found-tor = Trovis Tor ĉe la pordo { $port }.

routing-no-tor = Tor ne troviĝis. Malfermu Tor Browser aŭ lanĉu tor.

routing-bridges = Uzi pontojn

routing-multi-circuit = Pluraj cirkvitoj

routing-bridges-none = Neniuj pontoj agorditaj.

routing-bridges-count = { $count ->
    [one] { $count } ponto agordita
   *[other] { $count } pontoj agorditaj
}

routing-obfs4-missing = Por obfs4-pontoj necesas instali obfs4proxy. Ĝis tiam ne eblos konservi.

routing-bridges-hint = Po unu ponto en linio. Ni rekomendas obfs4 (ĝi evitas DPI). Por privataj pontoj eblas ankaŭ simpla IP:pordo kun fingrospuro.

routing-bridges-get = Trovu pontojn ĉe bridges.torproject.org.

routing-apply-reconnect = Apliki kaj rekonekti

routing-circuit-new-tip = Konstrui novan cirkviton

routing-circuit-new = Nova

routing-circuits = Cirkvitoj

routing-circuit-active = Aktiva cirkvito

routing-circuits-external = Tiu Tor mem konstruas la cirkvitojn. “Nova” donas al ĉiu servilo freŝan.

routing-circuits-active = { $count ->
    [one] aktiva cirkvito
   *[other] aktivaj cirkvitoj
}

routing-circuits-across = { $hosts ->
    [one] por { $hosts } servilo. Vi trovas ĝian cirkviton en ĝiaj informoj.
   *[other] por { $hosts } relajsoj kaj serviloj. Vi trovas la cirkviton de ĉiu el ili en ĝiaj informoj.
}

routing-circuit-building = Konstruado de cirkvito…

routing-circuit-failed = Malsukcesis: { $error }

routing-circuit-none = Neniu aktiva cirkvito.

routing-hop-guard = Enirejo

routing-hop-middle = Mezo

routing-hop-exit = Elirejo

routing-hop-onion = Onion

routing-hop-rendezvous = Renkontejo

routing-hop-bridge = { $position } · Ponto

routing-connection = Konekto

routing-test = Testi

routing-router = Enkursigilo

routing-signs-in-as = Ensalutas kiel { $user }.

routing-remove = Forigi

routing-sam-password = SAM-pasvorto

routing-username = Uzantnomo

routing-password = Pasvorto

routing-add-sam-password = Aldoni SAM-pasvorton

routing-address = Adreso

routing-address-account = viaj relajsoj

routing-address-shared = aliaj serviloj

routing-new-address = Nova adreso

routing-renew = Renovigi

routing-i2p-only = Nur I2P

routing-stranded = Neniu el viaj relajsoj estas en I2P.

routing-open-network = Malfermi agordojn de Reto

routing-only-note = Nur I2P-serviloj kaj I2P-adresoj, kiujn vi aldonis.

routing-outproxies = Eliraj prokuriloj

routing-reset = Restarigi

routing-move-up = Movi supren

routing-move-down = Movi malsupren

routing-stale = Laste konata stato. I2P ne estas konektita.

routing-on = Ŝaltita

routing-off = Malŝaltita

routing-name = Nomo

routing-add-outproxy = Aldoni eliran prokurilon

routing-outproxies-max = Vi povas aldoni maksimume { $count } elirajn prokurilojn.

routing-foot = Funkcias kun i2pd aŭ Java I2P, se SAM estas ŝaltita.

routing-health-untried = Ne provita

routing-health-resting = Paŭzas { $minutes } min

routing-health-failing = Ne funkcias

routing-health-ok = Funkcias

routing-health-ok-except = Funkcias, sed ne ĉe pordo { $ports }

routing-health-refuses = Rifuzas la pordon { $ports }

routing-health-unreached = Ankoraŭ ne atingita

routing-notice-router-unreachable = La I2P-enkursigilo ne respondas.

routing-notice-sam-refused = Ĉe tiu pordo ne estas I2P-enkursigilo.

routing-notice-sam-too-old = La I2P-enkursigilo estas tro malnova.

routing-notice-sam-auth-required = La I2P-enkursigilo petas pasvorton.

routing-notice-sam-auth-failed = La I2P-enkursigilo rifuzis la pasvorton.

routing-notice-session-failed = La I2P-enkursigilo ne povis malfermi seancon.

routing-notice-session-lost = Rekonektiĝo al I2P.

routing-notice-tor-failed = Tor ne povis konektiĝi.

routing-notice-not-starting = { $network } ne startas.

routing-notice-unnamed-not-starting = La reto ne startas.

routing-notice-stranded = “Nur I2P” estas ŝaltita, sed neniu el viaj relajsoj estas en I2P.

routing-notice-no-outproxy = Neniu elira prokurilo atingeblas nun.

routing-new-address-toast = Nova I2P-adreso uzata.

routing-port-auto = Aŭtomate

routing-i2p-only-ask = Ĉu ŝalti “Nur I2P”?

routing-i2p-only-ask-text = Neniu el viaj relajsoj estas en I2P. Ĉu tamen ŝalti “Nur I2P”?

routing-i2p-only-ask-confirm = Ŝalti

routing-outproxy-remove-ask = Ĉu forigi { $name }?

routing-outproxy-remove-text = Vector ne plu uzos ĉi tiun eliran prokurilon.

routing-outproxies-reset-ask = Ĉu uzi la enkonstruitajn elirajn prokurilojn?

routing-outproxies-reset-own = Viaj propraj eliraj prokuriloj estos forigitaj.

routing-outproxies-reset-order = La enkonstruita ordo revenos.

routing-address-copied = Adreso kopiita

routing-no-router = Neniu I2P-enkursigilo respondis ĉe la pordo { $port }.

routing-switch-i2p-ask = Ĉu ŝanĝi al I2P?

routing-switch-i2p-text = { $reason } Ĉu tamen ŝanĝi?

routing-switch = Ŝanĝi

routing-keep-realtime-ask = Ĉu daŭrigi la miniaplikaĵon?

routing-keep-realtime-text = Ĝi konektiĝas rekte, ekster { $network }.

routing-keep-realtime-end = Finu ĝin, por ke ĉio restu en { $network }.

routing-keep = Daŭrigi

routing-end = Fini

routing-bridges-add-apply = Aldonu pontoliniojn, poste premu “Apliki kaj rekonekti”.

routing-bridges-add-save = Aldonu pontoliniojn, poste premu “Konservi”.

routing-bridges-enabling = Ŝaltado de pontoj, rekonektiĝo…

routing-bridges-disabling = Malŝaltado de pontoj, rekonektiĝo…

routing-bridges-applying = Aplikado kaj rekonektiĝo…

routing-bridges-saving = Konservado…

routing-bridges-enabled = Pontoj ŝaltitaj. Tor rekonektiĝis.

routing-bridges-disabled = Pontoj malŝaltitaj. Tor rekonektiĝis rekte.

routing-bridges-on = Pontoj ŝaltitaj. Tor konektiĝos tra ili.

routing-bridges-off = Pontoj malŝaltitaj. Tor konektiĝos rekte.

routing-bridges-saved = Pontoj konservitaj. Tor uzos ilin.

routing-bridges-applied = Pontoj aplikitaj. Tor rekonektiĝis.

routing-port-range = Enigu pordon inter 1 kaj 65535.

routing-pref-not-loaded = La retaj agordoj ankoraŭ ne ŝargiĝis.

routing-change-before-login = Ĉi tie eblas ŝanĝi la reton nur antaŭ ensaluto.

routing-finish-signer = Unue finu aŭ nuligu la konektadon al la subskribilo.

routing-end-call = Finu la vokon por ŝanĝi la reton.

routing-save-failed = Ne eblis konservi la elekton de reto. Ĝi validos nur ĝis la relanĉo de Vector.

routing-alias-needs-network = Uzu Tor aŭ I2P por kontroli ĉi tiun adreson.

routing-alias-own-relays = Vector serĉas tiajn adresojn nur por viaj propraj relajsoj.

routing-tor-before-login = Ĉi tie eblas ŝalti aŭ malŝalti Tor nur antaŭ ensaluto.

routing-circuit-timeout = Konstruado aŭ legado de cirkvito daŭris tro longe (20 s)
