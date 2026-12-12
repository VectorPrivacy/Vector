### te: machine-drafted, awaiting review by native speakers.

day-today = ఈ రోజు
day-yesterday = నిన్న

typing-dm = టైప్ చేస్తున్నారు...

typing-group = { $count ->
    [1] { $first } టైప్ చేస్తున్నారు...
    [2] { $first }, { $second } టైప్ చేస్తున్నారు...
    [3] { $first }, { $second }, { $third } టైప్ చేస్తున్నారు...
   *[other] చాలామంది టైప్ చేస్తున్నారు...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> టైప్ చేస్తున్నారు
    [2] <b>{ $first }</b>, <b>{ $second }</b> టైప్ చేస్తున్నారు
    [3] <b>{ $first }</b>, <b>{ $second }</b>, <b>{ $third }</b> టైప్ చేస్తున్నారు
   *[other] చాలామంది టైప్ చేస్తున్నారు
}

hidden-blocked = బ్లాక్ చేసిన సందేశం
hidden-unauthorized = అనుమతి లేని పోస్టర్
hidden-no-send = పంపలేని చోట పోస్ట్ చేశారు
hidden-timed-out = టైమ్‌అవుట్‌లో ఉండగా పంపారు
hidden-blocked-run = { $count ->
    [one] { $count } బ్లాక్ చేసిన సందేశం
   *[other] { $count } బ్లాక్ చేసిన సందేశాలు
}
hidden-hide = { $what } · దాచండి

system-left = <b>{ $name }</b> వెళ్లిపోయారు
system-joined = <b>{ $name }</b> చేరారు
system-joined-via = <b>{ $name }</b> { $link } ద్వారా చేరారు
system-removed = <b>{ $name }</b> తొలగించబడ్డారు
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> వాల్‌పేపర్ మార్చారు
   *[other] <b>{ $name }</b> వాల్‌పేపర్‌ను { $count } సార్లు మార్చారు
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> వాల్‌పేపర్ తొలగించారు
   *[other] <b>{ $name }</b> వాల్‌పేపర్‌ను { $count } సార్లు తొలగించారు
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> పిన్‌లను మార్చారు
   *[other] <b>{ $name }</b> పిన్‌లను { $count } సార్లు మార్చారు
}
system-timer-set = <b>{ $name }</b> స్వీయ-నాశన టైమర్‌ను { $duration }కు సెట్ చేశారు
system-timer-off = <b>{ $name }</b> స్వీయ-నాశన టైమర్‌ను ఆఫ్ చేశారు
system-via-tip = { $name } ఆహ్వాన లింక్

compose-lock-blocked = సందేశాలు పంపడానికి బ్లాక్ తొలగించండి
compose-lock-dissolved = ఈ కమ్యూనిటీ రద్దు చేయబడింది.
compose-lock-no-permission = ఈ ఛానెల్‌లో మీరు సందేశాలు పంపలేరు
compose-lock-key-pending = ఇక్కడ పోస్ట్ చేయడానికి మీ కీ వస్తోంది
compose-lock-timed-out = మీరు { $until } వరకు టైమ్‌అవుట్‌లో ఉన్నారు

chat-end-blocked = బ్లాక్ చేశారు: వారి నుండి కొత్త సందేశాలు మీకు రావు
chat-end-dissolved = ఈ కమ్యూనిటీని యజమాని రద్దు చేశారు.
chat-end-dissolved-named = { $name }-ను యజమాని రద్దు చేశారు.

wallpaper-remove-title = వాల్‌పేపర్ తొలగించాలా?
wallpaper-remove-text = ఇది వాల్‌పేపర్‌ను తొలగించి డిఫాల్ట్ థీమ్‌కు మారుస్తుంది. ఈ మార్పు మీ కాంటాక్ట్‌తో, మీ ఇతర పరికరాలతో సింక్ అవుతుంది.
wallpaper-uploading = అప్‌లోడ్ అవుతోంది…
wallpaper-uploading-percent = అప్‌లోడ్ అవుతోంది… { $percent }%

block-user-title = యూజర్‌ను బ్లాక్ చేయండి
block-user-text = ఈ యూజర్‌ను బ్లాక్ చేయాలని ఖచ్చితంగా అనుకుంటున్నారా? వారి నుండి ఇకపై డైరెక్ట్ మెసేజ్‌లు రావు.

chat-notify-failed = నోటిఫికేషన్ సెట్టింగ్‌లు
chat-mute-failed = మ్యూట్

unread-jump-syncing = సింక్ అవుతోంది…
unread-jump-syncing-percent = సింక్ అవుతోంది… { $percent }%
unread-jump-unreachable = మొదటి చదవని సందేశాన్ని చేరుకోలేకపోయింది.

emoji-unavailable-title = ఎమోజీ అందుబాటులో లేదు
emoji-unavailable-text = ఈ ఎమోజీని లోడ్ చేయలేకపోయింది (హోస్ట్ ఆఫ్‌లైన్‌లో ఉండవచ్చు, లేదా ఫైల్ తొలగించబడి ఉండవచ్చు).
emoji-unavailable-why = ఈ ఎమోజీని లోడ్ చేయలేకపోయింది ({ $why }).

block-user-done = యూజర్ బ్లాక్ అయ్యారు
unblock-user-done = యూజర్ బ్లాక్ తొలగించబడింది
unblock-user-title = యూజర్ బ్లాక్ తొలగించండి
unblock-user-text = { $name } బ్లాక్‌ను తొలగించాలని ఖచ్చితంగా అనుకుంటున్నారా?
request-accept-failed = అంగీకరించడం విఫలమైంది
wallpaper-remove-failed = వాల్‌పేపర్ తొలగించబడలేదు
wallpaper-processing = చిత్రాన్ని ప్రాసెస్ చేస్తోంది...
wallpaper-bad-image = ఆ చిత్రాన్ని ఉపయోగించలేకపోయింది
wallpaper-edit-mode = ఎడిట్ మోడ్ ప్రారంభించబడింది.
wallpaper-static-title = స్టాటిక్ వాల్‌పేపర్‌లు మాత్రమే
wallpaper-static-text = Vector వాల్‌పేపర్‌లు కదలవు. బదులుగా మీ చిత్రం మొదటి ఫ్రేమ్‌ను తీసుకున్నాం.
wallpaper-hidden-title = బ్యాక్‌గ్రౌండ్ వాల్‌పేపర్
wallpaper-hidden-text = మీ వాల్‌పేపర్ సెట్ అయింది. అది కనిపించాలంటే, దయచేసి <b>సెట్టింగ్‌లు → డిస్‌ప్లే → బ్యాక్‌గ్రౌండ్ వాల్‌పేపర్</b>ను ఆన్ చేయండి.
wallpaper-not-sent = వాల్‌పేపర్ పంపబడలేదు

chat-notes = నోట్స్
chat-notes-subtitle = మీకు మీరే ఎన్‌క్రిప్ట్ చేసిన నోట్స్
chat-call = కాల్
chat-options = చాట్ ఎంపికలు
chat-menu-self-destruct = స్వీయ-నాశన టైమర్
chat-menu-auto-translate = ఆటో అనువాదం
chat-menu-edit-channel = ఛానెల్ సవరించండి
chat-menu-wallpaper-change = వాల్‌పేపర్ మార్చండి
chat-menu-wallpaper-remove = వాల్‌పేపర్ తొలగించండి

self-destruct-permanent = శాశ్వతం
self-destruct-channel = ఛానెల్ టైమర్ ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } సంవత్సరం
   *[other] { $count } సంవత్సరాలు
}
self-destruct-weeks = { $count ->
    [one] { $count } వారం
   *[other] { $count } వారాలు
}
self-destruct-days = { $count ->
    [one] { $count } రోజు
   *[other] { $count } రోజులు
}
self-destruct-hours = { $count ->
    [one] { $count } గంట
   *[other] { $count } గంటలు
}
self-destruct-minutes = { $count ->
    [one] { $count } నిమిషం
   *[other] { $count } నిమిషాలు
}
self-destruct-seconds = { $count ->
    [one] { $count } సెకను
   *[other] { $count } సెకన్లు
}

chat-timeline = సందేశాలు
day-divider = <b>{ $day }</b>, { $time }
history-loading = పాత సందేశాలు లోడ్ అవుతున్నాయి…
history-failed = పాత సందేశాలను లోడ్ చేయలేకపోయింది
history-retry = మళ్లీ ప్రయత్నించండి
chat-unread-divider = కొత్త
chat-start-channel-title = #{ $name }-కు స్వాగతం
chat-start-channel = ఇది ఛానెల్ ప్రారంభం.
chat-start-channel-alone = ఇది ఛానెల్ అసలు ప్రారంభం, హలో చెప్పండి! 👋
chat-start-limited = ఇది మీ చరిత్ర ప్రారంభం.
chat-start-notes = ఇది మీ నోట్స్ ప్రారంభం.
chat-start-dm = ఇది మీ సంభాషణ ప్రారంభం.
unread-jump-lots = చదవని చరిత్ర చాలా ఉంది: లోడ్ చేస్తూనే ఉండాలా?
unread-jump-count = { NUMBER($count) }+ కొత్త సందేశాలు

request-title = సందేశం అభ్యర్థన
request-load-pictures = మీడియా, ప్రొఫైల్ లోడ్ చేయడానికి అంగీకరించండి
request-load = మీడియా లోడ్ చేయడానికి అంగీకరించండి
request-block = బ్లాక్
request-accept = అంగీకరించండి
emoji-why-cancelled = రద్దు అయింది
emoji-why-not-found = కనుగొనబడలేదు
emoji-why-invalid = చెల్లని చిత్రం
emoji-why-too-large = చిత్రం చాలా పెద్దది
emoji-why-no-cache = కాష్ డైరెక్టరీ లేదు
emoji-why-bad-url = చెల్లని ఎమోజీ URL
emoji-why-integrity = చిత్రం సమగ్రత తనిఖీలో విఫలమైంది
wallpaper-blur = బ్లర్
wallpaper-brightness = ప్రకాశం

react-by-1 = { $a } ప్రతిస్పందించారు
react-by-2 = { $a }, { $b } ప్రతిస్పందించారు
react-by-3 = { $a }, { $b }, { $c } ప్రతిస్పందించారు
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c }, మరో { $count } మంది ప్రతిస్పందించారు
   *[other] { $a }, { $b }, { $c }, మరో { $count } మంది ప్రతిస్పందించారు
}
react-details = వివరాల కోసం రైట్-క్లిక్ చేయండి

jump-present = తాజా సందేశానికి వెళ్లండి
jump-new = { $count ->
    [one] { $count } కొత్త సందేశం
   *[other] { $count } కొత్త సందేశాలు
}
jump-new-many = 99+ కొత్త సందేశాలు
share-choose-chat = ఫార్వర్డ్ చేయడానికి చాట్‌ను ఎంచుకోండి
