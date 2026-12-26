### lv: machine-drafted, awaiting review by native speakers.

routing-standard = Standarta

routing-in-use = Lieto

routing-choose = Izvēlies, kā Vector savienojas.

routing-missing = Šajā versijā nav iekļauts { $network }.

routing-direct-note = Savienojas ar relejiem un serveriem tieši.

routing-connected = Savienots.

routing-bootstrapping-at = Veido savienojumu: { $percent }%…

routing-bootstrapping = Veido savienojumu…

routing-failed = Neizdevās palaist.

routing-starting = Palaiž…

routing-connected-inside = Savienots tikai I2P tīklā.

routing-finding-router = Meklē maršrutētāju…

routing-building-tunnels = Veido tuneļus…

routing-not-in-use = Netiek lietots.

routing-held-call = Lai mainītu tīklu, beidz zvanu.

routing-held-tor = Pagaidi, līdz Tor pabeidz savienoties.

routing-retrying-in = Mēģinās vēlreiz pēc { $seconds } s.

routing-retry-now = Mēģināt tūlīt

routing-retry = Mēģināt vēlreiz

routing-choose-title = Izvēlies tīklu

routing-tor-title = Virzīt datus caur Tor

routing-direct-title = Tiešs savienojums

routing-route-through = Virzīt datus caur { $network }

routing-spoken-connected = { $network }: savienots.

routing-spoken-failed = { $network }: neizdevās palaist.

routing-spoken-connecting = { $network }: savienojas.

routing-visit-tor = Atvērt torproject.org

routing-use = Izmantot tīklu { $network }

routing-tor-external = Izmantot jau palaistu Tor

routing-save = Saglabāt

routing-find = Atrast

routing-port = Ports

routing-found-tor-browser = Atrasts Tor Browser, ports { $port }.

routing-found-tor = Atrasts Tor, ports { $port }.

routing-no-tor = Tor netika atrasts. Atver Tor Browser vai palaid tor.

routing-bridges = Izmantot tiltus

routing-multi-circuit = Atsevišķas ķēdes

routing-bridges-none = Tilti nav iestatīti.

routing-bridges-count = { $count ->
    [zero] Iestatīti { $count } tilti
    [one] Iestatīts { $count } tilts
   *[other] Iestatīti { $count } tilti
}

routing-obfs4-missing = obfs4 tiltiem jābūt instalētam obfs4proxy. Kamēr tā nav, saglabāt neizdosies.

routing-bridges-hint = Katrā rindā viens tilts. Ieteicams obfs4 (apiet DPI). Privātiem tiltiem der arī parastais formāts „IP:ports nospiedums”.

routing-bridges-get = Tiltus var iegūt vietnē bridges.torproject.org.

routing-apply-reconnect = Lietot un atjaunot savienojumu

routing-circuit-new-tip = Izveidot jaunu ķēdi

routing-circuit-new = Jauna

routing-circuits = Ķēdes

routing-circuit-active = Aktīvā ķēde

routing-circuits-external = Ķēdes veido jau palaistais Tor. Ar „Jauna” katrs serveris saņem jaunu ķēdi.

routing-circuits-active = { $count ->
    [zero] aktīvu ķēžu
    [one] aktīva ķēde
   *[other] aktīvas ķēdes
}

routing-circuits-across = { $hosts ->
    [zero] uz { $hosts } relejiem un serveriem. Katra ķēde ir redzama tā informācijā.
    [one] uz { $hosts } releju vai serveri. Katra ķēde ir redzama tā informācijā.
   *[other] uz { $hosts } relejiem un serveriem. Katra ķēde ir redzama tā informācijā.
}

routing-circuit-building = Veido ķēdi…

routing-circuit-failed = Neizdevās: { $error }

routing-circuit-none = Nav aktīvas ķēdes.

routing-hop-guard = Ieeja

routing-hop-middle = Vidus

routing-hop-exit = Izeja

routing-hop-onion = Onion

routing-hop-rendezvous = Satikšanās punkts

routing-hop-bridge = { $position } · Tilts

routing-connection = Savienojums

routing-test = Pārbaudīt

routing-router = Maršrutētājs

routing-signs-in-as = Pierakstās kā { $user }.

routing-remove = Noņemt

routing-sam-password = SAM parole

routing-username = Lietotājvārds

routing-password = Parole

routing-add-sam-password = Pievienot SAM paroli

routing-address = Adrese

routing-address-account = tavi releji

routing-address-shared = citi serveri

routing-new-address = Jauna adrese

routing-renew = Atjaunot

routing-i2p-only = Tikai I2P

routing-stranded = Neviens no taviem relejiem nav I2P tīklā.

routing-open-network = Atvērtais tīkls

routing-only-note = Tikai I2P serveri un tevis pievienotās I2P adreses.

routing-outproxies = Izejas starpniekserveri

routing-reset = Atiestatīt

routing-move-up = Pārvietot augšup

routing-move-down = Pārvietot lejup

routing-stale = Pēdējie zināmie dati. I2P nav savienots.

routing-on = Ieslēgts

routing-off = Izslēgts

routing-name = Nosaukums

routing-add-outproxy = Pievienot izejas starpniekserveri

routing-outproxies-max = Izejas starpniekserveru skaits nevar pārsniegt { $count }.

routing-foot = Darbojas ar i2pd vai Java I2P, ja ieslēgts SAM.

routing-health-untried = Nav pārbaudīts

routing-health-resting = Pauze { $minutes } min

routing-health-failing = Kļūdas

routing-health-ok = Darbojas

routing-health-ok-except = Darbojas, bet ne ports { $ports }

routing-health-refuses = Noraida portu { $ports }

routing-health-unreached = Vēl nav sasniegts

routing-notice-router-unreachable = I2P maršrutētājs neatbild.

routing-notice-sam-refused = Šajā portā nav I2P maršrutētāja.

routing-notice-sam-too-old = I2P maršrutētājs ir pārāk vecs.

routing-notice-sam-auth-required = I2P maršrutētājs prasa paroli.

routing-notice-sam-auth-failed = I2P maršrutētājs noraidīja paroli.

routing-notice-session-failed = I2P maršrutētājs neizveidoja sesiju.

routing-notice-session-lost = Atjauno savienojumu ar I2P.

routing-notice-tor-failed = Tor neizdevās savienoties.

routing-notice-not-starting = { $network } nevar palaist.

routing-notice-unnamed-not-starting = Tīklu nevar palaist.

routing-notice-stranded = Ieslēgts „Tikai I2P”, bet neviens no taviem relejiem nav I2P tīklā.

routing-notice-no-outproxy = Neviens izejas starpniekserveris pašlaik nav sasniedzams.

routing-new-address-toast = Tiek lietota jauna I2P adrese.

routing-port-auto = Automātiski

routing-i2p-only-ask = Vai ieslēgt „Tikai I2P”?

routing-i2p-only-ask-text = Neviens no taviem relejiem nav I2P tīklā. Vai tomēr ieslēgt „Tikai I2P”?

routing-i2p-only-ask-confirm = Ieslēgt

routing-outproxy-remove-ask = Vai noņemt { $name }?

routing-outproxy-remove-text = Vector vairs neizmantos šo izejas starpniekserveri.

routing-outproxies-reset-ask = Vai izmantot iebūvētos izejas starpniekserverus?

routing-outproxies-reset-own = Tevis pievienotie izejas starpniekserveri tiks noņemti.

routing-outproxies-reset-order = Tiks atjaunota sākotnējā secība.

routing-address-copied = Adrese nokopēta

routing-no-router = Portā { $port } neatbildēja neviens I2P maršrutētājs.

routing-switch-i2p-ask = Vai pāriet uz I2P?

routing-switch-i2p-text = { $reason } Vai tomēr pāriet?

routing-switch = Pāriet

routing-keep-realtime-ask = Vai paturēt minilietotnes sesiju?

routing-keep-realtime-text = Tā savienojas tieši, ārpus tīkla { $network }.

routing-keep-realtime-end = Beidz to, lai viss notiktu tikai tīklā { $network }.

routing-keep = Paturēt

routing-end = Beigt

routing-bridges-add-apply = Pievieno tiltus un nospied „Lietot un atjaunot savienojumu”.

routing-bridges-add-save = Pievieno tiltus un nospied „Saglabāt”.

routing-bridges-enabling = Ieslēdz tiltus un atjauno savienojumu…

routing-bridges-disabling = Izslēdz tiltus un atjauno savienojumu…

routing-bridges-applying = Lieto izmaiņas un atjauno savienojumu…

routing-bridges-saving = Saglabā…

routing-bridges-enabled = Tilti ieslēgti. Tor savienojums ir atjaunots.

routing-bridges-disabled = Tilti izslēgti. Tor atkal ir savienots tieši.

routing-bridges-on = Tilti ieslēgti. Tor savienosies caur tiem.

routing-bridges-off = Tilti izslēgti. Tor savienosies tieši.

routing-bridges-saved = Tilti saglabāti. Tor tos izmantos.

routing-bridges-applied = Izmaiņas tiltos stājušās spēkā. Tor savienojums ir atjaunots.

routing-port-range = Ievadi portu no 1 līdz 65535.

routing-pref-not-loaded = Tīkla izvēle vēl nav ielādēta.

routing-change-before-login = Šeit tīklu var mainīt tikai pirms pierakstīšanās.

routing-finish-signer = Vispirms pabeidz vai atcel savienošanu ar parakstīšanas lietotni.

routing-end-call = Lai mainītu tīklu, beidz zvanu.

routing-save-failed = Neizdevās saglabāt tīkla izvēli. Tā būs spēkā līdz Vector restartēšanai.

routing-alias-needs-network = Lai pārbaudītu šo adresi, izmanto Tor vai I2P.

routing-alias-own-relays = Vector šīs adreses meklē tikai taviem relejiem.

routing-tor-before-login = Tor šeit var ieslēgt vai izslēgt tikai pirms pierakstīšanās.

routing-circuit-timeout = Ķēdi neizdevās izveidot vai nolasīt laikus (20 s)
