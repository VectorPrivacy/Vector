### cy: machine-drafted, awaiting review by native speakers.

routing-standard = Safonol

routing-in-use = Yn cael ei ddefnyddio

routing-choose = Dewiswch sut mae Vector yn cysylltu.

routing-missing = Dydy’r fersiwn hwn ddim yn cynnwys { $network }.

routing-direct-note = Mae’n cysylltu’n syth â releiau a gweinyddion.

routing-connected = Wedi cysylltu.

routing-bootstrapping-at = Wrthi’n cychwyn { $percent }%…

routing-bootstrapping = Wrthi’n cychwyn…

routing-failed = Methu cychwyn.

routing-starting = Wrthi’n cychwyn…

routing-connected-inside = Wedi cysylltu o fewn I2P yn unig.

routing-finding-router = Wrthi’n chwilio am eich llwybrydd…

routing-building-tunnels = Wrthi’n creu twneli…

routing-not-in-use = Ddim yn cael ei ddefnyddio.

routing-held-call = Gorffennwch yr alwad i newid rhwydwaith.

routing-held-tor = Arhoswch i Tor orffen cysylltu.

routing-retrying-in = Ceisio eto ymhen { $seconds } eiliad.

routing-retry-now = Ceisio eto

routing-retry = Ceisio eto

routing-choose-title = Dewiswch rwydwaith

routing-tor-title = Anfon traffig drwy Tor

routing-direct-title = Cysylltiad uniongyrchol

routing-route-through = Anfon traffig drwy { $network }

routing-spoken-connected = { $network }: wedi cysylltu.

routing-spoken-failed = { $network }: methu cychwyn.

routing-spoken-connecting = { $network }: wrthi’n cysylltu.

routing-visit-tor = Mynd i torproject.org

routing-use = Defnyddio { $network }

routing-tor-external = Defnyddio Tor sy’n rhedeg yn barod

routing-save = Cadw

routing-find = Chwilio

routing-port = Porth

routing-found-tor-browser = Mae Tor Browser ar borth { $port }.

routing-found-tor = Mae Tor ar borth { $port }.

routing-no-tor = Heb ddod o hyd i Tor. Agorwch Tor Browser neu cychwynnwch tor.

routing-bridges = Defnyddio pontydd

routing-multi-circuit = Sawl cylched

routing-bridges-none = Dim pontydd wedi’u gosod.

routing-bridges-count = { $count ->
    [zero] Dim pontydd wedi’u gosod
    [one] { $count } bont wedi’i gosod
    [two] { $count } bont wedi’u gosod
    [few] { $count } pont wedi’u gosod
    [many] { $count } phont wedi’u gosod
   *[other] { $count } pont wedi’u gosod
}

routing-obfs4-missing = Mae angen gosod obfs4proxy er mwyn defnyddio pontydd obfs4. Fydd dim modd eu cadw nes ei fod ar gael.

routing-bridges-hint = Un bont ar bob llinell. obfs4 sydd orau (mae’n osgoi DPI). Ar gyfer pontydd preifat, gallwch roi IP:porth ac ôl bys yn unig hefyd.

routing-bridges-get = Mae pontydd ar gael o bridges.torproject.org.

routing-apply-reconnect = Gosod ac ailgysylltu

routing-circuit-new-tip = Creu cylched newydd

routing-circuit-new = Newydd

routing-circuits = Cylchedau

routing-circuit-active = Cylched weithredol

routing-circuits-external = Y Tor hwnnw sy’n creu’r cylchedau. Mae “Newydd” yn rhoi un ffres i bob gweinydd.

routing-circuits-active = { $count ->
    [zero] cylched weithredol
    [one] gylched weithredol
    [two] gylched weithredol
    [few] cylched weithredol
    [many] chylched weithredol
   *[other] cylched weithredol
}

routing-circuits-across = { $hosts ->
    [zero] Dim relái na gweinydd yn eu defnyddio eto.
    [one] ar gyfer { $hosts } relái neu weinydd. Mae’r gylched i’w gweld yn ei wybodaeth.
    [two] ar gyfer { $hosts } relái neu weinydd. Mae cylched pob un i’w gweld yn ei wybodaeth.
    [few] ar gyfer { $hosts } relái neu weinydd. Mae cylched pob un i’w gweld yn ei wybodaeth.
    [many] ar gyfer { $hosts } relái neu weinydd. Mae cylched pob un i’w gweld yn ei wybodaeth.
   *[other] ar gyfer { $hosts } relái neu weinydd. Mae cylched pob un i’w gweld yn ei wybodaeth.
}

routing-circuit-building = Wrthi’n creu cylched…

routing-circuit-failed = Methiant: { $error }

routing-circuit-none = Dim cylched weithredol.

routing-hop-guard = Gwarchodwr

routing-hop-middle = Canol

routing-hop-exit = Allanfa

routing-hop-onion = Onion

routing-hop-rendezvous = Man cyfarfod

routing-hop-bridge = { $position } · Pont

routing-connection = Cysylltiad

routing-test = Profi

routing-router = Llwybrydd

routing-signs-in-as = Mae’n mewngofnodi fel { $user }.

routing-remove = Tynnu

routing-sam-password = Cyfrinair SAM

routing-username = Enw defnyddiwr

routing-password = Cyfrinair

routing-add-sam-password = Ychwanegu cyfrinair SAM

routing-address = Cyfeiriad

routing-address-account = eich releiau

routing-address-shared = gweinyddion eraill

routing-new-address = Cyfeiriad newydd

routing-renew = Adnewyddu

routing-i2p-only = I2P yn unig

routing-stranded = Does dim un o’ch releiau ar I2P.

routing-open-network = Agor Rhwydwaith

routing-only-note = Dim ond gweinyddion I2P a’r cyfeiriadau I2P rydych chi wedi’u hychwanegu.

routing-outproxies = Dirprwyon allanol

routing-reset = Ailosod

routing-move-up = Symud i fyny

routing-move-down = Symud i lawr

routing-stale = Y cyfeiriad diwethaf. Dydy I2P ddim wedi cysylltu.

routing-on = Ymlaen

routing-off = Wedi’i ddiffodd

routing-name = Enw

routing-add-outproxy = Ychwanegu dirprwy allanol

routing-outproxies-max = Dirprwyon allanol: { $count } ar y mwyaf.

routing-foot = Mae’n gweithio gydag i2pd neu Java I2P gyda SAM ymlaen.

routing-health-untried = Heb roi cynnig arno

routing-health-resting = Yn gorffwys { $minutes } mun

routing-health-failing = Yn methu

routing-health-ok = Iawn

routing-health-ok-except = Iawn, heblaw porth { $ports }

routing-health-refuses = Yn gwrthod porth { $ports }

routing-health-unreached = Heb ei gyrraedd eto

routing-notice-router-unreachable = Dydy’r llwybrydd I2P ddim yn ateb.

routing-notice-sam-refused = Nid llwybrydd I2P sydd ar y porth hwnnw.

routing-notice-sam-too-old = Mae’r llwybrydd I2P yn rhy hen i Vector.

routing-notice-sam-auth-required = Mae’r llwybrydd I2P yn gofyn am gyfrinair.

routing-notice-sam-auth-failed = Gwrthododd y llwybrydd I2P y cyfrinair.

routing-notice-session-failed = Methodd y llwybrydd I2P agor sesiwn.

routing-notice-session-lost = Wrthi’n ailgysylltu ag I2P.

routing-notice-tor-failed = Methodd Tor gysylltu.

routing-notice-not-starting = Dydy { $network } ddim yn cychwyn.

routing-notice-unnamed-not-starting = Dydy’r rhwydwaith ddim yn cychwyn.

routing-notice-stranded = Mae “I2P yn unig” ymlaen a does dim un o’ch releiau ar I2P.

routing-notice-no-outproxy = Does dim modd cyrraedd unrhyw ddirprwy allanol ar hyn o bryd.

routing-new-address-toast = Mae’r cyfeiriad I2P newydd yn cael ei ddefnyddio.

routing-port-auto = Awto

routing-i2p-only-ask = Troi “I2P yn unig” ymlaen?

routing-i2p-only-ask-text = Does dim un o’ch releiau ar I2P. Troi “I2P yn unig” ymlaen beth bynnag?

routing-i2p-only-ask-confirm = Troi ymlaen

routing-outproxy-remove-ask = Tynnu { $name }?

routing-outproxy-remove-text = Bydd Vector yn stopio defnyddio’r dirprwy allanol hwn.

routing-outproxies-reset-ask = Defnyddio’r dirprwyon allanol sydd yn Vector?

routing-outproxies-reset-own = Bydd eich dirprwyon allanol chi’n cael eu tynnu.

routing-outproxies-reset-order = Bydd y drefn wreiddiol yn dod yn ôl.

routing-address-copied = Cyfeiriad wedi’i gopïo

routing-no-router = Wnaeth dim llwybrydd I2P ateb ar borth { $port }.

routing-switch-i2p-ask = Newid i I2P?

routing-switch-i2p-text = { $reason } Newid beth bynnag?

routing-switch = Newid

routing-keep-realtime-ask = Cadw eich sesiwn Ap Mini?

routing-keep-realtime-text = Mae’n cysylltu’n uniongyrchol, y tu allan i { $network }.

routing-keep-realtime-end = Gorffennwch hi i gadw popeth ar { $network }.

routing-keep = Cadw

routing-end = Gorffen

routing-bridges-add-apply = Ychwanegwch linellau pontydd, yna pwyswch “Gosod”.

routing-bridges-add-save = Ychwanegwch linellau pontydd, yna pwyswch “Cadw”.

routing-bridges-enabling = Wrthi’n troi pontydd ymlaen ac yn ailgysylltu…

routing-bridges-disabling = Wrthi’n diffodd pontydd ac yn ailgysylltu…

routing-bridges-applying = Wrthi’n gosod ac yn ailgysylltu…

routing-bridges-saving = Wrthi’n cadw…

routing-bridges-enabled = Pontydd ymlaen. Mae Tor wedi ailgysylltu.

routing-bridges-disabled = Pontydd wedi’u diffodd. Mae Tor wedi ailgysylltu’n uniongyrchol.

routing-bridges-on = Pontydd ymlaen. Bydd Tor yn cysylltu drwyddyn nhw.

routing-bridges-off = Pontydd wedi’u diffodd. Bydd Tor yn cysylltu’n uniongyrchol.

routing-bridges-saved = Pontydd wedi’u cadw. Bydd Tor yn eu defnyddio.

routing-bridges-applied = Pontydd wedi’u gosod. Mae Tor wedi ailgysylltu.

routing-port-range = Rhowch borth rhwng 1 a 65535.

routing-pref-not-loaded = Dydy eich dewis o rwydwaith ddim wedi llwytho.

routing-change-before-login = Dim ond cyn mewngofnodi mae modd newid y rhwydwaith yma.

routing-finish-signer = Gorffennwch neu ganslwch y cysylltiad â’r ap llofnodi yn gyntaf.

routing-end-call = Gorffennwch yr alwad i newid rhwydwaith.

routing-save-failed = Methu cadw’r dewis o rwydwaith. Bydd yn para nes i Vector ailgychwyn.

routing-alias-needs-network = Defnyddiwch Tor neu I2P i wirio’r cyfeiriad hwn.

routing-alias-own-relays = Dim ond ar gyfer eich releiau eich hun mae Vector yn chwilio am y rhain.

routing-tor-before-login = Dim ond cyn mewngofnodi mae modd newid Tor yma.

routing-circuit-timeout = Cymerodd y gylched ormod o amser i’w chreu neu ei darllen (20 eiliad)
