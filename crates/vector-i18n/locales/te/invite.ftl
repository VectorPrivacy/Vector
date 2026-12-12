### te: machine-drafted, awaiting review by native speakers.

## Naming a new invite link

invite-label-title = ఈ లింక్‌కు లేబుల్ ఇవ్వండి
invite-label-text = ఐచ్ఛికం. లేబుల్ వల్ల వ్యక్తులు ఏ లింక్ ద్వారా చేరుతున్నారో చూడవచ్చు (ఉదా. "Reddit", "Twitter"). దాటవేయడానికి ఖాళీగా ఉంచండి.
invite-label-create = లింక్‌ను సృష్టించండి
invite-label-placeholder = లేబుల్ (ఐచ్ఛికం)

## Progress

invite-creating = లింక్‌ను సృష్టిస్తోంది...
invite-revoking = రద్దు చేస్తోంది…
invite-privatizing = కమ్యూనిటీని ప్రైవేట్ చేస్తోంది
invite-privatized = కమ్యూనిటీ ఇప్పుడు ప్రైవేట్
invite-privatize-failed = ప్రైవేట్ చేయలేకపోయాము

## Making a community public or private through its links

invite-public-title = కమ్యూనిటీని పబ్లిక్ చేయాలా?
invite-public-text = ఆహ్వాన లింక్‌ను సృష్టిస్తే ఈ కమ్యూనిటీ <b>పబ్లిక్</b> అవుతుంది: లింక్ ఉన్న ఎవరైనా చేరవచ్చు. ప్రతి లింక్‌ను రద్దు చేయడం ద్వారా తర్వాత దాన్ని మళ్లీ ప్రైవేట్ చేయవచ్చు.
invite-public-confirm = పబ్లిక్ చేయండి
invite-private-title = కమ్యూనిటీని ప్రైవేట్ చేయాలా?
invite-private-text = చివరి ఆహ్వాన లింక్‌ను రద్దు చేస్తే ఈ కమ్యూనిటీ మళ్లీ <b>ప్రైవేట్</b> అవుతుంది. దీనికి కొన్ని సెకన్లు పట్టవచ్చు.
invite-private-confirm = ప్రైవేట్ చేయండి

## Inviting people directly

invite-sending = { $count ->
    [one] { $count } వ్యక్తిని ఆహ్వానిస్తోంది…
   *[other] { $count } మందిని ఆహ్వానిస్తోంది…
}
invite-sent = { $count ->
    [one] { $count } వ్యక్తిని ఆహ్వానించాము!
   *[other] { $count } మందిని ఆహ్వానించాము!
}
invite-partial = { $ok } మందిని ఆహ్వానించాము, { $failed } విఫలమయ్యాయి.

## A community link's visibility tag

invite-public = పబ్లిక్
invite-private = ప్రైవేట్

## The invite screen

invite-public-tip = లింక్ ఉన్న ఎవరైనా చేరవచ్చు
invite-private-tip = ఆహ్వానంతో మాత్రమే — పబ్లిక్ లింక్‌లు లేవు
invite-view-others = { $count ->
    [one] మరో { $count } ఆహ్వానాన్ని చూడండి
   *[other] మరో { $count } ఆహ్వానాలను చూడండి
}
invite-member-links = { $count ->
    [one] { $name }-కు { $count } క్రియాశీల ఆహ్వాన లింక్ ఉంది
   *[other] { $name }-కు { $count } క్రియాశీల ఆహ్వాన లింక్‌లు ఉన్నాయి
}
invite-none-yet = క్రియాశీల లింక్‌లు ఇంకా లేవు. ఆహ్వానించడం మొదలుపెట్టడానికి ఒకటి సృష్టించండి.
invite-none-own = మీకు సొంత లింక్‌లు ఇంకా లేవు. ఆహ్వానించడం మొదలుపెట్టడానికి ఒకటి సృష్టించండి.
invite-links-title = ఆహ్వాన లింక్‌లు
invite-links-text = లింక్ ఉన్న ఎవరైనా చేరవచ్చు. మళ్లీ ప్రైవేట్ కావడానికి ప్రతి లింక్‌ను రద్దు చేయండి.
invite-link-unlabelled = ఆహ్వానం · { $tail }
invite-link-joins = { $count ->
    [one] ఈ లింక్ ద్వారా { $count } సభ్యుడు చేరారు
   *[other] ఈ లింక్ ద్వారా { $count } సభ్యులు చేరారు
}
invite-copy-link = లింక్‌ను కాపీ చేయండి
invite-revoke-link = లింక్‌ను రద్దు చేయండి
invite-creating-short = సృష్టిస్తోంది…
invite-create-link = ఆహ్వాన లింక్‌ను సృష్టించండి
invite-title = { $name }-కు ఆహ్వానించండి
invite-lead = మీ కమ్యూనిటీలోకి వ్యక్తులను తీసుకురండి.
invite-direct-title = డైరెక్ట్ ఆహ్వానాలు
invite-direct-text = ఆహ్వానించడానికి కాంటాక్ట్‌లను ఎంచుకోండి, లేదా కొత్తవారిని జోడించడానికి npub పేస్ట్ చేయండి.
invite-send = { $count } మందిని ఆహ్వానించండి
invite-done = పూర్తయింది
