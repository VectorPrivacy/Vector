### et: machine-drafted, awaiting review by native speakers.

routing-standard = Tavaline

routing-in-use = Kasutusel

routing-choose = Vali, kuidas Vector ühenduse loob.

routing-missing = Selles Vectori versioonis pole võrgu { $network } tuge.

routing-direct-note = Ühendub releede ja serveritega otse.

routing-connected = Ühendatud.

routing-bootstrapping-at = Ühenduse loomine { $percent }%…

routing-bootstrapping = Ühenduse loomine…

routing-failed = Käivitamine ebaõnnestus.

routing-starting = Käivitamine…

routing-connected-inside = Ühendatud ainult I2P sees.

routing-finding-router = Sinu ruuteri otsimine…

routing-building-tunnels = Tunnelite loomine…

routing-not-in-use = Pole kasutusel.

routing-held-call = Võrgu vahetamiseks lõpeta kõne.

routing-held-tor = Oota, kuni Tor on ühenduse loonud.

routing-retrying-in = Uus katse { $seconds } s pärast.

routing-retry-now = Proovi kohe uuesti

routing-retry = Proovi uuesti

routing-choose-title = Vali võrk

routing-tor-title = Suuna liiklus Tori kaudu

routing-direct-title = Otseühendus

routing-route-through = Suuna liiklus võrgu { $network } kaudu

routing-spoken-connected = { $network }: ühendatud.

routing-spoken-failed = { $network }: käivitamine ebaõnnestus.

routing-spoken-connecting = { $network }: ühenduse loomine.

routing-visit-tor = Ava torproject.org

routing-use = Vali { $network }

routing-tor-external = Kasuta töötavat Tori

routing-save = Salvesta

routing-find = Otsi

routing-port = Port

routing-found-tor-browser = Tor Browser leitud pordilt { $port }.

routing-found-tor = Tor leitud pordilt { $port }.

routing-no-tor = Tori ei leitud. Ava Tor Browser või käivita tor.

routing-bridges = Kasuta sildu

routing-multi-circuit = Mitu ahelat

routing-bridges-none = Ühtegi silda pole seadistatud.

routing-bridges-count = { $count ->
    [one] { $count } sild seadistatud
   *[other] { $count } silda seadistatud
}

routing-obfs4-missing = obfs4-sildade jaoks peab olema paigaldatud obfs4proxy. Seni ei saa salvestada.

routing-bridges-hint = Üks sild rea kohta. Soovitame obfs4-sildu (lähevad mööda DPI-st). Privaatsete sildade jaoks sobib ka tavaline kuju IP:port sõrmejälg.

routing-bridges-get = Sildu saad aadressilt bridges.torproject.org.

routing-apply-reconnect = Rakenda ja ühenda uuesti

routing-circuit-new-tip = Loo uus ahel

routing-circuit-new = Uus

routing-circuits = Ahelad

routing-circuit-active = Aktiivne ahel

routing-circuits-external = Ahelad loob väline Tor. Nupp Uus annab igale serverile uue ahela.

routing-circuits-active = { $count ->
    [one] aktiivne ahel
   *[other] aktiivset ahelat
}

routing-circuits-across = { $hosts ->
    [one] { $hosts } serveri jaoks. Serveri ahelat näed selle teabes.
   *[other] { $hosts } relee ja serveri jaoks. Igaühe ahelat näed selle teabes.
}

routing-circuit-building = Ahela loomine…

routing-circuit-failed = Ebaõnnestus: { $error }

routing-circuit-none = Aktiivset ahelat pole.

routing-hop-guard = Sisendsõlm

routing-hop-middle = Vahesõlm

routing-hop-exit = Väljumissõlm

routing-hop-onion = Onion

routing-hop-rendezvous = Kohtumispunkt

routing-hop-bridge = { $position } · Sild

routing-connection = Ühendus

routing-test = Testi

routing-router = Ruuter

routing-signs-in-as = Logib sisse kasutajana { $user }.

routing-remove = Eemalda

routing-sam-password = SAM-i parool

routing-username = Kasutajanimi

routing-password = Parool

routing-add-sam-password = Lisa SAM-i parool

routing-address = Aadress

routing-address-account = sinu releed

routing-address-shared = muud serverid

routing-new-address = Uus aadress

routing-renew = Vaheta

routing-i2p-only = Ainult I2P

routing-stranded = Ükski sinu relee pole I2P-s.

routing-open-network = Ava Võrk

routing-only-note = Ainult I2P-serverid ja sinu lisatud I2P-aadressid.

routing-outproxies = Väljundproksid

routing-reset = Lähtesta

routing-move-up = Liiguta üles

routing-move-down = Liiguta alla

routing-stale = Viimane teadaolev seis. I2P pole ühendatud.

routing-on = Sees

routing-off = Väljas

routing-name = Nimi

routing-add-outproxy = Lisa väljundproksi

routing-outproxies-max = Lisada saab kuni { $count } väljundproksit.

routing-foot = Töötab i2pd või Java I2P-ga, kui SAM on sisse lülitatud.

routing-health-untried = Proovimata

routing-health-resting = Puhkab { $minutes } min

routing-health-failing = Ei tööta

routing-health-ok = Korras

routing-health-ok-except = Korras, v.a port { $ports }

routing-health-refuses = Ei luba porti { $ports }

routing-health-unreached = Ühendust veel pole olnud

routing-notice-router-unreachable = I2P-ruuter ei vasta.

routing-notice-sam-refused = Sellel pordil pole I2P-ruuterit.

routing-notice-sam-too-old = I2P-ruuter on Vectori jaoks liiga vana.

routing-notice-sam-auth-required = I2P-ruuter küsib parooli.

routing-notice-sam-auth-failed = I2P-ruuter ei võtnud parooli vastu.

routing-notice-session-failed = I2P-ruuter ei saanud seanssi avada.

routing-notice-session-lost = Uuesti I2P-ga ühendumine.

routing-notice-tor-failed = Tor ei saanud ühendust.

routing-notice-not-starting = { $network } ei käivitu.

routing-notice-unnamed-not-starting = Võrk ei käivitu.

routing-notice-stranded = Ainult I2P on sees ja ükski sinu relee pole I2P-s.

routing-notice-no-outproxy = Praegu ei saa ühegi väljundproksiga ühendust.

routing-new-address-toast = Uus I2P-aadress on kasutusel.

routing-port-auto = Automaatne

routing-i2p-only-ask = Kas lülitada Ainult I2P sisse?

routing-i2p-only-ask-text = Ükski sinu relee pole I2P-s. Kas lülitada Ainult I2P ikkagi sisse?

routing-i2p-only-ask-confirm = Lülita sisse

routing-outproxy-remove-ask = Kas eemaldada { $name }?

routing-outproxy-remove-text = Vector ei kasuta seda väljundproksit enam.

routing-outproxies-reset-ask = Kas kasutada sisseehitatud väljundprokseid?

routing-outproxies-reset-own = Sinu enda lisatud väljundproksid eemaldatakse.

routing-outproxies-reset-order = Taastatakse algne järjekord.

routing-address-copied = Aadress kopeeritud

routing-no-router = Pordil { $port } ei vastanud ükski I2P-ruuter.

routing-switch-i2p-ask = Kas minna üle I2P-le?

routing-switch-i2p-text = { $reason } Kas minna ikkagi üle?

routing-switch = Mine üle

routing-keep-realtime-ask = Kas jätkata minirakenduse seanssi?

routing-keep-realtime-text = See kasutab otseühendust, väljaspool võrku { $network }.

routing-keep-realtime-end = Lõpeta see, kui tahad, et kogu liiklus käiks võrgu { $network } kaudu.

routing-keep = Jätka

routing-end = Lõpeta

routing-bridges-add-apply = Lisa sildade read ja vajuta siis Rakenda.

routing-bridges-add-save = Lisa sildade read ja vajuta siis Salvesta.

routing-bridges-enabling = Sildade sisselülitamine, uuesti ühendamine…

routing-bridges-disabling = Sildade väljalülitamine, uuesti ühendamine…

routing-bridges-applying = Rakendamine ja uuesti ühendamine…

routing-bridges-saving = Salvestamine…

routing-bridges-enabled = Sillad sisse lülitatud. Tor on uuesti ühendatud.

routing-bridges-disabled = Sillad välja lülitatud. Tor on uuesti otse ühendatud.

routing-bridges-on = Sillad on sees. Tor loob ühenduse nende kaudu.

routing-bridges-off = Sillad on väljas. Tor loob ühenduse otse.

routing-bridges-saved = Sillad salvestatud. Tor hakkab neid kasutama.

routing-bridges-applied = Sillad rakendatud. Tor on uuesti ühendatud.

routing-port-range = Sisesta port vahemikus 1–65535.

routing-pref-not-loaded = Võrgueelistus pole veel laaditud.

routing-change-before-login = Siin saab võrku muuta ainult enne sisselogimist.

routing-finish-signer = Vii enne allkirjastajaga ühendamine lõpule või tühista see.

routing-end-call = Võrgu vahetamiseks lõpeta kõne.

routing-save-failed = Võrgu valikut ei õnnestunud salvestada. See kehtib Vectori taaskäivitamiseni.

routing-alias-needs-network = Selle aadressi kontrollimiseks kasuta Tori või I2P-d.

routing-alias-own-relays = Vector otsib neid ainult sinu enda releede jaoks.

routing-tor-before-login = Siin saab Tori sisse või välja lülitada ainult enne sisselogimist.

routing-circuit-timeout = Ahela loomine või lugemine aegus (20 s)
