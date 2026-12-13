### ro: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector nu a putut contacta recent acest server. Încărcările sunt direcționate în altă parte până când răspunde din nou.

server-notice-maxed = O cotă de pe acest server a fost epuizată. Încărcările sunt direcționate în altă parte până când se eliberează.

server-notice-no-access = Acest server nu va accepta încărcări din contul tău.

server-notice-disabled = Dezactivat — încărcările nu sunt direcționate aici.

server-remove = Elimină

server-add-failed = Serverul nu a putut fi adăugat

server-disable = Dezactivează

server-enable = Activează

server-latency = Latență

server-upload = Încărcare

server-best = Cel mai bun

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } încărcare
    [few] { $count } încărcări
   *[other] { $count } de încărcări
}

server-speed-of-last = { $count ->
    [one] Viteza ultimei încărcări
    [few] Viteza ultimelor { $count } încărcări
   *[other] Viteza ultimelor { $count } de încărcări
}

server-meter-of = din { $size }

server-accepts-up-to = Acceptă fișiere de până la { $size }.

server-no-access = Fără acces

server-member = Membru

server-your-plan = Planul tău

server-per-file = per fișier

server-storage = Stocare

server-files = { $count ->
    [one] { $count } fișier
    [few] { $count } fișiere
   *[other] { $count } de fișiere
}

server-today = Azi

server-resets = se resetează la 00:00 UTC

server-caps-title = Ce am aflat

server-caps-blurb = Acest server nu spune ce acceptă, așa că Vector învață pe măsură ce trimiți: cel mai mare fișier acceptat din fiecare tip și tipurile refuzate. Încărcările sunt direcționate automat către serverul cel mai potrivit.

server-caps-loading = Se încarcă…

server-caps-error = Datele despre capabilități nu au putut fi încărcate.

server-caps-none = Încă nu există date despre capabilități. Vector învață limitele de tip și dimensiune ale fiecărui server pe măsură ce trimiți fișiere.

server-caps-accepts = Acceptă

server-caps-limited = Limitat ca dimensiune

server-caps-rejects = Refuză

server-cap-encrypted = Criptat
    .tip = Testat cu date de conversație criptate

server-cap-public = Public
    .tip = Testat cu încărcări publice (avatar, banner etc.)

server-cap-max = max. { $size }

server-cap-rejects-from = refuză ≥ { $size }

server-exists = Serverul există deja

server-not-found = Serverul nu a fost găsit

server-is-default = Un server implicit nu poate fi adăugat ca server personalizat
