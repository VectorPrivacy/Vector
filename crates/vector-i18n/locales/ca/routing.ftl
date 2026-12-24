## Configuració > Privadesa > Encaminament: una píndola per xarxa, la targeta de la que es veu, i després
## la configuració pròpia d’aquesta xarxa. Tor i I2P són noms i es queden tal qual.

routing-standard = Estàndard
routing-in-use = En ús
routing-choose = Tria com es connecta Vector.
routing-missing = Aquesta versió no inclou { $network }.
routing-direct-note = Es connecta directament als relés i servidors.
routing-connected = Connectat.
routing-bootstrapping-at = Arrencant { $percent }%…
routing-bootstrapping = Arrencant…
routing-failed = No s’ha pogut iniciar.
routing-starting = Iniciant…
routing-connected-inside = Connectat només dins d’I2P.
routing-finding-router = Cercant el teu router…
routing-building-tunnels = Construint túnels…
routing-not-in-use = No està en ús.
routing-held-call = Acaba la trucada per canviar de xarxa.
routing-held-tor = Espera que Tor acabi de connectar-se.
routing-retrying-in = Reintentant d’aquí a { $seconds } s.
routing-retry-now = Reintenta ara
routing-retry = Reintenta
routing-choose-title = Tria una xarxa
routing-tor-title = Encamina el trànsit per Tor
routing-direct-title = Connexió directa
routing-route-through = Encamina el trànsit per { $network }
routing-spoken-connected = { $network } connectat.
routing-spoken-failed = { $network } no s’ha pogut iniciar.
routing-spoken-connecting = { $network } connectant.
routing-visit-tor = Visita torproject.org
routing-use = Usa { $network }

## Tor

routing-tor-external = Usa el Tor que ja funciona
routing-save = Desa
routing-find = Cerca
routing-port = Port
routing-found-tor-browser = S’ha trobat Tor Browser al port { $port }.
routing-found-tor = S’ha trobat Tor al port { $port }.
routing-no-tor = No s’ha trobat cap Tor. Obre Tor Browser o inicia tor.
routing-bridges = Usa ponts
routing-multi-circuit = Multicircuit
routing-bridges-none = No hi ha cap pont configurat.
routing-bridges-count = { $count ->
    [one] { $count } pont configurat
   *[other] { $count } ponts configurats
}
routing-obfs4-missing = Els ponts obfs4 necessiten tenir obfs4proxy instal·lat. No es podran desar fins que estigui disponible.
routing-bridges-hint = Un pont per línia. Es recomana obfs4 (evita la DPI). També funciona la forma simple IP:port amb empremta per a ponts privats.
routing-bridges-get = Aconsegueix ponts a bridges.torproject.org.
routing-apply-reconnect = Aplica i reconnecta
routing-circuit-new-tip = Construeix un circuit nou
routing-circuit-new = Nou
routing-circuits = Circuits
routing-circuit-active = Circuit actiu
routing-circuits-external = Aquest Tor construeix els circuits. «Nou» dona a cada servidor un circuit nou.
routing-circuits-active = { $count ->
    [one] circuit actiu
   *[other] circuits actius
}
routing-circuits-across = { $hosts ->
    [one] en { $hosts } servidor. El circuit de cadascun és a la seva informació.
   *[other] en { $hosts } relés i servidors. El circuit de cadascun és a la seva informació.
}
routing-circuit-building = Construint el circuit…
routing-circuit-failed = Ha fallat: { $error }
routing-circuit-none = No hi ha cap circuit actiu.
routing-hop-guard = Guarda
routing-hop-middle = Intermedi
routing-hop-exit = Sortida
routing-hop-onion = Onion
routing-hop-rendezvous = Punt de trobada
routing-hop-bridge = { $position } · Pont

## I2P

routing-connection = Connexió
routing-test = Prova
routing-router = Router
routing-signs-in-as = Inicia la sessió com a { $user }.
routing-remove = Treu
routing-sam-password = Contrasenya de SAM
routing-username = Nom d’usuari
routing-password = Contrasenya
routing-add-sam-password = Afegeix una contrasenya de SAM
routing-address = Adreça
routing-address-account = els teus relés
routing-address-shared = altres servidors
routing-new-address = Adreça nova
routing-renew = Renova
routing-i2p-only = Només I2P
routing-stranded = Cap dels teus relés és a I2P.
routing-open-network = Xarxa oberta
routing-only-note = Només servidors I2P i adreces I2P que hagis afegit.
routing-outproxies = Outproxies
routing-reset = Restableix
routing-move-up = Mou amunt
routing-move-down = Mou avall
routing-stale = Última coneguda. I2P no està connectat.
routing-on = Activat
routing-off = Desactivat
routing-name = Nom
routing-add-outproxy = Afegeix un outproxy
routing-outproxies-max = Pots afegir fins a { $count } outproxies.
routing-foot = Funciona amb i2pd o Java I2P amb SAM activat.
routing-health-untried = No provat
routing-health-resting = En repòs { $minutes } min
routing-health-failing = Falla
routing-health-ok = OK
routing-health-ok-except = OK, excepte el port { $ports }
routing-health-refuses = Rebutja el port { $ports }
routing-health-unreached = Encara sense contacte

## La línia sobre la llista de xats mentre la xarxa reté el trànsit. El tauler és estret, així que
## són curtes.

routing-notice-router-unreachable = El router I2P no respon.
routing-notice-sam-refused = Aquest port no és un router I2P.
routing-notice-sam-too-old = El router I2P és massa antic per a Vector.
routing-notice-sam-auth-required = El router I2P demana una contrasenya.
routing-notice-sam-auth-failed = El router I2P ha rebutjat la contrasenya.
routing-notice-session-failed = El router I2P no ha pogut obrir una sessió.
routing-notice-session-lost = Tornant a connectar a I2P.
routing-notice-tor-failed = Tor no s’ha pogut connectar.
routing-notice-not-starting = { $network } no s’inicia.
routing-notice-unnamed-not-starting = La xarxa no s’inicia.
routing-notice-stranded = Només I2P està activat i cap dels teus relés és a I2P.
routing-notice-no-outproxy = Ara mateix no es pot arribar a cap outproxy.

## Finestres emergents, avisos i notes de l’encaminament

routing-new-address-toast = S’usa una adreça I2P nova.
routing-port-auto = Automàtic
routing-i2p-only-ask = Activar Només I2P?
routing-i2p-only-ask-text = Cap dels teus relés és a I2P. Vols activar Només I2P igualment?
routing-i2p-only-ask-confirm = Activa
routing-outproxy-remove-ask = Treure { $name }?
routing-outproxy-remove-text = Vector deixa d’usar aquest outproxy.
routing-outproxies-reset-ask = Usar els outproxies integrats?
routing-outproxies-reset-own = S’eliminaran els teus outproxies.
routing-outproxies-reset-order = Torna l’ordre integrat.
routing-address-copied = Adreça copiada
routing-no-router = Cap router I2P ha respost al port { $port }.
routing-switch-i2p-ask = Canviar a I2P?
routing-switch-i2p-text = { $reason } Vols canviar igualment?
routing-switch = Canvia
routing-keep-realtime-ask = Conservar la sessió de la Mini App?
routing-keep-realtime-text = Es connecta directament, fora de { $network }.
routing-keep-realtime-end = Acaba-la per mantenir-ho tot a { $network }.
routing-keep = Conserva
routing-end = Acaba
routing-bridges-add-apply = Afegeix les línies dels ponts i després prem Aplica.
routing-bridges-add-save = Afegeix les línies dels ponts i després prem Desa.
routing-bridges-enabling = Activant els ponts, reconnectant…
routing-bridges-disabling = Desactivant els ponts, reconnectant…
routing-bridges-applying = Aplicant i reconnectant…
routing-bridges-saving = Desant…
routing-bridges-enabled = Ponts activats. Tor s’ha reconnectat.
routing-bridges-disabled = Ponts desactivats. Tor s’ha reconnectat directament.
routing-bridges-on = Ponts activats. Tor es connectarà a través seu.
routing-bridges-off = Ponts desactivats. Tor es connectarà directament.
routing-bridges-saved = Ponts desats. Tor els usarà.
routing-bridges-applied = Ponts aplicats. Tor s’ha reconnectat.
routing-port-range = Introdueix un port d’1 a 65535.

## Per què s’ha rebutjat un canvi de xarxa

routing-pref-not-loaded = La preferència de xarxa no està carregada.
routing-change-before-login = La xarxa només es pot canviar aquí abans d’iniciar la sessió.
routing-finish-signer = Primer acaba o cancel·la la connexió amb el signador.
routing-end-call = Acaba la trucada per canviar de xarxa.
routing-save-failed = No s’ha pogut desar la xarxa triada. S’aplica fins que Vector es reiniciï.
routing-alias-needs-network = Usa Tor o I2P per comprovar aquesta adreça.
routing-alias-own-relays = Vector només cerca això per als teus propis relés.
routing-tor-before-login = Tor només es pot activar aquí abans d’iniciar la sessió.
routing-circuit-timeout = Temps esgotat en construir o llegir el circuit (20 s)
