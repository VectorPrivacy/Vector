### is: machine-drafted, awaiting review by native speakers.

routing-standard = Venjulegt net

routing-in-use = Í notkun

routing-choose = Veldu hvernig Vector tengist.

routing-missing = { $network } fylgir ekki með í þessari útgáfu.

routing-direct-note = Tengist beint við endurvarpa og netþjóna.

routing-connected = Tengt.

routing-bootstrapping-at = Undirbý tengingu { $percent }%…

routing-bootstrapping = Undirbý tengingu…

routing-failed = Fór ekki í gang.

routing-starting = Fer í gang…

routing-connected-inside = Aðeins tengt innan I2P.

routing-finding-router = Leita að beininum þínum…

routing-building-tunnels = Bý til göng…

routing-not-in-use = Ekki í notkun.

routing-held-call = Ljúktu símtalinu til að skipta um net.

routing-held-tor = Bíddu þar til Tor hefur tengst.

routing-retrying-in = Reyni aftur eftir { $seconds } s.

routing-retry-now = Reyna aftur núna

routing-retry = Reyna aftur

routing-choose-title = Veldu net

routing-tor-title = Beina umferð í gegnum Tor

routing-direct-title = Bein tenging

routing-route-through = Beina umferð í gegnum { $network }

routing-spoken-connected = { $network }: tengt.

routing-spoken-failed = { $network }: fór ekki í gang.

routing-spoken-connecting = { $network }: tengist.

routing-visit-tor = Opna torproject.org

routing-use = Nota { $network }

routing-tor-external = Nota Tor sem er í gangi

routing-save = Vista

routing-find = Finna

routing-port = Port

routing-found-tor-browser = Tor Browser fannst á porti { $port }.

routing-found-tor = Tor fannst á porti { $port }.

routing-no-tor = Ekkert Tor fannst. Opnaðu Tor Browser eða ræstu tor.

routing-bridges = Nota brýr

routing-multi-circuit = Margar leiðir

routing-bridges-none = Engar brýr uppsettar.

routing-bridges-count = { $count ->
    [one] { $count } brú uppsett
   *[other] { $count } brýr uppsettar
}

routing-obfs4-missing = obfs4-brýr þurfa obfs4proxy. Ekki er hægt að vista fyrr en það er uppsett.

routing-bridges-hint = Ein brú í hverja línu. Mælt er með obfs4 (kemst fram hjá DPI). Venjulegt snið, IP:port og fingrafar, virkar líka fyrir einkabrýr.

routing-bridges-get = Þú færð brýr á bridges.torproject.org.

routing-apply-reconnect = Nota og tengjast aftur

routing-circuit-new-tip = Búa til nýja leið

routing-circuit-new = Ný

routing-circuits = Leiðir

routing-circuit-active = Virk leið

routing-circuits-external = Tor-forritið sem er í gangi býr til leiðirnar. „Ný“ gefur hverjum netþjóni nýja leið.

routing-circuits-active = { $count ->
    [one] virk leið
   *[other] virkar leiðir
}

routing-circuits-across = { $hosts ->
    [one] til { $hosts } netþjóns. Leiðin sést í upplýsingum hans.
   *[other] til { $hosts } endurvarpa og netþjóna. Leið hvers og eins sést í upplýsingum hans.
}

routing-circuit-building = Bý til leið…

routing-circuit-failed = Mistókst: { $error }

routing-circuit-none = Engin virk leið.

routing-hop-guard = Inngangur

routing-hop-middle = Milliliður

routing-hop-exit = Útgangur

routing-hop-onion = Onion

routing-hop-rendezvous = Mótsstaður

routing-hop-bridge = { $position } · Brú

routing-connection = Tenging

routing-test = Prófa

routing-router = Beinir

routing-signs-in-as = Skráir sig inn sem { $user }.

routing-remove = Fjarlægja

routing-sam-password = SAM-lykilorð

routing-username = Notandanafn

routing-password = Lykilorð

routing-add-sam-password = Bæta við SAM-lykilorði

routing-address = Vistfang

routing-address-account = endurvarparnir þínir

routing-address-shared = aðrir netþjónar

routing-new-address = Nýtt vistfang

routing-renew = Endurnýja

routing-i2p-only = Aðeins I2P

routing-stranded = Enginn af endurvörpunum þínum er á I2P.

routing-open-network = Opna netstillingar

routing-only-note = Aðeins I2P-netþjónar og I2P-vistföng sem þú bættir við.

routing-outproxies = Útgangsþjónar

routing-reset = Endurstilla

routing-move-up = Færa upp

routing-move-down = Færa niður

routing-stale = Síðasta þekkta staða. I2P er ekki tengt.

routing-on = Kveikt

routing-off = Slökkt

routing-name = Heiti

routing-add-outproxy = Bæta við útgangsþjóni

routing-outproxies-max = Hámarksfjöldi útgangsþjóna er { $count }.

routing-foot = Virkar með i2pd eða Java I2P ef kveikt er á SAM.

routing-health-untried = Ekki prófaður

routing-health-resting = Í hvíld í { $minutes } mín.

routing-health-failing = Svarar illa

routing-health-ok = Í lagi

routing-health-ok-except = Í lagi, nema port { $ports }

routing-health-refuses = Hafnar porti { $ports }

routing-health-unreached = Ekkert samband enn

routing-notice-router-unreachable = I2P-beinirinn svarar ekki.

routing-notice-sam-refused = Þetta port er ekki I2P-beinir.

routing-notice-sam-too-old = I2P-beinirinn er of gamall fyrir Vector.

routing-notice-sam-auth-required = I2P-beinirinn biður um lykilorð.

routing-notice-sam-auth-failed = I2P-beinirinn hafnaði lykilorðinu.

routing-notice-session-failed = I2P-beinirinn gat ekki opnað lotu.

routing-notice-session-lost = Tengist I2P aftur.

routing-notice-tor-failed = Tor náði ekki að tengjast.

routing-notice-not-starting = { $network } fer ekki í gang.

routing-notice-unnamed-not-starting = Netið fer ekki í gang.

routing-notice-stranded = Kveikt er á „Aðeins I2P“ en enginn af endurvörpunum þínum er á I2P.

routing-notice-no-outproxy = Ekki næst í neinn útgangsþjón núna.

routing-new-address-toast = Nýtt I2P-vistfang komið í notkun.

routing-port-auto = Sjálfvirkt

routing-i2p-only-ask = Kveikja á „Aðeins I2P“?

routing-i2p-only-ask-text = Enginn af endurvörpunum þínum er á I2P. Kveikja samt á „Aðeins I2P“?

routing-i2p-only-ask-confirm = Kveikja

routing-outproxy-remove-ask = Fjarlægja { $name }?

routing-outproxy-remove-text = Vector hættir að nota þennan útgangsþjón.

routing-outproxies-reset-ask = Nota innbyggðu útgangsþjónana?

routing-outproxies-reset-own = Þínir eigin útgangsþjónar verða fjarlægðir.

routing-outproxies-reset-order = Upprunalega röðin kemur aftur.

routing-address-copied = Vistfang afritað

routing-no-router = Enginn I2P-beinir svaraði á porti { $port }.

routing-switch-i2p-ask = Skipta yfir í I2P?

routing-switch-i2p-text = { $reason } Skipta samt?

routing-switch = Skipta

routing-keep-realtime-ask = Halda smáappinu gangandi?

routing-keep-realtime-text = Það tengist beint, fram hjá { $network }.

routing-keep-realtime-end = Lokaðu því til að halda allri umferð á { $network }.

routing-keep = Halda gangandi

routing-end = Loka

routing-bridges-add-apply = Bættu við brúm og veldu svo „Nota og tengjast aftur“.

routing-bridges-add-save = Bættu við brúm og veldu svo „Vista“.

routing-bridges-enabling = Kveiki á brúm og tengist aftur…

routing-bridges-disabling = Slekk á brúm og tengist aftur…

routing-bridges-applying = Vista og tengist aftur…

routing-bridges-saving = Vista…

routing-bridges-enabled = Kveikt á brúm. Tor hefur tengst aftur.

routing-bridges-disabled = Slökkt á brúm. Tor hefur tengst aftur beint.

routing-bridges-on = Kveikt á brúm. Tor tengist í gegnum þær.

routing-bridges-off = Slökkt á brúm. Tor tengist beint.

routing-bridges-saved = Brýr vistaðar. Tor notar þær.

routing-bridges-applied = Brýr komnar í notkun. Tor hefur tengst aftur.

routing-port-range = Sláðu inn port á bilinu 1 til 65535.

routing-pref-not-loaded = Netstillingin hefur ekki hlaðist.

routing-change-before-login = Hér er aðeins hægt að skipta um net fyrir innskráningu.

routing-finish-signer = Kláraðu fyrst að tengja undirritunarforritið eða hættu við það.

routing-end-call = Ljúktu símtalinu til að skipta um net.

routing-save-failed = Ekki tókst að vista netvalið. Það gildir þar til Vector er endurræst.

routing-alias-needs-network = Notaðu Tor eða I2P til að athuga þetta vistfang.

routing-alias-own-relays = Vector flettir þessu aðeins upp fyrir þína eigin endurvarpa.

routing-tor-before-login = Hér er aðeins hægt að kveikja eða slökkva á Tor fyrir innskráningu.

routing-circuit-timeout = Það tók of langan tíma að búa til eða lesa leið (20 s)
