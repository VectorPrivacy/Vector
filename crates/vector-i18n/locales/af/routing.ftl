### af: machine-drafted, awaiting review by native speakers.

routing-standard = Standaard

routing-in-use = In gebruik

routing-choose = Kies hoe Vector koppel.

routing-missing = Hierdie weergawe sluit nie { $network } in nie.

routing-direct-note = Koppel direk aan relês en bedieners.

routing-connected = Gekoppel.

routing-bootstrapping-at = Begin koppel: { $percent }%…

routing-bootstrapping = Begin koppel…

routing-failed = Kon nie begin nie.

routing-starting = Begin…

routing-connected-inside = Net binne I2P gekoppel.

routing-finding-router = Soek jou roeteerder…

routing-building-tunnels = Bou tonnels…

routing-not-in-use = Nie in gebruik nie.

routing-held-call = Beëindig die oproep om van netwerk te wissel.

routing-held-tor = Wag dat Tor klaar koppel.

routing-retrying-in = Probeer oor { $seconds } s weer.

routing-retry-now = Probeer nou weer

routing-retry = Probeer weer

routing-choose-title = Kies ’n netwerk

routing-tor-title = Stuur verkeer deur Tor

routing-direct-title = Direkte verbinding

routing-route-through = Stuur verkeer deur { $network }

routing-spoken-connected = { $network } gekoppel.

routing-spoken-failed = { $network } kon nie begin nie.

routing-spoken-connecting = { $network } koppel tans.

routing-visit-tor = Besoek torproject.org

routing-use = Gebruik { $network }

routing-tor-external = Gebruik lopende Tor

routing-save = Stoor

routing-find = Soek

routing-port = Poort

routing-found-tor-browser = Tor Browser op poort { $port } gevind.

routing-found-tor = Tor op poort { $port } gevind.

routing-no-tor = Geen Tor gevind nie. Maak Tor Browser oop of begin tor.

routing-bridges = Gebruik brûe

routing-multi-circuit = Meer as een kring

routing-bridges-none = Geen brûe opgestel nie.

routing-bridges-count = { $count ->
    [one] { $count } brug opgestel
   *[other] { $count } brûe opgestel
}

routing-obfs4-missing = obfs4-brûe het obfs4proxy nodig. Stoor sal misluk totdat dit geïnstalleer is.

routing-bridges-hint = Een brug per reël. obfs4 word aanbeveel (omseil DPI). ’n Gewone IP:poort met vingerafdruk werk ook vir private brûe.

routing-bridges-get = Kry brûe by bridges.torproject.org.

routing-apply-reconnect = Pas toe en koppel weer

routing-circuit-new-tip = Bou ’n nuwe kring

routing-circuit-new = Nuut

routing-circuits = Kringe

routing-circuit-active = Aktiewe kring

routing-circuits-external = Daardie Tor bou die kringe. Nuut gee vir elke bediener ’n vars een.

routing-circuits-active = { $count ->
    [one] aktiewe kring
   *[other] aktiewe kringe
}

routing-circuits-across = { $hosts ->
    [one] vir { $hosts } bediener. Die kring wys in die bediener se inligting.
   *[other] vir { $hosts } relês en bedieners. Elkeen se kring wys in sy inligting.
}

routing-circuit-building = Bou kring…

routing-circuit-failed = Het misluk: { $error }

routing-circuit-none = Geen aktiewe kring nie.

routing-hop-guard = Wag

routing-hop-middle = Middel

routing-hop-exit = Uitgang

routing-hop-onion = Onion

routing-hop-rendezvous = Ontmoetingspunt

routing-hop-bridge = { $position } · Brug

routing-connection = Verbinding

routing-test = Toets

routing-router = Roeteerder

routing-signs-in-as = Meld aan as { $user }.

routing-remove = Verwyder

routing-sam-password = SAM-wagwoord

routing-username = Gebruikersnaam

routing-password = Wagwoord

routing-add-sam-password = Voeg SAM-wagwoord by

routing-address = Adres

routing-address-account = jou relês

routing-address-shared = ander bedieners

routing-new-address = Nuwe adres

routing-renew = Vernuwe

routing-i2p-only = Net I2P

routing-stranded = Nie een van jou relês is op I2P nie.

routing-open-network = Maak Netwerk oop

routing-only-note = Net I2P-bedieners en I2P-adresse wat jy bygevoeg het.

routing-outproxies = Uitgaande instaanbedieners

routing-reset = Stel terug

routing-move-up = Skuif op

routing-move-down = Skuif af

routing-stale = Laas bekend. I2P is nie gekoppel nie.

routing-on = Aan

routing-off = Af

routing-name = Naam

routing-add-outproxy = Voeg uitgaande instaanbediener by

routing-outproxies-max = Jy kan tot { $count } uitgaande instaanbedieners byvoeg.

routing-foot = Werk met i2pd of Java I2P met SAM aangeskakel.

routing-health-untried = Nog nie probeer nie

routing-health-resting = Rus { $minutes } min.

routing-health-failing = Werk nie

routing-health-ok = Reg

routing-health-ok-except = Reg, maar nie poort { $ports } nie

routing-health-refuses = Weier poort { $ports }

routing-health-unreached = Nog nie bereik nie

routing-notice-router-unreachable = I2P-roeteerder antwoord nie.

routing-notice-sam-refused = Daardie poort is nie ’n I2P-roeteerder nie.

routing-notice-sam-too-old = I2P-roeteerder te oud vir Vector.

routing-notice-sam-auth-required = I2P-roeteerder vra ’n wagwoord.

routing-notice-sam-auth-failed = I2P-roeteerder het die wagwoord geweier.

routing-notice-session-failed = I2P-roeteerder kon nie ’n sessie oopmaak nie.

routing-notice-session-lost = Koppel weer aan I2P.

routing-notice-tor-failed = Tor kon nie koppel nie.

routing-notice-not-starting = { $network } begin nie.

routing-notice-unnamed-not-starting = Die netwerk begin nie.

routing-notice-stranded = Net I2P is aan en nie een van jou relês is op I2P nie.

routing-notice-no-outproxy = Geen uitgaande instaanbediener is nou bereikbaar nie.

routing-new-address-toast = Nuwe I2P-adres in gebruik.

routing-port-auto = Outo

routing-i2p-only-ask = Skakel Net I2P aan?

routing-i2p-only-ask-text = Nie een van jou relês is op I2P nie. Wil jy Net I2P steeds aanskakel?

routing-i2p-only-ask-confirm = Skakel aan

routing-outproxy-remove-ask = Verwyder { $name }?

routing-outproxy-remove-text = Vector gebruik nie meer hierdie uitgaande instaanbediener nie.

routing-outproxies-reset-ask = Gebruik die ingeboude uitgaande instaanbedieners?

routing-outproxies-reset-own = Jou eie uitgaande instaanbedieners word verwyder.

routing-outproxies-reset-order = Die ingeboude volgorde kom terug.

routing-address-copied = Adres gekopieer

routing-no-router = Geen I2P-roeteerder het op poort { $port } geantwoord nie.

routing-switch-i2p-ask = Skakel oor na I2P?

routing-switch-i2p-text = { $reason } Skakel steeds oor?

routing-switch = Skakel oor

routing-keep-realtime-ask = Hou jou Mini-app-sessie?

routing-keep-realtime-text = Dit koppel direk, buite { $network }.

routing-keep-realtime-end = Beëindig dit om alles op { $network } te hou.

routing-keep = Hou

routing-end = Beëindig

routing-bridges-add-apply = Voeg brugreëls by en pas dan toe.

routing-bridges-add-save = Voeg brugreëls by en stoor dan.

routing-bridges-enabling = Skakel brûe aan en koppel weer…

routing-bridges-disabling = Skakel brûe af en koppel weer…

routing-bridges-applying = Pas toe en koppel weer…

routing-bridges-saving = Stoor tans…

routing-bridges-enabled = Brûe aangeskakel. Tor het weer gekoppel.

routing-bridges-disabled = Brûe afgeskakel. Tor het weer direk gekoppel.

routing-bridges-on = Brûe aan. Tor sal daardeur koppel.

routing-bridges-off = Brûe af. Tor sal direk koppel.

routing-bridges-saved = Brûe gestoor. Tor sal dit gebruik.

routing-bridges-applied = Brûe toegepas. Tor het weer gekoppel.

routing-port-range = Voer ’n poort van 1 tot 65535 in.

routing-pref-not-loaded = Die netwerkkeuse is nie gelaai nie.

routing-change-before-login = Die netwerk kan net hier verander word voordat jy aanmeld.

routing-finish-signer = Voltooi of kanselleer eers die ondertekenaar se verbinding.

routing-end-call = Beëindig die oproep om van netwerk te wissel.

routing-save-failed = Kon nie die netwerkkeuse stoor nie. Dit geld totdat Vector weer begin.

routing-alias-needs-network = Gebruik Tor of I2P om hierdie adres na te gaan.

routing-alias-own-relays = Vector soek dit net vir jou eie relês op.

routing-tor-before-login = Tor kan net hier omgeskakel word voordat jy aanmeld.

routing-circuit-timeout = Die kring het te lank geneem om te bou of te lees (20 s)
