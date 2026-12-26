### hu: machine-drafted, awaiting review by native speakers.

server-notice-offline = A Vector az utóbbi időben nem érte el ezt a szervert. Amíg nem válaszol újra, máshová tölt fel.

server-notice-maxed = Betelt a kereted ezen a szerveren. Amíg fel nem szabadul, a Vector máshová tölt fel.

server-notice-no-access = Ez a szerver nem fogad feltöltést a fiókodtól.

server-notice-disabled = Kikapcsolva, ide nem töltünk fel semmit.

server-remove = Eltávolítás

server-add-failed = Nem sikerült hozzáadni a szervert

server-disable = Kikapcsolás

server-enable = Bekapcsolás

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

server-no-access = Nincs hozzáférésed

server-member = Tag

server-your-plan = Csomagod

server-per-file = fájlonként

server-storage = Tárhely

server-files = { $count ->
    [one] { $count } fájl
   *[other] { $count } fájl
}

server-today = Ma

server-resets = 00:00-kor (UTC) újraindul

server-caps-title = Amit eddig megtudtunk

server-caps-blurb = Ez a szerver nem árulja el, mit fogad el, ezért a Vector a küldéseidből tanul: megjegyzi a típusonként eddig elfogadott legnagyobb fájlt, és azt is, milyen típusokat utasított el. A feltöltés automatikusan a legmegfelelőbb szerverre kerül.

server-caps-loading = Betöltés…

server-caps-error = Nem sikerült betölteni a szerver adatait.

server-caps-none = Még nincs adat. A Vector a fájlküldéseidből tanulja meg, milyen típusú és méretű fájlokat fogadnak az egyes szerverek.

server-caps-accepts = Elfogad

server-caps-limited = Méretkorlátos

server-caps-rejects = Elutasít

server-cap-encrypted = Titkosított
    .tip = Titkosított csevegési adatokkal kipróbálva

server-cap-public = Nyilvános
    .tip = Nyilvános feltöltésekkel kipróbálva (profilkép, szalagkép stb.)

server-cap-max = max. { $size }

server-cap-rejects-from = { $size } felett elutasít

server-exists = A szerver már létezik

server-not-found = A szerver nem található

server-is-default = Alapértelmezett szerver nem adható hozzá egyéniként
