### cs: machine-drafted, awaiting review by native speakers.

policies-relaxed = Uvolněná
    .desc = Dva zásahy v jedné zprávě, než něco řekne, s nižší jistotou.

policies-balanced = Vyvážená
    .desc = Stačí jeden zásah, s vlastní jistotou této šablony.

policies-strict = Přísná
    .desc = Stačí jeden zásah, s vyšší jistotou.

policies-sensitivity = Citlivost

policies-sensitivity-intro = Citlivost určuje, kolik je potřeba k aktivaci pravidla a jak jistý je výsledek.

policies-sensitivity-relaxed = Uvolněná: dva zásahy v jedné zprávě, s nižší jistotou.

policies-sensitivity-balanced = Vyvážená: jeden zásah, s vlastní jistotou šablony.

policies-sensitivity-strict = Přísná: jeden zásah, s vyšší jistotou.

policies-not-ready = Tato zásada ještě není připravena.

policies-no-rules = Před náhledem přidej alespoň jedno pravidlo.

policies-no-domains = Jedno z tvých pravidel neobsahuje žádné domény.

policies-no-words = Jedno z tvých pravidel neobsahuje žádná slova.

policies-invalid = Tato zásada není platná.

policies-save-failed = Zásadu se nepodařilo uložit

policies-builtin = Výchozí zásady Vectoru

policies-builtin-running = Sleduje vlny nájezdů · běží

policies-builtin-replaced = Nahrazeno tvou vlastní verzí níže.

policies-inspect = Zobrazit pravidla

policies-active = { $count ->
    [one] { $count } pravidlo · aktivní
    [few] { $count } pravidla · aktivní
    [many] { $count } pravidla · aktivní
   *[other] { $count } pravidel · aktivní
}

policies-paused = { $count ->
    [one] { $count } pravidlo · pozastaveno
    [few] { $count } pravidla · pozastaveno
    [many] { $count } pravidla · pozastaveno
   *[other] { $count } pravidel · pozastaveno
}

policies-not-running = Neběží: { $reason }

policies-not-running-invalid = Neběží: neplatné

policies-templates = Začít ze šablony

policies-catches = Zachytí: { $example }

policies-after-another = jen po spuštění jiného pravidla

policies-no-channels = Tato komunita nemá žádné kanály.

policies-loading-channels = Načítám kanály…

policies-words-placeholder = jedno slovo na řádek

policies-spoiler-placeholder = Filtr spoilerů

policies-preview-failed = Není připraveno: { $reason }

policies-preview-head = Za posledních 7 dní by to označilo { $count ->
    [one] <b>{ $count }</b> člena
    [few] <b>{ $count }</b> členy
    [many] <b>{ $count }</b> člena
   *[other] <b>{ $count }</b> členů
} a citovalo { $cited ->
    [one] <b>{ $cited }</b> zprávu
    [few] <b>{ $cited }</b> zprávy
    [many] <b>{ $cited }</b> zprávy
   *[other] <b>{ $cited }</b> zpráv
}.

policies-preview-nothing = { $count ->
    [one] Zkontrolována { $count } zpráva a nic toto pravidlo neaktivovalo. Obvykle dobrá zpráva, ale znamená to také, že náhled nemůže říct, zda pravidlo funguje. Zkus slovo, o kterém víš, že ho někdo použil.
    [few] Zkontrolovány { $count } zprávy a nic toto pravidlo neaktivovalo. Obvykle dobrá zpráva, ale znamená to také, že náhled nemůže říct, zda pravidlo funguje. Zkus slovo, o kterém víš, že ho někdo použil.
    [many] Zkontrolováno { $count } zprávy a nic toto pravidlo neaktivovalo. Obvykle dobrá zpráva, ale znamená to také, že náhled nemůže říct, zda pravidlo funguje. Zkus slovo, o kterém víš, že ho někdo použil.
   *[other] Zkontrolováno { $count } zpráv a nic toto pravidlo neaktivovalo. Obvykle dobrá zpráva, ale znamená to také, že náhled nemůže říct, zda pravidlo funguje. Zkus slovo, o kterém víš, že ho někdo použil.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } zpr.)
    [few] { $name } ({ $count } zpr.)
    [many] { $name } ({ $count } zpr.)
   *[other] { $name } ({ $count } zpr.)
}

policies-shielded = { $count ->
    [one] { $count } důvěryhodný člen také odpovídal tomuto pravidlu a ušetřilo ho jen jeho postavení: { $names }. Pokud je pravidlo určeno pro nájezdníky, zachytává běžnou konverzaci.
    [few] { $count } důvěryhodní členové také odpovídali tomuto pravidlu a ušetřilo je jen jejich postavení: { $names }. Pokud je pravidlo určeno pro nájezdníky, zachytává běžnou konverzaci.
    [many] { $count } důvěryhodného člena také odpovídalo tomuto pravidlu a ušetřilo je jen jejich postavení: { $names }. Pokud je pravidlo určeno pro nájezdníky, zachytává běžnou konverzaci.
   *[other] { $count } důvěryhodných členů také odpovídalo tomuto pravidlu a ušetřilo je jen jejich postavení: { $names }. Pokud je pravidlo určeno pro nájezdníky, zachytává běžnou konverzaci.
}

policies-unchecked = Zde nezkontrolováno: { $rules }

policies-suspected = { $score } · podezření

policies-provable = { $score } · prokazatelné

policies-checking = Kontroluji skutečnou historii…

policies-preview = Náhled na skutečné historii

policies-enable = Zapnout tuto zásadu

policies-preview-first = Před zapnutím zobraz náhled
