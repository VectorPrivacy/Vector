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
   *[other] { $count } మంది టైప్ చేస్తున్నారు
}
doing-recording = <b>{ $name }</b> వాయిస్ మెసేజ్ రికార్డ్ చేస్తున్నారు
doing-recording-short = <b>{ $name }</b> రికార్డ్ చేస్తున్నారు
doing-sending-file = <b>{ $name }</b> ఫైల్ పంపుతున్నారు
doing-sending-image = <b>{ $name }</b> ఫోటో పంపుతున్నారు
doing-sending-video = <b>{ $name }</b> వీడియో పంపుతున్నారు
doing-sending-audio = <b>{ $name }</b> ఆడియో ఫైల్ పంపుతున్నారు
doing-sending-voice = <b>{ $name }</b> వాయిస్ మెసేజ్ పంపుతున్నారు
doing-and-others = { $said }, { $count ->
    [one] ఇంకో { $count } వ్యక్తి టైప్ చేస్తున్నారు
   *[other] ఇంకో { $count } మంది టైప్ చేస్తున్నారు
}
doing-as-yapping = <b>{ $name }</b> వాగుతున్నారు
doing-as-scribing = <b>{ $name }</b> గ్రంథం రాస్తున్నారు
doing-as-pondering = <b>{ $name }</b> దీర్ఘంగా ఆలోచిస్తున్నారు
doing-as-waffling = <b>{ $name }</b> సోది చెబుతున్నారు
doing-as-spilling-tea = <b>{ $name }</b> గాసిప్ చెబుతున్నారు
doing-as-ranting = <b>{ $name }</b> గోల పెడుతున్నారు
doing-as-cooking = <b>{ $name }</b> ఏదో వండుతున్నారు
doing-as-scheming = <b>{ $name }</b> స్కెచ్ వేస్తున్నారు
doing-as-strongly-debating = <b>{ $name }</b> గట్టిగా వాదిస్తున్నారు
doing-as-daydreaming = <b>{ $name }</b> పగటి కలలు కంటున్నారు
doing-as-overthinking = <b>{ $name }</b> అతిగా ఆలోచిస్తున్నారు
doing-as-typing-with-paws = <b>{ $name }</b> పంజాలతో టైప్ చేస్తున్నారు
doing-words-typing = టైప్ చేస్తున్నారు
doing-words-yapping = వాగుతున్నారు
doing-words-scribing = గ్రంథం రాస్తున్నారు
doing-words-pondering = దీర్ఘంగా ఆలోచిస్తున్నారు
doing-words-waffling = సోది చెబుతున్నారు
doing-words-spilling-tea = గాసిప్ చెబుతున్నారు
doing-words-ranting = గోల పెడుతున్నారు
doing-words-cooking = ఏదో వండుతున్నారు
doing-words-scheming = స్కెచ్ వేస్తున్నారు
doing-words-strongly-debating = గట్టిగా వాదిస్తున్నారు
doing-words-daydreaming = పగటి కలలు కంటున్నారు
doing-words-overthinking = అతిగా ఆలోచిస్తున్నారు
doing-words-typing-with-paws = పంజాలతో టైప్ చేస్తున్నారు
doing-own-hint = ప్రతీకారం ప్లాన్ చేస్తున్నారు
doing-preview-recording = వాయిస్ మెసేజ్ రికార్డ్ చేస్తున్నారు...
doing-preview-file = ఫైల్ పంపుతున్నారు...
doing-preview-image = ఫోటో పంపుతున్నారు...
doing-preview-video = వీడియో పంపుతున్నారు...
doing-preview-audio = ఆడియో ఫైల్ పంపుతున్నారు...
doing-preview-voice = వాయిస్ మెసేజ్ పంపుతున్నారు...

hidden-blocked = బ్లాక్ చేసిన మెసేజ్
hidden-unauthorized = అనుమతి లేనివారి మెసేజ్
hidden-no-send = పంపే అనుమతి లేని చోట పోస్ట్ చేశారు
hidden-timed-out = టైమ్‌అవుట్‌లో ఉండగా పంపారు
hidden-blocked-run = { $count ->
    [one] { $count } బ్లాక్ చేసిన మెసేజ్
   *[other] { $count } బ్లాక్ చేసిన మెసేజ్‌లు
}
hidden-hide = { $what } · దాచండి

system-left = <b>{ $name }</b> వెళ్లిపోయారు
system-joined = <b>{ $name }</b> చేరారు
system-joined-via = <b>{ $name }</b> { $link } ద్వారా చేరారు
system-removed = <b>{ $name }</b>ను తీసేశారు
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> వాల్‌పేపర్ మార్చారు
   *[other] <b>{ $name }</b> వాల్‌పేపర్‌ను { $count } సార్లు మార్చారు
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> వాల్‌పేపర్ తీసేశారు
   *[other] <b>{ $name }</b> వాల్‌పేపర్‌ను { $count } సార్లు తీసేశారు
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> పిన్‌లను మార్చారు
   *[other] <b>{ $name }</b> పిన్‌లను { $count } సార్లు మార్చారు
}
system-hide-title = { $count ->
    [one] ఈ సిస్టమ్ మెసేజ్‌ను దాచాలా?
   *[other] ఈ { $count } సిస్టమ్ మెసేజ్‌లను దాచాలా?
}
system-hide-text = { $count ->
    [one] ఈ సిస్టమ్ మెసేజ్ కమ్యూనిటీలో ఎవరికీ ఇక కనిపించదు. దీన్ని వెనక్కి తీసుకోలేరు.
   *[other] ఈ సిస్టమ్ మెసేజ్‌లు కమ్యూనిటీలో ఎవరికీ ఇక కనిపించవు. దీన్ని వెనక్కి తీసుకోలేరు.
}
system-timer-set = <b>{ $name }</b> ఆటో-డిలీట్ టైమర్‌ను { $duration }కు సెట్ చేశారు
system-timer-off = <b>{ $name }</b> ఆటో-డిలీట్ టైమర్‌ను ఆఫ్ చేశారు
system-via-tip = { $name } ఆహ్వాన లింక్

compose-lock-blocked = మెసేజ్‌లు పంపడానికి అన్‌బ్లాక్ చేయండి
compose-lock-dissolved = ఈ కమ్యూనిటీని మూసేశారు.
compose-lock-no-permission = ఈ ఛానెల్‌లో మీరు మెసేజ్‌లు పంపలేరు
compose-lock-key-pending = ఇక్కడ పోస్ట్ చేయడానికి మీ కీ త్వరలో వస్తుంది
compose-lock-timed-out = మీరు { $until } వరకు టైమ్‌అవుట్‌లో ఉన్నారు

chat-end-blocked = బ్లాక్‌లో ఉన్నారు: వారి నుండి మీకు కొత్త మెసేజ్‌లు రావు
chat-end-dissolved = ఓనర్ ఈ కమ్యూనిటీని మూసేశారు.
chat-end-dissolved-named = ఓనర్ { $name }ను మూసేశారు.

wallpaper-remove-title = వాల్‌పేపర్ తొలగించాలా?
wallpaper-remove-text = వాల్‌పేపర్ తొలగిపోయి డిఫాల్ట్ థీమ్ వస్తుంది. ఈ మార్పు అవతలి వారికి, మీ ఇతర డివైజ్‌లకు కూడా సింక్ అవుతుంది.
wallpaper-uploading = అప్‌లోడ్ అవుతోంది…
wallpaper-uploading-percent = అప్‌లోడ్ అవుతోంది… { $percent }%

block-user-title = యూజర్‌ను బ్లాక్ చేయండి
block-user-text = ఈ యూజర్‌ను బ్లాక్ చేయాలా? వారి నుండి ఇక డైరెక్ట్ మెసేజ్‌లు రావు.

chat-notify-failed = నోటిఫికేషన్ సెట్టింగ్‌లు
chat-mute-failed = మ్యూట్

unread-jump-syncing = సింక్ అవుతోంది…
unread-jump-syncing-percent = సింక్ అవుతోంది… { $percent }%
unread-jump-unreachable = చదవని మొదటి మెసేజ్‌కు వెళ్లలేకపోయాం.

emoji-unavailable-title = ఎమోజీ అందుబాటులో లేదు
emoji-unavailable-text = ఈ ఎమోజీని లోడ్ చేయలేకపోయాం (హోస్ట్ ఆఫ్‌లైన్‌లో ఉండవచ్చు, లేదా ఫైల్‌ను తొలగించి ఉండవచ్చు).
emoji-unavailable-why = ఈ ఎమోజీని లోడ్ చేయలేకపోయాం ({ $why }).

block-user-done = యూజర్‌ను బ్లాక్ చేశారు
unblock-user-done = యూజర్‌ను అన్‌బ్లాక్ చేశారు
unblock-user-title = యూజర్‌ను అన్‌బ్లాక్ చేయండి
unblock-user-text = { $name }ను అన్‌బ్లాక్ చేయాలా?
request-accept-failed = ఒప్పుకోలేకపోయాం
wallpaper-remove-failed = వాల్‌పేపర్ తొలగించలేదు
self-destruct-share-failed = ఆటో-డిలీట్ టైమర్ మారలేదు
self-destruct-unshared = { $name } తాజా మెసేజ్‌కు ఆటో-డిలీట్ లేదు. వారి యాప్ ఈ టైమర్‌ను ఇంకా షేర్ చేయకపోవచ్చు.
wallpaper-processing = ఇమేజ్‌ను ప్రాసెస్ చేస్తోంది...
wallpaper-bad-image = ఆ ఇమేజ్‌ను వాడలేకపోయాం
wallpaper-edit-mode = ఎడిట్ మోడ్ ఆన్‌లో ఉంది.
wallpaper-static-title = కదలని వాల్‌పేపర్‌లు మాత్రమే
wallpaper-static-text = Vector వాల్‌పేపర్‌లు కదలవు. అందుకే మీ ఇమేజ్‌లోని మొదటి ఫ్రేమ్‌ను తీసుకున్నాం.
wallpaper-hidden-title = బ్యాక్‌గ్రౌండ్ వాల్‌పేపర్
wallpaper-hidden-text = మీ వాల్‌పేపర్ సెట్ అయింది. అది కనిపించాలంటే <b>సెట్టింగ్‌లు → డిస్‌ప్లే → బ్యాక్‌గ్రౌండ్ వాల్‌పేపర్</b>ను ఆన్ చేయండి.
wallpaper-not-sent = వాల్‌పేపర్ పంపలేదు

chat-notes = నోట్స్
chat-notes-subtitle = మీ కోసం మీరే రాసుకునే ఎన్‌క్రిప్టెడ్ నోట్స్
chat-call = కాల్
chat-options = చాట్ ఆప్షన్‌లు
chat-menu-self-destruct = ఆటో-డిలీట్ టైమర్
chat-menu-auto-translate = ఆటో ట్రాన్స్‌లేట్
chat-menu-edit-channel = ఛానెల్‌ను ఎడిట్ చేయండి
chat-menu-wallpaper-change = వాల్‌పేపర్ మార్చండి
chat-menu-wallpaper-remove = వాల్‌పేపర్ తొలగించండి

self-destruct-permanent = ఎప్పటికీ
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

chat-timeline = మెసేజ్‌లు
day-divider = <b>{ $day }</b>, { $time }
history-loading = పాత మెసేజ్‌లు లోడ్ అవుతున్నాయి…
history-failed = పాత మెసేజ్‌లను లోడ్ చేయలేకపోయాం
history-retry = మళ్లీ ప్రయత్నించండి
chat-unread-divider = కొత్త
chat-start-channel-title = #{ $name }కు స్వాగతం
chat-start-channel = ఛానెల్ ఇక్కడే మొదలైంది.
chat-start-channel-alone = ఛానెల్ ఇక్కడే మొదలైంది, హాయ్ చెప్పండి! 👋
chat-start-limited = మీ చాట్ ఇక్కడే మొదలైంది.
chat-start-notes = మీ నోట్స్ ఇక్కడే మొదలయ్యాయి.
chat-start-dm = మీ సంభాషణ ఇక్కడే మొదలైంది.
unread-jump-lots = చదవని మెసేజ్‌లు చాలా ఉన్నాయి. ఇంకా లోడ్ చేయాలా?
unread-jump-count = { NUMBER($count) }+ కొత్త మెసేజ్‌లు

request-title = మెసేజ్ రిక్వెస్ట్
request-load-pictures = ఫోటోలు, వీడియోలు, ప్రొఫైల్ చూడాలంటే ఒప్పుకోండి
request-load = ఫోటోలు, వీడియోలు చూడాలంటే ఒప్పుకోండి
request-block = బ్లాక్ చేయండి
request-accept = ఒప్పుకోండి
emoji-why-cancelled = రద్దు అయింది
emoji-why-not-found = దొరకలేదు
emoji-why-invalid = ఇమేజ్ సరైనది కాదు
emoji-why-too-large = ఇమేజ్ చాలా పెద్దది
emoji-why-no-cache = క్యాష్ ఫోల్డర్ లేదు
emoji-why-bad-url = ఎమోజీ URL సరైనది కాదు
emoji-why-integrity = ఇమేజ్ పాడైంది లేదా మారిపోయింది
wallpaper-blur = బ్లర్
wallpaper-brightness = బ్రైట్‌నెస్

react-by-1 = { $a } రియాక్ట్ అయ్యారు
react-by-2 = { $a }, { $b } రియాక్ట్ అయ్యారు
react-by-3 = { $a }, { $b }, { $c } రియాక్ట్ అయ్యారు
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c }, మరో { $count } మంది రియాక్ట్ అయ్యారు
   *[other] { $a }, { $b }, { $c }, మరో { $count } మంది రియాక్ట్ అయ్యారు
}
react-details = వివరాల కోసం రైట్-క్లిక్ చేయండి

jump-present = తాజా మెసేజ్‌కు వెళ్లండి
jump-new = { $count ->
    [one] { $count } కొత్త మెసేజ్
   *[other] { $count } కొత్త మెసేజ్‌లు
}
jump-new-many = 99+ కొత్త మెసేజ్‌లు
share-choose-chat = ఫార్వర్డ్ చేయడానికి చాట్‌ను ఎంచుకోండి
