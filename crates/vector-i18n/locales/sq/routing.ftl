### sq: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = Në përdorim

routing-choose = Zgjidh si lidhet Vector.

routing-missing = Ky version nuk e përfshin { $network }.

routing-direct-note = Lidhet drejtpërdrejt me reletë dhe serverët.

routing-connected = Lidhja u krye.

routing-bootstrapping-at = Po përgatitet { $percent }%…

routing-bootstrapping = Po përgatitet…

routing-failed = Nisja dështoi.

routing-starting = Po niset…

routing-connected-inside = Lidhje vetëm brenda I2P.

routing-finding-router = Po kërkohet ruteri…

routing-building-tunnels = Po ndërtohen tunelet…

routing-not-in-use = Nuk po përdoret.

routing-held-call = Mbylle telefonatën për të ndryshuar rrjetin.

routing-held-tor = Prit sa të lidhet Tor.

routing-retrying-in = Provohet sërish pas { $seconds } s.

routing-retry-now = Provo përsëri tani

routing-retry = Provo përsëri

routing-choose-title = Zgjidh një rrjet

routing-tor-title = Kaloje trafikun përmes Tor

routing-direct-title = Lidhje e drejtpërdrejtë

routing-route-through = Kaloje trafikun përmes { $network }

routing-spoken-connected = { $network } u lidh.

routing-spoken-failed = { $network } nuk u nis dot.

routing-spoken-connecting = { $network } po lidhet.

routing-visit-tor = Vizito torproject.org

routing-use = Përdor { $network }

routing-tor-external = Përdor Tor-in që është hapur

routing-save = Ruaj

routing-find = Gjej

routing-port = Porta

routing-found-tor-browser = U gjet Tor Browser në portën { $port }.

routing-found-tor = U gjet Tor në portën { $port }.

routing-no-tor = Nuk u gjet Tor. Hap Tor Browser ose nis tor.

routing-bridges = Përdor ura

routing-multi-circuit = Shumë qarqe

routing-bridges-none = Nuk është caktuar asnjë urë.

routing-bridges-count = { $count ->
    [one] { $count } urë e caktuar
   *[other] { $count } ura të caktuara
}

routing-obfs4-missing = Urat obfs4 kërkojnë obfs4proxy të instaluar. Pa të, ruajtja do të dështojë.

routing-bridges-hint = Një urë për rresht. Rekomandohet obfs4 (anashkalon DPI). Për ura private funksionon edhe formati i thjeshtë “IP:port fingerprint”.

routing-bridges-get = Merr ura te bridges.torproject.org.

routing-apply-reconnect = Zbato dhe rilidhu

routing-circuit-new-tip = Ndërto një qark të ri

routing-circuit-new = I ri

routing-circuits = Qarqet

routing-circuit-active = Qarku aktiv

routing-circuits-external = Qarqet i ndërton ai Tor. “I ri” i jep çdo serveri një qark të freskët.

routing-circuits-active = { $count ->
    [one] qark aktiv
   *[other] qarqe aktive
}

routing-circuits-across = { $hosts ->
    [one] për { $hosts } server. Qarku i secilit gjendet te informacioni i tij.
   *[other] për { $hosts } rele dhe serverë. Qarku i secilit gjendet te informacioni i tij.
}

routing-circuit-building = Po ndërtohet qarku…

routing-circuit-failed = Dështoi: { $error }

routing-circuit-none = Asnjë qark aktiv.

routing-hop-guard = Hyrja

routing-hop-middle = Mesi

routing-hop-exit = Dalja

routing-hop-onion = Onion

routing-hop-rendezvous = Pika e takimit

routing-hop-bridge = { $position } · Urë

routing-connection = Lidhja

routing-test = Testo

routing-router = Ruteri

routing-signs-in-as = Vector hyn si { $user }.

routing-remove = Hiq

routing-sam-password = Fjalëkalimi SAM

routing-username = Emri i përdoruesit

routing-password = Fjalëkalimi

routing-add-sam-password = Shto fjalëkalimin SAM

routing-address = Adresa

routing-address-account = reletë e tua

routing-address-shared = serverët e tjerë

routing-new-address = Adresë e re

routing-renew = Rinovo

routing-i2p-only = Vetëm I2P

routing-stranded = Asnjë nga reletë e tua nuk është në I2P.

routing-open-network = Rrjet i hapur

routing-only-note = Vetëm serverë I2P dhe adresa I2P që ke shtuar.

routing-outproxies = Outproxy-t

routing-reset = Rivendos

routing-move-up = Lëviz lart

routing-move-down = Lëviz poshtë

routing-stale = Gjendja e fundit e njohur. I2P nuk është lidhur.

routing-on = Aktiv

routing-off = Joaktiv

routing-name = Emri

routing-add-outproxy = Shto outproxy

routing-outproxies-max = Mund të shtosh deri në { $count } outproxy.

routing-foot = Punon me i2pd ose Java I2P me SAM të aktivizuar.

routing-health-untried = I paprovuar

routing-health-resting = Në pauzë { $minutes } min

routing-health-failing = Po dështon

routing-health-ok = Në rregull

routing-health-ok-except = Në rregull, përveç portave { $ports }

routing-health-refuses = Refuzon portat { $ports }

routing-health-unreached = Ende i paarritur

routing-notice-router-unreachable = Ruteri I2P nuk përgjigjet.

routing-notice-sam-refused = Ajo portë nuk është ruter I2P.

routing-notice-sam-too-old = Ruteri I2P është tepër i vjetër për Vector.

routing-notice-sam-auth-required = Ruteri I2P kërkon fjalëkalim.

routing-notice-sam-auth-failed = Ruteri I2P e refuzoi fjalëkalimin.

routing-notice-session-failed = Ruteri I2P nuk hapi dot një sesion.

routing-notice-session-lost = Po rilidhet me I2P.

routing-notice-tor-failed = Tor nuk u lidh dot.

routing-notice-not-starting = { $network } nuk po niset.

routing-notice-unnamed-not-starting = Rrjeti nuk po niset.

routing-notice-stranded = “Vetëm I2P” është aktiv dhe asnjë nga reletë e tua nuk është në I2P.

routing-notice-no-outproxy = Asnjë outproxy nuk arrihet për momentin.

routing-new-address-toast = Po përdoret një adresë e re I2P.

routing-port-auto = Automatike

routing-i2p-only-ask = Të aktivizohet “Vetëm I2P”?

routing-i2p-only-ask-text = Asnjë nga reletë e tua nuk është në I2P. Të aktivizohet “Vetëm I2P” gjithsesi?

routing-i2p-only-ask-confirm = Aktivizo

routing-outproxy-remove-ask = Të hiqet { $name }?

routing-outproxy-remove-text = Vector nuk do ta përdorë më këtë outproxy.

routing-outproxies-reset-ask = Të përdoren outproxy-t e integruar?

routing-outproxies-reset-own = Outproxy-t e tu do të hiqen.

routing-outproxies-reset-order = Kthehet renditja e integruar.

routing-address-copied = Adresa u kopjua

routing-no-router = Asnjë ruter I2P nuk u përgjigj në portën { $port }.

routing-switch-i2p-ask = Do të kalosh te I2P?

routing-switch-i2p-text = { $reason } Do të kalosh gjithsesi?

routing-switch = Kalo

routing-keep-realtime-ask = Do ta mbash sesionin e miniaplikacionit?

routing-keep-realtime-text = Ai lidhet drejtpërdrejt, jashtë { $network }.

routing-keep-realtime-end = Mbylle që gjithçka të kalojë përmes { $network }.

routing-keep = Mbaje

routing-end = Mbylle

routing-bridges-add-apply = Shto rreshtat e urave, pastaj “Zbato”.

routing-bridges-add-save = Shto rreshtat e urave, pastaj “Ruaj”.

routing-bridges-enabling = Po aktivizohen urat, po rilidhet…

routing-bridges-disabling = Po çaktivizohen urat, po rilidhet…

routing-bridges-applying = Po zbatohet dhe po rilidhet…

routing-bridges-saving = Po ruhet…

routing-bridges-enabled = Urat u aktivizuan. Tor u rilidh.

routing-bridges-disabled = Urat u çaktivizuan. Tor u rilidh drejtpërdrejt.

routing-bridges-on = Urat janë aktive. Tor do të lidhet përmes tyre.

routing-bridges-off = Urat janë joaktive. Tor do të lidhet drejtpërdrejt.

routing-bridges-saved = Urat u ruajtën. Tor do t’i përdorë.

routing-bridges-applied = Urat u zbatuan. Tor u rilidh.

routing-port-range = Shkruaj një portë nga 1 deri në 65535.

routing-pref-not-loaded = Zgjedhja e rrjetit nuk është ngarkuar ende.

routing-change-before-login = Këtu rrjeti ndryshohet vetëm para se të hysh në llogari.

routing-finish-signer = Përfundo ose anulo më parë lidhjen me nënshkruesin.

routing-end-call = Mbylle telefonatën për të ndryshuar rrjetin.

routing-save-failed = Zgjedhja e rrjetit nuk u ruajt dot. Vlen derisa Vector të riniset.

routing-alias-needs-network = Përdor Tor ose I2P për ta kontrolluar këtë adresë.

routing-alias-own-relays = Vector i kërkon këto vetëm për reletë e tua.

routing-tor-before-login = Këtu Tor ndryshohet vetëm para se të hysh në llogari.

routing-circuit-timeout = Ndërtimi ose leximi i qarkut zgjati tepër (20 s)
