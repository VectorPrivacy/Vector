### te: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = మోడరేషన్
moderation-unnamed = కమ్యూనిటీ
moderation-epoch = ఎపోక్ { $epoch }
moderation-close = మూసివేయండి
moderation-tab-members = సభ్యులు
moderation-tab-policies = విధానాలు
moderation-search = సభ్యులను శోధించండి...

## Lengths of time, written short

moderation-ago-unknown = తెలియదు
moderation-ago-seconds = { $count }సె
moderation-ago-minutes = { $count }ని
moderation-ago-hours = { $count }గం
moderation-ago-days = { $count }రో
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }సం

## The raid warning

moderation-raid = { $count ->
    [one] రైడ్: { $count } ఖాతా ఫ్లాగ్ చేయబడింది.
   *[other] రైడ్: { $count } ఖాతాలు ఫ్లాగ్ చేయబడ్డాయి.
}
moderation-raid-cohort = { $count } మంది “{ $sample }” పోస్ట్ చేశారు.
moderation-raid-burst = { $count } మంది ఒకరికొకరు { $span } లోపే చేరారు.
moderation-raid-unticked = వారు టిక్ లేకుండా మొదలవుతారు, కాబట్టి తొలగించబడేది వారే.
moderation-publishing = ప్రచురిస్తోంది. ఇది పూర్తయ్యే వరకు దీన్ని తెరిచి ఉంచండి.

## Counts across the top

moderation-stat-members = సభ్యులు
moderation-stat-trusted = విశ్వసనీయులు
moderation-stat-staff = సిబ్బంది
moderation-stat-flagged = ఫ్లాగ్ చేసినవి

## The member list

moderation-filter-all = అందరూ
moderation-filter-removing = తొలగించేవారు
moderation-filter-staying = ఉండేవారు
moderation-kept-note = డిఫాల్ట్‌గా అందరూ ఉంటారు. తదుపరి రొటేషన్‌లో ఎవరినైనా దూరం చేయడానికి వారి టిక్‌ను తీసివేయండి.
moderation-no-match = సరిపోలే సభ్యులు లేరు.
moderation-protected = రక్షితం
moderation-badge-owner = యజమాని
moderation-badge-you = మీరు
moderation-badge-staff = సిబ్బంది
moderation-badge-regular = రెగ్యులర్
moderation-badge-check = తనిఖీ
moderation-meta-here = ఇక్కడ <b>{ $age }</b>
moderation-meta-age-unknown = వయస్సు తెలియదు
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> సందేశం
   *[other] <b>{ $count }</b> సందేశాలు
}
moderation-meta-distinct = <b>{ $count }</b> విభిన్నమైనవి
moderation-meta-via = { $label } ద్వారా

## The footer

moderation-staying = <b>{ $count }</b> ఉంటారు
moderation-removing = <b>{ $count }</b> తొలగిస్తున్నారు
moderation-banlist = బ్యాన్ జాబితా { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } ఆహ్వానాన్ని రద్దు చేయండి
   *[other] { $count } ఆహ్వానాలను రద్దు చేయండి
}
moderation-no-invites = ఆహ్వాన లింక్‌లు లేవు
moderation-remove-rotate = { $count } మందిని తొలగించి రొటేట్ చేయండి
moderation-rotate = కీలను రొటేట్ చేయండి
moderation-ban-rotate-count = { $count } మందిని బ్యాన్ చేసి రొటేట్ చేయండి
moderation-ban-rotate = బ్యాన్ చేసి రొటేట్ చేయండి
moderation-banlist-full = { $room ->
    [one] బ్యాన్ జాబితాలో { $max } వరకు ఉంటాయి; { $room } స్థానం మాత్రమే ఖాళీగా ఉంది. బదులుగా రొటేట్ చేయండి: దానికి పరిమితి లేదు.
   *[other] బ్యాన్ జాబితాలో { $max } వరకు ఉంటాయి; { $room } స్థానాలు మాత్రమే ఖాళీగా ఉన్నాయి. బదులుగా రొటేట్ చేయండి: దానికి పరిమితి లేదు.
}

## Confirming an action

moderation-revoke-title = ప్రతి ఆహ్వాన లింక్‌ను రద్దు చేయండి
moderation-revoke-text = { $count ->
    [one] పబ్లిక్ ఆహ్వాన లింక్‌ను రిటైర్ చేయాలా? అది ఉన్నవారెవరూ ఇకపై చేరలేరు. ఇప్పటికే ఉన్న సభ్యులపై ప్రభావం ఉండదు.
   *[other] మొత్తం { $count } పబ్లిక్ ఆహ్వాన లింక్‌లను రిటైర్ చేయాలా? వాటిలో ఒకటి ఉన్నవారెవరూ ఇకపై చేరలేరు. ఇప్పటికే ఉన్న సభ్యులపై ప్రభావం ఉండదు.
}
moderation-remove-title = సభ్యులను తొలగించి రొటేట్ చేయండి
moderation-remove-text = { $count ->
    [one] { $count } సభ్యుడిని కమ్యూనిటీ నుండి తొలగించి, మిగిలిన { $kept } మంది మాత్రమే అనుసరించగల కొత్త ఎపోక్‌ను సృష్టించండి. వారు అందరి సభ్యుల జాబితా నుండి తొలగిపోయి, బ్యాన్ కాకుండానే యాక్సెస్ కోల్పోతారు.
   *[other] { $count } మంది సభ్యులను కమ్యూనిటీ నుండి తొలగించి, మిగిలిన { $kept } మంది మాత్రమే అనుసరించగల కొత్త ఎపోక్‌ను సృష్టించండి. వారు అందరి సభ్యుల జాబితా నుండి తొలగిపోయి, బ్యాన్ కాకుండానే యాక్సెస్ కోల్పోతారు.
}
moderation-remove-slow = ఇది ప్రతి సభ్యునికి ఒక తొలగింపును ప్రచురిస్తుంది, కాబట్టి { $count } మందికి కొంత సమయం పడుతుంది.
moderation-rotate-title = కీలను రొటేట్ చేయండి
moderation-rotate-text = ప్రస్తుతం కమ్యూనిటీలో ఉన్న అందరికీ కొత్త ఎపోక్‌ను సృష్టించండి. ఆహ్వాన లింక్ లీక్ అయినా సభ్యులందరూ నిజమైనవారే అయినప్పుడు దీన్ని ఉపయోగించండి.
moderation-links-live = { $count ->
    [one] 1 ఆహ్వాన లింక్ ఇంకా పనిచేస్తోంది. అది ఉన్నవారెవరైనా దీని వెంటనే తిరిగి చేరవచ్చు. ముందుగా దాన్ని రద్దు చేయండి.
   *[other] { $count } ఆహ్వాన లింక్‌లు ఇంకా పనిచేస్తున్నాయి. వాటిలో ఒకటి ఉన్నవారెవరైనా దీని వెంటనే తిరిగి చేరవచ్చు. ముందుగా వాటిని రద్దు చేయండి.
}
moderation-ban-title = బ్యాన్ చేసి రొటేట్ చేయండి
moderation-ban-text = { $count ->
    [one] { $count } సభ్యుడిని బ్యాన్ చేసి, వారి చుట్టూ కీలను రొటేట్ చేయండి. వారు బ్యాన్ జాబితాకు జోడించబడతారు, అన్ని రోల్‌లు తొలగించబడతాయి, బ్యాన్ తొలగించే వరకు తిరిగి చేరలేరు.
   *[other] { $count } మంది సభ్యులను బ్యాన్ చేసి, వారి చుట్టూ కీలను రొటేట్ చేయండి. వారు బ్యాన్ జాబితాకు జోడించబడతారు, అన్ని రోల్‌లు తొలగించబడతాయి, బ్యాన్ తొలగించే వరకు తిరిగి చేరలేరు.
}

## Progress and results

moderation-revoking = ఆహ్వాన లింక్‌లను రద్దు చేస్తోంది…
moderation-revoked = { $count ->
    [one] { $count } ఆహ్వాన లింక్ రద్దు చేయబడింది
   *[other] { $count } ఆహ్వాన లింక్‌లు రద్దు చేయబడ్డాయి
}
moderation-revoked-some = { $count } రద్దు చేయబడ్డాయి, { $failed } విఫలమయ్యాయి
moderation-revoke-failed = రద్దు చేయలేకపోయాము
moderation-banning = { $count } మందిని బ్యాన్ చేస్తోంది…
moderation-removing-progress = తొలగిస్తోంది { $done }/{ $total }
moderation-removing-percent = { $percent }% — ఇది పూర్తయ్యే వరకు దీన్ని తెరిచి ఉంచండి.
moderation-rotating = కీలను రొటేట్ చేస్తోంది…
moderation-banned = { $count } మంది బ్యాన్ చేయబడి రొటేట్ అయింది.
moderation-removed = { $count } మంది తొలగించబడి రొటేట్ అయింది.
moderation-removed-refused = { $count } మంది తొలగించబడి రొటేట్ అయింది. { $refused } తిరస్కరించారు.
moderation-rotated = కీలు రొటేట్ అయ్యాయి.
moderation-ban-failed = బ్యాన్ చేయలేకపోయాము
moderation-ban-unrotated = బ్యాన్ చేయబడింది, కానీ కీలు రొటేట్ కాలేదు
moderation-ban-unrotated-text = { $count ->
    [one] { $count } ఖాతా బ్యాన్ చేయబడింది, పోస్ట్ చేయలేదు. అయినా అది ప్రస్తుత కీని కలిగి ఉంది, రొటేషన్ పూర్తయ్యే వరకు చదవగలదు. పూర్తి చేయడానికి కీలను రొటేట్ చేయండి ఉపయోగించండి.
   *[other] { $count } ఖాతాలు బ్యాన్ చేయబడ్డాయి, పోస్ట్ చేయలేవు. అయినా అవి ప్రస్తుత కీని కలిగి ఉన్నాయి, రొటేషన్ పూర్తయ్యే వరకు చదవగలవు. పూర్తి చేయడానికి కీలను రొటేట్ చేయండి ఉపయోగించండి.
}
moderation-remove-failed = తొలగింపును పూర్తి చేయలేకపోయాము
moderation-no-data = మోడరేషన్ డేటా లేదు.
