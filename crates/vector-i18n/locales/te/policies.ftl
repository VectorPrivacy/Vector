### te: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = తేలిక
    .desc = ఒకే మెసేజ్‌లో రెండు హిట్‌లు ఉంటేనే చెబుతుంది, నమ్మకం తక్కువగా లెక్కిస్తుంది.
policies-balanced = మధ్యస్థం
    .desc = ఒక్క హిట్ చాలు, నమ్మకం టెంప్లేట్‌లో ఉన్నట్లే.
policies-strict = కఠినం
    .desc = ఒక్క హిట్ చాలు, నమ్మకం ఎక్కువగా లెక్కిస్తుంది.
policies-sensitivity = ఎంత కఠినంగా
policies-sensitivity-intro = షరతు ఎప్పుడు పట్టుకోవాలో, ఫలితాన్ని ఎంత నమ్మవచ్చో ఇది నిర్ణయిస్తుంది.
policies-sensitivity-relaxed = తేలిక: ఒకే మెసేజ్‌లో రెండు హిట్‌లు కావాలి, నమ్మకం తక్కువ.
policies-sensitivity-balanced = మధ్యస్థం: ఒక హిట్ చాలు, నమ్మకం టెంప్లేట్‌లో ఉన్నట్లే.
policies-sensitivity-strict = కఠినం: ఒక హిట్ చాలు, నమ్మకం ఎక్కువ.

## Why a policy can't be previewed yet

policies-not-ready = ఈ నియమం ఇంకా సిద్ధంగా లేదు.
policies-no-rules = ప్రివ్యూ చూసే ముందు కనీసం ఒక షరతు జోడించండి.
policies-no-domains = మీ షరతులలో ఒకదానిలో డొమైన్‌లు లేవు.
policies-no-words = మీ షరతులలో ఒకదానిలో పదాలు లేవు.
policies-invalid = ఈ నియమం సరైనది కాదు.
policies-save-failed = నియమాన్ని సేవ్ చేయలేకపోయాం

## The policy list

policies-builtin = Vector డిఫాల్ట్‌లు
policies-builtin-running = రైడ్‌ల కోసం గమనిస్తోంది · ఆన్‌లో ఉంది
policies-builtin-replaced = కింద ఉన్న మీ సొంత వెర్షన్ దీని బదులు పనిచేస్తోంది.
policies-inspect = షరతులు చూడండి
policies-active = { $count ->
    [one] { $count } షరతు · ఆన్‌లో ఉంది
   *[other] { $count } షరతులు · ఆన్‌లో ఉంది
}
policies-paused = { $count ->
    [one] { $count } షరతు · ఆపి ఉంచారు
   *[other] { $count } షరతులు · ఆపి ఉంచారు
}
policies-not-running = పనిచేయడం లేదు: { $reason }
policies-not-running-invalid = పనిచేయడం లేదు: సరైనది కాదు

## Templates and the editor

policies-templates = టెంప్లేట్‌తో మొదలుపెట్టండి
policies-catches = పట్టుకునేవి: { $example }
policies-after-another = మరో షరతు పట్టుకున్న తర్వాతే
policies-no-channels = ఈ కమ్యూనిటీలో ఛానెల్‌లు లేవు.
policies-loading-channels = ఛానెల్‌లను లోడ్ చేస్తోంది…
policies-words-placeholder = లైన్‌కు ఒక పదం
policies-spoiler-placeholder = స్పాయిలర్ ఫిల్టర్

## The preview

policies-preview-failed = సిద్ధంగా లేదు: { $reason }
policies-preview-head = గత 7 రోజుల్లో ఇది { $count ->
    [one] <b>{ $count }</b> సభ్యులను
   *[other] <b>{ $count }</b> మంది సభ్యులను
} పట్టుకుని, { $cited ->
    [one] <b>{ $cited }</b> మెసేజ్‌ను
   *[other] <b>{ $cited }</b> మెసేజ్‌లను
} చూపించి ఉండేది.
policies-preview-nothing = { $count ->
    [one] { $count } మెసేజ్‌ను చూశాం, ఈ షరతుకు ఏదీ దొరకలేదు. సాధారణంగా ఇది మంచి విషయమే, కానీ షరతు పనిచేస్తోందో లేదో ప్రివ్యూ చెప్పలేదని కూడా అర్థం. ఎవరైనా వాడారని మీకు తెలిసిన పదంతో ప్రయత్నించండి.
   *[other] { $count } మెసేజ్‌లను చూశాం, ఈ షరతుకు ఏదీ దొరకలేదు. సాధారణంగా ఇది మంచి విషయమే, కానీ షరతు పనిచేస్తోందో లేదో ప్రివ్యూ చెప్పలేదని కూడా అర్థం. ఎవరైనా వాడారని మీకు తెలిసిన పదంతో ప్రయత్నించండి.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } మెసేజ్)
   *[other] { $name } ({ $count } మెసేజ్‌లు)
}
policies-shielded = { $count ->
    [one] నమ్మకమైన { $count } సభ్యులు కూడా ఈ షరతుకు దొరికారు, పాతవారు కాబట్టి మాత్రమే వదిలేశాం: { $names }. ఇది రైడర్ల కోసం పెట్టిన షరతు అయితే, మామూలు మాటలను కూడా పట్టుకుంటోంది.
   *[other] నమ్మకమైన { $count } మంది సభ్యులు కూడా ఈ షరతుకు దొరికారు, పాతవారు కాబట్టి మాత్రమే వదిలేశాం: { $names }. ఇది రైడర్ల కోసం పెట్టిన షరతు అయితే, మామూలు మాటలను కూడా పట్టుకుంటోంది.
}
policies-unchecked = ఇక్కడ చూడలేదు: { $rules }
policies-suspected = { $score } · అనుమానం
policies-provable = { $score } · రుజువు ఉంది
policies-checking = అసలు మెసేజ్‌లను చూస్తోంది…
policies-preview = అసలు మెసేజ్‌లతో ప్రివ్యూ చూడండి
policies-enable = ఈ నియమాన్ని ఆన్ చేయండి
policies-preview-first = ఆన్ చేసే ముందు ప్రివ్యూ చూడండి
