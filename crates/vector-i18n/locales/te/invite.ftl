### te: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = ఈ లింక్‌కు పేరు పెట్టండి
invite-label-text = పెట్టకపోయినా పర్వాలేదు. పేరు పెడితే ఎవరు ఏ లింక్ ద్వారా చేరారో తెలుస్తుంది (ఉదా. “Reddit”, “Twitter”). వద్దనుకుంటే ఖాళీగా వదిలేయండి.
invite-label-create = లింక్ క్రియేట్ చేయండి
invite-label-placeholder = లింక్ పేరు (వద్దంటే వదిలేయండి)

## Progress

invite-creating = లింక్ క్రియేట్ అవుతోంది...
invite-revoking = రద్దు చేస్తోంది…
invite-privatizing = కమ్యూనిటీ ప్రైవేట్‌గా మారుతోంది
invite-privatized = కమ్యూనిటీ ఇప్పుడు ప్రైవేట్‌గా ఉంది
invite-privatize-failed = ప్రైవేట్‌గా మార్చలేకపోయాం

## Making a community public or private through its links

invite-public-title = కమ్యూనిటీని పబ్లిక్‌గా మార్చాలా?
invite-public-text = ఆహ్వాన లింక్ క్రియేట్ చేస్తే ఈ కమ్యూనిటీ <b>పబ్లిక్</b> అవుతుంది: లింక్ ఉన్న ఎవరైనా చేరవచ్చు. తర్వాత లింక్‌లన్నీ రద్దు చేస్తే మళ్లీ ప్రైవేట్ అవుతుంది.
invite-public-confirm = పబ్లిక్‌గా మార్చండి
invite-private-title = కమ్యూనిటీని ప్రైవేట్‌గా మార్చాలా?
invite-private-text = చివరి ఆహ్వాన లింక్‌ను రద్దు చేస్తే ఈ కమ్యూనిటీ మళ్లీ <b>ప్రైవేట్</b> అవుతుంది. దీనికి కొన్ని సెకన్లు పట్టవచ్చు.
invite-private-confirm = ప్రైవేట్‌గా మార్చండి

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } వ్యక్తిని ఆహ్వానిస్తోంది…
   *[other] { $count } మందిని ఆహ్వానిస్తోంది…
}
invite-sent = { $count ->
    [one] { $count } వ్యక్తిని ఆహ్వానించాం!
   *[other] { $count } మందిని ఆహ్వానించాం!
}
invite-partial = { $ok } మందిని ఆహ్వానించాం, { $failed } మందిని ఆహ్వానించలేకపోయాం.

## A community link's visibility tag

invite-public = పబ్లిక్
invite-private = ప్రైవేట్

## The invite screen

invite-public-tip = లింక్ ఉన్న ఎవరైనా చేరవచ్చు
invite-private-tip = ఆహ్వానం ఉంటేనే చేరగలరు, పబ్లిక్ లింక్‌లు లేవు
invite-view-others = { $count ->
    [one] మరో { $count } ఆహ్వానాన్ని చూడండి
   *[other] మరో { $count } ఆహ్వానాలను చూడండి
}
invite-member-links = { $count ->
    [one] { $name }కు { $count } యాక్టివ్ ఆహ్వాన లింక్ ఉంది
   *[other] { $name }కు { $count } యాక్టివ్ ఆహ్వాన లింక్‌లు ఉన్నాయి
}
invite-none-yet = ఇంకా లింక్‌లు లేవు. ఆహ్వానించడానికి ఒకటి క్రియేట్ చేయండి.
invite-none-own = మీరు ఇంకా లింక్‌లు క్రియేట్ చేయలేదు. ఆహ్వానించడానికి ఒకటి క్రియేట్ చేయండి.
invite-links-title = ఆహ్వాన లింక్‌లు
invite-links-text = లింక్ ఉన్న ఎవరైనా చేరవచ్చు. మళ్లీ ప్రైవేట్‌గా మార్చాలంటే లింక్‌లన్నీ రద్దు చేయండి.
invite-link-unlabelled = ఆహ్వానం · { $tail }
invite-link-joins = { $count ->
    [one] ఈ లింక్ ద్వారా { $count } వ్యక్తి చేరారు
   *[other] ఈ లింక్ ద్వారా { $count } మంది చేరారు
}
invite-copy-link = లింక్‌ను కాపీ చేయండి
invite-revoke-link = లింక్‌ను రద్దు చేయండి
invite-creating-short = క్రియేట్ చేస్తోంది…
invite-create-link = ఆహ్వాన లింక్ క్రియేట్ చేయండి
invite-title = { $name }కు ఆహ్వానించండి
invite-lead = మీవాళ్లను మీ కమ్యూనిటీలోకి తీసుకురండి.
invite-direct-title = డైరెక్ట్ ఆహ్వానాలు
invite-direct-text = ఆహ్వానించడానికి కాంటాక్ట్‌లను ఎంచుకోండి, లేదా కొత్తవారి కోసం npub పేస్ట్ చేయండి.
invite-send = { $count } మందిని ఆహ్వానించండి
invite-done = పూర్తయింది
