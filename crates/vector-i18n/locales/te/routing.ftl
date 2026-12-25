### te: machine-drafted, awaiting review by native speakers.

routing-standard = మామూలుగా
routing-in-use = వాడుతున్నారు
routing-choose = Vector ఎలా కనెక్ట్ అవ్వాలో ఎంచుకోండి.
routing-missing = ఈ బిల్డ్‌లో { $network } లేదు.
routing-direct-note = రిలేలకు, సర్వర్లకు డైరెక్ట్‌గా కనెక్ట్ అవుతుంది.
routing-connected = కనెక్ట్ అయింది.
routing-bootstrapping-at = సిద్ధమవుతోంది { $percent }%…
routing-bootstrapping = సిద్ధమవుతోంది…
routing-failed = స్టార్ట్ కాలేదు.
routing-starting = స్టార్ట్ అవుతోంది…
routing-connected-inside = I2P లోపల మాత్రమే కనెక్ట్ అయి ఉంది.
routing-finding-router = మీ రూటర్ కోసం వెతుకుతోంది…
routing-building-tunnels = టన్నెల్స్ తయారవుతున్నాయి…
routing-not-in-use = వాడటం లేదు.
routing-held-call = నెట్‌వర్క్ మార్చాలంటే కాల్ కట్ చేయండి.
routing-held-tor = Tor పూర్తిగా కనెక్ట్ అయ్యే వరకు ఆగండి.
routing-retrying-in = { $seconds } సెకన్లలో మళ్లీ ప్రయత్నిస్తుంది.
routing-retry-now = ఇప్పుడే మళ్లీ ప్రయత్నించండి
routing-retry = మళ్లీ ప్రయత్నించండి
routing-choose-title = నెట్‌వర్క్‌ను ఎంచుకోండి
routing-tor-title = ట్రాఫిక్‌ను Tor ద్వారా పంపండి
routing-direct-title = డైరెక్ట్ కనెక్షన్
routing-route-through = ట్రాఫిక్‌ను { $network } ద్వారా పంపండి
routing-spoken-connected = { $network } కనెక్ట్ అయింది.
routing-spoken-failed = { $network } స్టార్ట్ కాలేదు.
routing-spoken-connecting = { $network } కనెక్ట్ అవుతోంది.
routing-visit-tor = torproject.org చూడండి
routing-use = { $network } వాడండి

## Tor

routing-tor-external = ఇప్పటికే రన్ అవుతున్న Torను వాడండి
routing-save = సేవ్ చేయండి
routing-find = వెతకండి
routing-port = పోర్ట్
routing-found-tor-browser = పోర్ట్ { $port }లో Tor Browser దొరికింది.
routing-found-tor = పోర్ట్ { $port }లో Tor దొరికింది.
routing-no-tor = Tor దొరకలేదు. Tor Browser తెరవండి లేదా torను స్టార్ట్ చేయండి.
routing-bridges = బ్రిడ్జ్‌లను వాడండి
routing-multi-circuit = ఒక్కో సర్వర్‌కు వేరే సర్క్యూట్
routing-bridges-none = బ్రిడ్జ్‌లు ఏవీ పెట్టలేదు.
routing-bridges-count = { $count ->
    [one] { $count } బ్రిడ్జ్ పెట్టారు
   *[other] { $count } బ్రిడ్జ్‌లు పెట్టారు
}
routing-obfs4-missing = obfs4 బ్రిడ్జ్‌ల కోసం obfs4proxy ఇన్‌స్టాల్ అయి ఉండాలి. అది లేకపోతే సేవ్ అవ్వదు.
routing-bridges-hint = లైన్‌కు ఒక బ్రిడ్జ్. obfs4 మంచిది (DPI కంట పడదు). ప్రైవేట్ బ్రిడ్జ్‌లకు మామూలు IP:పోర్ట్ ఫింగర్‌ప్రింట్ కూడా పనిచేస్తుంది.
routing-bridges-get = బ్రిడ్జ్‌లు bridges.torproject.orgలో దొరుకుతాయి.
routing-apply-reconnect = అమలు చేసి మళ్లీ కనెక్ట్ చేయండి
routing-circuit-new-tip = కొత్త సర్క్యూట్ తయారు చేయండి
routing-circuit-new = కొత్తది
routing-circuits = సర్క్యూట్‌లు
routing-circuit-active = యాక్టివ్ సర్క్యూట్
routing-circuits-external = సర్క్యూట్‌లను ఆ Tor తయారు చేస్తుంది. “కొత్తది” నొక్కితే ప్రతి సర్వర్‌కు కొత్త సర్క్యూట్ వస్తుంది.
routing-circuits-active = { $count ->
    [one] యాక్టివ్ సర్క్యూట్
   *[other] యాక్టివ్ సర్క్యూట్‌లు
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } హోస్ట్‌కు. ఏ సర్క్యూట్ అనేది దాని వివరాల్లో ఉంటుంది.
   *[other] { $hosts } రిలేలు, సర్వర్లకు. దేనికి ఏ సర్క్యూట్ అనేది దాని వివరాల్లో ఉంటుంది.
}
routing-circuit-building = సర్క్యూట్ తయారవుతోంది…
routing-circuit-failed = కుదరలేదు: { $error }
routing-circuit-none = యాక్టివ్ సర్క్యూట్ లేదు.
routing-hop-guard = గార్డ్
routing-hop-middle = మిడిల్
routing-hop-exit = ఎగ్జిట్
routing-hop-onion = ఆనియన్
routing-hop-rendezvous = కలిసే చోటు
routing-hop-bridge = { $position } · బ్రిడ్జ్

## I2P

routing-connection = కనెక్షన్
routing-test = పరీక్షించండి
routing-router = రూటర్
routing-signs-in-as = { $user } పేరుతో సైన్ ఇన్ అవుతుంది.
routing-remove = తీసేయండి
routing-sam-password = SAM పాస్‌వర్డ్
routing-username = యూజర్‌నేమ్
routing-password = పాస్‌వర్డ్
routing-add-sam-password = SAM పాస్‌వర్డ్‌ను జోడించండి
routing-address = అడ్రస్
routing-address-account = మీ రిలేలు
routing-address-shared = ఇతర సర్వర్లు
routing-new-address = కొత్త అడ్రస్
routing-renew = కొత్తది తీసుకోండి
routing-i2p-only = I2P మాత్రమే
routing-stranded = మీ రిలేలలో ఒక్కటి కూడా I2Pలో లేదు.
routing-open-network = నెట్‌వర్క్ తెరవండి
routing-only-note = I2P సర్వర్లు, మీరు జోడించిన I2P అడ్రస్‌లు మాత్రమే.
routing-outproxies = అవుట్‌ప్రాక్సీలు
routing-reset = రీసెట్ చేయండి
routing-move-up = పైకి జరపండి
routing-move-down = కిందికి జరపండి
routing-stale = చివరిసారి తెలిసినది. I2P ఇప్పుడు కనెక్ట్ అయి లేదు.
routing-on = ఆన్
routing-off = ఆఫ్
routing-name = పేరు
routing-add-outproxy = అవుట్‌ప్రాక్సీని జోడించండి
routing-outproxies-max = { $count } అవుట్‌ప్రాక్సీల వరకే జోడించగలరు.
routing-foot = SAM ఆన్‌లో ఉన్న i2pd లేదా Java I2Pతో పనిచేస్తుంది.
routing-health-untried = ఇంకా ప్రయత్నించలేదు
routing-health-resting = { $minutes } నిమిషాలు ఆపి ఉంచాం
routing-health-failing = పనిచేయడం లేదు
routing-health-ok = పనిచేస్తోంది
routing-health-ok-except = పనిచేస్తోంది, పోర్ట్ { $ports } తప్ప
routing-health-refuses = పోర్ట్ { $ports }ను ఒప్పుకోదు
routing-health-unreached = ఇంకా కనెక్ట్ కాలేదు

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P రూటర్ స్పందించడం లేదు.
routing-notice-sam-refused = ఆ పోర్ట్ I2P రూటర్ కాదు.
routing-notice-sam-too-old = Vectorకు ఈ I2P రూటర్ చాలా పాతది.
routing-notice-sam-auth-required = I2P రూటర్ పాస్‌వర్డ్ అడుగుతోంది.
routing-notice-sam-auth-failed = I2P రూటర్ పాస్‌వర్డ్‌ను ఒప్పుకోలేదు.
routing-notice-session-failed = I2P రూటర్ సెషన్‌ను మొదలుపెట్టలేకపోయింది.
routing-notice-session-lost = I2Pకి మళ్లీ కనెక్ట్ అవుతోంది.
routing-notice-tor-failed = Tor కనెక్ట్ కాలేకపోయింది.
routing-notice-not-starting = { $network } స్టార్ట్ కావడం లేదు.
routing-notice-unnamed-not-starting = నెట్‌వర్క్ స్టార్ట్ కావడం లేదు.
routing-notice-stranded = “I2P మాత్రమే” ఆన్‌లో ఉంది, కానీ మీ రిలేలలో ఒక్కటి కూడా I2Pలో లేదు.
routing-notice-no-outproxy = ప్రస్తుతం ఏ అవుట్‌ప్రాక్సీ అందుబాటులో లేదు.

## Routing's popups, toasts and notes

routing-new-address-toast = కొత్త I2P అడ్రస్ వాడుతోంది.
routing-port-auto = ఆటోమేటిక్
routing-i2p-only-ask = “I2P మాత్రమే”ను ఆన్ చేయాలా?
routing-i2p-only-ask-text = మీ రిలేలలో ఒక్కటి కూడా I2Pలో లేదు. అయినా “I2P మాత్రమే” ఆన్ చేయాలా?
routing-i2p-only-ask-confirm = ఆన్ చేయండి
routing-outproxy-remove-ask = { $name }ను తీసేయాలా?
routing-outproxy-remove-text = Vector ఇక ఈ అవుట్‌ప్రాక్సీని వాడదు.
routing-outproxies-reset-ask = Vectorలో ముందే ఉన్న అవుట్‌ప్రాక్సీలను వాడాలా?
routing-outproxies-reset-own = మీ సొంత అవుట్‌ప్రాక్సీలు తొలగిపోతాయి.
routing-outproxies-reset-order = ముందున్న వరుస తిరిగి వస్తుంది.
routing-address-copied = అడ్రస్ కాపీ అయింది
routing-no-router = పోర్ట్ { $port }లో ఏ I2P రూటర్ స్పందించలేదు.
routing-switch-i2p-ask = I2Pకి మారాలా?
routing-switch-i2p-text = { $reason } అయినా మారాలా?
routing-switch = మార్చండి
routing-keep-realtime-ask = మీ మినీ యాప్ సెషన్‌ను కొనసాగించాలా?
routing-keep-realtime-text = ఇది { $network } బయట, డైరెక్ట్‌గా కనెక్ట్ అవుతుంది.
routing-keep-realtime-end = అంతా { $network }లోనే ఉండాలంటే దీన్ని ముగించండి.
routing-keep = కొనసాగించండి
routing-end = ముగించండి
routing-bridges-add-apply = బ్రిడ్జ్ లైన్‌లు జోడించి, తర్వాత అమలు చేయండి.
routing-bridges-add-save = బ్రిడ్జ్ లైన్‌లు జోడించి, తర్వాత సేవ్ చేయండి.
routing-bridges-enabling = బ్రిడ్జ్‌లు ఆన్ అవుతున్నాయి, మళ్లీ కనెక్ట్ అవుతోంది…
routing-bridges-disabling = బ్రిడ్జ్‌లు ఆఫ్ అవుతున్నాయి, మళ్లీ కనెక్ట్ అవుతోంది…
routing-bridges-applying = అమలు చేసి మళ్లీ కనెక్ట్ అవుతోంది…
routing-bridges-saving = సేవ్ చేస్తోంది…
routing-bridges-enabled = బ్రిడ్జ్‌లు ఆన్ అయ్యాయి. Tor మళ్లీ కనెక్ట్ అయింది.
routing-bridges-disabled = బ్రిడ్జ్‌లు ఆఫ్ అయ్యాయి. Tor మళ్లీ డైరెక్ట్‌గా కనెక్ట్ అయింది.
routing-bridges-on = బ్రిడ్జ్‌లు ఆన్‌లో ఉన్నాయి. Tor వాటి ద్వారా కనెక్ట్ అవుతుంది.
routing-bridges-off = బ్రిడ్జ్‌లు ఆఫ్‌లో ఉన్నాయి. Tor డైరెక్ట్‌గా కనెక్ట్ అవుతుంది.
routing-bridges-saved = బ్రిడ్జ్‌లు సేవ్ అయ్యాయి. Tor వాటిని వాడుతుంది.
routing-bridges-applied = బ్రిడ్జ్‌లు అమలయ్యాయి. Tor మళ్లీ కనెక్ట్ అయింది.
routing-port-range = 1 నుండి 65535 వరకు ఏదైనా పోర్ట్ టైప్ చేయండి.

## Why a network change was refused

routing-pref-not-loaded = మీ నెట్‌వర్క్ సెట్టింగ్ ఇంకా లోడ్ కాలేదు.
routing-change-before-login = ఇక్కడ నెట్‌వర్క్‌ను సైన్ ఇన్ చేసే ముందే మార్చగలరు.
routing-finish-signer = ముందు సైనర్ కనెక్షన్‌ను పూర్తి చేయండి లేదా రద్దు చేయండి.
routing-end-call = నెట్‌వర్క్ మార్చాలంటే కాల్ కట్ చేయండి.
routing-save-failed = నెట్‌వర్క్ ఎంపికను సేవ్ చేయలేకపోయాం. Vectorను మళ్లీ స్టార్ట్ చేసే వరకే ఇది పనిచేస్తుంది.
routing-alias-needs-network = ఈ అడ్రస్‌ను తనిఖీ చేయడానికి Tor లేదా I2P వాడండి.
routing-alias-own-relays = Vector మీ సొంత రిలేల కోసమే వీటిని వెతుకుతుంది.
routing-tor-before-login = ఇక్కడ Torను సైన్ ఇన్ చేసే ముందే మార్చగలరు.
routing-circuit-timeout = సర్క్యూట్ తయారు కావడానికి చాలా సమయం పట్టింది (20 సె)
