### sw: machine-drafted, awaiting review by native speakers.

policies-relaxed = Mpole
    .desc = Hadi maneno mawili yanaswe kwenye ujumbe mmoja, na uhakika wake ni mdogo.
policies-balanced = Wastani
    .desc = Moja linatosha, kwa uhakika wa kiolezo chenyewe.
policies-strict = Mkali
    .desc = Moja linatosha, na uhakika wake ni mkubwa.
policies-sensitivity = Ukali
policies-sensitivity-intro = Ukali huamua kanuni inashtuka kwa urahisi gani, na matokeo yana uhakika kiasi gani.
policies-sensitivity-relaxed = Mpole: hadi yanaswe mawili kwenye ujumbe mmoja, na uhakika wake ni mdogo.
policies-sensitivity-balanced = Wastani: moja linatosha, kwa uhakika wa kiolezo chenyewe.
policies-sensitivity-strict = Mkali: moja linatosha, na uhakika wake ni mkubwa.

policies-not-ready = Sera hii bado haiko tayari.
policies-no-rules = Ongeza angalau kanuni moja kabla ya kujaribu.
policies-no-domains = Kanuni yako moja haina tovuti yoyote.
policies-no-words = Kanuni yako moja haina maneno yoyote.
policies-invalid = Sera hii ina kasoro.
policies-save-failed = Imeshindwa kuhifadhi sera

policies-builtin = Za Vector
policies-builtin-running = Inaangalia uvamizi · inafanya kazi
policies-builtin-replaced = Toleo lako hapa chini linatumika badala yake.
policies-inspect = Tazama kanuni
policies-active = { $count ->
    [one] Kanuni { $count } · inafanya kazi
   *[other] Kanuni { $count } · zinafanya kazi
}
policies-paused = { $count ->
    [one] Kanuni { $count } · imesimamishwa
   *[other] Kanuni { $count } · zimesimamishwa
}
policies-not-running = Haifanyi kazi: { $reason }
policies-not-running-invalid = Haifanyi kazi: ina kasoro

policies-templates = Anza na kiolezo
policies-catches = Hunasa: { $example }
policies-after-another = baada tu ya kanuni nyingine kushtuka
policies-no-channels = Jumuiya hii haina chaneli.
policies-loading-channels = Inapakia chaneli…
policies-words-placeholder = neno moja kwa kila mstari
policies-spoiler-placeholder = Kichujio cha spoiler

policies-preview-failed = Haiko tayari: { $reason }
policies-preview-head = Siku 7 zilizopita, sera hii ingewanasa { $count ->
    [one] mwanachama <b>{ $count }</b>
   *[other] wanachama <b>{ $count }</b>
} na kutaja { $cited ->
    [one] ujumbe <b>{ $cited }</b>
   *[other] jumbe <b>{ $cited }</b>
}.
policies-preview-nothing = { $count ->
    [one] Imeangalia ujumbe { $count }, na hakuna kilichonaswa. Kwa kawaida ni habari njema, ila jaribio haliwezi kukuambia kama kanuni inafanya kazi. Jaribu neno unalojua mtu ameshalitumia.
   *[other] Imeangalia jumbe { $count }, na hakuna kilichonaswa. Kwa kawaida ni habari njema, ila jaribio haliwezi kukuambia kama kanuni inafanya kazi. Jaribu neno unalojua mtu ameshalitumia.
}
policies-shielded-name = { $count ->
    [one] { $name } (ujumbe { $count })
   *[other] { $name } (jumbe { $count })
}
policies-shielded = { $count ->
    [one] Mwanachama { $count } unayemwamini naye amenaswa na kanuni hii, ameachwa tu kwa sababu ya heshima yake: { $names }. Kama kanuni hii ni ya wavamizi, basi inanasa mazungumzo ya kawaida.
   *[other] Wanachama { $count } unaowaamini nao wamenaswa na kanuni hii, wameachwa tu kwa sababu ya heshima yao: { $names }. Kama kanuni hii ni ya wavamizi, basi inanasa mazungumzo ya kawaida.
}
policies-unchecked = Hazikuangaliwa hapa: { $rules }
policies-suspected = { $score } · anashukiwa
policies-provable = { $score } · kuna ushahidi
policies-checking = Inaangalia historia halisi…
policies-preview = Jaribu kwenye historia halisi
policies-enable = Washa sera hii
policies-preview-first = Jaribu Kabla ya Kuwasha
