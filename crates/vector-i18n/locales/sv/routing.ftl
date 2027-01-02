### sv: machine-drafted, awaiting review by native speakers.

routing-standard = Standard

routing-in-use = Används

routing-choose = Välj hur Vector ansluter.

routing-missing = Den här versionen har inte stöd för { $network }.

routing-direct-note = Ansluter direkt till reläer och servrar.

routing-connected = Ansluten.

routing-bootstrapping-at = Startar { $percent } %…

routing-bootstrapping = Startar…

routing-failed = Det gick inte att starta.

routing-starting = Startar…

routing-connected-inside = Ansluten, bara inom I2P.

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

routing-direct-title = Direktanslutning

routing-route-through = Skicka trafiken via { $network }

routing-spoken-connected = { $network } är anslutet.

routing-spoken-failed = Det gick inte att starta { $network }.

routing-spoken-connecting = { $network } ansluter.

routing-visit-tor = Besök torproject.org

routing-use = Använd { $network }

routing-tor-external = Använd Tor som redan är igång

routing-save = Spara

routing-find = Sök

routing-port = Port

routing-found-tor-browser = Hittade Tor Browser på port { $port }.

routing-found-tor = Hittade Tor på port { $port }.

routing-no-tor = Tor hittades inte. Öppna Tor Browser eller starta tor.

routing-bridges = Använd bryggor

routing-multi-circuit = Flera kretsar

routing-bridges-none = Inga bryggor är inställda.

routing-bridges-count = { $count ->
    [one] { $count } brygga inställd
   *[other] { $count } bryggor inställda
}

routing-obfs4-missing = obfs4-bryggor kräver att obfs4proxy är installerat. Det går inte att spara innan dess.

routing-bridges-hint = En brygga per rad. obfs4 rekommenderas (tar sig förbi trafikfiltrering). Vanlig IP:port med fingeravtryck fungerar också för privata bryggor.

routing-bridges-get = Hämta bryggor på bridges.torproject.org.

routing-apply-reconnect = Använd och återanslut

routing-circuit-new-tip = Bygg en ny krets

routing-circuit-new = Ny

routing-circuits = Kretsar

routing-circuit-active = Aktiv krets

routing-circuits-external = Tor som körs på enheten bygger kretsarna. Ny ger varje server en ny.

routing-circuits-active = { $count ->
    [one] aktiv krets
   *[other] aktiva kretsar
}

routing-circuits-across = { $hosts ->
    [one] till { $hosts } server. Kretsen visas i serverns info.
   *[other] till { $hosts } reläer och servrar. Varje krets visas i serverns info.
}

routing-circuit-building = Bygger krets…

routing-circuit-failed = Det gick inte: { $error }

routing-circuit-none = Ingen aktiv krets.

routing-hop-guard = Ingång

routing-hop-middle = Mitten

routing-hop-exit = Utgång

routing-hop-onion = Onion

routing-hop-rendezvous = Mötespunkt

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

routing-only-note = Bara I2P-servrar och I2P-adresser som du har lagt till.

routing-outproxies = Utproxyer

routing-reset = Återställ

routing-move-up = Flytta upp

routing-move-down = Flytta ner

routing-stale = Senast kända. I2P är inte anslutet.

routing-on = På

routing-off = Av

routing-name = Namn

routing-add-outproxy = Lägg till utproxy

routing-outproxies-max = Du kan lägga till högst { $count } utproxyer.

routing-foot = Fungerar med i2pd eller Java I2P med SAM påslaget.

routing-health-untried = Inte provad

routing-health-resting = Vilar { $minutes } min

routing-health-failing = Fungerar inte

routing-health-ok = OK

routing-health-ok-except = OK, inte port { $ports }

routing-health-refuses = Nekar port { $ports }

routing-health-unreached = Inte nådd än

routing-notice-router-unreachable = I2P-routern svarar inte.

routing-notice-sam-refused = Den porten är inte en I2P-router.

routing-notice-sam-too-old = I2P-routern är för gammal för Vector.

routing-notice-sam-auth-required = I2P-routern kräver ett lösenord.

routing-notice-sam-auth-failed = I2P-routern godkände inte lösenordet.

routing-notice-session-failed = I2P-routern kunde inte öppna en session.

routing-notice-session-lost = Återansluter till I2P.

routing-notice-tor-failed = Tor kunde inte ansluta.

routing-notice-not-starting = { $network } startar inte.

routing-notice-unnamed-not-starting = Nätverket startar inte.

routing-notice-stranded = Endast I2P är på och inget av dina reläer finns på I2P.

routing-notice-no-outproxy = Det går inte att nå någon utproxy just nu.

routing-new-address-toast = En ny I2P-adress används.

routing-port-auto = Auto

routing-i2p-only-ask = Slå på Endast I2P?

routing-i2p-only-ask-text = Inget av dina reläer finns på I2P. Slå på Endast I2P ändå?

routing-i2p-only-ask-confirm = Slå på

routing-outproxy-remove-ask = Ta bort { $name }?

routing-outproxy-remove-text = Vector slutar använda utproxyn.

routing-outproxies-reset-ask = Använda de inbyggda utproxyerna?

routing-outproxies-reset-own = Dina egna utproxyer tas bort.

routing-outproxies-reset-order = Den inbyggda ordningen kommer tillbaka.

routing-address-copied = Adressen har kopierats

routing-no-router = Ingen I2P-router svarade på port { $port }.

routing-switch-i2p-ask = Byta till I2P?

routing-switch-i2p-text = { $reason } Byt ändå?

routing-switch = Byt

routing-keep-realtime-ask = Behålla miniappens session?

routing-keep-realtime-text = Den ansluter direkt, utanför { $network }.

routing-keep-realtime-end = Avsluta den för att all trafik ska gå via { $network }.

routing-keep = Behåll

routing-end = Avsluta

routing-bridges-add-apply = Lägg till bryggor och välj sedan Använd.

routing-bridges-add-save = Lägg till bryggor och välj sedan Spara.

routing-bridges-enabling = Slår på bryggor, återansluter…

routing-bridges-disabling = Stänger av bryggor, återansluter…

routing-bridges-applying = Ändrar och återansluter…

routing-bridges-saving = Sparar…

routing-bridges-enabled = Bryggor är på. Tor har återanslutit.

routing-bridges-disabled = Bryggor är av. Tor har återanslutit direkt.

routing-bridges-on = Bryggor är på. Tor ansluter via dem.

routing-bridges-off = Bryggor är av. Tor ansluter direkt.

routing-bridges-saved = Bryggorna har sparats. Tor använder dem.

routing-bridges-applied = Bryggorna används nu. Tor har återanslutit.

routing-port-range = Ange en port från 1 till 65535.

routing-pref-not-loaded = Nätverksvalet har inte laddats.

routing-change-before-login = Nätverket går bara att ändra här innan du loggar in.

routing-finish-signer = Gör först klart anslutningen till signeraren, eller avbryt den.

routing-end-call = Avsluta samtalet för att byta nätverk.

routing-save-failed = Det gick inte att spara nätverksvalet. Det gäller tills Vector startas om.

routing-alias-needs-network = Använd Tor eller I2P för att kontrollera adressen.

routing-alias-own-relays = Vector slår bara upp de här för dina egna reläer.

routing-tor-before-login = Tor går bara att slå på eller av här innan du loggar in.

routing-circuit-timeout = Kretsen svarade inte i tid (20 s)
