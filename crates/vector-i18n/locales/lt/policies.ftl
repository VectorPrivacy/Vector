### lt: machine-drafted, awaiting review by native speakers.

policies-relaxed = Švelnus
    .desc = Suveikia tik radus du atitikmenis vienoje žinutėje, rezultatas ne toks patikimas.

policies-balanced = Subalansuotas
    .desc = Užtenka vieno atitikmens, patikimumas – koks numatytas šablone.

policies-strict = Griežtas
    .desc = Užtenka vieno atitikmens, rezultatas patikimesnis.

policies-sensitivity = Jautrumas

policies-sensitivity-intro = Nuo jautrumo priklauso, kada taisyklė suveikia ir kiek patikimas rezultatas.

policies-sensitivity-relaxed = Švelnus: du atitikmenys vienoje žinutėje, rezultatas ne toks patikimas.

policies-sensitivity-balanced = Subalansuotas: vienas atitikmuo, patikimumas pagal šabloną.

policies-sensitivity-strict = Griežtas: vienas atitikmuo, rezultatas patikimesnis.

policies-not-ready = Ši politika dar neparuošta.

policies-no-rules = Pirma pridėk bent vieną taisyklę.

policies-no-domains = Vienoje iš taisyklių nėra nė vieno domeno.

policies-no-words = Vienoje iš taisyklių nėra nė vieno žodžio.

policies-invalid = Ši politika netinkama.

policies-save-failed = Nepavyko išsaugoti politikos

policies-builtin = Numatytoji Vector politika

policies-builtin-running = Saugo nuo antpuolių · veikia

policies-builtin-replaced = Vietoj jos galioja tavo versija žemiau.

policies-inspect = Žiūrėti taisykles

policies-active = { $count ->
    [one] { $count } taisyklė · veikia
    [few] { $count } taisyklės · veikia
    [many] { $count } taisyklės · veikia
   *[other] { $count } taisyklių · veikia
}

policies-paused = { $count ->
    [one] { $count } taisyklė · pristabdyta
    [few] { $count } taisyklės · pristabdyta
    [many] { $count } taisyklės · pristabdyta
   *[other] { $count } taisyklių · pristabdyta
}

policies-not-running = Neveikia: { $reason }

policies-not-running-invalid = Neveikia: netinkama

policies-templates = Pradėk nuo šablono

policies-catches = Sugauna: { $example }

policies-after-another = tik suveikus kitai taisyklei

policies-no-channels = Šioje bendruomenėje kanalų nėra.

policies-loading-channels = Įkeliami kanalai…

policies-words-placeholder = po vieną žodį eilutėje

policies-spoiler-placeholder = Spoilerių filtras

policies-preview-failed = Dar neparuošta: { $reason }

policies-preview-head = Per pastarąsias 7 dienas { $count ->
    [one] būtų pažymėtas <b>{ $count }</b> narys
    [few] būtų pažymėti <b>{ $count }</b> nariai
    [many] būtų pažymėta <b>{ $count }</b> nario
   *[other] būtų pažymėta <b>{ $count }</b> narių
} ir { $cited ->
    [one] nurodyta <b>{ $cited }</b> žinutė
    [few] nurodytos <b>{ $cited }</b> žinutės
    [many] nurodyta <b>{ $cited }</b> žinutės
   *[other] nurodyta <b>{ $cited }</b> žinučių
}.

policies-preview-nothing = { $count ->
    [one] Patikrinta { $count } žinutė, taisyklė nesuveikė nė karto. Dažniausiai tai gera žinia, bet iš bandymo neaišku, ar taisyklė apskritai veikia. Pabandyk žodį, kuris pokalbiuose tikrai pasitaikė.
    [few] Patikrintos { $count } žinutės, taisyklė nesuveikė nė karto. Dažniausiai tai gera žinia, bet iš bandymo neaišku, ar taisyklė apskritai veikia. Pabandyk žodį, kuris pokalbiuose tikrai pasitaikė.
    [many] Patikrinta { $count } žinutės, taisyklė nesuveikė nė karto. Dažniausiai tai gera žinia, bet iš bandymo neaišku, ar taisyklė apskritai veikia. Pabandyk žodį, kuris pokalbiuose tikrai pasitaikė.
   *[other] Patikrinta { $count } žinučių, taisyklė nesuveikė nė karto. Dažniausiai tai gera žinia, bet iš bandymo neaišku, ar taisyklė apskritai veikia. Pabandyk žodį, kuris pokalbiuose tikrai pasitaikė.
}

policies-shielded-name = { $count ->
    [one] { $name } ({ $count } žin.)
    [few] { $name } ({ $count } žin.)
    [many] { $name } ({ $count } žin.)
   *[other] { $name } ({ $count } žin.)
}

policies-shielded = { $count ->
    [one] Taisyklę atitiko ir { $count } patikimas narys, bet dėl gero vardo jis nebuvo pažymėtas: { $names }. Jei taisyklė skirta antpuoliams stabdyti, ji kliudo ir įprastus pokalbius.
    [few] Taisyklę atitiko ir { $count } patikimi nariai, bet dėl gero vardo jie nebuvo pažymėti: { $names }. Jei taisyklė skirta antpuoliams stabdyti, ji kliudo ir įprastus pokalbius.
    [many] Taisyklę atitiko ir { $count } patikimo nario, bet dėl gero vardo jie nebuvo pažymėti: { $names }. Jei taisyklė skirta antpuoliams stabdyti, ji kliudo ir įprastus pokalbius.
   *[other] Taisyklę atitiko ir { $count } patikimų narių, bet dėl gero vardo jie nebuvo pažymėti: { $names }. Jei taisyklė skirta antpuoliams stabdyti, ji kliudo ir įprastus pokalbius.
}

policies-unchecked = Čia nepatikrinta: { $rules }

policies-suspected = { $score } · įtariama

policies-provable = { $score } · įrodoma

policies-checking = Tikrinama tikra žinučių istorija…

policies-preview = Išbandyti su tikromis žinutėmis

policies-enable = Įjungti šią politiką

policies-preview-first = Prieš įjungiant išbandyk
