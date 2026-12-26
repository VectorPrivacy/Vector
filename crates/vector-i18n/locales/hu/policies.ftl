### hu: machine-drafted, awaiting review by native speakers.

policies-relaxed = Enyhe
    .desc = Csak akkor jelez, ha egy üzenetben két találat van, és kevésbé biztosra veszi.

policies-balanced = Kiegyensúlyozott
    .desc = Egy találat elég, a sablon saját bizonyosságával.

policies-strict = Szigorú
    .desc = Egy találat is elég, és biztosabbra veszi.

policies-sensitivity = Érzékenység

policies-sensitivity-intro = Az érzékenység adja meg, mennyi kell ahhoz, hogy egy szabály jelezzen, és mennyire biztos az eredmény.

policies-sensitivity-relaxed = Enyhe: két találat kell egy üzenetben, és kevésbé veszi biztosra.

policies-sensitivity-balanced = Kiegyensúlyozott: egy találat elég, a sablon saját bizonyosságával.

policies-sensitivity-strict = Szigorú: egy találat elég, és biztosabbra veszi.

policies-not-ready = Ez a szabályzat még nem áll készen.

policies-no-rules = Az előnézethez adj hozzá legalább egy szabályt.

policies-no-domains = Az egyik szabályodban nincs domain.

policies-no-words = Az egyik szabályodban nincs szó.

policies-invalid = Ez a szabályzat érvénytelen.

policies-save-failed = Nem sikerült menteni a szabályzatot

policies-builtin = A Vector alapszabályai

policies-builtin-running = Raidek figyelése · fut

policies-builtin-replaced = Lejjebb a saját változatod váltotta fel.

policies-inspect = Szabályok megtekintése

policies-active = { $count ->
    [one] { $count } szabály · aktív
   *[other] { $count } szabály · aktív
}

policies-paused = { $count ->
    [one] { $count } szabály · szüneteltetve
   *[other] { $count } szabály · szüneteltetve
}

policies-not-running = Nem fut: { $reason }

policies-not-running-invalid = Nem fut: érvénytelen

policies-templates = Kezdés sablonból

policies-catches = Ezt fogja meg: { $example }

policies-after-another = csak akkor, ha egy másik szabály már jelzett

policies-no-channels = Ennek a közösségnek nincs csatornája.

policies-loading-channels = Csatornák betöltése…

policies-words-placeholder = soronként egy szó

policies-spoiler-placeholder = Spoilerszűrő

policies-preview-failed = Nem áll készen: { $reason }

policies-preview-head = Az elmúlt 7 napban ez { $count ->
    [one] <b>{ $count }</b> tagot
   *[other] <b>{ $count }</b> tagot
} jelölt volna meg, { $cited ->
    [one] <b>{ $cited }</b> üzenet
   *[other] <b>{ $cited }</b> üzenet
} alapján.

policies-preview-nothing = { $count ->
    [one] { $count } üzenetet néztünk át, és ez a szabály egyiknél sem jelzett. Ez általában jó hír, de így az sem derül ki, hogy működik-e a szabály. Próbáld ki egy olyan szóval, amelyet biztosan leírt már valaki.
   *[other] { $count } üzenetet néztünk át, és ez a szabály egyiknél sem jelzett. Ez általában jó hír, de így az sem derül ki, hogy működik-e a szabály. Próbáld ki egy olyan szóval, amelyet biztosan leírt már valaki.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } üz.)
   *[other] { $name } ({ $count } üz.)
}

policies-shielded = { $count ->
    [one] { $count } megbízható tagra is illett a szabály, és csak a rangja vagy a múltja miatt maradt ki: { $names }. Ha a szabály a raiderek ellen készült, a hétköznapi beszélgetést is elkapja.
   *[other] { $count } megbízható tagra is illett a szabály, és csak a rangjuk vagy a múltjuk miatt maradtak ki: { $names }. Ha a szabály a raiderek ellen készült, a hétköznapi beszélgetést is elkapja.
}

policies-unchecked = Itt nem ellenőrizve: { $rules }

policies-suspected = { $score } · gyanús

policies-provable = { $score } · bizonyítható

policies-checking = Valódi előzmények átnézése…

policies-preview = Előnézet valódi előzményeken

policies-enable = Szabályzat bekapcsolása

policies-preview-first = Bekapcsolás előtt nézd meg az előnézetet
