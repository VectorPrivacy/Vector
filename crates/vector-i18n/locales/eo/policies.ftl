### eo: machine-drafted, awaiting review by native speakers.

policies-relaxed = Milda
    .desc = Reagas nur post du trafoj en unu mesaĝo, kun malpli da certeco.

policies-balanced = Ekvilibra
    .desc = Unu trafo sufiĉas, kun la propra certeco de la ŝablono.

policies-strict = Severa
    .desc = Unu trafo sufiĉas, kun pli da certeco.

policies-sensitivity = Sentemo

policies-sensitivity-intro = La sentemo decidas, kiom necesas por aktivigi regulon kaj kiom certa estas la rezulto.

policies-sensitivity-relaxed = Milda: du trafoj en unu mesaĝo, kun malpli da certeco.

policies-sensitivity-balanced = Ekvilibra: unu trafo, kun la propra certeco de la ŝablono.

policies-sensitivity-strict = Severa: unu trafo, kun pli da certeco.

policies-not-ready = Ĉi tiu regularo ankoraŭ ne pretas.

policies-no-rules = Aldonu almenaŭ unu regulon antaŭ ol provi.

policies-no-domains = Al unu el viaj reguloj mankas domajnoj.

policies-no-words = Al unu el viaj reguloj mankas vortoj.

policies-invalid = Ĉi tiu regularo ne estas valida.

policies-save-failed = Ne eblis konservi la regularon

policies-builtin = Normaj reguloj de Vector

policies-builtin-running = Atentas pri ondoj da invadantoj · aktiva

policies-builtin-replaced = Anstataŭigita de via propra versio ĉi-sube.

policies-inspect = Vidi la regulojn

policies-active = { $count ->
    [one] { $count } regulo · aktiva
   *[other] { $count } reguloj · aktivaj
}

policies-paused = { $count ->
    [one] { $count } regulo · paŭzigita
   *[other] { $count } reguloj · paŭzigitaj
}

policies-not-running = Ne aktiva: { $reason }

policies-not-running-invalid = Ne aktiva: nevalida

policies-templates = Komenci per ŝablono

policies-catches = Kaptas: { $example }

policies-after-another = nur kiam alia regulo jam aktiviĝis

policies-no-channels = Ĉi tiu komunumo havas neniun kanalon.

policies-loading-channels = Ŝargado de kanaloj…

policies-words-placeholder = unu vorto en ĉiu linio

policies-spoiler-placeholder = Filtrilo kontraŭ intrigmalkaŝoj

policies-preview-failed = Ne preta: { $reason }

policies-preview-head = En la lastaj 7 tagoj ĝi estus markinta { $count ->
    [one] <b>{ $count }</b> membron
   *[other] <b>{ $count }</b> membrojn
} pro { $cited ->
    [one] <b>{ $cited }</b> mesaĝo
   *[other] <b>{ $cited }</b> mesaĝoj
}.

policies-preview-nothing = { $count ->
    [one] { $count } mesaĝo kontrolita, kaj nenio aktivigis la regulon. Kutime tio estas bona novaĵo, sed tiel la provo ne povas montri, ĉu la regulo funkcias. Provu per vorto, kiun certe iu jam uzis.
   *[other] { $count } mesaĝoj kontrolitaj, kaj nenio aktivigis la regulon. Kutime tio estas bona novaĵo, sed tiel la provo ne povas montri, ĉu la regulo funkcias. Provu per vorto, kiun certe iu jam uzis.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } mesaĝo)
   *[other] { $name } ({ $count } mesaĝoj)
}

policies-shielded = { $count ->
    [one] La regulo trafis ankaŭ { $count } fidatan membron, kiun savis nur ties reputacio: { $names }. Se la regulo celas invadantojn, ĝi kaptas ankaŭ ordinarajn konversaciojn.
   *[other] La regulo trafis ankaŭ { $count } fidatajn membrojn, kiujn savis nur ilia reputacio: { $names }. Se la regulo celas invadantojn, ĝi kaptas ankaŭ ordinarajn konversaciojn.
}

policies-unchecked = Ne kontrolita ĉi tie: { $rules }

policies-suspected = { $score } · suspektata

policies-provable = { $score } · pruvebla

policies-checking = Kontrolado de veraj mesaĝoj…

policies-preview = Provi per veraj mesaĝoj

policies-enable = Ŝalti ĉi tiun regularon

policies-preview-first = Provu antaŭ ol ŝalti
