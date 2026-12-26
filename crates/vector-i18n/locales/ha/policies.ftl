### ha: machine-drafted, awaiting review by native speakers.

policies-relaxed = Sassauci
    .desc = Bugu biyu a saƙo ɗaya kafin ya faɗi wani abu, da ƙarancin tabbaci.

policies-balanced = Daidaitacce
    .desc = Bugu ɗaya ya isa, da tabbacin samfurin da kansa.

policies-strict = Tsauri
    .desc = Bugu ɗaya ya isa, da ƙarin tabbaci.

policies-sensitivity = Hankali

policies-sensitivity-intro = Hankali yana tantance yawan abin da ake buƙata don ka'ida ta yi aiki, da kuma yadda sakamakon yake da tabbaci.

policies-sensitivity-relaxed = Sassauci: bugu biyu a saƙo ɗaya, da ƙarancin tabbaci.

policies-sensitivity-balanced = Daidaitacce: bugu ɗaya, da tabbacin samfurin da kansa.

policies-sensitivity-strict = Tsauri: bugu ɗaya, da ƙarin tabbaci.

policies-not-ready = Wannan manufa ba ta shirya ba tukuna.

policies-no-rules = Ƙara aƙalla ka'ida ɗaya kafin yin samfoti.

policies-no-domains = Ɗaya daga cikin ka'idojinka ba shi da domains.

policies-no-words = Ɗaya daga cikin ka'idojinka ba shi da kalmomi.

policies-invalid = Wannan manufa ba ta inganta ba.

policies-save-failed = Ba a iya adana manufar ba

policies-builtin = Na asali na Vector

policies-builtin-running = Ana sa ido kan raƙuman raid · yana aiki

policies-builtin-replaced = An maye gurbinsa da naka sigar a ƙasa.

policies-inspect = Duba ka'idoji

policies-active = { $count ->
    [one] ka'ida { $count } · tana aiki
   *[other] ka'idoji { $count } · suna aiki
}

policies-paused = { $count ->
    [one] ka'ida { $count } · an dakatar
   *[other] ka'idoji { $count } · an dakatar
}

policies-not-running = Ba ya aiki: { $reason }

policies-not-running-invalid = Ba ya aiki: bai inganta ba

policies-templates = Fara daga samfuri

policies-catches = Yana kamawa: { $example }

policies-after-another = sai bayan wata ka'ida ta yi aiki

policies-no-channels = Wannan al'umma ba ta da tashoshi.

policies-loading-channels = Ana loda tashoshi…

policies-words-placeholder = kalma ɗaya a kowane layi

policies-spoiler-placeholder = Tacewar ɓoyayye

policies-preview-failed = Ba a shirya ba: { $reason }

policies-preview-head = A cikin kwanaki 7 da suka wuce wannan zai yi wa { $count ->
    [one] memba <b>{ $count }</b>
   *[other] membobi <b>{ $count }</b>
} alama kuma ya ambaci { $cited ->
    [one] saƙo <b>{ $cited }</b>
   *[other] saƙonni <b>{ $cited }</b>
}.

policies-preview-nothing = { $count ->
    [one] An duba saƙo { $count }, kuma babu abin da ya taɓa wannan ka'ida. Yawanci albishir ne, amma yana nufin samfotin ba zai iya gaya maka ko ka'idar tana aiki ba. Gwada kalmar da ka san wani ya yi amfani da ita.
   *[other] An duba saƙonni { $count }, kuma babu abin da ya taɓa wannan ka'ida. Yawanci albishir ne, amma yana nufin samfotin ba zai iya gaya maka ko ka'idar tana aiki ba. Gwada kalmar da ka san wani ya yi amfani da ita.
}

policies-shielded-name = { $count ->
    [one] { $name } (saƙo { $count })
   *[other] { $name } (saƙonni { $count })
}

policies-shielded = { $count ->
    [one] Amintaccen memba { $count } ma ya dace da wannan ka'ida kuma matsayinsa ne kaɗai ya cece shi: { $names }. Idan an yi wannan ka'ida don masu raid, to tana kama hira ta yau da kullum.
   *[other] Amintattun membobi { $count } ma sun dace da wannan ka'ida kuma matsayinsu ne kaɗai ya cece su: { $names }. Idan an yi wannan ka'ida don masu raid, to tana kama hira ta yau da kullum.
}

policies-unchecked = Ba a duba a nan ba: { $rules }

policies-suspected = { $score } · ana zargi

policies-provable = { $score } · ana iya tabbatarwa

policies-checking = Ana duba ainihin tarihi…

policies-preview = Samfoti a ainihin tarihi

policies-enable = Kunna wannan manufa

policies-preview-first = Yi Samfoti kafin Kunnawa
