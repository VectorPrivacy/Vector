### te: machine-drafted, awaiting review by native speakers.

routing-standard = ప్రామాణికం
routing-in-use = వాడుకలో ఉంది
routing-choose = Vector ఎలా కనెక్ట్ అవ్వాలో ఎంచుకోండి.
routing-missing = ఈ బిల్డ్‌లో { $network } లేదు.
routing-direct-note = రిలేలు మరియు సర్వర్లకు నేరుగా కనెక్ట్ అవుతుంది.
routing-connected = కనెక్ట్ అయింది.
routing-bootstrapping-at = బూట్‌స్ట్రాప్ అవుతోంది { $percent }%…
routing-bootstrapping = బూట్‌స్ట్రాప్ అవుతోంది…
routing-failed = ప్రారంభించడం విఫలమైంది.
routing-starting = ప్రారంభమవుతోంది…
routing-connected-inside = I2P లోపల మాత్రమే కనెక్ట్ అయింది.
routing-finding-router = మీ రౌటర్ కోసం వెతుకుతోంది…
routing-building-tunnels = టన్నెల్‌లను నిర్మిస్తోంది…
routing-not-in-use = వాడుకలో లేదు.
routing-held-call = నెట్‌వర్క్‌లను మార్చడానికి కాల్‌ను ముగించండి.
routing-held-tor = Tor కనెక్ట్ అవడం పూర్తయ్యే వరకు వేచి ఉండండి.
routing-retrying-in = { $seconds } సెకన్లలో మళ్లీ ప్రయత్నిస్తుంది.
routing-retry-now = ఇప్పుడే మళ్లీ ప్రయత్నించండి
routing-retry = మళ్లీ ప్రయత్నించండి
routing-choose-title = నెట్‌వర్క్‌ను ఎంచుకోండి
routing-tor-title = ట్రాఫిక్‌ను Tor ద్వారా పంపండి
routing-direct-title = డైరెక్ట్ కనెక్షన్
routing-route-through = ట్రాఫిక్‌ను { $network } ద్వారా పంపండి
routing-spoken-connected = { $network } కనెక్ట్ అయింది.
routing-spoken-failed = { $network } ప్రారంభించడం విఫలమైంది.
routing-spoken-connecting = { $network } కనెక్ట్ అవుతోంది.
routing-visit-tor = torproject.org సందర్శించండి
routing-use = { $network } ఉపయోగించండి

## Tor

routing-tor-external = నడుస్తున్న Torను ఉపయోగించండి
routing-save = సేవ్ చేయండి
routing-find = కనుగొను
routing-port = పోర్ట్
routing-found-tor-browser = పోర్ట్ { $port }లో Tor Browser కనుగొనబడింది.
routing-found-tor = పోర్ట్ { $port }లో Tor కనుగొనబడింది.
routing-no-tor = Tor కనుగొనబడలేదు. Tor Browser తెరవండి లేదా tor ప్రారంభించండి.
routing-bridges = బ్రిడ్జ్‌లను ఉపయోగించండి
routing-multi-circuit = బహుళ సర్క్యూట్
routing-bridges-none = బ్రిడ్జ్‌లు ఏవీ కాన్ఫిగర్ చేయలేదు.
routing-bridges-count = { $count ->
    [one] { $count } బ్రిడ్జ్ కాన్ఫిగర్ చేయబడింది
   *[other] { $count } బ్రిడ్జ్‌లు కాన్ఫిగర్ చేయబడ్డాయి
}
routing-obfs4-missing = obfs4 బ్రిడ్జ్‌లకు obfs4proxy ఇన్‌స్టాల్ చేసి ఉండాలి. అది అందుబాటులోకి వచ్చే వరకు సేవ్ చేయడం విఫలమవుతుంది.
routing-bridges-hint = ప్రతి లైన్‌కు ఒక బ్రిడ్జ్. obfs4 సిఫార్సు చేయబడింది (DPIని దాటుతుంది). ప్రైవేట్ బ్రిడ్జ్‌లకు సాధారణ IP:పోర్ట్ ఫింగర్‌ప్రింట్ కూడా పనిచేస్తుంది.
routing-bridges-get = bridges.torproject.org లో బ్రిడ్జ్‌లను పొందండి.
routing-apply-reconnect = వర్తింపజేసి తిరిగి కనెక్ట్ చేయండి
routing-circuit-new-tip = కొత్త సర్క్యూట్‌ను నిర్మించండి
routing-circuit-new = కొత్తది
routing-circuits = సర్క్యూట్‌లు
routing-circuit-active = క్రియాశీల సర్క్యూట్
routing-circuits-external = ఆ Tor సర్క్యూట్‌లను నిర్మిస్తుంది. కొత్తది ప్రతి సర్వర్‌కు కొత్త సర్క్యూట్‌ను ఇస్తుంది.
routing-circuits-active = { $count ->
    [one] క్రియాశీల సర్క్యూట్
   *[other] క్రియాశీల సర్క్యూట్‌లు
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } హోస్ట్‌లో. ప్రతిదాని సర్క్యూట్ దాని సమాచారంలో ఉంటుంది.
   *[other] { $hosts } రిలేలు మరియు సర్వర్లలో. ప్రతిదాని సర్క్యూట్ దాని సమాచారంలో ఉంటుంది.
}
routing-circuit-building = సర్క్యూట్‌ను నిర్మిస్తోంది…
routing-circuit-failed = విఫలమైంది: { $error }
routing-circuit-none = క్రియాశీల సర్క్యూట్ లేదు.
routing-hop-guard = గార్డ్
routing-hop-middle = మిడిల్
routing-hop-exit = ఎగ్జిట్
routing-hop-onion = ఒనియన్
routing-hop-rendezvous = రెండెజ్వూ
routing-hop-bridge = { $position } · బ్రిడ్జ్

## I2P

routing-connection = కనెక్షన్
routing-test = పరీక్షించండి
routing-router = రౌటర్
routing-signs-in-as = { $user } గా సైన్ ఇన్ అవుతుంది.
routing-remove = తొలగించండి
routing-sam-password = SAM పాస్‌వర్డ్
routing-username = వినియోగదారు పేరు
routing-password = పాస్‌వర్డ్
routing-add-sam-password = SAM పాస్‌వర్డ్‌ను జోడించండి
routing-address = చిరునామా
routing-address-account = మీ రిలేలు
routing-address-shared = ఇతర సర్వర్లు
routing-new-address = కొత్త చిరునామా
routing-renew = పునరుద్ధరించండి
routing-i2p-only = I2P-మాత్రమే
routing-stranded = మీ రిలేలలో ఏవీ I2Pలో లేవు.
routing-open-network = ఓపెన్ నెట్‌వర్క్
routing-only-note = I2P సర్వర్లు మరియు మీరు జోడించిన I2P చిరునామాలు మాత్రమే.
routing-outproxies = ఔట్‌ప్రాక్సీలు
routing-reset = రీసెట్ చేయండి
routing-move-up = పైకి జరపండి
routing-move-down = క్రిందికి జరపండి
routing-stale = చివరిగా తెలిసినది. I2P కనెక్ట్ కాలేదు.
routing-on = ఆన్
routing-off = ఆఫ్
routing-name = పేరు
routing-add-outproxy = ఔట్‌ప్రాక్సీని జోడించండి
routing-outproxies-max = మీరు గరిష్ఠంగా { $count } ఔట్‌ప్రాక్సీలను జోడించవచ్చు.
routing-foot = SAM ఆన్ చేసిన i2pd లేదా Java I2Pతో పనిచేస్తుంది.
routing-health-untried = ప్రయత్నించలేదు
routing-health-resting = { $minutes } నిమిషాలు విశ్రాంతి
routing-health-failing = విఫలమవుతోంది
routing-health-ok = సరే
routing-health-ok-except = సరే, పోర్ట్ { $ports } కాదు
routing-health-refuses = పోర్ట్ { $ports }ను తిరస్కరిస్తుంది
routing-health-unreached = ఇంకా చేరుకోలేదు

## The line over the chat list while the network holds traffic back.

routing-notice-router-unreachable = I2P రౌటర్ స్పందించడం లేదు.
routing-notice-sam-refused = ఆ పోర్ట్ I2P రౌటర్ కాదు.
routing-notice-sam-too-old = I2P రౌటర్ Vectorకు మరీ పాతది.
routing-notice-sam-auth-required = I2P రౌటర్ పాస్‌వర్డ్ అడుగుతోంది.
routing-notice-sam-auth-failed = I2P రౌటర్ పాస్‌వర్డ్‌ను తిరస్కరించింది.
routing-notice-session-failed = I2P రౌటర్ సెషన్‌ను తెరవలేకపోయింది.
routing-notice-session-lost = I2Pకి తిరిగి కనెక్ట్ అవుతోంది.
routing-notice-tor-failed = Tor కనెక్ట్ కాలేకపోయింది.
routing-notice-not-starting = { $network } ప్రారంభం కావడం లేదు.
routing-notice-unnamed-not-starting = నెట్‌వర్క్ ప్రారంభం కావడం లేదు.
routing-notice-stranded = I2P-మాత్రమే ఆన్‌లో ఉంది, మీ రిలేలలో ఏవీ I2Pలో లేవు.
routing-notice-no-outproxy = ప్రస్తుతం ఏ ఔట్‌ప్రాక్సీ అందుబాటులో లేదు.

## Routing's popups, toasts and notes

routing-new-address-toast = కొత్త I2P చిరునామా వాడుకలో ఉంది.
routing-port-auto = ఆటో
routing-i2p-only-ask = I2P-మాత్రమేను ఆన్ చేయాలా?
routing-i2p-only-ask-text = మీ రిలేలలో ఏవీ I2Pలో లేవు. అయినా I2P-మాత్రమేను ఆన్ చేయాలా?
routing-i2p-only-ask-confirm = ఆన్ చేయండి
routing-outproxy-remove-ask = { $name }-ను తొలగించాలా?
routing-outproxy-remove-text = Vector ఈ ఔట్‌ప్రాక్సీని ఉపయోగించడం ఆపేస్తుంది.
routing-outproxies-reset-ask = అంతర్నిర్మిత ఔట్‌ప్రాక్సీలను ఉపయోగించాలా?
routing-outproxies-reset-own = మీ సొంత ఔట్‌ప్రాక్సీలు తొలగించబడతాయి.
routing-outproxies-reset-order = అంతర్నిర్మిత క్రమం తిరిగి వస్తుంది.
routing-address-copied = చిరునామా కాపీ చేయబడింది
routing-no-router = పోర్ట్ { $port }లో ఏ I2P రౌటర్ స్పందించలేదు.
routing-switch-i2p-ask = I2Pకి మారాలా?
routing-switch-i2p-text = { $reason } అయినా మారాలా?
routing-switch = మారు
routing-keep-realtime-ask = మీ మినీ యాప్ సెషన్‌ను ఉంచాలా?
routing-keep-realtime-text = ఇది { $network } బయట నేరుగా కనెక్ట్ అవుతుంది.
routing-keep-realtime-end = అన్నింటినీ { $network }-లోనే ఉంచడానికి దాన్ని ముగించండి.
routing-keep = ఉంచండి
routing-end = ముగించండి
routing-bridges-add-apply = బ్రిడ్జ్ లైన్‌లను జోడించి, ఆపై వర్తింపజేయండి.
routing-bridges-add-save = బ్రిడ్జ్ లైన్‌లను జోడించి, ఆపై సేవ్ చేయండి.
routing-bridges-enabling = బ్రిడ్జ్‌లను ప్రారంభిస్తోంది, తిరిగి కనెక్ట్ అవుతోంది…
routing-bridges-disabling = బ్రిడ్జ్‌లను నిలిపివేస్తోంది, తిరిగి కనెక్ట్ అవుతోంది…
routing-bridges-applying = వర్తింపజేసి తిరిగి కనెక్ట్ అవుతోంది…
routing-bridges-saving = సేవ్ చేస్తోంది…
routing-bridges-enabled = బ్రిడ్జ్‌లు ప్రారంభించబడ్డాయి. Tor తిరిగి కనెక్ట్ అయింది.
routing-bridges-disabled = బ్రిడ్జ్‌లు నిలిపివేయబడ్డాయి. Tor నేరుగా తిరిగి కనెక్ట్ అయింది.
routing-bridges-on = బ్రిడ్జ్‌లు ఆన్‌లో ఉన్నాయి. Tor వాటి ద్వారా కనెక్ట్ అవుతుంది.
routing-bridges-off = బ్రిడ్జ్‌లు ఆఫ్‌లో ఉన్నాయి. Tor నేరుగా కనెక్ట్ అవుతుంది.
routing-bridges-saved = బ్రిడ్జ్‌లు సేవ్ చేయబడ్డాయి. Tor వాటిని ఉపయోగిస్తుంది.
routing-bridges-applied = బ్రిడ్జ్‌లు వర్తింపజేయబడ్డాయి. Tor తిరిగి కనెక్ట్ అయింది.
routing-port-range = 1 నుండి 65535 మధ్య పోర్ట్‌ను నమోదు చేయండి.

## Why a network change was refused

routing-pref-not-loaded = నెట్‌వర్క్ ప్రాధాన్యత లోడ్ కాలేదు.
routing-change-before-login = నెట్‌వర్క్‌ను సైన్ ఇన్ చేసే ముందు ఇక్కడ మాత్రమే మార్చగలరు.
routing-finish-signer = ముందుగా సైనర్ కనెక్షన్‌ను పూర్తి చేయండి లేదా రద్దు చేయండి.
routing-end-call = నెట్‌వర్క్‌లను మార్చడానికి కాల్‌ను ముగించండి.
routing-save-failed = నెట్‌వర్క్ ఎంపికను సేవ్ చేయలేకపోయాము. Vector రీస్టార్ట్ అయ్యే వరకు ఇది వర్తిస్తుంది.
routing-alias-needs-network = ఈ చిరునామాను తనిఖీ చేయడానికి Tor లేదా I2P ఉపయోగించండి.
routing-alias-own-relays = Vector వీటిని మీ సొంత రిలేల కోసం మాత్రమే వెతుకుతుంది.
routing-tor-before-login = Torను సైన్ ఇన్ చేసే ముందు ఇక్కడ మాత్రమే మార్చగలరు.
routing-circuit-timeout = సర్క్యూట్‌ను నిర్మించడం/చదవడం సమయం మించిపోయింది (20 సె)
