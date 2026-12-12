### te: machine-drafted, awaiting review by native speakers.

## Sensitivity

policies-relaxed = సడలించినది
    .desc = ఏదైనా చెప్పే ముందు ఒకే సందేశంలో రెండు హిట్‌లు, తక్కువ నమ్మకంతో.
policies-balanced = సమతుల్యం
    .desc = ఒక్క హిట్ చాలు, ఈ టెంప్లేట్ సొంత నమ్మకంతో.
policies-strict = కఠినం
    .desc = ఒక్క హిట్ చాలు, ఎక్కువ నమ్మకంతో.
policies-sensitivity = సున్నితత్వం
policies-sensitivity-intro = ఒక నియమం ప్రేరేపించబడటానికి ఎంత అవసరమో, ఫలితంపై ఎంత నమ్మకమో సున్నితత్వం నిర్ణయిస్తుంది.
policies-sensitivity-relaxed = సడలించినది: ఒకే సందేశంలో రెండు హిట్‌లు, తక్కువ నమ్మకంతో.
policies-sensitivity-balanced = సమతుల్యం: ఒక హిట్, టెంప్లేట్ సొంత నమ్మకంతో.
policies-sensitivity-strict = కఠినం: ఒక హిట్, ఎక్కువ నమ్మకంతో.

## Why a policy can't be previewed yet

policies-not-ready = ఈ విధానం ఇంకా సిద్ధంగా లేదు.
policies-no-rules = ప్రివ్యూ చేసే ముందు కనీసం ఒక నియమాన్ని జోడించండి.
policies-no-domains = మీ నియమాలలో ఒకదానిలో డొమైన్‌లు లేవు.
policies-no-words = మీ నియమాలలో ఒకదానిలో పదాలు లేవు.
policies-invalid = ఈ విధానం చెల్లదు.
policies-save-failed = విధానాన్ని సేవ్ చేయలేకపోయాము

## The policy list

policies-builtin = Vector డిఫాల్ట్‌లు
policies-builtin-running = రైడ్ తరంగాల కోసం గమనిస్తోంది · నడుస్తోంది
policies-builtin-replaced = దిగువన ఉన్న మీ సొంత వెర్షన్‌తో భర్తీ చేయబడింది.
policies-inspect = నియమాలను చూడండి
policies-active = { $count ->
    [one] { $count } నియమం · క్రియాశీలం
   *[other] { $count } నియమాలు · క్రియాశీలం
}
policies-paused = { $count ->
    [one] { $count } నియమం · పాజ్ చేయబడింది
   *[other] { $count } నియమాలు · పాజ్ చేయబడ్డాయి
}
policies-not-running = నడవడం లేదు: { $reason }
policies-not-running-invalid = నడవడం లేదు: చెల్లదు

## Templates and the editor

policies-templates = టెంప్లేట్‌తో ప్రారంభించండి
policies-catches = పట్టుకునేది: { $example }
policies-after-another = మరో నియమం ప్రేరేపించిన తర్వాత మాత్రమే
policies-no-channels = ఈ కమ్యూనిటీలో ఛానెల్‌లు లేవు.
policies-loading-channels = ఛానెల్‌లను లోడ్ చేస్తోంది…
policies-words-placeholder = ప్రతి లైన్‌కు ఒక పదం
policies-spoiler-placeholder = స్పాయిలర్ ఫిల్టర్

## The preview

policies-preview-failed = సిద్ధంగా లేదు: { $reason }
policies-preview-head = గత 7 రోజుల్లో ఇది { $count ->
    [one] <b>{ $count }</b> సభ్యుడిని
   *[other] <b>{ $count }</b> సభ్యులను
} ఫ్లాగ్ చేసి, { $cited ->
    [one] <b>{ $cited }</b> సందేశాన్ని
   *[other] <b>{ $cited }</b> సందేశాలను
} ఉదహరించేది.
policies-preview-nothing = { $count ->
    [one] { $count } సందేశంతో సరిపోల్చాము, ఈ నియమాన్ని ఏదీ ప్రేరేపించలేదు. సాధారణంగా ఇది మంచి వార్త, కానీ నియమం పనిచేస్తుందో లేదో ప్రివ్యూ చెప్పలేదని కూడా దీని అర్థం. ఎవరైనా వాడినట్లు మీకు తెలిసిన పదాన్ని ప్రయత్నించండి.
   *[other] { $count } సందేశాలతో సరిపోల్చాము, ఈ నియమాన్ని ఏదీ ప్రేరేపించలేదు. సాధారణంగా ఇది మంచి వార్త, కానీ నియమం పనిచేస్తుందో లేదో ప్రివ్యూ చెప్పలేదని కూడా దీని అర్థం. ఎవరైనా వాడినట్లు మీకు తెలిసిన పదాన్ని ప్రయత్నించండి.
}
policies-shielded-name = { $count ->
    [one] { $name } ({ $count } సందేశం)
   *[other] { $name } ({ $count } సందేశాలు)
}
policies-shielded = { $count ->
    [one] { $count } విశ్వసనీయ సభ్యుడు కూడా ఈ నియమానికి సరిపోలారు, వారి స్థాయి వల్ల మాత్రమే తప్పించుకున్నారు: { $names }. ఈ నియమం రైడర్‌ల కోసం అయితే, ఇది సాధారణ సంభాషణను పట్టుకుంటోంది.
   *[other] { $count } విశ్వసనీయ సభ్యులు కూడా ఈ నియమానికి సరిపోలారు, వారి స్థాయి వల్ల మాత్రమే తప్పించుకున్నారు: { $names }. ఈ నియమం రైడర్‌ల కోసం అయితే, ఇది సాధారణ సంభాషణను పట్టుకుంటోంది.
}
policies-unchecked = ఇక్కడ తనిఖీ చేయలేదు: { $rules }
policies-suspected = { $score } · అనుమానితం
policies-provable = { $score } · నిరూపించదగినది
policies-checking = నిజమైన చరిత్రను తనిఖీ చేస్తోంది…
policies-preview = నిజమైన చరిత్రపై ప్రివ్యూ
policies-enable = ఈ విధానాన్ని ప్రారంభించండి
policies-preview-first = ప్రారంభించే ముందు ప్రివ్యూ చేయండి
