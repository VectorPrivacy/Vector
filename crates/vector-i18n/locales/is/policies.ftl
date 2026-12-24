### is: machine-drafted, awaiting review by native speakers.

policies-relaxed = Vægt
    .desc = Bregst ekki við fyrr en eftir tvö tilvik í sömu skilaboðunum, og vissan er minni.

policies-balanced = Hóflegt
    .desc = Eitt tilvik dugar, með þeirri vissu sem sniðmátið gefur.

policies-strict = Strangt
    .desc = Eitt tilvik dugar, og vissan er meiri.

policies-sensitivity = Næmi

policies-sensitivity-intro = Næmið ræður hversu mikið þarf til að regla bregðist við og hversu örugg niðurstaðan er.

policies-sensitivity-relaxed = Vægt: tvö tilvik í sömu skilaboðum, minni vissa.

policies-sensitivity-balanced = Hóflegt: eitt tilvik, með þeirri vissu sem sniðmátið gefur.

policies-sensitivity-strict = Strangt: eitt tilvik, meiri vissa.

policies-not-ready = Þetta reglusett er ekki tilbúið enn.

policies-no-rules = Bættu við að minnsta kosti einni reglu til að geta forskoðað.

policies-no-domains = Í einni af reglunum eru engin lén.

policies-no-words = Í einni af reglunum eru engin orð.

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

policies-preview-nothing = Borið saman við { $count } skilaboð og reglan brást aldrei við. Það veit yfirleitt á gott, en þýðir líka að forskoðunin getur ekki sagt til um hvort reglan virkar. Prófaðu orð sem þú veist að einhver hefur notað.

policies-shielded-name = { $name } ({ $count } skilaboð)

policies-shielded = { $count ->
    [one] Reglan náði líka til { $count } trausts meðlims sem slapp aðeins vegna stöðu sinnar: { $names }. Ef reglan á að stöðva áhlaup er hún að grípa venjulegt spjall.
   *[other] Reglan náði líka til { $count } traustra meðlima sem sluppu aðeins vegna stöðu sinnar: { $names }. Ef reglan á að stöðva áhlaup er hún að grípa venjulegt spjall.
}

policies-unchecked = Ekki athugað hér: { $rules }

policies-suspected = { $score } · grunur

policies-provable = { $score } · sannanlegt

policies-checking = Skoða raunveruleg skilaboð…

policies-preview = Forskoða á raunverulegum skilaboðum

policies-enable = Virkja reglusettið

policies-preview-first = Forskoðaðu áður en þú virkjar
