### sv: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = Används

routing-choose = Välj hur Vector ansluter.

routing-missing = Den här versionen innehåller inte { $network }.

routing-direct-note = Ansluter direkt till reläer och servrar.

routing-connected = Ansluten.

routing-bootstrapping-at = Startar upp { $percent } %…

routing-bootstrapping = Startar upp…

routing-failed = Det gick inte att starta.

routing-starting = Startar…

routing-connected-inside = Ansluten endast inom I2P.

routing-finding-router = Letar efter din router…

routing-building-tunnels = Bygger tunnlar…

routing-not-in-use = Används inte.

routing-held-call = Avsluta samtalet för att byta nätverk.

routing-held-tor = Vänta tills Tor har anslutit klart.

routing-retrying-in = Försöker igen om { $seconds } s.

routing-retry-now = Försök igen nu

routing-retry = Försök igen

routing-choose-title = Välj ett nätverk

routing-tor-title = Skicka trafiken via Tor

routing-direct-title = Direkt anslutning

routing-route-through = Skicka trafiken via { $network }

routing-spoken-connected = { $network } ansluten.

routing-spoken-failed = { $network } kunde inte starta.

routing-spoken-connecting = { $network } ansluter.

routing-visit-tor = Besök torproject.org

routing-use = Använd { $network }

routing-tor-external = Använd körande Tor

routing-save = Spara

routing-find = Sök

routing-port = Port

routing-found-tor-browser = Hittade Tor Browser på port { $port }.

routing-found-tor = Hittade Tor på port { $port }.

routing-no-tor = Hittade inget Tor. Öppna Tor Browser eller starta tor.

routing-bridges = Använd bryggor

routing-multi-circuit = Flera kretsar

routing-bridges-none = Inga bryggor konfigurerade.

routing-bridges-count = { $count ->
    [one] { $count } brygga konfigurerad
   *[other] { $count } bryggor konfigurerade
}

routing-obfs4-missing = obfs4-bryggor kräver att obfs4proxy är installerat. Det går inte att spara förrän det finns.

routing-bridges-hint = En brygga per rad. obfs4 rekommenderas (kringgår DPI). Vanlig IP:port med fingeravtryck fungerar också för privata bryggor.

routing-bridges-get = Hämta bryggor på bridges.torproject.org.

routing-apply-reconnect = Tillämpa och återanslut

routing-circuit-new-tip = Bygg en ny krets

routing-circuit-new = Ny

routing-circuits = Kretsar

routing-circuit-active = Aktiv krets

routing-circuits-external = Det Tor bygger kretsarna. Ny ger varje server en ny.

routing-circuits-active = { $count ->
    [one] aktiv krets
   *[other] aktiva kretsar
}

routing-circuits-across = { $hosts ->
    [one] över { $hosts } värd. Varje värds krets finns i dess info.
   *[other] över { $hosts } reläer och servrar. Varje enhets krets finns i dess info.
}

routing-circuit-building = Bygger krets…

routing-circuit-failed = Misslyckades: { $error }

routing-circuit-none = Ingen aktiv krets.

routing-hop-guard = Guard

routing-hop-middle = Mellan

routing-hop-exit = Exit

routing-hop-onion = Onion

routing-hop-rendezvous = Rendezvous

routing-hop-bridge = { $position } · Brygga

routing-connection = Anslutning

routing-test = Testa

routing-router = Router

routing-signs-in-as = Loggar in som { $user }.

routing-remove = Ta bort

routing-sam-password = SAM-lösenord

routing-username = Användarnamn

routing-password = Lösenord

routing-add-sam-password = Lägg till SAM-lösenord

routing-address = Adress

routing-address-account = dina reläer

routing-address-shared = andra servrar

routing-new-address = Ny adress

routing-renew = Förnya

routing-i2p-only = Endast I2P

routing-stranded = Inget av dina reläer finns på I2P.

routing-open-network = Öppet nätverk

routing-only-note = Bara I2P-servrar och I2P-adresser som du lagt till.

routing-outproxies = Utproxyn

routing-reset = Återställ

routing-move-up = Flytta upp

routing-move-down = Flytta ner

routing-stale = Senast kända. I2P är inte anslutet.

routing-on = På

routing-off = Av

routing-name = Namn

routing-add-outproxy = Lägg till utproxy

routing-outproxies-max = Du kan lägga till upp till { $count } utproxyn.

routing-foot = Fungerar med i2pd eller Java I2P med SAM aktiverat.

routing-health-untried = Inte prövad

routing-health-resting = Vilar { $minutes } min

routing-health-failing = Fungerar inte

routing-health-ok = OK

routing-health-ok-except = OK, inte port { $ports }

routing-health-refuses = Nekar port { $ports }

routing-health-unreached = Inte nådd än

routing-notice-router-unreachable = I2P-routern svarar inte.

routing-notice-sam-refused = Den porten är inte en I2P-router.

routing-notice-sam-too-old = I2P-routern är för gammal för Vector.

routing-notice-sam-auth-required = I2P-routern ber om ett lösenord.

routing-notice-sam-auth-failed = I2P-routern avvisade lösenordet.

routing-notice-session-failed = I2P-routern kunde inte öppna en session.

routing-notice-session-lost = Återansluter till I2P.

routing-notice-tor-failed = Tor kunde inte ansluta.

routing-notice-not-starting = { $network } startar inte.

routing-notice-unnamed-not-starting = Nätverket startar inte.

routing-notice-stranded = Endast I2P är på och inget av dina reläer finns på I2P.

routing-notice-no-outproxy = Ingen utproxy går att nå just nu.

routing-new-address-toast = Ny I2P-adress används.

routing-port-auto = Auto

routing-i2p-only-ask = Slå på Endast I2P?

routing-i2p-only-ask-text = Inget av dina reläer finns på I2P. Slå på Endast I2P ändå?

routing-i2p-only-ask-confirm = Slå på

routing-outproxy-remove-ask = Ta bort { $name }?

routing-outproxy-remove-text = Vector slutar använda den här utproxyn.

routing-outproxies-reset-ask = Använda de inbyggda utproxyna?

routing-outproxies-reset-own = Dina egna utproxyn tas bort.

routing-outproxies-reset-order = Den inbyggda ordningen kommer tillbaka.

routing-address-copied = Adress kopierad

routing-no-router = Ingen I2P-router svarade på port { $port }.

routing-switch-i2p-ask = Byta till I2P?

routing-switch-i2p-text = { $reason } Byt ändå?

routing-switch = Byt

routing-keep-realtime-ask = Behålla din Mini-app-session?

routing-keep-realtime-text = Den ansluter direkt, utanför { $network }.

routing-keep-realtime-end = Avsluta den för att hålla allt på { $network }.

routing-keep = Behåll

routing-end = Avsluta

routing-bridges-add-apply = Lägg till bryggrader och tillämpa sedan.

routing-bridges-add-save = Lägg till bryggrader och spara sedan.

routing-bridges-enabling = Aktiverar bryggor, återansluter…

routing-bridges-disabling = Inaktiverar bryggor, återansluter…

routing-bridges-applying = Tillämpar och återansluter…

routing-bridges-saving = Sparar…

routing-bridges-enabled = Bryggor aktiverade. Tor återanslöt.

routing-bridges-disabled = Bryggor inaktiverade. Tor återanslöt direkt.

routing-bridges-on = Bryggor på. Tor ansluter via dem.

routing-bridges-off = Bryggor av. Tor ansluter direkt.

routing-bridges-saved = Bryggor sparade. Tor kommer att använda dem.

routing-bridges-applied = Bryggor tillämpade. Tor återanslöt.

routing-port-range = Ange en port från 1 till 65535.

routing-pref-not-loaded = Nätverksvalet är inte inläst.

routing-change-before-login = Nätverket kan bara ändras här innan du loggar in.

routing-finish-signer = Slutför eller avbryt signerarens anslutning först.

routing-end-call = Avsluta samtalet för att byta nätverk.

routing-save-failed = Det gick inte att spara nätverksvalet. Det gäller tills Vector startas om.

routing-alias-needs-network = Använd Tor eller I2P för att kontrollera den här adressen.

routing-alias-own-relays = Vector slår bara upp dessa för dina egna reläer.

routing-tor-before-login = Tor kan bara slås på här innan du loggar in.

routing-circuit-timeout = Tidsgränsen överskreds vid bygge/läsning av krets (20 s)
