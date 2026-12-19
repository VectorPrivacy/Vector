policies-relaxed = Voľná
    .desc = Dva zásahy v jednej správe, než niečo oznámi, s nižšou istotou.
policies-balanced = Vyvážená
    .desc = Stačí jeden zásah, s vlastnou istotou tejto šablóny.
policies-strict = Prísna
    .desc = Stačí jeden zásah, s vyššou istotou.
policies-sensitivity = Citlivosť
policies-sensitivity-intro = Citlivosť určuje, koľko stačí na spustenie pravidla a aká istá je výsledná zhoda.
policies-sensitivity-relaxed = Voľná: dva zásahy v jednej správe, s nižšou istotou.
policies-sensitivity-balanced = Vyvážená: jeden zásah, s vlastnou istotou šablóny.
policies-sensitivity-strict = Prísna: jeden zásah, s vyššou istotou.
policies-not-ready = Táto politika ešte nie je pripravená.
policies-no-rules = Pred náhľadom pridaj aspoň jedno pravidlo.
policies-no-domains = Jedno z tvojich pravidiel neobsahuje žiadne domény.
policies-no-words = Jedno z tvojich pravidiel neobsahuje žiadne slová.
policies-invalid = Táto politika nie je platná.
policies-save-failed = Politiku sa nepodarilo uložiť
policies-builtin = Predvolené pravidlá Vectora
policies-builtin-running = Sleduje vlny nájazdov · beží
policies-builtin-replaced = Nahradené tvojou vlastnou verziou nižšie.
policies-inspect = Zobraziť pravidlá
policies-active = { $count ->
    [one] { $count } pravidlo · aktívne
    [few] { $count } pravidlá · aktívne
    [many] { $count } pravidla · aktívne
   *[other] { $count } pravidiel · aktívne
}
policies-paused = { $count ->
    [one] { $count } pravidlo · pozastavené
    [few] { $count } pravidlá · pozastavené
    [many] { $count } pravidla · pozastavené
   *[other] { $count } pravidiel · pozastavené
}
policies-not-running = Nebeží: { $reason }
policies-not-running-invalid = Nebeží: neplatná
policies-templates = Začať zo šablóny
policies-catches = Zachytí: { $example }
policies-after-another = až po spustení iného pravidla
policies-no-channels = Táto komunita nemá žiadne kanály.
policies-loading-channels = Načítavam kanály…
policies-words-placeholder = jedno slovo na riadok
policies-spoiler-placeholder = Filter spoilerov
policies-preview-failed = Nepripravené: { $reason }
policies-preview-head = Za posledných 7 dní by to označilo { $count ->
    [one] <b>{ $count }</b> člena
    [few] <b>{ $count }</b> členov
    [many] <b>{ $count }</b> člena
   *[other] <b>{ $count }</b> členov
} a citovalo { $cited ->
    [one] <b>{ $cited }</b> správu
    [few] <b>{ $cited }</b> správy
    [many] <b>{ $cited }</b> správy
   *[other] <b>{ $cited }</b> správ
}.
policies-preview-nothing = { $count ->
    [one] Skontrolované voči { $count } správe a nič toto pravidlo nespustilo. Zvyčajne dobrá správa, ale znamená to aj to, že náhľad nevie povedať, či pravidlo funguje. Skús slovo, o ktorom vieš, že ho niekto použil.
    [few] Skontrolované voči { $count } správam a nič toto pravidlo nespustilo. Zvyčajne dobrá správa, ale znamená to aj to, že náhľad nevie povedať, či pravidlo funguje. Skús slovo, o ktorom vieš, že ho niekto použil.
    [many] Skontrolované voči { $count } správy a nič toto pravidlo nespustilo. Zvyčajne dobrá správa, ale znamená to aj to, že náhľad nevie povedať, či pravidlo funguje. Skús slovo, o ktorom vieš, že ho niekto použil.
   *[other] Skontrolované voči { $count } správam a nič toto pravidlo nespustilo. Zvyčajne dobrá správa, ale znamená to aj to, že náhľad nevie povedať, či pravidlo funguje. Skús slovo, o ktorom vieš, že ho niekto použil.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } správa)
    [few] { $name } ({ $count } správy)
    [many] { $name } ({ $count } správy)
   *[other] { $name } ({ $count } správ)
}
policies-shielded = { $count ->
    [one] { $count } dôveryhodný člen tiež zodpovedal tomuto pravidlu a ušetrilo ho iba jeho postavenie: { $names }. Ak je toto pravidlo určené na nájazdníkov, zachytáva bežnú konverzáciu.
    [few] { $count } dôveryhodní členovia tiež zodpovedali tomuto pravidlu a ušetrilo ich iba ich postavenie: { $names }. Ak je toto pravidlo určené na nájazdníkov, zachytáva bežnú konverzáciu.
    [many] { $count } dôveryhodného člena tiež zodpovedalo tomuto pravidlu a ušetrilo ich iba ich postavenie: { $names }. Ak je toto pravidlo určené na nájazdníkov, zachytáva bežnú konverzáciu.
   *[other] { $count } dôveryhodných členov tiež zodpovedalo tomuto pravidlu a ušetrilo ich iba ich postavenie: { $names }. Ak je toto pravidlo určené na nájazdníkov, zachytáva bežnú konverzáciu.
}
policies-unchecked = Tu nekontrolované: { $rules }
policies-suspected = { $score } · podozrivé
policies-provable = { $score } · preukázateľné
policies-checking = Kontrolujem reálnu históriu…
policies-preview = Náhľad na reálnej histórii
policies-enable = Zapnúť túto politiku
policies-preview-first = Pred zapnutím si pozri náhľad
