### te: machine-drafted, awaiting review by native speakers.

## Header and tabs

moderation-title = మోడరేషన్
moderation-unnamed = కమ్యూనిటీ
moderation-epoch = కీ వెర్షన్ { $epoch }
moderation-close = మూసేయండి
moderation-tab-members = సభ్యులు
moderation-tab-policies = నియమాలు
moderation-search = సభ్యుల కోసం వెతకండి...

## Lengths of time, written short

moderation-ago-unknown = తెలియదు
moderation-ago-seconds = { $count }సె
moderation-ago-minutes = { $count }ని
moderation-ago-hours = { $count }గం
moderation-ago-days = { $count }రో
moderation-ago-years = { NUMBER($count, minimumFractionDigits: 1, maximumFractionDigits: 1) }సం

## The raid warning

moderation-raid = { $count ->
    [one] రైడ్: { $count } ఖాతాపై అనుమానం.
   *[other] రైడ్: { $count } ఖాతాలపై అనుమానం.
}
moderation-raid-cohort = { $count } మంది “{ $sample }” పోస్ట్ చేశారు.
moderation-raid-burst = { $count } మంది { $span } లోపే వరుసగా చేరారు.
moderation-raid-unticked = వారి టిక్ ముందే తీసేసి ఉంది, అంటే తీసేయబోయేది వారినే.
moderation-publishing = పంపుతోంది. పూర్తయ్యే వరకు దీన్ని మూసేయకండి.

## Counts across the top

moderation-stat-members = సభ్యులు
moderation-stat-trusted = నమ్మకస్తులు
moderation-stat-staff = నిర్వాహకులు
moderation-stat-flagged = అనుమానితులు

## The member list

moderation-filter-all = అందరూ
moderation-filter-removing = తీసేయబోయేవారు
moderation-filter-staying = ఉండేవారు
moderation-kept-note = మామూలుగా అందరూ ఉంటారు. ఎవరినైనా తీసేయాలంటే వారి టిక్ తీసేయండి, తర్వాత కీలు మారినప్పుడు వారికి యాక్సెస్ పోతుంది.
moderation-no-match = అలాంటి సభ్యులు లేరు.
moderation-protected = తీసేయలేరు
moderation-badge-owner = ఓనర్
moderation-badge-you = మీరు
moderation-badge-staff = నిర్వాహకులు
moderation-badge-regular = పాత సభ్యులు
moderation-badge-check = చూడండి
moderation-meta-here = చేరి <b>{ $age }</b>
moderation-meta-age-unknown = ఎప్పుడు చేరారో తెలియదు
moderation-meta-messages = { $count ->
    [one] <b>{ $count }</b> మెసేజ్
   *[other] <b>{ $count }</b> మెసేజ్‌లు
}
moderation-meta-distinct = <b>{ $count }</b> వేర్వేరు
moderation-meta-via = { $label } ద్వారా

## The footer

moderation-staying = <b>{ $count }</b> మంది ఉంటారు
moderation-removing = <b>{ $count }</b> మందిని తీసేస్తారు
moderation-banlist = బ్యాన్ లిస్ట్ { $count }/{ $max }
moderation-revoke = { $count ->
    [one] { $count } ఆహ్వానాన్ని రద్దు చేయండి
   *[other] { $count } ఆహ్వానాలను రద్దు చేయండి
}
moderation-no-invites = ఆహ్వాన లింక్‌లు లేవు
moderation-remove-rotate = { $count } మందిని తీసేసి కీలు మార్చండి
moderation-rotate = కీలు మార్చండి
moderation-ban-rotate-count = { $count } మందిని బ్యాన్ చేసి కీలు మార్చండి
moderation-ban-rotate = బ్యాన్ చేసి కీలు మార్చండి
moderation-banlist-full = { $room ->
    [one] బ్యాన్ లిస్ట్‌లో { $max } మందే పడతారు, { $room } చోటు మాత్రమే మిగిలింది. బదులుగా కీలు మార్చండి: దానికి లిమిట్ లేదు.
   *[other] బ్యాన్ లిస్ట్‌లో { $max } మందే పడతారు, { $room } చోట్లు మాత్రమే మిగిలాయి. బదులుగా కీలు మార్చండి: దానికి లిమిట్ లేదు.
}

## Confirming an action

moderation-revoke-title = ఆహ్వాన లింక్‌లన్నీ రద్దు చేయండి
moderation-revoke-text = { $count ->
    [one] పబ్లిక్ ఆహ్వాన లింక్‌ను రద్దు చేయాలా? ఆ లింక్ ఉన్నవారు ఇక చేరలేరు. ఇప్పుడున్న సభ్యులకు ఏమీ కాదు.
   *[other] { $count } పబ్లిక్ ఆహ్వాన లింక్‌లన్నీ రద్దు చేయాలా? ఆ లింక్‌లు ఉన్నవారు ఇక చేరలేరు. ఇప్పుడున్న సభ్యులకు ఏమీ కాదు.
}
moderation-remove-title = సభ్యులను తీసేసి కీలు మార్చండి
moderation-remove-text = { $count ->
    [one] { $count } సభ్యులను కమ్యూనిటీ నుండి తీసేసి, మిగిలిన { $kept } మందికి మాత్రమే కొత్త కీలు ఇస్తుంది. వారు అందరి సభ్యుల లిస్ట్ నుండి పోతారు, యాక్సెస్ కూడా పోతుంది, కానీ బ్యాన్ అవ్వరు.
   *[other] { $count } మంది సభ్యులను కమ్యూనిటీ నుండి తీసేసి, మిగిలిన { $kept } మందికి మాత్రమే కొత్త కీలు ఇస్తుంది. వారు అందరి సభ్యుల లిస్ట్ నుండి పోతారు, యాక్సెస్ కూడా పోతుంది, కానీ బ్యాన్ అవ్వరు.
}
moderation-remove-slow = ఒక్కొక్కరిని విడిగా తీసేయాలి, కాబట్టి { $count } మందికి కొంత సమయం పడుతుంది.
moderation-rotate-title = కీలు మార్చండి
moderation-rotate-text = ఇప్పుడు కమ్యూనిటీలో ఉన్న అందరికీ కొత్త కీలు ఇస్తుంది. ఆహ్వాన లింక్ బయటకు వెళ్లినా, సభ్యులందరూ అసలైనవారే అయితే దీన్ని వాడండి.
moderation-links-live = { $count ->
    [one] 1 ఆహ్వాన లింక్ ఇంకా పనిచేస్తోంది. అది ఉన్నవారు దీని తర్వాత వెంటనే తిరిగి చేరవచ్చు. ముందు దాన్ని రద్దు చేయండి.
   *[other] { $count } ఆహ్వాన లింక్‌లు ఇంకా పనిచేస్తున్నాయి. అవి ఉన్నవారు దీని తర్వాత వెంటనే తిరిగి చేరవచ్చు. ముందు వాటిని రద్దు చేయండి.
}
moderation-ban-title = బ్యాన్ చేసి కీలు మార్చండి
moderation-ban-text = { $count ->
    [one] { $count } సభ్యులను బ్యాన్ చేసి, మిగతావారికి కొత్త కీలు ఇస్తుంది. వారు బ్యాన్ లిస్ట్‌లోకి వెళ్తారు, రోల్‌లన్నీ పోతాయి, బ్యాన్ తీసే వరకు తిరిగి చేరలేరు.
   *[other] { $count } మంది సభ్యులను బ్యాన్ చేసి, మిగతావారికి కొత్త కీలు ఇస్తుంది. వారు బ్యాన్ లిస్ట్‌లోకి వెళ్తారు, రోల్‌లన్నీ పోతాయి, బ్యాన్ తీసే వరకు తిరిగి చేరలేరు.
}

## Progress and results

moderation-revoking = ఆహ్వాన లింక్‌లను రద్దు చేస్తోంది…
moderation-revoked = { $count ->
    [one] { $count } ఆహ్వాన లింక్‌ను రద్దు చేశాం
   *[other] { $count } ఆహ్వాన లింక్‌లను రద్దు చేశాం
}
moderation-revoked-some = { $count } రద్దు చేశాం, { $failed } రద్దు చేయలేకపోయాం
moderation-revoke-failed = రద్దు చేయలేకపోయాం
moderation-banning = { $count } మందిని బ్యాన్ చేస్తోంది…
moderation-removing-progress = తీసేస్తోంది { $done }/{ $total }
moderation-removing-percent = { $percent }%. పూర్తయ్యే వరకు దీన్ని మూసేయకండి.
moderation-rotating = కీలు మారుతున్నాయి…
moderation-banned = { $count } మందిని బ్యాన్ చేసి కీలు మార్చాం.
moderation-removed = { $count } మందిని తీసేసి కీలు మార్చాం.
moderation-removed-refused = { $count } మందిని తీసేసి కీలు మార్చాం. { $refused } మందిని తీసేయలేకపోయాం.
moderation-rotated = కీలు మారాయి.
moderation-ban-failed = బ్యాన్ చేయలేకపోయాం
moderation-ban-unrotated = బ్యాన్ చేశాం, కానీ కీలు మారలేదు
moderation-ban-unrotated-text = { $count ->
    [one] { $count } ఖాతాను బ్యాన్ చేశాం, అది పోస్ట్ చేయలేదు. కానీ పాత కీ ఇంకా దాని దగ్గరే ఉంది, కాబట్టి కీలు మారే వరకు మెసేజ్‌లు చదవగలదు. పని పూర్తి చేయడానికి “కీలు మార్చండి” వాడండి.
   *[other] { $count } ఖాతాలను బ్యాన్ చేశాం, అవి పోస్ట్ చేయలేవు. కానీ పాత కీ ఇంకా వాటి దగ్గరే ఉంది, కాబట్టి కీలు మారే వరకు మెసేజ్‌లు చదవగలవు. పని పూర్తి చేయడానికి “కీలు మార్చండి” వాడండి.
}
moderation-remove-failed = తీసేయడం పూర్తి చేయలేకపోయాం
moderation-no-data = మోడరేషన్ వివరాలు లేవు.
