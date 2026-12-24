### fi: machine-drafted, awaiting review by native speakers.
## Asetukset > Yksityisyys > Reititys: pilleri kullekin verkolle, katsottavan verkon kortti ja
## sitten kyseisen verkon omat asetukset. Tor ja I2P ovat nimiä ja pysyvät sellaisinaan.

routing-standard = Tavallinen
routing-in-use = Käytössä
routing-choose = Valitse, miten Vector muodostaa yhteyden.
routing-missing = Tässä Vectorin versiossa ei ole tukea verkolle { $network }.
routing-direct-note = Yhdistää suoraan releisiin ja palvelimiin.
routing-connected = Yhdistetty.
routing-bootstrapping-at = Muodostetaan yhteyttä… { $percent } %
routing-bootstrapping = Muodostetaan yhteyttä…
routing-failed = Käynnistys ei onnistunut.
routing-starting = Käynnistetään…
routing-connected-inside = Yhteys vain I2P:n sisällä.
routing-finding-router = Etsitään reititintä…
routing-building-tunnels = Luodaan tunneleita…
routing-not-in-use = Ei käytössä.
routing-held-call = Lopeta puhelu, niin voit vaihtaa verkkoa.
routing-held-tor = Odota, että Tor saa yhteyden muodostettua.
routing-retrying-in = Yritetään uudelleen { $seconds } sekunnin päästä.
routing-retry-now = Yritä heti
routing-retry = Yritä uudelleen
routing-choose-title = Valitse verkko
routing-tor-title = Ohjaa liikenne Torin kautta
routing-direct-title = Suora yhteys
routing-route-through = Ohjaa liikenne verkon { $network } kautta
routing-spoken-connected = { $network }: yhdistetty.
routing-spoken-failed = { $network }: käynnistys ei onnistunut.
routing-spoken-connecting = { $network }: yhdistetään.
routing-visit-tor = Siirry osoitteeseen torproject.org
routing-use = Käytä verkkoa { $network }

## Tor

routing-tor-external = Käytä jo käynnissä olevaa Toria
routing-save = Tallenna
routing-find = Etsi
routing-port = Portti
routing-found-tor-browser = Tor Browser löytyi portista { $port }.
routing-found-tor = Tor löytyi portista { $port }.
routing-no-tor = Toria ei löytynyt. Avaa Tor Browser tai käynnistä Tor.
routing-bridges = Käytä siltoja
routing-multi-circuit = Useita piirejä
routing-bridges-none = Siltoja ei ole määritetty.
routing-bridges-count = { $count ->
    [one] { $count } silta määritetty
   *[other] { $count } siltaa määritetty
}
routing-obfs4-missing = obfs4-sillat vaativat, että obfs4proxy on asennettu. Tallentaminen ei onnistu ennen sitä.
routing-bridges-hint = Yksi silta per rivi. Suosittelemme obfs4-siltoja (kiertävät DPI-suodatuksen). Yksityisille silloille käy myös tavallinen muoto IP:portti sormenjälki.
routing-bridges-get = Siltoja saat osoitteesta bridges.torproject.org.
routing-apply-reconnect = Ota käyttöön ja yhdistä uudelleen
routing-circuit-new-tip = Luo uusi piiri
routing-circuit-new = Uusi
routing-circuits = Piirit
routing-circuit-active = Nykyinen piiri
routing-circuits-external = Piirit luo käynnissä oleva Tor. ”Uusi” antaa jokaiselle palvelimelle uuden piirin.
routing-circuits-active = { $count ->
    [one] aktiivinen piiri
   *[other] aktiivista piiriä
}
routing-circuits-across = { $hosts ->
    [one] käytössä { $hosts } palvelimella. Kunkin piiri näkyy sen tiedoissa.
   *[other] käytössä { $hosts } releellä ja palvelimella. Kunkin piiri näkyy sen tiedoissa.
}
routing-circuit-building = Luodaan piiriä…
routing-circuit-failed = Ei onnistunut: { $error }
routing-circuit-none = Ei aktiivista piiriä.
routing-hop-guard = Vartija
routing-hop-middle = Välisolmu
routing-hop-exit = Poistumissolmu
routing-hop-onion = Onion
routing-hop-rendezvous = Kohtauspiste
routing-hop-bridge = { $position } · Silta

## I2P

routing-connection = Yhteys
routing-test = Testaa
routing-router = Reititin
routing-signs-in-as = Kirjautuu käyttäjänä { $user }.
routing-remove = Poista
routing-sam-password = SAM-salasana
routing-username = Käyttäjänimi
routing-password = Salasana
routing-add-sam-password = Lisää SAM-salasana
routing-address = Osoite
routing-address-account = omat releet
routing-address-shared = muut palvelimet
routing-new-address = Uusi osoite
routing-renew = Uusi
routing-i2p-only = Vain I2P
routing-stranded = Mikään releistäsi ei ole I2P-verkossa.
routing-open-network = Avoin verkko
routing-only-note = Vain I2P-palvelimet ja lisäämäsi I2P-osoitteet.
routing-outproxies = Outproxyt
routing-reset = Nollaa
routing-move-up = Siirrä ylös
routing-move-down = Siirrä alas
routing-stale = Viimeksi tiedossa ollut. I2P-yhteyttä ei ole.
routing-on = Päällä
routing-off = Pois
routing-name = Nimi
routing-add-outproxy = Lisää outproxy
routing-outproxies-max = Voit lisätä enintään { $count } outproxya.
routing-foot = Toimii i2pd:n tai Java I2P:n kanssa, kun SAM on otettu käyttöön.
routing-health-untried = Ei kokeiltu
routing-health-resting = Tauolla { $minutes } min
routing-health-failing = Ei toimi
routing-health-ok = OK
routing-health-ok-except = OK, paitsi portti { $ports }
routing-health-refuses = Ei salli porttia { $ports }
routing-health-unreached = Ei vielä yhteyttä

## Chat-listan yläpuolella oleva rivi, kun verkko pidättää liikennettä. Ruutu on kapea, joten
## tekstit ovat lyhyitä.

routing-notice-router-unreachable = I2P-reititin ei vastaa.
routing-notice-sam-refused = Portissa ei ole I2P-reititintä.
routing-notice-sam-too-old = I2P-reititin on liian vanha Vectorille.
routing-notice-sam-auth-required = I2P-reititin pyytää salasanaa.
routing-notice-sam-auth-failed = I2P-reititin ei hyväksynyt salasanaa.
routing-notice-session-failed = I2P-reititin ei voinut avata istuntoa.
routing-notice-session-lost = Yhdistetään I2P:hen uudelleen.
routing-notice-tor-failed = Tor ei saanut yhteyttä.
routing-notice-not-starting = { $network } ei käynnisty.
routing-notice-unnamed-not-starting = Verkko ei käynnisty.
routing-notice-stranded = Vain I2P on päällä, mutta mikään releistäsi ei ole I2P-verkossa.
routing-notice-no-outproxy = Mihinkään outproxyyn ei juuri nyt saada yhteyttä.

## Reitityksen ponnahdusikkunat, ilmoitukset ja huomautukset

routing-new-address-toast = Uusi I2P-osoite käytössä.
routing-port-auto = Automaattinen
routing-i2p-only-ask = Otetaanko Vain I2P käyttöön?
routing-i2p-only-ask-text = Mikään releistäsi ei ole I2P-verkossa. Otetaanko Vain I2P silti käyttöön?
routing-i2p-only-ask-confirm = Ota käyttöön
routing-outproxy-remove-ask = Poistetaanko outproxy { $name }?
routing-outproxy-remove-text = Vector ei enää käytä tätä outproxya.
routing-outproxies-reset-ask = Käytetäänkö Vectorin omia outproxyja?
routing-outproxies-reset-own = Itse lisäämäsi outproxyt poistetaan.
routing-outproxies-reset-order = Alkuperäinen järjestys palautetaan.
routing-address-copied = Osoite kopioitu
routing-no-router = Mikään I2P-reititin ei vastannut portissa { $port }.
routing-switch-i2p-ask = Vaihdetaanko I2P:hen?
routing-switch-i2p-text = { $reason } Vaihdetaanko silti?
routing-switch = Vaihda
routing-keep-realtime-ask = Jätetäänkö minisovellus auki?
routing-keep-realtime-text = Se yhdistää suoraan, verkon { $network } ulkopuolella.
routing-keep-realtime-end = Jos suljet sen, kaikki liikenne pysyy verkossa { $network }.
routing-keep = Jätä auki
routing-end = Sulje
routing-bridges-add-apply = Lisää siltarivit ja valitse sitten Ota käyttöön.
routing-bridges-add-save = Lisää siltarivit ja valitse sitten Tallenna.
routing-bridges-enabling = Otetaan siltoja käyttöön ja yhdistetään uudelleen…
routing-bridges-disabling = Poistetaan siltoja käytöstä ja yhdistetään uudelleen…
routing-bridges-applying = Otetaan käyttöön ja yhdistetään uudelleen…
routing-bridges-saving = Tallennetaan…
routing-bridges-enabled = Sillat käytössä. Tor yhdistettiin uudelleen.
routing-bridges-disabled = Sillat pois käytöstä. Tor yhdistettiin suoraan.
routing-bridges-on = Sillat päällä. Tor yhdistää niiden kautta.
routing-bridges-off = Sillat pois päältä. Tor yhdistää suoraan.
routing-bridges-saved = Sillat tallennettu. Tor käyttää niitä.
routing-bridges-applied = Sillat otettu käyttöön. Tor yhdistettiin uudelleen.
routing-port-range = Anna portti väliltä 1–65535.

## Miksi verkon vaihto evättiin

routing-pref-not-loaded = Verkkoasetusta ei ole vielä ladattu.
routing-change-before-login = Täällä verkkoa voi vaihtaa vain ennen kirjautumista.
routing-finish-signer = Viimeistele tai peruuta ensin allekirjoitussovelluksen yhdistäminen.
routing-end-call = Lopeta puhelu, niin voit vaihtaa verkkoa.
routing-save-failed = Verkkovalintaa ei voitu tallentaa. Se on voimassa Vectorin uudelleenkäynnistykseen asti.
routing-alias-needs-network = Osoitteen tarkistaminen vaatii Torin tai I2P:n.
routing-alias-own-relays = Vector hakee näitä vain omille releillesi.
routing-tor-before-login = Täällä Torin voi vaihtaa vain ennen kirjautumista.
routing-circuit-timeout = Piirin luominen tai lukeminen kesti liian kauan (20 s)
