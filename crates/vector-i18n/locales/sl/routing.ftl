### sl: machine-drafted, awaiting review by native speakers.

routing-standard = Standardno

routing-in-use = V uporabi

routing-choose = Izberi, kako se Vector povezuje.

routing-missing = Ta različica ne vključuje omrežja { $network }.

routing-direct-note = Povezuje se neposredno z releji in strežniki.

routing-connected = Povezano.

routing-bootstrapping-at = Vzpostavljanje { $percent } % …

routing-bootstrapping = Vzpostavljanje …

routing-failed = Zagon ni uspel.

routing-starting = Zaganjanje …

routing-connected-inside = Povezano samo znotraj I2P.

routing-finding-router = Iskanje tvojega usmerjevalnika …

routing-building-tunnels = Vzpostavljanje tunelov …

routing-not-in-use = Ni v uporabi.

routing-held-call = Za menjavo omrežja končaj klic.

routing-held-tor = Počakaj, da se Tor poveže.

routing-retrying-in = Nov poskus čez { $seconds } s.

routing-retry-now = Poskusi zdaj

routing-retry = Poskusi znova

routing-choose-title = Izberi omrežje

routing-tor-title = Usmeri promet prek Tora

routing-direct-title = Neposredna povezava

routing-route-through = Usmeri promet prek omrežja { $network }

routing-spoken-connected = { $network }: povezano.

routing-spoken-failed = { $network }: zagon ni uspel.

routing-spoken-connecting = { $network }: povezovanje.

routing-visit-tor = Obišči torproject.org

routing-use = Uporabi: { $network }

routing-tor-external = Uporabi zagnani Tor

routing-save = Shrani

routing-find = Poišči

routing-port = Vrata

routing-found-tor-browser = Tor Browser najden na vratih { $port }.

routing-found-tor = Tor najden na vratih { $port }.

routing-no-tor = Tor ni najden. Odpri Tor Browser ali zaženi tor.

routing-bridges = Uporabi mostove

routing-multi-circuit = Več poti

routing-bridges-none = Nastavljenih mostov ni.

routing-bridges-count = { $count ->
    [one] { $count } nastavljen most
    [two] { $count } nastavljena mostova
    [few] { $count } nastavljeni mostovi
   *[other] { $count } nastavljenih mostov
}

routing-obfs4-missing = Za mostove obfs4 mora biti nameščen obfs4proxy. Dokler ni na voljo, shranjevanje ne bo uspelo.

routing-bridges-hint = En most na vrstico. Priporočamo obfs4 (zaobide DPI). Za zasebne mostove deluje tudi običajna oblika IP:vrata in prstni odtis.

routing-bridges-get = Mostove dobiš na bridges.torproject.org.

routing-apply-reconnect = Uporabi in znova poveži

routing-circuit-new-tip = Vzpostavi novo pot

routing-circuit-new = Nova

routing-circuits = Poti

routing-circuit-active = Dejavna pot

routing-circuits-external = Poti vzpostavlja zunanji Tor. Gumb Nova vsakemu strežniku dodeli svežo pot.

routing-circuits-active = { $count ->
    [one] dejavna pot
    [two] dejavni poti
    [few] dejavne poti
   *[other] dejavnih poti
}

routing-circuits-across = { $hosts ->
    [one] za { $hosts } rele ali strežnik. Njegovo pot najdeš med njegovimi podatki.
    [two] za { $hosts } releja in strežnika. Pot vsakega najdeš med njegovimi podatki.
    [few] za { $hosts } releje in strežnike. Pot vsakega najdeš med njegovimi podatki.
   *[other] za { $hosts } relejev in strežnikov. Pot vsakega najdeš med njegovimi podatki.
}

routing-circuit-building = Vzpostavljanje poti …

routing-circuit-failed = Ni uspelo: { $error }

routing-circuit-none = Ni dejavne poti.

routing-hop-guard = Vstopno vozlišče

routing-hop-middle = Vmesno vozlišče

routing-hop-exit = Izhodno vozlišče

routing-hop-onion = Storitev onion

routing-hop-rendezvous = Točka srečanja

routing-hop-bridge = { $position } · most

routing-connection = Povezava

routing-test = Preizkusi

routing-router = Usmerjevalnik

routing-signs-in-as = Prijava kot { $user }.

routing-remove = Odstrani

routing-sam-password = Geslo za SAM

routing-username = Uporabniško ime

routing-password = Geslo

routing-add-sam-password = Dodaj geslo za SAM

routing-address = Naslov

routing-address-account = tvoji releji

routing-address-shared = drugi strežniki

routing-new-address = Nov naslov

routing-renew = Obnovi

routing-i2p-only = Samo I2P

routing-stranded = Noben od tvojih relejev ni v omrežju I2P.

routing-open-network = Odpri omrežje

routing-only-note = Samo strežniki I2P in naslovi I2P, ki jih dodaš.

routing-outproxies = Izhodni posredniki

routing-reset = Ponastavi

routing-move-up = Premakni gor

routing-move-down = Premakni dol

routing-stale = Zadnje znano stanje. I2P ni povezan.

routing-on = Vklopljeno

routing-off = Izklopljeno

routing-name = Ime

routing-add-outproxy = Dodaj izhodnega posrednika

routing-outproxies-max = Največje število izhodnih posrednikov: { $count }.

routing-foot = Deluje z i2pd ali Java I2P z vklopljenim SAM.

routing-health-untried = Še ni uporabljeno

routing-health-resting = Počiva še { $minutes } min

routing-health-failing = Ne deluje

routing-health-ok = V redu

routing-health-ok-except = V redu, razen vrat { $ports }

routing-health-refuses = Zavrača vrata { $ports }

routing-health-unreached = Še ni doseženo

routing-notice-router-unreachable = Usmerjevalnik I2P se ne odziva.

routing-notice-sam-refused = Na teh vratih ni usmerjevalnika I2P.

routing-notice-sam-too-old = Usmerjevalnik I2P je prestar za Vector.

routing-notice-sam-auth-required = Usmerjevalnik I2P zahteva geslo.

routing-notice-sam-auth-failed = Usmerjevalnik I2P je zavrnil geslo.

routing-notice-session-failed = Usmerjevalnik I2P ni mogel odpreti seje.

routing-notice-session-lost = Vnovično povezovanje z I2P.

routing-notice-tor-failed = Tor se ni mogel povezati.

routing-notice-not-starting = { $network } se ne zažene.

routing-notice-unnamed-not-starting = Omrežje se ne zažene.

routing-notice-stranded = Vklopljeno je Samo I2P, tvojih relejev pa ni v omrežju I2P.

routing-notice-no-outproxy = Trenutno ni dosegljiv noben izhodni posrednik.

routing-new-address-toast = V uporabi je nov naslov I2P.

routing-port-auto = Samodejno

routing-i2p-only-ask = Želiš vklopiti Samo I2P?

routing-i2p-only-ask-text = Noben od tvojih relejev ni v omrežju I2P. Želiš vseeno vklopiti Samo I2P?

routing-i2p-only-ask-confirm = Vklopi

routing-outproxy-remove-ask = Želiš odstraniti { $name }?

routing-outproxy-remove-text = Vector tega izhodnega posrednika ne bo več uporabljal.

routing-outproxies-reset-ask = Želiš uporabiti vgrajene izhodne posrednike?

routing-outproxies-reset-own = Tvoji lastni izhodni posredniki bodo odstranjeni.

routing-outproxies-reset-order = Povrnjen bo vgrajeni vrstni red.

routing-address-copied = Naslov kopiran

routing-no-router = Na vratih { $port } se ni odzval noben usmerjevalnik I2P.

routing-switch-i2p-ask = Želiš preklopiti na I2P?

routing-switch-i2p-text = { $reason } Želiš vseeno preklopiti?

routing-switch = Preklopi

routing-keep-realtime-ask = Želiš obdržati sejo mini aplikacije?

routing-keep-realtime-text = Povezuje se neposredno, zunaj omrežja { $network }.

routing-keep-realtime-end = Končaj jo, če naj gre vse prek omrežja { $network }.

routing-keep = Obdrži

routing-end = Končaj

routing-bridges-add-apply = Dodaj vrstice z mostovi in izberi Uporabi.

routing-bridges-add-save = Dodaj vrstice z mostovi in izberi Shrani.

routing-bridges-enabling = Vklapljanje mostov, vnovično povezovanje …

routing-bridges-disabling = Izklapljanje mostov, vnovično povezovanje …

routing-bridges-applying = Uveljavljanje in vnovično povezovanje …

routing-bridges-saving = Shranjevanje …

routing-bridges-enabled = Mostovi so vklopljeni. Tor je spet povezan.

routing-bridges-disabled = Mostovi so izklopljeni. Tor je spet povezan neposredno.

routing-bridges-on = Mostovi so vklopljeni. Tor se bo povezal prek njih.

routing-bridges-off = Mostovi so izklopljeni. Tor se bo povezal neposredno.

routing-bridges-saved = Mostovi so shranjeni. Tor jih bo uporabil.

routing-bridges-applied = Mostovi so v uporabi. Tor je spet povezan.

routing-port-range = Vpiši številko vrat od 1 do 65535.

routing-pref-not-loaded = Izbira omrežja še ni naložena.

routing-change-before-login = Tukaj lahko omrežje spremeniš samo pred prijavo.

routing-finish-signer = Najprej dokončaj ali prekliči povezavo s podpisnikom.

routing-end-call = Za menjavo omrežja končaj klic.

routing-save-failed = Izbire omrežja ni bilo mogoče shraniti. Velja do ponovnega zagona Vectorja.

routing-alias-needs-network = Za preverjanje tega naslova uporabi Tor ali I2P.

routing-alias-own-relays = Vector te naslove poišče samo za tvoje releje.

routing-tor-before-login = Tukaj lahko Tor vklopiš ali izklopiš samo pred prijavo.

routing-circuit-timeout = Pri vzpostavljanju ali branju poti je potekel čas (20 s)
