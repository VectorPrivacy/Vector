## Asetukset > Yksityisyys > Reititys: pilleri kullekin verkolle, katsottavan verkon kortti ja
## sitten kyseisen verkon omat asetukset. Tor ja I2P ovat nimiä ja pysyvät sellaisinaan.

routing-standard = Standard
routing-in-use = Käytössä
routing-choose = Valitse, miten Vector yhdistää.
routing-missing = Tämä versio ei sisällä verkkoa { $network }.
routing-direct-note = Yhdistää suoraan releisiin ja palvelimiin.
routing-connected = Yhdistetty.
routing-bootstrapping-at = Käynnistetään yhteyttä { $percent } %…
routing-bootstrapping = Käynnistetään yhteyttä…
routing-failed = Käynnistys epäonnistui.
routing-starting = Käynnistetään…
routing-connected-inside = Yhdistetty vain I2P:n sisällä.
routing-finding-router = Etsitään reititintäsi…
routing-building-tunnels = Rakennetaan tunneleita…
routing-not-in-use = Ei käytössä.
routing-held-call = Lopeta puhelu vaihtaaksesi verkkoa.
routing-held-tor = Odota, että Tor on valmis yhdistämään.
routing-retrying-in = Yritetään uudelleen { $seconds } s kuluttua.
routing-retry-now = Yritä nyt
routing-retry = Yritä uudelleen
routing-choose-title = Valitse verkko
routing-tor-title = Reititä liikenne Torin kautta
routing-direct-title = Suora yhteys
routing-route-through = Reititä liikenne verkon { $network } kautta
routing-spoken-connected = Yhdistetty: { $network }.
routing-spoken-failed = Käynnistys epäonnistui: { $network }.
routing-spoken-connecting = Yhdistetään: { $network }.
routing-visit-tor = Avaa torproject.org
routing-use = Käytä: { $network }

## Tor

routing-tor-external = Käytä käynnissä olevaa Toria
routing-save = Tallenna
routing-find = Etsi
routing-port = Portti
routing-found-tor-browser = Tor Browser löytyi portista { $port }.
routing-found-tor = Tor löytyi portista { $port }.
routing-no-tor = Toria ei löytynyt. Avaa Tor Browser tai käynnistä tor.
routing-bridges = Käytä siltoja
routing-multi-circuit = Monipiiri
routing-bridges-none = Siltoja ei ole määritetty.
routing-bridges-count = { $count ->
    [one] { $count } silta määritetty
   *[other] { $count } siltaa määritetty
}
routing-obfs4-missing = obfs4-siltoihin tarvitaan obfs4proxy asennettuna. Tallennus epäonnistuu, kunnes se on saatavilla.
routing-bridges-hint = Yksi silta riviä kohden. Suositeltu obfs4 (kiertää DPI:n). Tavallinen IP:portti sormenjälki toimii myös yksityisillä silloilla.
routing-bridges-get = Hanki siltoja osoitteesta bridges.torproject.org.
routing-apply-reconnect = Ota käyttöön ja yhdistä uudelleen
routing-circuit-new-tip = Rakenna uusi piiri
routing-circuit-new = Uusi
routing-circuits = Piirit
routing-circuit-active = Aktiivinen piiri
routing-circuits-external = Tuo Tor rakentaa piirit. Uusi antaa jokaiselle palvelimelle tuoreen.
routing-circuits-active = { $count ->
    [one] aktiivinen piiri
   *[other] aktiivista piiriä
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } isännän kesken. Kunkin piiri on sen tiedoissa.
   *[other] { $hosts } releen ja palvelimen kesken. Kunkin piiri on sen tiedoissa.
}
routing-circuit-building = Rakennetaan piiriä…
routing-circuit-failed = Epäonnistui: { $error }
routing-circuit-none = Ei aktiivista piiriä.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Silta

## I2P

routing-connection = Yhteys
routing-test = Testaa
routing-router = Reititin
routing-signs-in-as = Kirjautuu käyttäjänä: { $user }.
routing-remove = Poista
routing-sam-password = SAM-salasana
routing-username = Käyttäjänimi
routing-password = Salasana
routing-add-sam-password = Lisää SAM-salasana
routing-address = Osoite
routing-address-account = releesi
routing-address-shared = muut palvelimet
routing-new-address = Uusi osoite
routing-renew = Uusi
routing-i2p-only = Vain I2P
routing-stranded = Mikään releistäsi ei ole I2P:ssä.
routing-open-network = Avoin verkko
routing-only-note = Vain I2P-palvelimet ja lisäämäsi I2P-osoitteet.
routing-outproxies = Outproxyt
routing-reset = Nollaa
routing-move-up = Siirrä ylös
routing-move-down = Siirrä alas
routing-stale = Viimeksi tiedossa. I2P ei ole yhdistetty.
routing-on = Päällä
routing-off = Pois
routing-name = Nimi
routing-add-outproxy = Lisää outproxy
routing-outproxies-max = Voit lisätä enintään { $count } outproxya.
routing-foot = Toimii i2pd:n tai Java I2P:n kanssa, kun SAM on otettu käyttöön.
routing-health-untried = Ei kokeiltu
routing-health-resting = Lepää { $minutes } min
routing-health-failing = Epäonnistuu
routing-health-ok = OK
routing-health-ok-except = OK, ei portti { $ports }
routing-health-refuses = Kieltäytyy portista { $ports }
routing-health-unreached = Ei vielä tavoitettu

## Chat-listan yläpuolella oleva rivi, kun verkko pidättää liikennettä. Ruutu on kapea, joten
## tekstit ovat lyhyitä.

routing-notice-router-unreachable = I2P-reititin ei vastaa.
routing-notice-sam-refused = Tuo portti ei ole I2P-reititin.
routing-notice-sam-too-old = I2P-reititin on liian vanha Vectorille.
routing-notice-sam-auth-required = I2P-reititin pyytää salasanaa.
routing-notice-sam-auth-failed = I2P-reititin hylkäsi salasanan.
routing-notice-session-failed = I2P-reititin ei voinut avata istuntoa.
routing-notice-session-lost = Yhdistetään I2P:hen uudelleen.
routing-notice-tor-failed = Tor ei voinut yhdistää.
routing-notice-not-starting = Ei käynnisty: { $network }
routing-notice-unnamed-not-starting = Verkko ei käynnisty.
routing-notice-stranded = Vain I2P on päällä, eikä mikään releistäsi ole I2P:ssä.
routing-notice-no-outproxy = Yhtään outproxya ei tavoiteta juuri nyt.

## Reitityksen ponnahdusikkunat, ilmoitukset ja huomautukset

routing-new-address-toast = Uusi I2P-osoite käytössä.
routing-port-auto = Auto
routing-i2p-only-ask = Otetaanko Vain I2P käyttöön?
routing-i2p-only-ask-text = Mikään releistäsi ei ole I2P:ssä. Otetaanko Vain I2P silti käyttöön?
routing-i2p-only-ask-confirm = Ota käyttöön
routing-outproxy-remove-ask = Poistetaanko outproxy { $name }?
routing-outproxy-remove-text = Vector lopettaa tämän outproxyn käytön.
routing-outproxies-reset-ask = Käytetäänkö sisäänrakennettuja outproxyja?
routing-outproxies-reset-own = Omat outproxysi poistetaan.
routing-outproxies-reset-order = Sisäänrakennettu järjestys palaa.
routing-address-copied = Osoite kopioitu
routing-no-router = Portissa { $port } ei vastannut I2P-reititin.
routing-switch-i2p-ask = Vaihdetaanko I2P:hen?
routing-switch-i2p-text = { $reason } Vaihdetaanko silti?
routing-switch = Vaihda
routing-keep-realtime-ask = Säilytetäänkö Mini App -istuntosi?
routing-keep-realtime-text = Se yhdistää suoraan, verkon { $network } ulkopuolella.
routing-keep-realtime-end = Lopeta se, niin kaikki pysyy verkossa { $network }.
routing-keep = Säilytä
routing-end = Lopeta
routing-bridges-add-apply = Lisää siltarivit ja valitse sitten Ota käyttöön.
routing-bridges-add-save = Lisää siltarivit ja valitse sitten Tallenna.
routing-bridges-enabling = Otetaan siltoja käyttöön, yhdistetään uudelleen…
routing-bridges-disabling = Poistetaan siltoja käytöstä, yhdistetään uudelleen…
routing-bridges-applying = Otetaan käyttöön ja yhdistetään uudelleen…
routing-bridges-saving = Tallennetaan…
routing-bridges-enabled = Sillat käytössä. Tor yhdistyi uudelleen.
routing-bridges-disabled = Sillat pois käytöstä. Tor yhdistyi uudelleen suoraan.
routing-bridges-on = Sillat päällä. Tor yhdistää niiden kautta.
routing-bridges-off = Sillat pois. Tor yhdistää suoraan.
routing-bridges-saved = Sillat tallennettu. Tor käyttää niitä.
routing-bridges-applied = Sillat otettu käyttöön. Tor yhdistyi uudelleen.
routing-port-range = Anna portti väliltä 1–65535.

## Miksi verkon vaihto evättiin

routing-pref-not-loaded = Verkkoasetusta ei ole ladattu.
routing-change-before-login = Verkkoa voi vaihtaa täällä vain ennen kirjautumista.
routing-finish-signer = Viimeistele tai peruuta ensin allekirjoittajan yhteys.
routing-end-call = Lopeta puhelu vaihtaaksesi verkkoa.
routing-save-failed = Verkkovalintaa ei voitu tallentaa. Se on voimassa, kunnes Vector käynnistyy uudelleen.
routing-alias-needs-network = Käytä Toria tai I2P:tä tarkistaaksesi tämän osoitteen.
routing-alias-own-relays = Vector hakee nämä vain omille releillesi.
routing-tor-before-login = Toriin voi vaihtaa täällä vain ennen kirjautumista.
routing-circuit-timeout = Piirin rakennus/luku aikakatkaistiin (20 s)
