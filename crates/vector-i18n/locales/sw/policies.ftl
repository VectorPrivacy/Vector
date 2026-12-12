### sw: machine-drafted, awaiting review by native speakers.

policies-relaxed = Tulivu
    .desc = Mapigo mawili kwenye ujumbe mmoja kabla ya kusema chochote, kwa uhakika wa chini.
policies-balanced = Wastani
    .desc = Pigo moja linatosha, kwa uhakika wa kiolezo chenyewe.
policies-strict = Kali
    .desc = Pigo moja linatosha, kwa uhakika wa juu.
policies-sensitivity = Unyeti
policies-sensitivity-intro = Unyeti huweka kiasi kinachohitajika kuamsha kanuni, na uhakika wa matokeo.
policies-sensitivity-relaxed = Tulivu: mapigo mawili kwenye ujumbe mmoja, kwa uhakika wa chini.
policies-sensitivity-balanced = Wastani: pigo moja, kwa uhakika wa kiolezo chenyewe.
policies-sensitivity-strict = Kali: pigo moja, kwa uhakika wa juu.

policies-not-ready = Sera hii bado haiko tayari.
policies-no-rules = Ongeza angalau kanuni moja kabla ya kuhakiki.
policies-no-domains = Moja ya kanuni zako haina vikoa.
policies-no-words = Moja ya kanuni zako haina maneno.
policies-invalid = Sera hii si halali.
policies-save-failed = Haikuweza kuhifadhi sera

policies-builtin = Chaguomsingi za Vector
policies-builtin-running = Inafuatilia mawimbi ya mashambulizi · inaendesha
policies-builtin-replaced = Imebadilishwa na toleo lako mwenyewe hapa chini.
policies-inspect = Angalia kanuni
policies-active = { $count ->
    [one] Kanuni { $count } · inatumika
   *[other] Kanuni { $count } · zinatumika
}
policies-paused = { $count ->
    [one] Kanuni { $count } · imesitishwa
   *[other] Kanuni { $count } · zimesitishwa
}
policies-not-running = Haiendeshi: { $reason }
policies-not-running-invalid = Haiendeshi: si halali

policies-templates = Anza kutoka kiolezo
policies-catches = Hunasa: { $example }
policies-after-another = baada tu ya kanuni nyingine kuamka
policies-no-channels = Jumuiya hii haina chaneli.
policies-loading-channels = Inapakia chaneli…
policies-words-placeholder = neno moja kwa kila mstari
policies-spoiler-placeholder = Kichujio cha viharibifu

policies-preview-failed = Haiko tayari: { $reason }
policies-preview-head = Katika siku 7 zilizopita hii ingeweka alama { $count ->
    [one] mwanachama <b>{ $count }</b>
   *[other] wanachama <b>{ $count }</b>
} na kutaja { $cited ->
    [one] ujumbe <b>{ $cited }</b>
   *[other] jumbe <b>{ $cited }</b>
}.
policies-preview-nothing = { $count ->
    [one] Imekaguliwa dhidi ya ujumbe { $count }, na hakuna kilichoamsha kanuni hii. Kwa kawaida ni habari njema, ingawa pia inamaanisha hakiki haiwezi kukuambia kama kanuni inafanya kazi. Jaribu neno unalojua mtu ametumia.
   *[other] Imekaguliwa dhidi ya jumbe { $count }, na hakuna kilichoamsha kanuni hii. Kwa kawaida ni habari njema, ingawa pia inamaanisha hakiki haiwezi kukuambia kama kanuni inafanya kazi. Jaribu neno unalojua mtu ametumia.
}
policies-shielded-name = { $name } (jumbe: { $count })
policies-shielded = { $count ->
    [one] Mwanachama { $count } anayeaminika pia alilingana na kanuni hii na aliachwa kwa sababu ya hadhi yake tu: { $names }. Ikiwa kanuni hii imekusudiwa wavamizi, inanasa mazungumzo ya kawaida.
   *[other] Wanachama { $count } wanaoaminika pia walilingana na kanuni hii na waliachwa kwa sababu ya hadhi yao tu: { $names }. Ikiwa kanuni hii imekusudiwa wavamizi, inanasa mazungumzo ya kawaida.
}
policies-unchecked = Haikukaguliwa hapa: { $rules }
policies-suspected = { $score } · inayoshukiwa
policies-provable = { $score } · inayothibitika
policies-checking = Inakagua historia halisi…
policies-preview = Hakiki kwenye historia halisi
policies-enable = Washa sera hii
policies-preview-first = Hakiki kabla ya Kuwasha
