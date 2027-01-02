### is: machine-drafted, awaiting review by native speakers.

policies-relaxed = Vægt
    .desc = Bregst við þegar tvö tilvik finnast í sömu skilaboðum. Vissan er minni.

policies-balanced = Hóflegt
    .desc = Eitt tilvik dugar. Vissan fer eftir sniðmátinu.

policies-strict = Strangt
    .desc = Eitt tilvik dugar og vissan er meiri.

policies-sensitivity = Næmi

policies-sensitivity-intro = Næmið ræður því hvað þarf til að regla bregðist við og hversu örugg niðurstaðan er.

policies-sensitivity-relaxed = Vægt: tvö tilvik í sömu skilaboðum, minni vissa.

policies-sensitivity-balanced = Hóflegt: eitt tilvik, vissan fer eftir sniðmátinu.

policies-sensitivity-strict = Strangt: eitt tilvik, meiri vissa.

policies-not-ready = Þetta reglusett er ekki tilbúið enn.

policies-no-rules = Bættu við að minnsta kosti einni reglu áður en þú forskoðar.

policies-no-domains = Það vantar lén í eina af reglunum.

policies-no-words = Það vantar orð í eina af reglunum.

policies-invalid = Þetta reglusett er ekki gilt.

policies-save-failed = Ekki tókst að vista reglusettið

policies-builtin = Sjálfgefið í Vector

policies-builtin-running = Fylgist með áhlaupum · í gangi

policies-builtin-replaced = Þín eigin útgáfa hér fyrir neðan er notuð í staðinn.

policies-inspect = Sjá reglurnar

policies-active = { $count ->
    [one] { $count } regla · virkt
   *[other] { $count } reglur · virkt
}

policies-paused = { $count ->
    [one] { $count } regla · í bið
   *[other] { $count } reglur · í bið
}

policies-not-running = Ekki í gangi: { $reason }

policies-not-running-invalid = Ekki í gangi: ógilt

policies-templates = Byrja með sniðmáti

policies-catches = Grípur: { $example }

policies-after-another = aðeins eftir að önnur regla hefur brugðist við

policies-no-channels = Engar rásir eru í þessu samfélagi.

policies-loading-channels = Sæki rásir…

policies-words-placeholder = eitt orð í hverja línu

policies-spoiler-placeholder = Spillasía

policies-preview-failed = Ekki tilbúið: { $reason }

policies-preview-head = Síðustu 7 daga hefði þetta flaggað { $count ->
    [one] <b>{ $count }</b> meðlim
   *[other] <b>{ $count }</b> meðlimi
} og vísað í <b>{ $cited }</b> skilaboð.

policies-preview-nothing = Reglan fann ekkert í { $count } skilaboðum. Það eru yfirleitt góðar fréttir en segir ekki til um hvort reglan virkar. Prófaðu orð sem þú veist að einhver hefur notað.

policies-shielded-name = { $name } ({ $count } skilaboð)

policies-shielded = { $count ->
    [one] Reglan greip líka { $count } traustan meðlim sem slapp aðeins vegna stöðu sinnar: { $names }. Ef hún á að stöðva áhlaup er hún farin að grípa venjulegt spjall.
   *[other] Reglan greip líka { $count } trausta meðlimi sem sluppu aðeins vegna stöðu sinnar: { $names }. Ef hún á að stöðva áhlaup er hún farin að grípa venjulegt spjall.
}

policies-unchecked = Ekki athugað hér: { $rules }

policies-suspected = { $score } · grunur

policies-provable = { $score } · sannanlegt

policies-checking = Skoða eldri skilaboð…

policies-preview = Forskoða með eldri skilaboðum

policies-enable = Virkja reglusettið

policies-preview-first = Forskoðaðu áður en þú virkjar
