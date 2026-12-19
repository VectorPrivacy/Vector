### hu: machine-drafted, awaiting review by native speakers.

policies-relaxed = Enyhe
    .desc = Két találat kell egy üzenetben, alacsonyabb megbízhatósággal.

policies-balanced = Kiegyensúlyozott
    .desc = Egy találat elég, a sablon saját megbízhatóságával.

policies-strict = Szigorú
    .desc = Egy találat elég, magasabb megbízhatósággal.

policies-sensitivity = Érzékenység

policies-sensitivity-intro = Az érzékenység azt szabja meg, mennyi kell egy szabály kiváltásához, és mennyire megbízható az eredmény.

policies-sensitivity-relaxed = Enyhe: két találat egy üzenetben, alacsonyabb megbízhatósággal.

policies-sensitivity-balanced = Kiegyensúlyozott: egy találat, a sablon saját megbízhatóságával.

policies-sensitivity-strict = Szigorú: egy találat, magasabb megbízhatósággal.

policies-not-ready = Ez a szabályzat még nem áll készen.

policies-no-rules = Az előnézet előtt adj hozzá legalább egy szabályt.

policies-no-domains = Az egyik szabályodban nincs tartomány.

policies-no-words = Az egyik szabályodban nincs szó.

policies-invalid = Ez a szabályzat érvénytelen.

policies-save-failed = A szabályzatot nem sikerült elmenteni

policies-builtin = A Vector alapértelmezései

policies-builtin-running = Raidhullámok figyelése · fut

policies-builtin-replaced = Lent a saját verziód váltotta fel.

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

policies-templates = Indulás sablonból

policies-catches = Elkapja: { $example }

policies-after-another = csak egy másik szabály kiváltása után

policies-no-channels = Ennek a közösségnek nincsenek csatornái.

policies-loading-channels = Csatornák betöltése…

policies-words-placeholder = soronként egy szó

policies-spoiler-placeholder = Spoilerszűrő

policies-preview-failed = Nem áll készen: { $reason }

policies-preview-head = Az elmúlt 7 napban ez { $count ->
    [one] <b>{ $count }</b> tagot
   *[other] <b>{ $count }</b> tagot
} jelölt volna meg, és { $cited ->
    [one] <b>{ $cited }</b> üzenetet
   *[other] <b>{ $cited }</b> üzenetet
} idézett volna.

policies-preview-nothing = { $count ->
    [one] { $count } üzenet ellenőrizve, és semmi nem váltotta ki a szabályt. Általában jó hír, de azt is jelenti, hogy az előnézet nem tudja megmondani, működik-e a szabály. Próbálj ki egy szót, amelyről tudod, hogy valaki használta.
   *[other] { $count } üzenet ellenőrizve, és semmi nem váltotta ki a szabályt. Általában jó hír, de azt is jelenti, hogy az előnézet nem tudja megmondani, működik-e a szabály. Próbálj ki egy szót, amelyről tudod, hogy valaki használta.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } üz.)
   *[other] { $name } ({ $count } üz.)
}

policies-shielded = { $count ->
    [one] { $count } megbízható tag is illeszkedett erre a szabályra, és csak a státusza mentette meg: { $names }. Ha ez a szabály a raiderek ellen szól, akkor a hétköznapi beszélgetést is elkapja.
   *[other] { $count } megbízható tag is illeszkedett erre a szabályra, és csak a státuszuk mentette meg őket: { $names }. Ha ez a szabály a raiderek ellen szól, akkor a hétköznapi beszélgetést is elkapja.
}

policies-unchecked = Itt nem ellenőrizve: { $rules }

policies-suspected = { $score } · gyanús

policies-provable = { $score } · bizonyítható

policies-checking = Valódi előzmények ellenőrzése…

policies-preview = Előnézet valódi előzményeken

policies-enable = Szabályzat engedélyezése

policies-preview-first = Engedélyezés előtt nézd meg az előnézetet
