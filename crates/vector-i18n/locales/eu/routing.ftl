### eu: machine-drafted, awaiting review by native speakers.

routing-standard = Arrunta

routing-in-use = Martxan

routing-choose = Aukeratu Vector nola konektatu.

routing-missing = Vector-en bertsio honek ez du { $network } onartzen.

routing-direct-note = Zuzenean konektatzen da errele eta zerbitzarietara.

routing-connected = Konektatuta.

routing-bootstrapping-at = Abiarazten: % { $percent }…

routing-bootstrapping = Abiarazten…

routing-failed = Ezin izan da abiarazi.

routing-starting = Abiarazten…

routing-connected-inside = I2P barruan bakarrik konektatuta.

routing-finding-router = Bideratzailea bilatzen…

routing-building-tunnels = Tunelak sortzen…

routing-not-in-use = Ez dago martxan.

routing-held-call = Sarea aldatzeko, amaitu deia.

routing-held-tor = Itxaron Tor konektatu arte.

routing-retrying-in = Berriro saiatuko da { $seconds } s barru.

routing-retry-now = Saiatu orain

routing-retry = Saiatu berriro

routing-choose-title = Aukeratu sarea

routing-tor-title = Bideratu trafikoa Tor bidez

routing-direct-title = Konexio zuzena

routing-route-through = Bideratu trafikoa { $network } bidez

routing-spoken-connected = { $network }: konektatuta.

routing-spoken-failed = { $network }: ezin izan da abiarazi.

routing-spoken-connecting = { $network }: konektatzen.

routing-visit-tor = Joan torproject.org gunera

routing-use = Erabili { $network }

routing-tor-external = Erabili martxan dagoen Tor

routing-save = Gorde

routing-find = Bilatu

routing-port = Ataka

routing-found-tor-browser = Tor Browser aurkitu da { $port } atakan.

routing-found-tor = Tor aurkitu da { $port } atakan.

routing-no-tor = Ez da Tor aurkitu. Ireki Tor Browser edo abiarazi tor.

routing-bridges = Erabili zubiak

routing-multi-circuit = Hainbat zirkuitu

routing-bridges-none = Ez dago zubirik konfiguratuta.

routing-bridges-count = { $count ->
    [one] Zubi { $count } konfiguratuta
   *[other] { $count } zubi konfiguratuta
}

routing-obfs4-missing = obfs4 zubiek obfs4proxy instalatuta behar dute. Instalatu arte, ezingo duzu gorde.

routing-bridges-hint = Zubi bat lerro bakoitzeko. obfs4 gomendatzen da (DPI saihesten du). Zubi pribatuetarako, “IP:ataka hatz-marka” arruntak ere balio du.

routing-bridges-get = Lortu zubiak bridges.torproject.org gunean.

routing-apply-reconnect = Aplikatu eta berriro konektatu

routing-circuit-new-tip = Sortu beste zirkuitu bat

routing-circuit-new = Berria

routing-circuits = Zirkuituak

routing-circuit-active = Zirkuitu aktiboa

routing-circuits-external = Tor horrek berak sortzen ditu zirkuituak. “Berria” sakatuta, zerbitzari bakoitzak zirkuitu berri bat izango du.

routing-circuits-active = { $count ->
    [one] zirkuitu aktibo
   *[other] zirkuitu aktibo
}

routing-circuits-across = { $hosts ->
    [one] zerbitzari { $hosts } erabiltzeko. Bakoitzaren zirkuitua bere informazioan dago.
   *[other] { $hosts } errele eta zerbitzari erabiltzeko. Bakoitzaren zirkuitua bere informazioan dago.
}

routing-circuit-building = Zirkuitua sortzen…

routing-circuit-failed = Huts egin du: { $error }

routing-circuit-none = Ez dago zirkuitu aktiborik.

routing-hop-guard = Sarrera

routing-hop-middle = Tartekoa

routing-hop-exit = Irteera

routing-hop-onion = Onion

routing-hop-rendezvous = Elkargunea

routing-hop-bridge = { $position } · Zubia

routing-connection = Konexioa

routing-test = Probatu

routing-router = Bideratzailea

routing-signs-in-as = Erabiltzaile-izena: { $user }.

routing-remove = Kendu

routing-sam-password = SAM pasahitza

routing-username = Erabiltzaile-izena

routing-password = Pasahitza

routing-add-sam-password = Gehitu SAM pasahitza

routing-address = Helbidea

routing-address-account = zure erreleak

routing-address-shared = gainerako zerbitzariak

routing-new-address = Helbide berria

routing-renew = Berritu

routing-i2p-only = I2P bakarrik

routing-stranded = Zure erreleetako bat ere ez dago I2P sarean.

routing-open-network = Ireki Sarea

routing-only-note = I2P zerbitzariak eta zuk gehitutako I2P helbideak bakarrik.

routing-outproxies = Irteerako proxyak

routing-reset = Berrezarri

routing-move-up = Eraman gora

routing-move-down = Eraman behera

routing-stale = Azken datu ezagunak. I2P ez dago konektatuta.

routing-on = Aktibatuta

routing-off = Desaktibatuta

routing-name = Izena

routing-add-outproxy = Gehitu irteerako proxya

routing-outproxies-max = Gehienez { $count } irteerako proxy gehi ditzakezu.

routing-foot = i2pd edo Java I2P erabil daiteke, SAM aktibatuta badute.

routing-health-untried = Probatu gabe

routing-health-resting = Atsedenean: { $minutes } min

routing-health-failing = Huts egiten ari da

routing-health-ok = Ondo

routing-health-ok-except = Ondo, ataka hauetan izan ezik: { $ports }

routing-health-refuses = Onartzen ez dituen atakak: { $ports }

routing-health-unreached = Oraindik ezin izan da iritsi

routing-notice-router-unreachable = I2P bideratzaileak ez du erantzuten.

routing-notice-sam-refused = Ataka hori ez da I2P bideratzaile batena.

routing-notice-sam-too-old = I2P bideratzailea zaharregia da Vector-entzat.

routing-notice-sam-auth-required = I2P bideratzaileak pasahitza eskatzen du.

routing-notice-sam-auth-failed = I2P bideratzaileak ez du pasahitza onartu.

routing-notice-session-failed = I2P bideratzaileak ezin izan du saiorik ireki.

routing-notice-session-lost = I2Pra berriro konektatzen.

routing-notice-tor-failed = Tor ezin izan da konektatu.

routing-notice-not-starting = { $network } ez da abiarazten ari.

routing-notice-unnamed-not-starting = Sarea ez da abiarazten ari.

routing-notice-stranded = “I2P bakarrik” aktibatuta dago eta zure errele bat ere ez dago I2P sarean.

routing-notice-no-outproxy = Orain ezin da irteerako proxy batera ere iritsi.

routing-new-address-toast = I2P helbide berria erabiltzen ari zara.

routing-port-auto = Automatikoa

routing-i2p-only-ask = “I2P bakarrik” aktibatu nahi duzu?

routing-i2p-only-ask-text = Zure erreleetako bat ere ez dago I2P sarean. “I2P bakarrik” aktibatu nahi duzu hala ere?

routing-i2p-only-ask-confirm = Aktibatu

routing-outproxy-remove-ask = { $name } kendu nahi duzu?

routing-outproxy-remove-text = Vector-ek irteerako proxy hau erabiltzeari utziko dio.

routing-outproxies-reset-ask = Vector-ekin datozen irteerako proxyak erabili nahi dituzu?

routing-outproxies-reset-own = Zuk gehitutako irteerako proxyak kenduko dira.

routing-outproxies-reset-order = Hasierako ordena berrezarriko da.

routing-address-copied = Helbidea kopiatu da

routing-no-router = { $port } atakan ez du I2P bideratzailerik erantzun.

routing-switch-i2p-ask = I2P erabiltzen hasi nahi duzu?

routing-switch-i2p-text = { $reason } Aldatu nahi duzu hala ere?

routing-switch = Aldatu

routing-keep-realtime-ask = Mini App-aren saioarekin jarraitu nahi duzu?

routing-keep-realtime-text = Zuzenean konektatzen da, { $network } saretik kanpo.

routing-keep-realtime-end = Amaitu saioa, dena { $network } bidez joan dadin.

routing-keep = Jarraitu

routing-end = Amaitu

routing-bridges-add-apply = Gehitu zubi-lerroak, eta gero sakatu Aplikatu.

routing-bridges-add-save = Gehitu zubi-lerroak, eta gero sakatu Gorde.

routing-bridges-enabling = Zubiak aktibatzen, berriro konektatzen…

routing-bridges-disabling = Zubiak desaktibatzen, berriro konektatzen…

routing-bridges-applying = Aplikatzen eta berriro konektatzen…

routing-bridges-saving = Gordetzen…

routing-bridges-enabled = Zubiak aktibatu dira. Tor berriro konektatu da.

routing-bridges-disabled = Zubiak desaktibatu dira. Tor zuzenean konektatu da berriro.

routing-bridges-on = Zubiak aktibatuta. Tor haien bidez konektatuko da.

routing-bridges-off = Zubiak desaktibatuta. Tor zuzenean konektatuko da.

routing-bridges-saved = Zubiak gorde dira. Tor-ek erabiliko ditu.

routing-bridges-applied = Zubiak aplikatu dira. Tor berriro konektatu da.

routing-port-range = Idatzi 1 eta 65535 arteko ataka bat.

routing-pref-not-loaded = Ez da kargatu zein sare aukeratuta dagoen.

routing-change-before-login = Hemen, saioa hasi aurretik bakarrik alda daiteke sarea.

routing-finish-signer = Lehenengo, amaitu edo utzi sinatzailearekiko konexioa.

routing-end-call = Sarea aldatzeko, amaitu deia.

routing-save-failed = Ezin izan da sarearen aukera gorde. Vector berrabiarazi arte bakarrik balioko du.

routing-alias-needs-network = Helbide hau egiaztatzeko, erabili Tor edo I2P.

routing-alias-own-relays = Vector-ek zure erreleenak bakarrik bilatzen ditu.

routing-tor-before-login = Hemen, saioa hasi aurretik bakarrik aktiba edo desaktiba daiteke Tor.

routing-circuit-timeout = Denbora agortu da zirkuitua sortu edo irakurtzean (20 s)
