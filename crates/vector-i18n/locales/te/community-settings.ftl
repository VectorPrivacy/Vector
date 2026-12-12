### te: machine-drafted, awaiting review by native speakers.

## Pages

community-settings-page-overview = అవలోకనం
community-settings-page-relays = రిలేలు
community-settings-page-roles = రోల్‌లు
community-settings-page-bans = బ్యాన్‌లు
community-settings-page-audit = ఆడిట్ లాగ్

## Sections

community-settings-section-identity = చిహ్నం & పేరు
    .keys = చిహ్నం ఐకాన్ అవతార్ లోగో చిత్రం ఫోటో పేరు శీర్షిక పేరు మార్చు icon avatar logo picture image name title rename
community-settings-section-banner = బ్యానర్
    .keys = బ్యానర్ కవర్ హెడర్ ఆర్ట్ నేపథ్యం చిత్రం banner cover header art background picture image
community-settings-section-description = వివరణ
    .keys = వివరణ గురించి బయో సారాంశం description about bio summary
community-settings-section-system-messages = సిస్టమ్ సందేశాలు
    .keys = సిస్టమ్ సందేశాలు చేరు వెళ్ళు చేరారు వెళ్లారు స్వాగతం ఛానెల్ system messages join leave joined left welcome channel
community-settings-section-landing-channel = ప్రారంభ ఛానెల్
    .keys = ప్రారంభ ఛానెల్ మొదటి కొత్త సభ్యులు నియమాలు స్వాగతం ధృవీకరణ ఆన్‌బోర్డింగ్ landing channel first start new members rules welcome verify captcha onboarding
community-settings-section-relay-list = హోస్టింగ్ రిలేలు
    .keys = రిలేలు సర్వర్లు హోస్టింగ్ నెట్‌వర్క్ nostr relays servers hosting network
community-settings-section-voice-relays = వాయిస్ రిలేలు
    .keys = వాయిస్ రిలేలు కాల్స్ ఆడియో voice relays iroh calls audio
community-settings-section-ban-list = బ్యాన్ చేసిన సభ్యులు
    .keys = బ్యాన్ బ్యాన్ జాబితా బ్లాక్ తొలగించు బ్యాన్ తొలగించు bans banned unban blocked removed
community-settings-section-audit-list = ఆడిట్ లాగ్
    .keys = ఆడిట్ లాగ్ చరిత్ర మార్పులు చర్యలు ఎవరు ఎప్పుడు రికార్డు audit log history changes actions who when record

## Checking a relay address as it's added

community-settings-relay-invalid = అది రిలే చిరునామా కాదు.
community-settings-relay-scheme = wss:// ఉపయోగించండి, .onion లేదా .i2p చిరునామాకు ws://.
community-settings-relay-listed = ఆ రిలే ఇప్పటికే జాబితాలో ఉంది.
community-settings-voice-relay-scheme = వాయిస్ రిలే అనేది https:// చిరునామా.
community-settings-voice-relays-max = { $count ->
    [one] గరిష్ఠంగా { $count } వాయిస్ రిలే.
   *[other] గరిష్ఠంగా { $count } వాయిస్ రిలేలు.
}

## Overview

community-settings-new = కొత్తది
community-settings-add-banner = బ్యానర్‌ను జోడించండి
community-settings-no-banner = బ్యానర్ లేదు
community-settings-change-icon = చిహ్నాన్ని మార్చండి
community-settings-change-banner = బ్యానర్‌ను మార్చండి
community-settings-remove = తొలగించండి
community-settings-remove-banner = బ్యానర్‌ను తొలగించండి
community-settings-name = కమ్యూనిటీ పేరు
community-settings-icon-hint = చిహ్నం రైల్‌లో మరియు ప్రతి ఆహ్వానం పక్కన కనిపిస్తుంది. చతురస్ర చిత్రాలు ఉత్తమంగా క్రాప్ అవుతాయి.
community-settings-description-hint = ఈ కమ్యూనిటీ దేని గురించి
community-settings-system-messages = చేరిక మరియు నిష్క్రమణ సందేశాలు
community-settings-system-messages-hint = ప్రైవేట్ ఛానెల్‌లో, దాన్ని చదవగల సభ్యులకు మాత్రమే అవి కనిపిస్తాయి.
community-settings-landing = కొత్త సభ్యులు ఎక్కడ ప్రారంభిస్తారు
community-settings-landing-hint = చేరిన తర్వాత, వారు మరో ఛానెల్‌ను ఎంచుకునే వరకు ఇదే మొదట తెరుచుకుంటుంది.
community-settings-landing-first = వారు చదవగల మొదటి ఛానెల్
community-settings-system-messages-off = ఆఫ్

## Relays

community-settings-auth-tip = AUTH అంటే ఏమిటి
community-settings-add = జోడించండి
community-settings-no-relays = ఈ కమ్యూనిటీకి రిలేలు నమోదు కాలేదు.
community-settings-iroh-relays = n0 నడిపే iroh పబ్లిక్ రిలేలను ఉపయోగిస్తోంది.
community-settings-learn-more = మరింత తెలుసుకోండి
community-settings-relays-lede = ఈ కమ్యూనిటీలోని ప్రతి సందేశం, ఛానెల్ మరియు సభ్యుల జాబితా ఈ రిలేలలో, ఎండ్-టు-ఎండ్ ఎన్‌క్రిప్ట్ చేయబడి ఉంటాయి.
community-settings-relays-hint = కొత్త రిలేను తనిఖీ చేసి, ఎవరైనా దానికి మారే ముందు ఈ కమ్యూనిటీ పూర్తి చరిత్రను దానికి ఇస్తారు, పాత రిలేలు అందరూ ఎక్కడికి వెళ్లారో సభ్యులకు చెబుతాయి.
community-settings-relay-auth = Auth
community-settings-voice-relays-lede = వాయిస్ ఛానెల్‌లు ఈ రిలేల ద్వారా, ఎండ్-టు-ఎండ్ ఎన్‌క్రిప్ట్ చేయబడి కనెక్ట్ అవుతాయి. కాల్ చేసేవారు ఎక్కడి నుండి కనెక్ట్ అవుతున్నారో ప్రతి రిలే చూస్తుంది.

## Bans

community-settings-no-matches = సరిపోలికలు లేవు.
community-settings-no-bans = ఈ కమ్యూనిటీలో ఎవరూ బ్యాన్ కాలేదు.
community-settings-select-all = అన్నీ ఎంచుకోండి ({ $count })
community-settings-deselect-all = అన్నీ ఎంపిక తీసివేయండి ({ $count })
community-settings-select-matches = సరిపోలినవి ఎంచుకోండి ({ $count })
community-settings-deselect-matches = సరిపోలినవాటి ఎంపిక తీసివేయండి ({ $count })
community-settings-bans-lede = బ్యాన్ చేసిన సభ్యుడు ఈ కమ్యూనిటీ అంతటా నిశ్శబ్దం చేయబడతారు, బ్యాన్ తొలగించే వరకు తిరిగి చేరలేరు.
community-settings-bans-count = { $max }లో { $count }
community-settings-unban-all = అందరి బ్యాన్ తొలగించండి
community-settings-unban = { $count } బ్యాన్ తొలగించండి
community-settings-unbanning = { $count } బ్యాన్ తొలగిస్తోంది...
community-settings-selected = { $count ->
    [one] { $count } సభ్యుడు ఎంచుకోబడ్డారు
   *[other] { $count } సభ్యులు ఎంచుకోబడ్డారు
}
community-settings-clear = క్లియర్ చేయండి

## Audit Log

community-settings-audit-reading = ఈ కమ్యూనిటీ చరిత్రను చదువుతోంది…
community-settings-audit-empty = ఇక్కడ ఇంకా ఏదీ జరగలేదు.
community-settings-show-more = మరిన్ని చూపండి
community-settings-audit-compacted = ఈ పరికరం చూడని కీ రొటేషన్‌కు ముందున్న కొంత చరిత్రను తిరిగి చదవడం సాధ్యం కాదు.
community-settings-sync-report = సింక్ నివేదిక
community-settings-refresh = రిఫ్రెష్ చేయండి
community-settings-audit-lede = ఈ కమ్యూనిటీలో ప్రతి మార్పు, చేసినవారు సంతకం చేసినది.

## The save bar

community-settings-saving-progress = సేవ్ చేస్తోంది { $percent }%
community-settings-saving = సేవ్ చేస్తోంది...
community-settings-save-before-closing = మూసే ముందు మీ మార్పులను సేవ్ చేయండి లేదా రీసెట్ చేయండి
community-settings-unsaved = మీకు సేవ్ చేయని మార్పులు ఉన్నాయి
community-settings-reset = రీసెట్ చేయండి
community-settings-save = మార్పులను సేవ్ చేయండి

community-settings-unnamed = కమ్యూనిటీ

## Sync Report

community-settings-report-reading = కంట్రోల్ ప్లేన్‌ను చదువుతోంది…
community-settings-report-flagged = చూడదగినవి
community-settings-report-full = పూర్తి నివేదిక
community-settings-report-lede = ఈ పరికరం కమ్యూనిటీని ఎలా చదువుతుంది. వెర్షన్‌లు మరియు చిన్న IDలు మాత్రమే, షేర్ చేయడానికి సురక్షితం.
community-settings-report-close = మూసివేయండి
community-settings-report-copy = నివేదికను కాపీ చేయండి

## Leaving or deleting a community

community-settings-not-deleted = తొలగించబడలేదు
community-settings-not-deleted-text = పేరు సరిపోలలేదు, కాబట్టి ఏదీ మార్చబడలేదు.
community-settings-delete-failed = తొలగించడం విఫలమైంది
community-settings-leave-failed = వదిలివేయడం విఫలమైంది

## Relays

community-settings-auth-title = ఈ రిలే AUTH ఉపయోగిస్తుంది
community-settings-auth-text = AUTH రిలేలు ప్రతి యాప్‌ను దాని Nostr కీతో సైన్ ఇన్ చేయమని అడుగుతాయి. Vector మీరుగా సైన్ ఇన్ చేస్తుంది, కాబట్టి మీరు కనెక్ట్ అయిన ప్రతిసారీ రిలే మీ npubను ఈ కమ్యూనిటీకి అనుసంధానించగలదు. AUTH లేకపోతే, రిలే ఈ కమ్యూనిటీని Concord అజ్ఞాత కీల ద్వారా మాత్రమే చూస్తుంది.

    వేగవంతమైన కనెక్షన్‌లు మరియు ఎక్కువ గోప్యత కోసం, AUTH లేని రిలేలను ఉపయోగించండి.
community-settings-relays-max = గరిష్ఠంగా { $max } రిలేలు.
community-settings-relays-checking = కొత్త రిలేలను తనిఖీ చేస్తోంది
community-settings-relay-refused = ఈ రిలే కమ్యూనిటీని హోస్ట్ చేయలేదు
community-settings-relay-cant-hold = { $relay } ఈ కమ్యూనిటీని ఉంచుకోలేదు.
community-settings-move-title = ఈ కమ్యూనిటీ మారే ముందు
community-settings-move-text = { $cautions }<br><br>అయినా మార్చాలా?
community-settings-move-anyway = అయినా మార్చండి
community-settings-moving = కొత్త రిలేలకు మారుస్తోంది
community-settings-moved = అందరూ కమ్యూనిటీని అనుసరించి దాని కొత్త రిలేలకు వస్తారు
community-settings-moved-gaps = మార్చబడింది, కొన్ని ఖాళీలతో
community-settings-unban-failed = బ్యాన్ తొలగింపు విఫలమైంది
community-settings-report-copied = సింక్ నివేదిక కాపీ చేయబడింది
community-settings-report-unread = నివేదికను చదవలేకపోయాము.
community-settings-audit-unread = ఆడిట్ లాగ్‌ను చదవలేకపోయాము.

## What could go wrong moving to these relays

community-settings-caution-throttled = { $relays } కొన్ని పరీక్ష ఈవెంట్‌ల చిన్న వెల్లువను నెమ్మదింపజేశాయి. రేట్-లిమిట్ ఉన్న రిలేపై ఉన్న కమ్యూనిటీ బిజీగా ఉన్నప్పుడు పోస్ట్‌లను కోల్పోవచ్చు మరియు సింక్ తప్పవచ్చు.
community-settings-caution-tor = { $count ->
    [one] { $relays } Tor ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా I2P ద్వారా Vector వాడే సభ్యులు దాన్ని చేరలేరు.
   *[other] { $relays } Tor ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా I2P ద్వారా Vector వాడే సభ్యులు వాటిని చేరలేరు.
}
community-settings-caution-tor-last = { $count ->
    [one] { $relays } Tor ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా I2P ద్వారా Vector వాడే సభ్యులు దాన్ని చేరలేరు, మరో రిలే లేకపోవడంతో వారు ఈ కమ్యూనిటీని కోల్పోతారు.
   *[other] { $relays } Tor ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా I2P ద్వారా Vector వాడే సభ్యులు వాటిని చేరలేరు, మరో రిలే లేకపోవడంతో వారు ఈ కమ్యూనిటీని కోల్పోతారు.
}
community-settings-caution-i2p = { $count ->
    [one] { $relays } I2P ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా Tor ద్వారా Vector వాడే సభ్యులు దాన్ని చేరలేరు.
   *[other] { $relays } I2P ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా Tor ద్వారా Vector వాడే సభ్యులు వాటిని చేరలేరు.
}
community-settings-caution-i2p-last = { $count ->
    [one] { $relays } I2P ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా Tor ద్వారా Vector వాడే సభ్యులు దాన్ని చేరలేరు, మరో రిలే లేకపోవడంతో వారు ఈ కమ్యూనిటీని కోల్పోతారు.
   *[other] { $relays } I2P ద్వారా మాత్రమే చేరుకోగలం. Standard లేదా Tor ద్వారా Vector వాడే సభ్యులు వాటిని చేరలేరు, మరో రిలే లేకపోవడంతో వారు ఈ కమ్యూనిటీని కోల్పోతారు.
}

## Changing a community's icon or banner

community-art-upload-stopped = అప్‌లోడ్ ఆగిపోయింది
community-art-icon-failed = చిహ్నాన్ని అప్‌డేట్ చేయలేకపోయాము
community-art-pick-icon = కమ్యూనిటీ చిహ్నాన్ని ఎంచుకోండి
community-art-pick-image = చిత్రాన్ని ఎంచుకోండి
community-art-unreadable = ఆ చిత్రాన్ని చదవలేకపోయాము
