### eu: machine-drafted, awaiting review by native speakers.

policies-relaxed = Lasaia
    .desc = Mezu berean bi aldiz gertatu arte ez du ezer esaten, eta ziurtasun txikiagoa ematen dio emaitzari.

policies-balanced = Orekatua
    .desc = Behin gertatzea nahikoa da, txantiloiaren berezko ziurtasunarekin.

policies-strict = Zorrotza
    .desc = Behin gertatzea nahikoa da, eta ziurtasun handiagoa ematen dio emaitzari.

policies-sensitivity = Sentikortasuna

policies-sensitivity-intro = Sentikortasunak erabakitzen du zenbat behar den arau bat aktibatzeko, eta zenbateko ziurtasuna duen emaitzak.

policies-sensitivity-relaxed = Lasaia: bi aldiz mezu berean, ziurtasun txikiagoarekin.

policies-sensitivity-balanced = Orekatua: behin, txantiloiaren berezko ziurtasunarekin.

policies-sensitivity-strict = Zorrotza: behin, ziurtasun handiagoarekin.

policies-not-ready = Politika hau oraindik ez dago prest.

policies-no-rules = Gehitu gutxienez arau bat aurrebista ikusteko.

policies-no-domains = Zure arauetako batek ez du domeinurik.

policies-no-words = Zure arauetako batek ez du hitzik.

policies-invalid = Politika honek ez du balio.

policies-save-failed = Ezin izan da politika gorde

policies-builtin = Vector-en lehenetsiak

policies-builtin-running = Eraso-boladak zaintzen · martxan

policies-builtin-replaced = Beheko zure bertsioak ordezten du.

policies-inspect = Ikusi arauak

policies-active = { $count ->
    [one] Arau { $count } · aktibo
   *[other] { $count } arau · aktibo
}

policies-paused = { $count ->
    [one] Arau { $count } · pausatuta
   *[other] { $count } arau · pausatuta
}

policies-not-running = Ez dago martxan: { $reason }

policies-not-running-invalid = Ez dago martxan: baliogabea

policies-templates = Hasi txantiloi batetik

policies-catches = Harrapatzen duena: { $example }

policies-after-another = beste arau bat aktibatu ondoren bakarrik

policies-no-channels = Komunitate honek ez du kanalik.

policies-loading-channels = Kanalak kargatzen…

policies-words-placeholder = hitz bat lerroko

policies-spoiler-placeholder = Spoiler-iragazkia

policies-preview-failed = Ez dago prest: { $reason }

policies-preview-head = { $count ->
    [one] Azken 7 egunetan kide <b>{ $count }</b> markatuko zuen, <b>{ $cited }</b> mezutan oinarrituta.
   *[other] Azken 7 egunetan <b>{ $count }</b> kide markatuko zituen, <b>{ $cited }</b> mezutan oinarrituta.
}

policies-preview-nothing = { $count ->
    [one] Mezu { $count } aztertu da, eta ez du arau hau aktibatu. Seinale ona izan ohi da, baina aurrebistak ezin dizu esan arauak funtzionatzen duen. Probatu norbaitek noizbait erabili duen hitz batekin.
   *[other] { $count } mezu aztertu dira, eta batek ere ez du arau hau aktibatu. Seinale ona izan ohi da, baina aurrebistak ezin dizu esan arauak funtzionatzen duen. Probatu norbaitek noizbait erabili duen hitz batekin.
}

policies-shielded-name = { $count ->
    [one] { $name } (mezu { $count })
   *[other] { $name } ({ $count } mezu)
}

policies-shielded = { $count ->
    [one] Konfiantzazko kide { $count } ere harrapatu du arau honek, eta komunitatean duen ibilbideagatik bakarrik libratu da: { $names }. Araua erasotzaileentzat bada, elkarrizketa arruntak harrapatzen ari da.
   *[other] Konfiantzazko { $count } kide ere harrapatu ditu arau honek, eta komunitatean duten ibilbideagatik bakarrik libratu dira: { $names }. Araua erasotzaileentzat bada, elkarrizketa arruntak harrapatzen ari da.
}

policies-unchecked = Hemen egiaztatu gabe: { $rules }

policies-suspected = { $score } · susmagarria

policies-provable = { $score } · frogagarria

policies-checking = Benetako historia aztertzen…

policies-preview = Probatu benetako historiarekin

policies-enable = Aktibatu politika hau

policies-preview-first = Ikusi aurrebista aktibatu aurretik
