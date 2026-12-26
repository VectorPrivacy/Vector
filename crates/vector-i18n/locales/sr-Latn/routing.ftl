### sr-Latn: machine-drafted, awaiting review by native speakers.

routing-standard = Standardna veza

routing-in-use = Koristi se

routing-choose = Izaberi kako se Vector povezuje.

routing-missing = Ova verzija ne podržava { $network }.

routing-direct-note = Povezuje se direktno na releje i servere.

routing-connected = Povezano.

routing-bootstrapping-at = Pokretanje { $percent }%…

routing-bootstrapping = Pokretanje…

routing-failed = Pokretanje nije uspelo.

routing-starting = Pokretanje…

routing-connected-inside = Povezano samo unutar I2P mreže.

routing-finding-router = Traži se tvoj ruter…

routing-building-tunnels = Uspostavljanje tunela…

routing-not-in-use = Ne koristi se.

routing-held-call = Završi poziv da promeniš mrežu.

routing-held-tor = Sačekaj da se Tor poveže.

routing-retrying-in = Novi pokušaj za { $seconds } sek.

routing-retry-now = Pokušaj odmah

routing-retry = Pokušaj ponovo

routing-choose-title = Izaberi mrežu

routing-tor-title = Usmeri saobraćaj kroz Tor

routing-direct-title = Direktna veza

routing-route-through = Usmeri saobraćaj kroz { $network }

routing-spoken-connected = { $network }: povezano.

routing-spoken-failed = { $network }: pokretanje nije uspelo.

routing-spoken-connecting = { $network }: povezivanje.

routing-visit-tor = Poseti torproject.org

routing-use = Koristi: { $network }

routing-tor-external = Koristi pokrenuti Tor

routing-save = Sačuvaj

routing-find = Pronađi

routing-port = Port

routing-found-tor-browser = Pronađen je Tor Browser na portu { $port }.

routing-found-tor = Pronađen je Tor na portu { $port }.

routing-no-tor = Tor nije pronađen. Otvori Tor Browser ili pokreni tor.

routing-bridges = Koristi mostove

routing-multi-circuit = Više putanja

routing-bridges-none = Nema podešenih mostova.

routing-bridges-count = { $count ->
    [one] Podešen je { $count } most
    [few] Podešena su { $count } mosta
   *[other] Podešeno je { $count } mostova
}

routing-obfs4-missing = Za obfs4 mostove mora da bude instaliran obfs4proxy. Bez njega ovo ne može da se sačuva.

routing-bridges-hint = Po jedan most u redu. Preporučujemo obfs4 (zaobilazi DPI). Za privatne mostove može i običan zapis: IP:port otisak.

routing-bridges-get = Mostove možeš da dobiješ na bridges.torproject.org.

routing-apply-reconnect = Primeni i ponovo poveži

routing-circuit-new-tip = Uspostavi novu putanju

routing-circuit-new = Nova

routing-circuits = Putanje

routing-circuit-active = Aktivna putanja

routing-circuits-external = Putanje pravi taj Tor. „Nova” svakom serveru daje svežu putanju.

routing-circuits-active = { $count ->
    [one] aktivna putanja
    [few] aktivne putanje
   *[other] aktivnih putanja
}

routing-circuits-across = { $hosts ->
    [one] za { $hosts } relej ili server. Putanju svakog vidiš u njegovim detaljima.
    [few] za { $hosts } releja i servera. Putanju svakog vidiš u njegovim detaljima.
   *[other] za { $hosts } releja i servera. Putanju svakog vidiš u njegovim detaljima.
}

routing-circuit-building = Uspostavljanje putanje…

routing-circuit-failed = Nije uspelo: { $error }

routing-circuit-none = Nema aktivne putanje.

routing-hop-guard = Ulazni

routing-hop-middle = Srednji

routing-hop-exit = Izlazni

routing-hop-onion = Onion

routing-hop-rendezvous = Mesto susreta

routing-hop-bridge = { $position } · most

routing-connection = Veza

routing-test = Testiraj

routing-router = Ruter

routing-signs-in-as = Korisničko ime na ruteru: { $user }.

routing-remove = Ukloni

routing-sam-password = SAM lozinka

routing-username = Korisničko ime

routing-password = Lozinka

routing-add-sam-password = Dodaj SAM lozinku

routing-address = Adresa

routing-address-account = tvoji releji

routing-address-shared = drugi serveri

routing-new-address = Nova adresa

routing-renew = Obnovi

routing-i2p-only = Samo I2P

routing-stranded = Nijedan od tvojih releja nije na I2P mreži.

routing-open-network = Otvori Mrežu

routing-only-note = Samo I2P serveri i I2P adrese koje dodaš.

routing-outproxies = Izlazni proksiji

routing-reset = Vrati podrazumevano

routing-move-up = Pomeri gore

routing-move-down = Pomeri dole

routing-stale = Poslednje poznato stanje. I2P nije povezan.

routing-on = Uključeno

routing-off = Isključeno

routing-name = Naziv

routing-add-outproxy = Dodaj izlazni proksi

routing-outproxies-max = Najviše izlaznih proksija: { $count }.

routing-foot = Radi uz i2pd ili Java I2P sa uključenim SAM-om.

routing-health-untried = Još nije isprobano

routing-health-resting = Pauza { $minutes } min

routing-health-failing = Ne radi kako treba

routing-health-ok = U redu

routing-health-ok-except = U redu, osim portova: { $ports }

routing-health-refuses = Odbija portove: { $ports }

routing-health-unreached = Još nije korišćeno

routing-notice-router-unreachable = I2P ruter ne odgovara.

routing-notice-sam-refused = Na tom portu nema I2P rutera.

routing-notice-sam-too-old = I2P ruter je prestar za Vector.

routing-notice-sam-auth-required = I2P ruter traži lozinku.

routing-notice-sam-auth-failed = I2P ruter je odbio lozinku.

routing-notice-session-failed = I2P ruter nije otvorio sesiju.

routing-notice-session-lost = Ponovno povezivanje na I2P.

routing-notice-tor-failed = Tor nije uspeo da se poveže.

routing-notice-not-starting = { $network } se ne pokreće.

routing-notice-unnamed-not-starting = Mreža se ne pokreće.

routing-notice-stranded = Uključeno je „Samo I2P”, a nijedan tvoj relej nije na I2P mreži.

routing-notice-no-outproxy = Trenutno nije dostupan nijedan izlazni proksi.

routing-new-address-toast = Koristi se nova I2P adresa.

routing-port-auto = Automatski

routing-i2p-only-ask = Uključiti „Samo I2P”?

routing-i2p-only-ask-text = Nijedan od tvojih releja nije na I2P mreži. Ipak uključiti „Samo I2P”?

routing-i2p-only-ask-confirm = Uključi

routing-outproxy-remove-ask = Ukloniti { $name }?

routing-outproxy-remove-text = Vector više neće koristiti ovaj izlazni proksi.

routing-outproxies-reset-ask = Koristiti ugrađene izlazne proksije?

routing-outproxies-reset-own = Tvoji izlazni proksiji se uklanjaju.

routing-outproxies-reset-order = Vraća se ugrađeni redosled.

routing-address-copied = Adresa je kopirana

routing-no-router = Nijedan I2P ruter ne odgovara na portu { $port }.

routing-switch-i2p-ask = Preći na I2P?

routing-switch-i2p-text = { $reason } Ipak preći?

routing-switch = Pređi

routing-keep-realtime-ask = Zadržati sesiju mini-aplikacije?

routing-keep-realtime-text = Povezuje se direktno, izvan mreže { $network }.

routing-keep-realtime-end = Završi je da sve ostane unutar mreže { $network }.

routing-keep = Zadrži

routing-end = Završi

routing-bridges-add-apply = Dodaj mostove, pa primeni.

routing-bridges-add-save = Dodaj mostove, pa sačuvaj.

routing-bridges-enabling = Mostovi se uključuju, ponovno povezivanje…

routing-bridges-disabling = Mostovi se isključuju, ponovno povezivanje…

routing-bridges-applying = Primena i ponovno povezivanje…

routing-bridges-saving = Čuvanje…

routing-bridges-enabled = Mostovi su uključeni. Tor je ponovo povezan.

routing-bridges-disabled = Mostovi su isključeni. Tor je ponovo povezan, sada direktno.

routing-bridges-on = Mostovi su uključeni. Tor će se povezivati preko njih.

routing-bridges-off = Mostovi su isključeni. Tor će se povezivati direktno.

routing-bridges-saved = Mostovi su sačuvani. Tor će ih koristiti.

routing-bridges-applied = Mostovi su primenjeni. Tor je ponovo povezan.

routing-port-range = Unesi port od 1 do 65535.

routing-pref-not-loaded = Podešavanja mreže nisu učitana.

routing-change-before-login = Mreža ovde može da se promeni samo pre prijave.

routing-finish-signer = Prvo završi ili otkaži povezivanje sa potpisnikom.

routing-end-call = Završi poziv da promeniš mrežu.

routing-save-failed = Izbor mreže nije sačuvan. Važi dok se Vector ponovo ne pokrene.

routing-alias-needs-network = Za proveru ove adrese koristi Tor ili I2P.

routing-alias-own-relays = Vector ih traži samo za tvoje releje.

routing-tor-before-login = Tor ovde može da se uključi ili isključi samo pre prijave.

routing-circuit-timeout = Isteklo je vreme za uspostavljanje ili čitanje putanje (20 sek)
