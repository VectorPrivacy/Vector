### af: machine-drafted, awaiting review by native speakers.

policies-relaxed = Ontspanne
    .desc = Twee treffers in een boodskap voordat dit iets sê, met laer sekerheid.

policies-balanced = Gebalanseer
    .desc = Een treffer is genoeg, met hierdie sjabloon se eie sekerheid.

policies-strict = Streng
    .desc = Een treffer is genoeg, met hoër sekerheid.

policies-sensitivity = Sensitiwiteit

policies-sensitivity-intro = Sensitiwiteit bepaal hoeveel nodig is om ’n reël te aktiveer, en hoe seker die resultaat is.

policies-sensitivity-relaxed = Ontspanne: twee treffers in een boodskap, met laer sekerheid.

policies-sensitivity-balanced = Gebalanseer: een treffer, met die sjabloon se eie sekerheid.

policies-sensitivity-strict = Streng: een treffer, met hoër sekerheid.

policies-not-ready = Hierdie beleid is nog nie gereed nie.

policies-no-rules = Voeg minstens een reël by voordat jy die voorskou kyk.

policies-no-domains = Een van jou reëls het geen domeine nie.

policies-no-words = Een van jou reëls het geen woorde nie.

policies-invalid = Hierdie beleid is nie geldig nie.

policies-save-failed = Kon nie die beleid stoor nie

policies-builtin = Vector se verstekbeleid

policies-builtin-running = Kyk uit vir invalle · aan die gang

policies-builtin-replaced = Vervang deur jou eie weergawe hieronder.

policies-inspect = Sien die reëls

policies-active = { $count ->
    [one] { $count } reël · aktief
   *[other] { $count } reëls · aktief
}

policies-paused = { $count ->
    [one] { $count } reël · onderbreek
   *[other] { $count } reëls · onderbreek
}

policies-not-running = Loop nie: { $reason }

policies-not-running-invalid = Loop nie: ongeldig

policies-templates = Begin met ’n sjabloon

policies-catches = Vang: { $example }

policies-after-another = net nadat ’n ander reël geaktiveer is

policies-no-channels = Hierdie gemeenskap het geen kanale nie.

policies-loading-channels = Laai kanale…

policies-words-placeholder = een woord per reël

policies-spoiler-placeholder = Bederwerfilter

policies-preview-failed = Nie gereed nie: { $reason }

policies-preview-head = Oor die afgelope 7 dae sou dit { $count ->
    [one] <b>{ $count }</b> lid
   *[other] <b>{ $count }</b> lede
} gemerk en { $cited ->
    [one] <b>{ $cited }</b> boodskap
   *[other] <b>{ $cited }</b> boodskappe
} aangehaal het.

policies-preview-nothing = { $count ->
    [one] { $count } boodskap is nagegaan, en niks het hierdie reël geaktiveer nie. Gewoonlik goeie nuus, al beteken dit ook dat die voorskou nie kan sê of die reël werk nie. Probeer ’n woord wat jy weet iemand al gebruik het.
   *[other] { $count } boodskappe is nagegaan, en niks het hierdie reël geaktiveer nie. Gewoonlik goeie nuus, al beteken dit ook dat die voorskou nie kan sê of die reël werk nie. Probeer ’n woord wat jy weet iemand al gebruik het.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } boodskap)
   *[other] { $name } ({ $count } boodskappe)
}

policies-shielded = { $count ->
    [one] { $count } vertroude lid het ook aan hierdie reël voldoen en is net weens hul status gespaar: { $names }. As hierdie reël vir invallers bedoel is, vang dit gewone gesprekke.
   *[other] { $count } vertroude lede het ook aan hierdie reël voldoen en is net weens hul status gespaar: { $names }. As hierdie reël vir invallers bedoel is, vang dit gewone gesprekke.
}

policies-unchecked = Nie hier nagegaan nie: { $rules }

policies-suspected = { $score } · verdag

policies-provable = { $score } · bewysbaar

policies-checking = Gaan regte geskiedenis na…

policies-preview = Voorskou op regte geskiedenis

policies-enable = Skakel hierdie beleid aan

policies-preview-first = Kyk eers die voorskou
