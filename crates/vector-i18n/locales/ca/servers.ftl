## El diàleg d’un servidor multimèdia: el seu estat, les velocitats d’aquest dispositiu cap a ell, el pla que
## posa en aquest compte i el que les pujades han ensenyat a Vector que accepta.

server-notice-offline = Vector no ha pogut arribar a aquest servidor fa poc. Les pujades s’encaminen cap a un altre fins que torni a respondre.
server-notice-maxed = S’ha esgotat una quota d’aquest servidor. Les pujades s’encaminen cap a un altre fins que s’alliberi.
server-notice-no-access = Aquest servidor no acceptarà pujades del teu compte.
server-notice-disabled = Desactivat — les pujades no s’hi encaminen.
server-remove = Treu
server-add-failed = No s’ha pogut afegir el servidor
server-disable = Desactiva
server-enable = Activa
server-latency = Latència
server-upload = Pujada
server-best = Millor
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } pujada
   *[other] { $count } pujades
}
server-speed-of-last = { $count ->
    [one] Velocitat de la teva última pujada
   *[other] Velocitat de les teves últimes { $count } pujades
}
server-meter-of = de { $size }
server-accepts-up-to = Accepta fitxers de fins a { $size }.
server-no-access = Sense accés
server-member = Membre
server-your-plan = El teu pla
server-per-file = per fitxer
server-storage = Emmagatzematge
server-files = { $count ->
    [one] { $count } fitxer
   *[other] { $count } fitxers
}
server-today = Avui
server-resets = es restableix a les 00:00 UTC
server-caps-title = Què hem après
server-caps-blurb = Aquest servidor no diu què accepta, així que Vector ho aprèn a mesura que envies: el fitxer més gran que ha acceptat de cada tipus i els tipus que ha rebutjat. Les pujades s’encaminen automàticament al servidor més adequat.
server-caps-loading = Carregant…
server-caps-error = No s’han pogut carregar les dades de capacitats.
server-caps-none = Encara no hi ha dades de capacitats. Vector aprèn els límits de tipus de fitxer i de mida de cada servidor a mesura que envies fitxers.
server-caps-accepts = Accepta
server-caps-limited = Amb límit de mida
server-caps-rejects = Rebutja
server-cap-encrypted = Xifrat
    .tip = Provat amb dades de xat xifrades
server-cap-public = Públic
    .tip = Provat amb pujades públiques (avatar, bàner, etc.)
server-cap-max = { $size } com a màx.
server-cap-rejects-from = rebutja ≥ { $size }

## Per què no s’ha pogut afegir o canviar un servidor multimèdia

server-exists = El servidor ja existeix
server-not-found = No s’ha trobat el servidor
server-is-default = No es pot afegir un servidor predeterminat com a personalitzat
