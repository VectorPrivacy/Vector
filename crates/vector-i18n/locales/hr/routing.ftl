## Postavke > Privatnost > Usmjeravanje: pilula po mreži, kartica one koja je prikazana, pa
## postavke te mreže. Tor i I2P su nazivi i ostaju isti.

routing-standard = Standardno
routing-in-use = Koristi se
routing-choose = Odaberi kako se Vector spaja.
routing-missing = Ova verzija ne uključuje { $network }.
routing-direct-note = Spaja se izravno na releje i poslužitelje.
routing-connected = Spojeno.
routing-bootstrapping-at = Pokretanje { $percent }%…
routing-bootstrapping = Pokretanje…
routing-failed = Pokretanje nije uspjelo.
routing-starting = Pokretanje…
routing-connected-inside = Spojeno samo unutar I2P-a.
routing-finding-router = Traženje tvog routera…
routing-building-tunnels = Izgradnja tunela…
routing-not-in-use = Ne koristi se.
routing-held-call = Završi poziv da promijeniš mreže.
routing-held-tor = Pričekaj da se Tor završi spajati.
routing-retrying-in = Ponovni pokušaj za { $seconds }s.
routing-retry-now = Pokušaj odmah
routing-retry = Pokušaj ponovno
routing-choose-title = Odaberi mrežu
routing-tor-title = Usmjeri promet kroz Tor
routing-direct-title = Izravna veza
routing-route-through = Usmjeri promet kroz { $network }
routing-spoken-connected = { $network } spojen.
routing-spoken-failed = { $network } se nije uspio pokrenuti.
routing-spoken-connecting = { $network } se spaja.
routing-visit-tor = Posjeti torproject.org
routing-use = Koristi { $network }

## Tor

routing-tor-external = Koristi pokrenuti Tor
routing-save = Spremi
routing-find = Pronađi
routing-port = Port
routing-found-tor-browser = Pronađen Tor Browser na portu { $port }.
routing-found-tor = Pronađen Tor na portu { $port }.
routing-no-tor = Tor nije pronađen. Otvori Tor Browser ili pokreni tor.
routing-bridges = Koristi mostove
routing-multi-circuit = Višestruki krugovi
routing-bridges-none = Nema postavljenih mostova.
routing-bridges-count = { $count ->
    [one] { $count } most postavljen
    [few] { $count } mosta postavljena
   *[other] { $count } mostova postavljeno
}
routing-obfs4-missing = obfs4 mostovi trebaju instaliran obfs4proxy. Spremanje neće uspjeti dok nije dostupan.
routing-bridges-hint = Jedan most po retku. Preporučuje se obfs4 (zaobilazi DPI). Obični IP:port otisak također radi za privatne mostove.
routing-bridges-get = Nabavi mostove na bridges.torproject.org.
routing-apply-reconnect = Primijeni i ponovno spoji
routing-circuit-new-tip = Izgradi novi krug
routing-circuit-new = Novi
routing-circuits = Krugovi
routing-circuit-active = Aktivni krug
routing-circuits-external = Taj Tor gradi krugove. Novi daje svakom poslužitelju svježi.
routing-circuits-active = { $count ->
    [one] aktivni krug
    [few] aktivna kruga
   *[other] aktivnih krugova
}
routing-circuits-across = { $hosts ->
    [one] preko { $hosts } hosta. Krug svakog nalazi se u njegovim informacijama.
    [few] preko { $hosts } releja i poslužitelja. Krug svakog nalazi se u njegovim informacijama.
   *[other] preko { $hosts } releja i poslužitelja. Krug svakog nalazi se u njegovim informacijama.
}
routing-circuit-building = Izgradnja kruga…
routing-circuit-failed = Nije uspjelo: { $error }
routing-circuit-none = Nema aktivnog kruga.
routing-hop-guard = Guard
routing-hop-middle = Middle
routing-hop-exit = Exit
routing-hop-onion = Onion
routing-hop-rendezvous = Rendezvous
routing-hop-bridge = { $position } · Most

## I2P

routing-connection = Veza
routing-test = Testiraj
routing-router = Router
routing-signs-in-as = Prijavljuje se kao { $user }.
routing-remove = Ukloni
routing-sam-password = SAM lozinka
routing-username = Korisničko ime
routing-password = Lozinka
routing-add-sam-password = Dodaj SAM lozinku
routing-address = Adresa
routing-address-account = tvoji releji
routing-address-shared = ostali poslužitelji
routing-new-address = Nova adresa
routing-renew = Obnovi
routing-i2p-only = Samo I2P
routing-stranded = Nijedan tvoj relej nije na I2P-u.
routing-open-network = Otvorena mreža
routing-only-note = Samo I2P poslužitelji i I2P adrese koje si dodao.
routing-outproxies = Outproxyji
routing-reset = Resetiraj
routing-move-up = Pomakni gore
routing-move-down = Pomakni dolje
routing-stale = Zadnje poznato. I2P nije spojen.
routing-on = Uključeno
routing-off = Isključeno
routing-name = Naziv
routing-add-outproxy = Dodaj outproxy
routing-outproxies-max = Možeš dodati do { $count } outproxyja.
routing-foot = Radi s i2pd-om ili Java I2P-om s uključenim SAM-om.
routing-health-untried = Nije isprobano
routing-health-resting = Odmara { $minutes }m
routing-health-failing = Ne uspijeva
routing-health-ok = U redu
routing-health-ok-except = U redu, osim porta { $ports }
routing-health-refuses = Odbija port { $ports }
routing-health-unreached = Još nije dosegnuto

## Redak nad popisom chatova dok mreža zadržava promet. Ploča je uska, pa su
## kratki.

routing-notice-router-unreachable = I2P router ne odgovara.
routing-notice-sam-refused = Taj port nije I2P router.
routing-notice-sam-too-old = I2P router je prestar za Vector.
routing-notice-sam-auth-required = I2P router traži lozinku.
routing-notice-sam-auth-failed = I2P router je odbio lozinku.
routing-notice-session-failed = I2P router nije mogao otvoriti sesiju.
routing-notice-session-lost = Ponovno spajanje na I2P.
routing-notice-tor-failed = Tor se nije mogao spojiti.
routing-notice-not-starting = { $network } se ne pokreće.
routing-notice-unnamed-not-starting = Mreža se ne pokreće.
routing-notice-stranded = Samo I2P je uključen, a nijedan tvoj relej nije na I2P-u.
routing-notice-no-outproxy = Trenutno nijedan outproxy nije dostupan.

## Skočni prozori, obavijesti i bilješke usmjeravanja

routing-new-address-toast = Koristi se nova I2P adresa.
routing-port-auto = Automatski
routing-i2p-only-ask = Uključiti Samo I2P?
routing-i2p-only-ask-text = Nijedan tvoj relej nije na I2P-u. Svejedno uključiti Samo I2P?
routing-i2p-only-ask-confirm = Uključi
routing-outproxy-remove-ask = Ukloniti { $name }?
routing-outproxy-remove-text = Vector prestaje koristiti ovaj outproxy.
routing-outproxies-reset-ask = Koristiti ugrađene outproxyje?
routing-outproxies-reset-own = Tvoji vlastiti outproxyji se uklanjaju.
routing-outproxies-reset-order = Vraća se ugrađeni redoslijed.
routing-address-copied = Adresa kopirana
routing-no-router = Nijedan I2P router nije odgovorio na portu { $port }.
routing-switch-i2p-ask = Prebaciti na I2P?
routing-switch-i2p-text = { $reason } Svejedno prebaciti?
routing-switch = Prebaci
routing-keep-realtime-ask = Zadržati sesiju Mini Appa?
routing-keep-realtime-text = Spaja se izravno, izvan mreže { $network }.
routing-keep-realtime-end = Završi je da sve ostane na mreži { $network }.
routing-keep = Zadrži
routing-end = Završi
routing-bridges-add-apply = Dodaj retke mostova, zatim Primijeni.
routing-bridges-add-save = Dodaj retke mostova, zatim Spremi.
routing-bridges-enabling = Omogućavanje mostova, ponovno spajanje…
routing-bridges-disabling = Onemogućavanje mostova, ponovno spajanje…
routing-bridges-applying = Primjena i ponovno spajanje…
routing-bridges-saving = Spremanje…
routing-bridges-enabled = Mostovi omogućeni. Tor se ponovno spojio.
routing-bridges-disabled = Mostovi onemogućeni. Tor se ponovno spojio izravno.
routing-bridges-on = Mostovi uključeni. Tor će se spajati preko njih.
routing-bridges-off = Mostovi isključeni. Tor će se spajati izravno.
routing-bridges-saved = Mostovi spremljeni. Tor će ih koristiti.
routing-bridges-applied = Mostovi primijenjeni. Tor se ponovno spojio.
routing-port-range = Upiši port od 1 do 65535.

## Zašto je promjena mreže odbijena

routing-pref-not-loaded = Postavka mreže nije učitana.
routing-change-before-login = Mreža se ovdje može promijeniti samo prije prijave.
routing-finish-signer = Prvo završi ili otkaži vezu s potpisnikom.
routing-end-call = Završi poziv da promijeniš mreže.
routing-save-failed = Izbor mreže nije se mogao spremiti. Vrijedi do ponovnog pokretanja Vectora.
routing-alias-needs-network = Koristi Tor ili I2P da provjeriš ovu adresu.
routing-alias-own-relays = Vector ih traži samo za tvoje vlastite releje.
routing-tor-before-login = Tor se ovdje može uključiti samo prije prijave.
routing-circuit-timeout = Isteklo vrijeme izgradnje/čitanja kruga (20s)
