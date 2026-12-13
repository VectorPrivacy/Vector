### hu: machine-drafted, awaiting review by native speakers.

server-notice-offline = A Vector mostanában nem érte el ezt a szervert. A feltöltések máshová irányulnak, amíg újra nem válaszol.

server-notice-maxed = A szerver egyik kerete elfogyott. A feltöltések máshová irányulnak, amíg fel nem szabadul.

server-notice-no-access = Ez a szerver nem fogad feltöltést a fiókodtól.

server-notice-disabled = Letiltva — a feltöltések nem ide irányulnak.

server-remove = Eltávolítás

server-add-failed = A szerver hozzáadása nem sikerült

server-disable = Letiltás

server-enable = Engedélyezés

server-latency = Késleltetés

server-upload = Feltöltés

server-best = Legjobb

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } feltöltés
   *[other] { $count } feltöltés
}

server-speed-of-last = { $count ->
    [one] Az utolsó feltöltésed sebessége
   *[other] Az utolsó { $count } feltöltésed sebessége
}

server-meter-of = / { $size }

server-accepts-up-to = Legfeljebb { $size } méretű fájlokat fogad.

server-no-access = Nincs hozzáférés

server-member = Tag

server-your-plan = Csomagod

server-per-file = fájlonként

server-storage = Tárhely

server-files = { $count ->
    [one] { $count } fájl
   *[other] { $count } fájl
}

server-today = Ma

server-resets = nullázódik 00:00-kor (UTC)

server-caps-title = Amit megtanultunk

server-caps-blurb = Ez a szerver nem árulja el, mit fogad el, ezért a Vector küldés közben tanul: típusonként a legnagyobb elfogadott fájlt, és az elutasított típusokat. A feltöltések automatikusan a legalkalmasabb szerverre kerülnek.

server-caps-loading = Betöltés…

server-caps-error = A képességadatokat nem sikerült betölteni.

server-caps-none = Még nincsenek képességadatok. A Vector fájlküldés közben tanulja meg az egyes szerverek fájltípus- és méretkorlátait.

server-caps-accepts = Elfogad

server-caps-limited = Méretkorlátos

server-caps-rejects = Elutasít

server-cap-encrypted = Titkosított
    .tip = Titkosított csevegési adatokkal tesztelve

server-cap-public = Nyilvános
    .tip = Nyilvános feltöltésekkel tesztelve (avatar, banner stb.)

server-cap-max = max. { $size }

server-cap-rejects-from = elutasít ≥ { $size } felett

server-exists = A szerver már létezik

server-not-found = A szerver nem található

server-is-default = Alapértelmezett szerver nem adható hozzá egyéniként
