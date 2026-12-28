### te: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = అప్‌లోడ్ ఆగిపోయింది: { $server } { $seconds } సెకన్లుగా ఏమీ తీసుకోలేదు ({ $total } బైట్లలో { $sent } వెళ్లాయి)
core-upload-stalled-received-all-bytes = అప్‌లోడ్ ఆగిపోయింది: { $server }కు మొత్తం { $total } బైట్లు చేరాయి, కానీ { $seconds } సెకన్లలో ఏ జవాబూ రాలేదు
core-upload-request-failed = అప్‌లోడ్ రిక్వెస్ట్ కాలేదు: { $error }
core-upload-no-upload-attempts-were = అప్‌లోడ్ అసలు మొదలవ్వలేదు
core-upload-accepted-upload-but-blob = { $server } అప్‌లోడ్‌ను తీసుకుంది, కానీ ఫైల్ తిరిగి రావడం లేదు
core-upload-no-media-server-configured = మీడియా సర్వర్ ఏదీ పెట్టలేదు.
core-upload-accept-files = { $host } { $kind } ఫైళ్లను తీసుకోదు.
core-upload-refused-files-before = { $size } సైజు ఫైళ్లను { $host } ఇంతకుముందు తీసుకోలేదు.
core-upload-today-upload-allowance-used = { $host }లో ఈ రోజు { $limit } అప్‌లోడ్ లిమిట్ అయిపోయింది (ఇప్పటివరకు { $used } అప్‌లోడ్ అయింది). UTC అర్ధరాత్రికి మళ్లీ మొదలవుతుంది.
core-upload-today-s-upload-allowance-on-is = { $host }లో ఈ రోజు అప్‌లోడ్ లిమిట్ అయిపోయింది. UTC అర్ధరాత్రికి మళ్లీ మొదలవుతుంది.
core-upload-storage-full-delete-some = { $host }లో మీ స్టోరేజ్ నిండిపోయింది ({ $limit }లో { $used }). అక్కడ కొన్ని ఫైళ్లు డిలీట్ చేయండి, లేదా మరో సర్వర్ వాడండి.
core-upload-storage-full = { $host }లో మీ స్టోరేజ్ నిండిపోయింది.
core-upload-allows-files-up-account = { $host } మీ ఖాతా నుండి { $limit } వరకు ఉన్న ఫైళ్లనే తీసుకుంటుంది.
core-upload-accept-file-large = { $host } ఇంత పెద్ద ఫైల్‌ను తీసుకోదు.
core-upload-accept-kind-file = { $host } ఈ రకమైన ఫైల్‌ను తీసుకోదు.
core-upload-only-takes-uploads-from = { $host } తనకు తెలిసిన Vector ఖాతాల నుండే అప్‌లోడ్‌లు తీసుకుంటుంది. { $detail }
core-upload-rate-limiting-try-again = { $host } మిమ్మల్ని కాసేపు ఆపింది. { $seconds } సెకన్ల తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-is-rate-limiting-you-try-again = { $host } మిమ్మల్ని కాసేపు ఆపింది. కొద్దిసేపటి తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-out-space = { $host }లో స్థలం అయిపోయింది.
core-upload-blocked-file = { $host } ఈ ఫైల్‌ను బ్లాక్ చేసింది.
core-upload-vector-checking-time-relays = Vector మీ రిలేలతో సమయాన్ని సరిచూస్తోంది. కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-turn-decentralised-clock-settings = సెట్టింగ్‌లలో డీసెంట్రలైజ్డ్ క్లాక్‌ను ఆన్ చేయండి, లేదా ఈ డివైజ్ టైమ్ ఆటోమేటిక్‌గా అప్‌డేట్ అయ్యేలా పెట్టండి.
core-upload-rejected-upload-signature-timestamp = { $host } అప్‌లోడ్ సంతకంలోని సమయాన్ని ఒప్పుకోలేదు. ఈ డివైజ్ టైమ్ తప్పుగా ఉండవచ్చు.
core-upload-rejected-upload-authorization = { $host } అప్‌లోడ్ అనుమతిని తిరస్కరించింది ({ $detail }).
core-upload-hit-internal-error = { $host }లో ఏదో ఎర్రర్ వచ్చింది.
core-upload-refused-vector-upload-signature = { $host } Vector అప్‌లోడ్ సంతకాన్ని తిరస్కరించింది ({ $detail }).
core-upload-having-trouble-http = { $host }లో ఏదో సమస్య ఉంది (HTTP { $status }).
core-upload-request-failed-short = అప్‌లోడ్ రిక్వెస్ట్ కాలేదు
core-upload-cancelled = అప్‌లోడ్ రద్దు అయింది
core-upload-stalled = అప్‌లోడ్ ఆగిపోయింది
core-upload-stopped-accepting-file-mid = { $host } ఫైల్‌ను మధ్యలోనే తీసుకోవడం ఆపేసింది.
core-upload-could-not-reached = { $host }కు కనెక్ట్ కాలేకపోయాం.
core-upload-altered-file-instead-storing = { $host } ఫైల్‌ను ఉన్నది ఉన్నట్లు ఉంచకుండా మార్చేసింది.
core-upload-no-media-server-is-configured-add = మీడియా సర్వర్ ఏదీ పెట్టలేదు. సెట్టింగ్‌లు → నెట్‌వర్క్‌లో ఒకటి జోడించండి.
core-upload-no-media-server-accepted = ఏ మీడియా సర్వర్ ఫైల్‌ను తీసుకోలేదు:
core-upload-i2p-only-media-servers = “I2P మాత్రమే” ఆన్‌లో ఉంది, కాబట్టి మీ మీడియా సర్వర్లు ఆఫ్‌లో ఉన్నాయి.
core-upload-take-uploads-from-account = { $host } ఈ ఖాతా నుండి అప్‌లోడ్‌లను తీసుకోదు.
core-upload-allows-files-up = { $host } { $bytes } వరకు ఉన్న ఫైళ్లనే తీసుకుంటుంది.
core-upload-invalid-server-url = సర్వర్ URL సరైనది కాదు: { $error }
core-upload-clock-slow = ఈ డివైజ్ టైమ్ సుమారు { $span } వెనకపడిందని { $host } చెబుతోంది. { $hint }
core-upload-clock-fast = ఈ డివైజ్ టైమ్ సుమారు { $span } ముందుందని { $host } చెబుతోంది. { $hint }
core-span-seconds = { $count ->
    [one] { $count } సెకను
   *[other] { $count } సెకన్లు
}
core-span-minutes = { $count ->
    [one] { $count } నిమిషం
   *[other] { $count } నిమిషాలు
}
core-span-hours = { $count ->
    [one] { $count } గంట
   *[other] { $count } గంటలు
}
core-span-days = { $count ->
    [one] { $count } రోజు
   *[other] { $count } రోజులు
}

## Adding a media server.

core-media-server-url-cannot-empty = URL ఖాళీగా ఉండకూడదు
core-media-server-url-must-use-https = URL https:// లేదా http://తో మొదలవ్వాలి
core-media-server-url-must-include-host = URLలో హోస్ట్ ఉండాలి
core-media-server-invalid-url = URL సరైనది కాదు: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = ఈ మెసేజ్‌కు రియాక్షన్‌ల లిమిట్ అయిపోయింది
core-reaction-used-all-new-reactions = ఈ మెసేజ్‌కు మీరు ఇవ్వగలిగే కొత్త రియాక్షన్‌లన్నీ అయిపోయాయి

## One-to-one calls.

core-call-calls-not-available = కాల్స్ అందుబాటులో లేవు
core-call-voice-available-platform-yet = ఈ ప్లాట్‌ఫామ్‌లో వాయిస్ ఇంకా అందుబాటులో లేదు
core-call-not-available-platform = ఈ ప్లాట్‌ఫామ్‌లో అందుబాటులో లేదు
core-call-not-valid-npub = ఇది సరైన npub కాదు
core-call-leave-voice-channel-first = ముందు వాయిస్ ఛానెల్ నుండి బయటకు రండి
core-call-already-call = ఇప్పటికే కాల్‌లో ఉన్నారు
core-call-no-incoming-call-accept = ఎత్తడానికి కాల్ ఏదీ రావడం లేదు
core-call-no-call = కాల్ లేదు
core-call-they-cannot-receive-video = వారికి వీడియో రాదు
core-call-their-vector-cannot-play = వారి Vector మీ వీడియోను ప్లే చేయలేదు. కొత్త వెర్షన్ అయితే చేయగలదు.
core-call-screen-recording-off-vector = System Settingsలో Vectorకు స్క్రీన్ రికార్డింగ్ ఆఫ్‌లో ఉంది

## Voice channels in a community.

core-voice-not-call = ఈ కాల్‌లో లేరు
core-voice-unavailable = వాయిస్ అందుబాటులో లేదు: { $error }
core-voice-end-call-first = ముందు మీ కాల్‌ను ముగించండి
core-voice-channel = అది వాయిస్ ఛానెల్ కాదు
core-voice-channel-key-hasn-arrived = ఈ ఛానెల్ కీ ఇంకా రాలేదు
core-voice-connect-channel = మీరు ఈ ఛానెల్‌కు కనెక్ట్ కాలేరు
core-voice-share-video-channel = మీరు ఈ ఛానెల్‌లో వీడియోను షేర్ చేయలేరు
core-voice-not-in-that-call = ఆ కాల్‌లో లేరు
core-voice-moderator-muted-call = మోడరేటర్ ఈ కాల్‌లో మిమ్మల్ని మ్యూట్ చేశారు
core-voice-moderator-deafened-call = మోడరేటర్ ఈ కాల్‌లో మీకు సౌండ్ ఆఫ్ చేశారు
core-voice-video-ready-call-yet = ఈ కాల్‌లో వీడియో ఇంకా సిద్ధంగా లేదు
core-voice-they-share-video-here = వారు ఇక్కడ వీడియోను షేర్ చేయలేరు
core-voice-no-such-channel = అలాంటి ఛానెల్ లేదు

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = ఒకే మెసేజ్‌లో { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-window = విండోలో { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-trips = { $thresholds } దాటితే పట్టుకుంటుంది.
core-preset-list-matched-whole-words = లిస్ట్‌లో { $count ->
    [one] { $count } పదం ఉంది
   *[other] { $count } పదాలు ఉన్నాయి
}. * మధ్యలో పెడితే తప్ప పూర్తి పదం కలిస్తేనే పట్టుకుంటుంది.
core-preset-link-domains = లింక్ డొమైన్‌లు
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } డొమైన్
   *[other] { $count } డొమైన్‌లు
} బ్లాక్ అయ్యాయి, వాటి సబ్‌డొమైన్‌లతో సహా.
core-preset-same-message-repeated = ఒకే మెసేజ్ మళ్లీ మళ్లీ
core-preset-one-account-posting-same = ఒకే ఖాతా { $minutes ->
    [one] { $minutes } నిమిషం
   *[other] { $minutes } నిమిషాల
} లోపు ఒకటే మళ్లీ మళ్లీ పోస్ట్ చేయడం. పెద్ద/చిన్న అక్షరాలు, విరామ చిహ్నాలు, అంకెలను లెక్కలోకి తీసుకోం, కాబట్టి వాటిని మార్చినా దొరికిపోతారు.
core-preset-one-account-posting-the-same-thing = ఒకే ఖాతా ఒకటే మళ్లీ మళ్లీ పోస్ట్ చేయడం. పెద్ద/చిన్న అక్షరాలు, విరామ చిహ్నాలు, అంకెలను లెక్కలోకి తీసుకోం, కాబట్టి వాటిని మార్చినా దొరికిపోతారు.
core-preset-posting-too-fast = మరీ వేగంగా పోస్ట్ చేయడం
core-preset-one-account-messages-counted = ఏం రాశారనేది చూడకుండా, ఒక ఖాతా { $seconds ->
    [one] { $seconds } సెకనులో
   *[other] { $seconds } సెకన్లలో
} పంపిన మెసేజ్‌లను లెక్కిస్తుంది.
core-preset-mass-tagging = చాలామందిని ట్యాగ్ చేయడం
core-preset-how-many-distinct-people = ఒక మెసేజ్‌లో ఎంతమంది వేర్వేరు వ్యక్తులను ట్యాగ్ చేశారు. ఒకరినే చాలాసార్లు ట్యాగ్ చేస్తే ఒక్కరిగానే లెక్క.
core-preset-many-accounts-one-line = చాలా ఖాతాలు, ఒకటే మెసేజ్
core-preset-more-separate-accounts-posting = { $count } లేదా అంతకంటే ఎక్కువ ఖాతాలు ఒకేసారి ఒకటే మెసేజ్ పోస్ట్ చేయడం. రైడ్ ఇలాగే ఉంటుంది.
core-preset-join-flood = ఒక్కసారిగా చాలామంది చేరడం
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } నిమిషం
   *[other] { $minutes } నిమిషాల
} లోపు { $count } లేదా అంతకంటే ఎక్కువ మంది చేరడం.
core-preset-new-account = కొత్త ఖాతా
core-preset-joined-less-than-hours = చేరి { $hours ->
    [one] { $hours } గంట
   *[other] { $hours } గంటలు
} కూడా కాలేదు.
core-preset-barely-posted = పెద్దగా పోస్ట్ చేయలేదు
core-preset-posted-most = { $count ->
    [one] { $count } మెసేజ్
   *[other] { $count } మెసేజ్‌ల
} కంటే ఎక్కువ పోస్ట్ చేయలేదు.
core-preset-someone-posts-word-from = మీ లిస్ట్‌లోని పదాన్ని ఎవరైనా పోస్ట్ చేస్తే.
core-preset-words-catch = పట్టుకోవాల్సిన పదాలు
core-preset-one-per-line-use = లైన్‌కు ఒకటి. పెద్ద పదాల మధ్యలో ఉన్నా పట్టుకోవాలంటే *word* అని రాయండి.
core-preset-someone-posts-link-domain = మీ లిస్ట్‌లోని డొమైన్ లింక్‌ను ఎవరైనా పోస్ట్ చేస్తే.
core-preset-domains-block = బ్లాక్ చేయాల్సిన డొమైన్‌లు
core-preset-one-per-line-matches = లైన్‌కు ఒకటి. ఆ డొమైన్‌ను, దాని సబ్‌డొమైన్‌లను కూడా పట్టుకుంటుంది.
core-preset-one-account-posting-same-thing-over-over = ఒకే ఖాతా అరగంట లోపు ఒకటే మళ్లీ మళ్లీ పోస్ట్ చేయడం. పెద్ద/చిన్న అక్షరాలు, విరామ చిహ్నాలు, అంకెలను లెక్కలోకి తీసుకోం, కాబట్టి వాటిని మార్చినా దొరికిపోతారు.
core-preset-one-message-naming-crowd = ఒకే మెసేజ్‌లో చాలామందిని ట్యాగ్ చేయడం. వేర్వేరు వ్యక్తులనే లెక్కిస్తుంది, కాబట్టి ఒకరిని ఇరవై సార్లు పింగ్ చేసినా ఒక్కరే. అది చిరాకే, కానీ రైడ్ కాదు.
core-preset-one-account-posting-faster = ఏం రాస్తున్నా సరే, మనిషి మామూలుగా టైప్ చేయగలిగే దానికంటే వేగంగా ఒక ఖాతా పోస్ట్ చేయడం. ప్రతిసారీ కొత్తగా కనిపించేలా టెక్స్ట్‌ను కొంచెం కొంచెం మార్చే స్పామర్‌లను పట్టుకుంటుంది.
core-preset-over-how-many-seconds = ఎన్ని సెకన్లలో
core-preset-span-counts-within-10 = ఎంత సమయంలో లెక్కించాలి. 10 అయితే ఒక్కసారిగా వచ్చే మెసేజ్‌లను, 60 అయితే ఆగకుండా వచ్చే వాటిని పట్టుకుంటుంది.
core-preset-separate-accounts-posting-same = వేర్వేరు ఖాతాలు ఒకేసారి ఒకటే మెసేజ్ పోస్ట్ చేయడం. రైడ్ ఇలాగే ఉంటుంది.
core-preset-vector-defaults = Vector డిఫాల్ట్‌లు
core-preset-raid-detection-running-here = రైడ్‌లను గుర్తించే ఏర్పాటు ఇక్కడ ఇప్పటికే ఆన్‌లో ఉంది. ప్రతి షరతును చదవడానికి తెరవండి, లేదా మీ సొంత వెర్షన్‌ను సేవ్ చేసుకోండి.
core-preset-swarm-fresh-accounts-posting = కొత్త ఖాతాల గుంపు ఒకటే మెసేజ్ పోస్ట్ చేయడం
core-preset-built-anti-raid-policy = ముందే సిద్ధంగా ఉన్న యాంటీ-రైడ్ నియమం: రైడ్‌లను మొదట్లోనే గుర్తించి, మీరు త్వరగా చర్య తీసుకునేలా అనుమానితుల లిస్ట్‌తో అలర్ట్ పంపుతుంది.
core-preset-what-these-rules-do = ఈ షరతులు ఏం చేస్తాయి
core-preset-every-rule-runs-here = ఇక్కడ పనిచేసే ప్రతి షరతు, వరుసగా.
core-preset-how-much-takes-trip = ఏ షరతు ఎప్పుడు పట్టుకుంటుంది, ఫలితాన్ని ఎంత నమ్మవచ్చు.
core-preset-scam-links = స్కామ్ లింక్‌లు
core-preset-blocks-link-shorteners-redirectors = స్కామ్‌లు దాక్కునే షార్ట్ లింక్‌లను, రీడైరెక్ట్ లింక్‌లను బ్లాక్ చేస్తుంది.
core-preset-claim-airdrop-bit-ly = మీ ఎయిర్‌డ్రాప్ ఇక్కడ తీసుకోండి: bit.ly/…
core-preset-only-catches-shorteners-bundled = ముందే ఉన్న లిస్ట్‌లోని షార్ట్ లింక్ సైట్‌లను, మీరు జోడించే డొమైన్‌లను మాత్రమే పట్టుకుంటుంది.
core-preset-also-block-these-domains = ఈ డొమైన్‌లను కూడా బ్లాక్ చేయండి
core-preset-one-per-line-bundled = లైన్‌కు ఒకటి. ముందే ఉన్న షార్ట్ లింక్ సైట్‌ల లిస్ట్ ఎప్పుడూ ఉంటుంది.
core-preset-never-flag-these-domains = ఈ డొమైన్‌లను ఎప్పుడూ పట్టుకోవద్దు
core-preset-own-links-docs-anything = మీ సొంత లింక్‌లు, డాక్యుమెంట్‌లు, మీరు నమ్మేవి ఏవైనా.
core-preset-no-spam = స్పామ్ వద్దు
core-preset-same-message-over-over = ఒకే ఖాతా నుండి గానీ, చాలా ఖాతాల నుండి గానీ మళ్లీ మళ్లీ వచ్చే ఒకటే మెసేజ్.
core-preset-same-pitch-twelve-times = ఒకటే ప్రకటన, పన్నెండు సార్లు
core-preset-counts-shapes-not-words = పదాలను కాదు, మెసేజ్ రూపాన్ని చూస్తుంది: అక్షరాలు, విరామ చిహ్నాలు, అంకెలు మార్చినా స్పామర్ తప్పించుకోలేరు.
core-preset-word-filter = పదాల ఫిల్టర్
core-preset-any-list-words-choose = మీరు ఎంచుకున్న పదాల లిస్ట్. కొన్ని ఛానెల్‌లకు మినహాయింపు కూడా ఇవ్వవచ్చు.
core-preset-spoilers-slurs-scam-phrase = స్పాయిలర్లు, తిట్లు, లేదా స్కామ్ మాటలు
core-preset-whole-words-default-filtering = పూర్తి పదం కలిస్తేనే పట్టుకుంటుంది, కాబట్టి “art”ను ఫిల్టర్ చేసినా “start”కు ఏమీ కాదు.
core-preset-allowed-these-channels = ఈ ఛానెల్‌లలో పర్వాలేదు
core-preset-filter-ignores-these-channels = ఈ ఛానెల్‌లలో ఫిల్టర్ అసలు పనిచేయదు.
core-preset-mass-tagging-name = చాలామందిని ట్యాగ్ చేయడం
core-preset-one-message-names-crowd = ఒకరిద్దరిని కాకుండా గుంపు మొత్తాన్ని ట్యాగ్ చేసే మెసేజ్.
core-preset-post-tagging-twelve-people = ఒకేసారి పన్నెండు మందిని ట్యాగ్ చేసే పోస్ట్
core-preset-counts-distinct-people-per = ఒక మెసేజ్‌లో ఎంతమంది వేర్వేరు వ్యక్తులు ఉన్నారో లెక్కిస్తుంది: ఒకరినే ఇరవై సార్లు పింగ్ చేస్తే ఒక్కరిగానే లెక్క.
core-preset-announcement-channels-where-tagging = అందరినీ ట్యాగ్ చేయడం మామూలే అయిన అనౌన్స్‌మెంట్ ఛానెల్‌లు.
core-preset-rate-limit = వేగం లిమిట్
core-preset-too-many-messages-too = ఏం రాసినా సరే, ఒకే ఖాతా నుండి తక్కువ సమయంలో మరీ ఎక్కువ మెసేజ్‌లు.
core-preset-twelve-messages-ten-seconds = పది సెకన్లలో పన్నెండు మెసేజ్‌లు
core-preset-counts-messages-not-content = మెసేజ్‌లో ఏముందో చూడదు, ఎన్ని మెసేజ్‌లో మాత్రమే లెక్కిస్తుంది. సందడిగా ఉండే ఛానెల్‌లో వేగంగా టైప్ చేసేవారు కూడా దొరకవచ్చు, కాబట్టి ఆన్ చేసే ముందు ప్రివ్యూ చూడండి.
core-preset-start-from-scratch = కొత్తగా మొదలుపెట్టండి
core-preset-empty-policy-name-add = ఖాళీ నియమం. పేరు పెట్టండి, కావాల్సిన షరతులు జోడించండి, అమలు చేసే ముందు ప్రివ్యూ చూడండి.
core-preset-whatever-community-actually-needs = ఈ కమ్యూనిటీకి నిజంగా ఏది కావాలో అది
core-preset-policy-no-rules-catches = షరతులు లేని నియమం దేన్నీ పట్టుకోదు. ప్రివ్యూలో కూడా అదే కనిపిస్తుంది.
core-preset-policy-name = నియమం పేరు
core-preset-what-will-see-list = లిస్ట్‌లో మీకు కనిపించే పేరు.
core-preset-add-many-like-any = ఎన్నైనా జోడించండి. వాటిలో ఏ ఒక్కటి కలిసినా చాలు, పట్టుకుంటుంది.
core-preset-these-channels-ignored-entirely = ఈ ఛానెల్‌లను అసలు పట్టించుకోదు.
core-preset-new-policy = కొత్త నియమం
core-preset-words = పదాలు
core-preset-patterns = ప్యాటర్న్‌లు
core-preset-rules = షరతులు
core-preset-expressions = ప్రతి మెసేజ్‌ను { $count ->
    [one] { $count } ఎక్స్‌ప్రెషన్‌తో
   *[other] { $count } ఎక్స్‌ప్రెషన్‌లతో
} పోల్చి చూస్తుంది.
core-preset-hits = { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-then = { $first }, ఆ తర్వాత { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = మరో { $count ->
    [one] { $count } సభ్యులు
   *[other] { $count } మంది సభ్యులు
} పోస్ట్ చేసిన మెసేజ్‌నే పోస్ట్ చేశారు: “{ $quoted }”
core-policy-joined-burst = ఒక్కసారిగా చేరిన { $count } మందిలో ఒకరు
core-policy-barely-posted = పెద్దగా పోస్ట్ చేయలేదు
core-policy-repeated-one-message-times = ఒకటే మెసేజ్‌ను { $count ->
    [one] ఒకసారి
   *[other] { $count } సార్లు
} మళ్లీ పంపారు
core-policy-posted-flagged-link = { $count ->
    [one] అనుమానాస్పదమైన { $count } లింక్‌ను
   *[other] అనుమానాస్పదమైన { $count } లింక్‌లను
} పోస్ట్ చేశారు
core-policy-posted-flagged-link-s = { $count ->
    [one] అనుమానాస్పదమైన { $count } లింక్‌ను
   *[other] అనుమానాస్పదమైన { $count } లింక్‌లను
} పోస్ట్ చేశారు: { $domains }
core-policy-used-time = { $name } అని రాశారు { $count ->
    [one] (ఒకసారి)
   *[other] ({ $count } సార్లు)
}
core-policy-matched-rule = { $rule } షరతుకు దొరికారు
core-policy-long-standing-member = చాలా కాలంగా ఉన్న సభ్యులు
core-policy-sent-messages = { $seconds } సెకన్లలో { $count ->
    [one] { $count } మెసేజ్
   *[other] { $count } మెసేజ్‌లు
} పంపారు

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = కమ్యూనిటీ ఓనర్
core-raid-holds-role = రోల్ ఉంది
core-raid-posted-same-message-other = మరో { $count ->
    [one] { $count } సభ్యులు
   *[other] { $count } మంది సభ్యులు
} పోస్ట్ చేసిన మెసేజ్‌నే పోస్ట్ చేశారు
core-raid-joined-last-24h = గత 24 గంటల్లో చేరారు
core-raid-never-posted = ఇప్పటివరకు ఏమీ పోస్ట్ చేయలేదు
core-raid-only-message = { $count ->
    [one] { $count } మెసేజ్
   *[other] { $count } మెసేజ్‌లు
} మాత్రమే
core-raid-repeats-one-message = ఒకటే మెసేజ్‌ను మళ్లీ మళ్లీ పంపుతున్నారు
core-raid-long-standing-active-member = చాలా కాలంగా ఉన్న, యాక్టివ్ సభ్యులు
core-raid-varied-conversation-history = రకరకాల మెసేజ్‌లు పంపుతుంటారు

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = కమ్యూనిటీ ఐకాన్‌లకు, బ్యానర్‌లకు SVG పనిచేయదు
core-community-relay-stopped-answering = రిలే స్పందించడం ఆపేసింది
core-community-still-connecting-wait-moment = { $network } ఇంకా కనెక్ట్ అవుతోంది. కాసేపు ఆగి మళ్లీ ప్రయత్నించండి.
core-community-none-community-relays-reachable = ఈ కమ్యూనిటీ రిలేలలో ఒక్కటి కూడా { $network }లో అందుబాటులో లేదు.
core-community-no-relay-accepted-event = ఏ రిలే ఈవెంట్‌ను తీసుకోలేదు
core-community-no-relay-accepted-the-event-within = { $seconds } సెకన్లలో ఏ రిలే కూడా ఈవెంట్‌ను తీసుకోలేదు
core-community-only-community-staff-hold = ఈ కమ్యూనిటీలో మార్పులు చేసే కీ నిర్వాహకుల దగ్గర మాత్రమే ఉంటుంది. మీ రోల్‌ను మళ్లీ ఇవ్వమని అడ్మిన్‌ను అడగండి
core-community-already-invite-link-labeled = “{ $label }” పేరుతో మీకు ఇప్పటికే ఆహ్వాన లింక్ ఉంది. వేరే పేరు పెట్టండి.
core-community-needs-permission = { $action } కోసం “{ $permission }” అనుమతి కావాలి
core-community-category-needs-name = కేటగిరీకి పేరు కావాలి
core-community-holds-most-categories = ఒక కమ్యూనిటీలో { $max } కేటగిరీల వరకే ఉండవచ్చు
core-community-no-room-another-category = ఇక కేటగిరీలు జోడించలేరు
core-community-no-room-between-those = ఆ కేటగిరీల మధ్య స్థలం లేదు
core-community-no-room-between-those-channels = ఆ ఛానెల్‌ల మధ్య స్థలం లేదు
core-community-category-sets-own-permissions = ఈ కేటగిరీకి సొంత అనుమతులు ఉన్నాయి, కాబట్టి అందులో ఛానెల్ పెట్టాలంటే “రోల్‌లను మేనేజ్ చేయడం” అనుమతి కావాలి
core-community-duplicate-private-channel-read = మీరు చదవలేని ప్రైవేట్ ఛానెల్‌ను కాపీ చేయలేరు
core-community-channel-permissions-set-above = ఈ ఛానెల్ అనుమతులు మీ రోల్‌ల కంటే పై స్థాయిలో పెట్టినవి, కాబట్టి మీ పైన ఉన్నవారు మాత్రమే దీన్ని కాపీ చేయగలరు
core-community-channel-made-but-not = ఛానెల్ క్రియేట్ అయింది, కానీ అన్నీ కాపీ కాలేదు: { $error }
core-community-no-room-order-these = వీటి వరుస మార్చలేకపోయాం
core-community-making-channel-private-needs = ఛానెల్‌ను ప్రైవేట్ చేయాలంటే కమ్యూనిటీ కొత్త రోల్‌లకు మారాలి
core-community-only-edit-private-channel = మీరు చదవగలిగే ప్రైవేట్ ఛానెల్‌ను మాత్రమే ఎడిట్ చేయగలరు
core-community-turn-view-channel-back = ఈ ఛానెల్‌ను పబ్లిక్ చేసే ముందు అందరికీ “ఛానెల్ చూడటం” మళ్లీ ఆన్ చేయండి
core-community-channel-public-every-member = ఇది పబ్లిక్ ఛానెల్: సభ్యులందరూ ఇప్పటికే చదవగలరు
core-community-channel-is-public-every-member-already = ఇది పబ్లిక్ ఛానెల్, సభ్యులందరూ ఇప్పటికే చదవగలరు
core-community-not-authorized-manage-channel = ఈ ఛానెల్‌ను ఎవరు చూడాలో మార్చే అనుమతి మీకు లేదు
core-community-channel-no-permission-less = ఈ ఛానెల్‌లోకి రావడానికి ఇవ్వగలిగే రోల్ లేదు
core-community-channel-public-there-no = ఇది పబ్లిక్ ఛానెల్, తీసేయడానికి ప్రత్యేక యాక్సెస్ ఏదీ లేదు
core-community-owner-supreme-cannot-removed = ఓనర్‌కు అన్ని హక్కులూ ఉంటాయి, వారిని తీసేయలేరు
core-community-channel-access-role-not = ఈ ఛానెల్ యాక్సెస్ రోల్ ఇంకా సిద్ధం కాలేదు. కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-community-we-hold-no-key = ఈ ఛానెల్ కీ మన దగ్గర లేదు, కాబట్టి దాన్ని మార్చలేం
core-community-roster-read-whole-no = సభ్యులు, రోల్‌ల లిస్ట్‌ను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఏ ఛానెల్ కీ ఇంకా మారలేదు
core-community-the-roster-couldn-t-be-read = సభ్యులు, రోల్‌ల లిస్ట్‌ను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఏ ఛానెల్ కీ ఇంకా మారలేదు. తర్వాతి సింక్‌లో మళ్లీ ప్రయత్నిస్తాం
core-community-too-many-invite-links = సింక్ చేయడానికి ఆహ్వాన లింక్‌లు మరీ ఎక్కువగా ఉన్నాయి. ముందు కొన్ని రద్దు చేయండి, లేదా వాటి గడువు ముగిసే వరకు ఆగండి
core-community-private-channel-key-not = ఈ ప్రైవేట్ ఛానెల్ కీ ఇంకా రాలేదు
core-community-copy-invite-list-read = మీ ఆహ్వానాల లిస్ట్ కాపీ ఒకటి చదవలేకపోయాం, అందుకే దాన్ని మార్చలేదు: { $error }
core-community-channel-pins-sealed-under = ఈ ఛానెల్ పిన్‌లు మీ దగ్గర లేని కీతో లాక్ అయ్యాయి. ఇప్పుడు పిన్ చేస్తే అవి పోతాయి
core-community-channel-already-holds-pins = ఈ ఛానెల్‌లో ఇప్పటికే { $max } పిన్‌లు ఉన్నాయి. ముందు ఒకదాన్ని అన్‌పిన్ చేయండి
core-dm-already-holds-pins = ఈ చాట్‌లో ఇప్పటికే { $max } పిన్‌లు ఉన్నాయి. ముందు ఒకదాన్ని తీసేయండి.
core-community-message-not-found-device = ఈ డివైజ్ చరిత్రలో ఆ మెసేజ్ లేదు
core-community-message-wrap-no-longer = ఆ మెసేజ్ ఇప్పుడు ఈ కమ్యూనిటీ రిలేలలో లేదు
core-community-message-from-key-epoch = ఆ మెసేజ్ పాత కీతో వచ్చింది, ఆ కీ ఇప్పుడు ఈ డివైజ్‌లో లేదు
core-community-message-seal-form-cannot = ఇలాంటి మెసేజ్‌ను పిన్ చేయలేరు
core-community-message-proof-did-not = ఈ మెసేజ్ అసలైనదో కాదో తేల్చలేకపోయాం
core-community-message-from-root-epoch = ఆ మెసేజ్ పాత కమ్యూనిటీ కీతో వచ్చింది, ఆ కీ ఇప్పుడు ఈ డివైజ్‌లో లేదు
core-community-no-invite-list-found = రద్దు చేయడానికి ఆహ్వానాల లిస్ట్ దొరకలేదు
core-community-control-plane-read-whole = కమ్యూనిటీ వివరాలను పూర్తిగా చదవలేకపోయాం
core-community-invite-expired = ఈ ఆహ్వానం గడువు ముగిసింది
core-community-invite-link-been-revoked = ఈ ఆహ్వాన లింక్‌ను రద్దు చేశారు
core-community-invite-bundle-not-found = ఆహ్వానం వివరాలు రిలేలలో దొరకలేదు
core-community-timed-out-here-until = మీరు { $time } వరకు ఇక్కడ టైమ్‌అవుట్‌లో ఉన్నారు
core-community-not-authorized-kick-member = ఈ సభ్యులను బయటకు పంపే అనుమతి మీకు లేదు
core-community-only-time-out-members = మీ కింద ఉన్న సభ్యులకు మాత్రమే, “సభ్యులకు టైమ్‌అవుట్ ఇవ్వడం” అనుమతి ఉంటేనే టైమ్‌అవుట్ ఇవ్వగలరు
core-community-nickname-hold-line-breaks = నిక్‌నేమ్ ఒకే లైన్‌లో ఉండాలి, ప్రత్యేక కంట్రోల్ అక్షరాలు ఉండకూడదు
core-community-nickname-most-characters = నిక్‌నేమ్ { $max } అక్షరాలు దాటకూడదు
core-community-change-nickname-here = మీరు ఇక్కడ మీ నిక్‌నేమ్‌ను మార్చలేరు
core-community-only-change-nicknames-members = మీ కింద ఉన్న సభ్యుల నిక్‌నేమ్‌లను మాత్రమే, “నిక్‌నేమ్‌లను మేనేజ్ చేయడం” అనుమతి ఉంటేనే మార్చగలరు
core-community-do-not-outrank-member = మీ రోల్ వీరి రోల్ కంటే పైన లేదు
core-community-rescuing-stranded-members-requires = వెనకపడిపోయిన సభ్యులను తిరిగి కలపాలంటే కీలను మార్చే అధికారం (ఓనర్ లేదా “సభ్యులను బ్యాన్ చేయడం”) కావాలి
core-community-rescue-requires-split-community = రెండుగా విడిపోయిన కమ్యూనిటీలోనే ఇది పనిచేస్తుంది (కంట్రోల్ కీ లేదు)
core-community-dissolved-accepts-no-new = ఈ కమ్యూనిటీని మూసేశారు. ఇక మోడరేషన్ చర్యలు తీసుకోలేరు
core-community-hide-message-channel = మీరు ఈ ఛానెల్‌లో ఆ మెసేజ్‌ను దాచలేరు
core-community-hide-system-channel = ఈ ఛానెల్‌లో సిస్టమ్ మెసేజ్‌లను మీరు దాచలేరు
core-community-only-owner-dissolve-community = ఓనర్ మాత్రమే కమ్యూనిటీని మూసేయగలరు
core-community-been-dissolved-cannot-founded = ఈ కమ్యూనిటీని మూసేశారు. దాని కీలను ఇక మార్చలేరు
core-community-founding-requires-ban-permission = కమ్యూనిటీ కీలను మార్చాలంటే “సభ్యులను బ్యాన్ చేయడం” అనుమతి ఉండాలి, తీసేసే ప్రతి ఒక్కరి కంటే మీ రోల్ పైన ఉండాలి
core-community-control-plane-too-deep = కమ్యూనిటీ వివరాలు ఇప్పుడు పూర్తిగా చదవలేనంత ఎక్కువగా ఉన్నాయి. ఎవరూ వెనకపడకూడదని కీల మార్పును ఆపేశాం.
core-community-do-member = వీరిపై మీరు ఆ పని చేయలేరు
core-community-move-them-voice-channel = వారిని ఒక వాయిస్ ఛానెల్‌కు మార్చండి
core-community-banned-from-community = ఈ కమ్యూనిటీలో మీరు బ్యాన్ అయ్యారు
core-community-fragment-would-not-open = లిస్ట్‌లో ఒక భాగం తెరుచుకోలేదు. అదే కొత్తది కావచ్చు, అందుకే దానిపై రాయడం లేదు
core-community-no-relay-we-write = మనం రాసే రిలేలలో ఒక్కటి కూడా స్పందించలేదు
core-community-hold-fragments-refusing-rewrite = { $total } భాగాలలో { $count } మాత్రమే ఉన్నాయి. పూర్తిగా చదవకుండా మళ్లీ రాయడం లేదు
core-community-tombstone-published-but-relays = కమ్యూనిటీని మూసేసినట్లు పంపాం, కానీ అది రిలేలలో కనిపించడం లేదు
core-community-admin-rights-synced-device = మీ అడ్మిన్ హక్కులు ఈ డివైజ్‌కు ఇంకా సింక్ కాలేదు. కమ్యూనిటీని మళ్లీ తెరిచి ప్రయత్నించండి
core-community-founded-mid-action-epoch = మధ్యలో కమ్యూనిటీ కీలు మారాయి ({ $old } -> { $new }). మళ్లీ ప్రయత్నించండి
core-community-hold-community-staff-write = ఈ కమ్యూనిటీ నిర్వాహకుల కీ మీ దగ్గర లేదు, కాబట్టి ఇంకా ఎవరినీ నిర్వాహకులుగా చేయలేరు
core-community-held-staff-write-key = ఈ కమ్యూనిటీ నిర్వాహకుల కీ పాడైంది. ఎవరినైనా నిర్వాహకులుగా చేసే ముందు మళ్లీ సింక్ చేయండి
core-community-only-community-owner-grant = కమ్యూనిటీ ఓనర్ మాత్రమే @admin ఇవ్వగలరు
core-community-only-community-owner-revoke = కమ్యూనిటీ ఓనర్ మాత్రమే @adminను తీసేయగలరు
core-community-managing-roles-needs-manage = రోల్‌లను మార్చాలంటే “రోల్‌లను మేనేజ్ చేయడం” అనుమతి కావాలి
core-community-role-current-state-could = ఈ రోల్ ప్రస్తుత వివరాలు దొరకలేదు. కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-community-holds-most-roles = ఒక కమ్యూనిటీలో { $max } రోల్‌ల వరకే ఉండవచ్చు
core-community-there-no-room-beneath = మీ రోల్ కింద కొత్తదానికి చోటు లేదు. ముందు రోల్‌ల వరుస మార్చండి
core-community-give-role-permissions-hold = మీకు లేని అనుమతులను రోల్‌కు ఇవ్వలేరు
core-community-only-edit-roles-beneath = మీ రోల్ కంటే కింద ఉన్న రోల్‌లనే ఎడిట్ చేయగలరు
core-community-role-channel-changed-once = క్రియేట్ చేసిన తర్వాత రోల్ ఛానెల్‌ను మార్చలేరు
core-community-move-permissions-hold = “{ $role }”ను జరపలేరు: దానికి మీకు లేని అనుమతులు ఉన్నాయి
core-community-still-uses-legacy-roster = ఈ కమ్యూనిటీ ఇంకా పాత రోల్‌లనే వాడుతోంది
core-community-roles-read-try-again = కమ్యూనిటీ రోల్‌లను చదవలేకపోయాం; మళ్లీ ప్రయత్నించండి
core-community-no-room-left-bottom = కింద ఇక చోటు లేదు. ముందు రోల్‌ల వరుస మార్చండి
core-community-only-move-roles-beneath = మీ రోల్ కింద ఉన్న రోల్‌లనే జరపగలరు, అది కూడా మీ రోల్ కిందికే
core-community-no-room-between-those-roles-move = ఆ రోల్‌ల మధ్య చోటు లేదు. ముందు పక్కనున్నదాన్ని జరపండి
core-community-moving-there-would-take = “{ $role }”ను అక్కడికి జరిపితే, మీరు తిరిగి ఇవ్వలేని సభ్యుల నుండి ఆ రోల్ పోతుంది
core-community-only-delete-roles-beneath = మీ రోల్ కింద ఉన్న రోల్‌లనే తొలగించగలరు
core-community-give-everyone-permissions-hold = మీకు లేని అనుమతులను అందరికీ ఇవ్వలేరు
core-community-only-channel-permissions-set = ఒక్కో ఛానెల్‌కు ఛానెల్ అనుమతులు మాత్రమే పెట్టగలరు
core-community-no-such-channel-category = అలాంటి ఛానెల్ లేదా కేటగిరీ లేదు
core-community-owner-holds-every-permission = ఓనర్‌కు అన్నిచోట్లా అన్ని అనుమతులూ ఉంటాయి
core-community-only-set-permissions-hold = మీకున్న అనుమతులనే, మీ కింద ఉన్న రోల్‌లకు, సభ్యులకు మాత్రమే పెట్టగలరు
core-community-syncing-swaps-permissions-set = సింక్ చేస్తే మీరు మార్చలేని అనుమతులు మారిపోతాయి. మార్చగలిగేవారిని అడగండి
core-community-change-who-see-private = ఈ ప్రైవేట్ ఛానెల్‌ను ఎవరు చూడాలో మీరు మార్చలేరు: మీకే దానికి యాక్సెస్ లేదు.
core-community-device-hold-channel-key = ఈ డివైజ్‌లో ఆ ఛానెల్ కీ లేదు
core-community-active-signer-account = ఇప్పుడున్న సైనర్ ఈ ఖాతాది కాదు
core-community-roster-read-whole-no-key-delivered = సభ్యులు, రోల్‌ల లిస్ట్‌ను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఏ కీ పంపలేదు
core-community-only-owner-moves-community = ఓనర్ మాత్రమే కమ్యూనిటీని కొత్త రోల్‌లకు మార్చగలరు
core-community-already-uses-new-roles = ఈ కమ్యూనిటీ ఇప్పటికే కొత్త రోల్‌లను వాడుతోంది
core-community-moves-new-roles-most = { $max } ఛానెల్‌ల వరకు ఉన్న కమ్యూనిటీలే కొత్త రోల్‌లకు మారగలవు
core-community-too-many-roles-carry = తీసుకెళ్లడానికి రోల్‌లు మరీ ఎక్కువగా ఉన్నాయి
core-community-the-control-plane-couldn-t-be = కమ్యూనిటీ వివరాలను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఏదీ మార్చలేదు
core-community-member-holds-permissions-their = వీరికి మీకు లేని అనుమతులు ఉన్నాయి, కాబట్టి వీరు చేసిన మార్పులను ఉంచలేం. ఆ అనుమతులు ఉన్నవారిని అడగండి
core-community-member-decided-more-than = వీరు చేసిన మార్పులు ఒక రికార్డులో పట్టనంత ఎక్కువగా ఉన్నాయి, కాబట్టి ఏదీ మార్చలేదు
core-community-member-earlier-record-being = వీరి పాత రికార్డు దొరకడం లేదు, కాబట్టి ఏదీ మార్చలేదు. కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-community-only-owner-sets-owner = ఓనర్ రోల్‌లను ఓనర్ మాత్రమే మార్చగలరు
core-community-owner-holds-roles-only = కొత్త రోల్‌లు ఉన్న కమ్యూనిటీలోనే ఓనర్‌కు రోల్‌లు ఉంటాయి
core-community-only-change-roles-members = మీ కింద ఉన్న సభ్యుల రోల్‌లను మాత్రమే మార్చగలరు
core-community-grant-beneath-own-role = “{ $role }” ఇవ్వలేరు: అది మీ రోల్ కంటే కింద లేదు
core-community-remove-beneath-own-role = “{ $role }” తీసేయలేరు: అది మీ రోల్ కంటే కింద లేదు
core-community-member-holds-most-roles = ఒకరికి { $max } రోల్‌ల వరకే ఉండవచ్చు
core-community-give-opens-access-someone = { $what } ఇవ్వలేరు: దాని ద్వారా మీకు యాక్సెస్ లేని { $channels } కనిపిస్తాయి. యాక్సెస్ ఉన్నవారు ఇవ్వాలి, లేదా ముందు మీరు యాక్సెస్ తీసుకోండి.
core-community-member-current-grant-could = వీరి ప్రస్తుత రోల్‌లు దొరకలేదు. కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-community-editing-banlist-needs-ban = బ్యాన్ లిస్ట్‌ను మార్చాలంటే “సభ్యులను బ్యాన్ చేయడం” అనుమతి కావాలి
core-community-you-do-not-outrank-a-member = మీరు బ్యాన్ చేస్తున్నవారిలో ఒకరి రోల్ కంటే మీ రోల్ పైన లేదు
core-community-private-channel-details-sealed = ఈ ప్రైవేట్ ఛానెల్ వివరాలు ఈ డివైజ్‌లో లేని కీతో లాక్ అయ్యాయి
core-community-history-read-full-try = ఈ కమ్యూనిటీ చరిత్రను పూర్తిగా చదవలేకపోయాం; కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } రిలే అడ్రస్ కాదు
core-move-community-needs-least-one = కమ్యూనిటీకి కనీసం ఒక రిలే ఉండాలి
core-move-community-lists-most-relays = ఒక కమ్యూనిటీకి { $max } రిలేల వరకే ఉండవచ్చు
core-move-answer = { $relay } స్పందించలేదు
core-move-account-changed-during-move = మారుతున్న సమయంలో ఖాతా మారింది
core-move-accept-which-concord-community = Concord కమ్యూనిటీకి కావాల్సిన { $what }ను { $relay } తీసుకోదు, కాబట్టి ఏదీ మార్చలేదు. దాని జవాబు: { $error }
core-move-rate-limiting-check-relay = తనిఖీ చేస్తున్నప్పుడు అది మధ్యలో ఆపేసింది. బిజీగా ఉన్నప్పుడు తీసుకున్నవే వదిలేసే రిలే అయితే ఈ కమ్యూనిటీ పోస్ట్‌లు పోతాయి.
core-move-said-saved-test-but = టెస్ట్ { $what }ను సేవ్ చేశానని { $relay } చెప్పింది, కానీ తిరిగి ఇవ్వడం లేదు, కాబట్టి ఏదీ మార్చలేదు.{ $load }
core-move-only-reached-over-device = { $relay } { $kind } ద్వారా మాత్రమే అందుబాటులో ఉంటుంది. ఈ డివైజ్ ఇప్పుడు { $kind } వాడటం లేదు, కాబట్టి తనిఖీ చేయలేకపోయాం, ఏదీ మార్చలేదు.
core-move-checking = { $relay }ను తనిఖీ చేస్తోంది
core-move-checking-relays = { $count ->
    [one] { $count } రిలేను
   *[other] { $count } రిలేలను
} తనిఖీ చేస్తోంది
core-move-copying-message-history-far = పాత మెసేజ్‌లను కాపీ చేస్తోంది (ఇప్పటివరకు { $count })
core-move-refused-some-message-history = { $relay } కొన్ని పాత మెసేజ్‌లను ఒప్పుకోలేదు ({ $error })
core-move-catching-up-anything-posted = ఈలోపు వచ్చిన కొత్త పోస్ట్‌లను కూడా తీసుకుంటోంది
core-move-channel-histories-read-whole = పాత రిలేల నుండి { $count ->
    [one] { $count } ఛానెల్ చరిత్రను
   *[other] { $count } ఛానెల్‌ల చరిత్రను
} పూర్తిగా చదవలేకపోయాం, కాబట్టి కొన్ని పాత పోస్ట్‌లు కొత్త రిలేలలో కనిపించకపోవచ్చు
core-move-reading-community-from-relays = రిలేల నుండి కమ్యూనిటీని చదువుతోంది
core-move-none-relays-could-read = దాని రిలేలలో ఒక్కదాన్ని కూడా చదవలేకపోయాం
core-move-read-end = { $relay }ను చివరి వరకు చదవలేకపోయాం
core-move-read-whole = దీన్ని పూర్తిగా చదవలేకపోయాం
core-move-community-rules-read-full = ఈ కమ్యూనిటీ నియమాలను పూర్తిగా చదవలేకపోయాం ({ $error }), కాబట్టి ఏదీ మార్చలేదు.
core-move-parts-community-history-read = కమ్యూనిటీ చరిత్రలోని { $count ->
    [one] { $count } భాగాన్ని
   *[other] { $count } భాగాలను
} పాత రిలేల నుండి పూర్తిగా చదవలేకపోయాం
core-move-copying-community-structure = కమ్యూనిటీ వివరాలను కాపీ చేస్తోంది
core-move-accept-all-community-events = { $relay } కమ్యూనిటీ ఈవెంట్‌లన్నింటినీ తీసుకోలేదు, కాబట్టి ఏదీ మార్చలేదు. దాని జవాబు: { $error }
core-move-confirming-holds = { $relay }లో అన్నీ ఉన్నాయో లేదో చూస్తోంది
core-move-accepted-community-events-but = { $relay } కమ్యూనిటీ ఈవెంట్‌లను తీసుకుంది కానీ అన్నీ తిరిగి ఇవ్వడం లేదు, కాబట్టి ఏదీ మార్చలేదు.
core-move-announcing-move = రిలేలు మారుతున్నాయని సభ్యులకు చెబుతోంది
core-move-community-no-longer-held = ఈ కమ్యూనిటీ ఇప్పుడు ఈ డివైజ్‌లో లేదు
core-move-community-relays-changed-while = ఇది జరుగుతుండగా కమ్యూనిటీ రిలేలు మారాయి, కాబట్టి ఎవరికీ ఏమీ చెప్పలేదు. మళ్లీ ప్రయత్నించండి
core-move-none-current-relays-took = ప్రస్తుత రిలేలలో ఏదీ ఈ సమాచారాన్ని తీసుకోలేదు. సభ్యులకు తెలిసే మార్గం లేదు కాబట్టి ఏదీ మార్చలేదు ({ $error })
core-move-take-announcement = { $relay } ఈ సమాచారాన్ని తీసుకోలేదు ({ $error })
core-move-updating-community-list = మీ కమ్యూనిటీ లిస్ట్‌ను అప్‌డేట్ చేస్తోంది

## Posting in a community channel.

core-channel-join-calls-channel = ఈ ఛానెల్‌లో మీరు కాల్స్‌లో చేరలేరు
core-channel-only-channel-writers-post = అనుమతి ఉన్నవారు మాత్రమే ఈ ఛానెల్‌లో పోస్ట్ చేయగలరు

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = సేవ్ చేసే ముందే ఖాతా మారింది. దాని కీ ఇప్పుడు అన్‌లాక్‌లో లేదు
core-crypto-decryption-failed-wrong-key = డీక్రిప్ట్ చేయలేకపోయాం (కీ తప్పు లేదా డేటా పాడైంది)
core-crypto-account-key-derivation-from = ఈ ఖాతాను ఇంకా కొత్త Vector వెర్షన్‌లో లాక్ చేశారు. అన్‌లాక్ చేయాలంటే అప్‌డేట్ చేయండి
core-crypto-account-key-derivation-record = ఈ ఖాతా అన్‌లాక్ రికార్డు పాడైంది
core-crypto-account-encryption-changed-while = అన్‌లాక్ చేస్తుండగా ఈ ఖాతా ఎన్‌క్రిప్షన్ మారింది. మీ PIN మళ్లీ టైప్ చేయండి
core-crypto-incorrect-password = పాస్‌వర్డ్ తప్పు
core-crypto-encryption-failed = ఎన్‌క్రిప్షన్ కాలేదు: { $error }
core-crypto-file-too-large-encrypt = ఒకే అటాచ్‌మెంట్‌గా ఎన్‌క్రిప్ట్ చేయడానికి ఫైల్ చాలా పెద్దది (64 GiB దాటింది)
core-crypto-refusing-download-name-outside = డౌన్‌లోడ్ ఫోల్డర్ బయటకు వెళ్లే ఫైల్ పేరును ఒప్పుకోలేదు
core-crypto-file-changed-while-being = పంపుతుండగా ఫైల్ మారింది. పంపాలంటే మళ్లీ అటాచ్ చేయండి.

## Deleting messages.

core-delete-account-changed-before-deletion = డిలీట్ చేయకముందే ఖాతా మారింది

## Emoji packs.

core-emoji-pack-not-found-any = ఏ రిలేలోనూ ప్యాక్ దొరకలేదు
core-emoji-equip-most-packs-remove = { $max } ప్యాక్‌ల వరకే వాడగలరు. మరొకటి కావాలంటే ఒకదాన్ని తీసేయండి.
core-emoji-pack-hold-most-emojis = ఒక ప్యాక్‌లో { $max } ఎమోజీల వరకే ఉండవచ్చు.
core-emoji-cannot-delete-pack-own = మీది కాని ప్యాక్‌ను తొలగించలేరు
core-emoji-account-swapped-during-reorder = వరుస మారుస్తుండగా ఖాతా మారింది, కాబట్టి ఆపేశాం

## Sending messages and files.

core-send-too-large-send-once = పంపడానికి చాలా పెద్దది: ఎన్‌క్రిప్ట్ చేశాక { $size } అవుతుంది, రిలేలు 64 KB వరకే తీసుకుంటాయి
core-send-read-file = ఫైల్‌ను చదవలేకపోయాం: { $error }
core-send-upload-failed = అప్‌లోడ్ కాలేదు:
core-send-upload-failed-error = అప్‌లోడ్ కాలేదు: { $error }
core-send-no-relay-accepted-message = ఏ రిలే మెసేజ్‌ను తీసుకోలేదు.
core-send-failed-send-dm-after = { $max } సార్లు ప్రయత్నించినా డైరెక్ట్ మెసేజ్ వెళ్లలేదు (ఏ రిలే కూడా తీసుకోలేదు)
core-send-invalid-npub = npub సరైనది కాదు: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = పోర్ట్ { $port }లో ఉన్నది I2P SAM బ్రిడ్జ్ కాదు.
core-i2p-sam-port = పోర్ట్ { $port }లో SAM { $version }
core-i2p-not-answering = స్పందించడం లేదు
core-i2p-building = తయారవుతోంది… { $seconds }సె
core-i2p-off-i2p-only = ఆఫ్ (“I2P మాత్రమే”)
core-i2p-no-outproxy-answering = ఏ అవుట్‌ప్రాక్సీ స్పందించడం లేదు
core-i2p-through = { $name } ద్వారా
core-i2p-not-used-yet = ఇంకా వాడలేదు
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port }లోని మీ I2P రూటర్‌కు కనెక్ట్ కాలేకపోతున్నాం.
core-i2p-router-open-session = మీ రూటర్ సెషన్‌ను మొదలుపెట్టలేకపోయింది: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P సెషన్ పోయింది. మళ్లీ కనెక్ట్ అవుతోంది.
core-i2p-refused-port = పోర్ట్ { $port }ను ఒప్పుకోలేదు ({ $code })
core-i2p-busy = బిజీ ({ $code })
core-i2p-router-closed-session = రూటర్ సెషన్‌ను మూసేసింది
core-i2p-router-closed-connection = రూటర్ కనెక్షన్‌ను మూసేసింది
core-i2p-no-router-answered-port = పోర్ట్ { $port }లో ఏ రూటర్ స్పందించలేదు
core-i2p-found-router-sam = రూటర్ దొరికింది. SAM { $version }.
core-i2p-no-router-answered-on-this-port = ఈ పోర్ట్‌లో ఏ రూటర్ స్పందించలేదు.
core-i2p-port-sam-bridge = ఈ పోర్ట్ SAM బ్రిడ్జ్ కాదు.
core-i2p-router-asks-sam-username = మీ రూటర్ SAM యూజర్‌నేమ్, పాస్‌వర్డ్ అడుగుతోంది.
core-i2p-router-turned-down-sam = మీ రూటర్ SAM యూజర్‌నేమ్ లేదా పాస్‌వర్డ్‌ను ఒప్పుకోలేదు.
core-i2p-router-sam-too-old = మీ రూటర్‌లోని SAM చాలా పాతది. Vectorకు 3.2 లేదా అంతకంటే కొత్తది కావాలి.
core-i2p-router-speaks-sam-vector = మీ రూటర్‌లో SAM { $version } ఉంది. Vectorకు 3.2 లేదా అంతకంటే కొత్తది కావాలి.
core-i2p-looking = వెతుకుతోంది…
core-i2p-tunnels = టన్నెల్స్
core-i2p-ready = రెడీ
core-i2p-waiting = ఆగుతోంది…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG ఇమేజ్‌లు పనిచేయవు. PNG, JPEG, GIF లేదా WebP వాడండి
core-image-not-image-vector-read = Vector చదవగలిగే ఇమేజ్ కాదు (PNG, JPEG, GIF లేదా WebP మాత్రమే)
core-image-read-strip-metadata = మెటాడేటాను తీసేయడానికి ఈ { $format } ఫైల్‌ను చదవలేకపోయాం
core-image-x-too-many-pixels = ఈ ఇమేజ్ { $width }x{ $height } ఉంది: మార్చడానికి పిక్సెల్‌లు మరీ ఎక్కువ
core-image-brought-under-kb = ఈ ఇమేజ్‌ను { $size } KB కంటే తగ్గించలేకపోయాం
core-image-gif-declares-x-canvas = ఈ GIF సైజు { $width }x{ $height }. 4096x4096 దాటకూడదు

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = “I2P మాత్రమే” ఆన్‌లో ఉంది, కాబట్టి వారి ఇన్‌బాక్స్ రిలేలు ఆఫ్‌లో ఉన్నాయి.
core-inbox-their-inbox-relays-only = వారి ఇన్‌బాక్స్ రిలేలు { $network } ద్వారా మాత్రమే అందుబాటులో ఉంటాయి.
core-inbox-none-their-inbox-relays = వారి ఇన్‌బాక్స్ రిలేలలో ఒక్కటి కూడా ఈ నెట్‌వర్క్‌లో అందుబాటులో లేదు.
core-inbox-i2p-only-vector-find = “I2P మాత్రమే” ఆన్‌లో ఉంది, కాబట్టి Vectorకు వారి ఇన్‌బాక్స్ రిలేలు దొరకవు.
core-inbox-vector-find-their-inbox = ఈ నెట్‌వర్క్‌లో Vectorకు వారి ఇన్‌బాక్స్ రిలేలు దొరకడం లేదు.

## Communities, files and messages.

core-app-dms-no-per-message = డైరెక్ట్ మెసేజ్‌లలో ఒక్కో మెసేజ్‌కు వేరే గడువు పెట్టలేరు
core-app-only-own-author-withdraw = రియాక్షన్‌ను ఇచ్చినవారే తీసేయగలరు
core-app-empty-image-file = ఇమేజ్ ఫైల్ ఖాళీగా ఉంది
core-app-no-blossom-servers-configured = Blossom సర్వర్లు ఏవీ పెట్టలేదు
core-app-not-vector-invite-link = ఇది Vector ఆహ్వాన లింక్ కాదు
core-app-community-been-dissolved-invite = ఈ కమ్యూనిటీని మూసేశారు, కాబట్టి ఆహ్వానాన్ని తీసేశాం
core-app-npub-hex-pubkey = { $bot } సరైన npub లేదా hex పబ్లిక్ కీ కాదు
core-app-empty-file = ఫైల్ ఖాళీగా ఉంది
core-app-community-been-dissolved = ఈ కమ్యూనిటీని మూసేశారు
core-app-reacted-message-not-found = రియాక్ట్ అయిన మెసేజ్ దొరకలేదు
core-app-message-not-found-already = మెసేజ్ దొరకలేదు (ఇప్పటికే డిలీట్ చేశారా?)
core-app-no-such-channel-community = ఈ కమ్యూనిటీలో అలాంటి ఛానెల్ లేదు
core-app-private-channel-no-key = ఈ ప్రైవేట్ ఛానెల్ కీ ఇంకా రాలేదు
core-app-moderation-tools-require-concord = మోడరేషన్ టూల్స్ కోసం Concord v2 కమ్యూనిటీ కావాలి
core-app-policies-require-concord-v2 = నియమాల కోసం Concord v2 కమ్యూనిటీ కావాలి
core-app-policy-exceeds-maximum-document = నియమం మరీ పెద్దది
core-app-none-relays-answered = మీ రిలేలలో ఒక్కటి కూడా స్పందించలేదు
core-app-founding-requires-concord-v2 = కమ్యూనిటీ కీలను మార్చాలంటే Concord v2 కమ్యూనిటీ కావాలి
core-app-kicking-requires-concord-v2 = బయటకు పంపాలంటే Concord v2 కమ్యూనిటీ కావాలి
core-app-pins-only-available-concord = పిన్‌లు Concord v2 కమ్యూనిటీలలోనే ఉంటాయి
core-app-message-not-pinned = ఆ మెసేజ్ పిన్ చేసి లేదు
core-app-pin-carries-no-attachment = ఈ పిన్‌లో అటాచ్‌మెంట్ లేదు
core-app-roles-need-concord-v2 = రోల్‌ల కోసం Concord v2 కమ్యూనిటీ కావాలి
core-app-new-roles-channel-access = కొత్త రోల్‌లలో, ఛానెల్ యాక్సెస్‌ను ఆ ఛానెల్‌లోనే పెట్టాలి
core-app-needs-concord-v2-community = దీనికి Concord v2 కమ్యూనిటీ కావాలి
core-app-rescuing-requires-concord-v2 = వెనకపడిన సభ్యులను కలపాలంటే Concord v2 కమ్యూనిటీ కావాలి
core-app-community-image-url-refused = కమ్యూనిటీ ఇమేజ్ URLను ఒప్పుకోలేదు: { $error }
core-app-community-image-too-large = కమ్యూనిటీ ఇమేజ్ చాలా పెద్దది
core-app-community-image-failed-integrity = కమ్యూనిటీ ఇమేజ్ పాడైంది లేదా మారిపోయింది
core-app-relay-address = { $relay } రిలే అడ్రస్ కాదు
core-app-voice-relay-https-address = { $relay }: వాయిస్ రిలే అడ్రస్ https://తో మొదలవ్వాలి
core-app-most-voice-relays = గరిష్ఠంగా { $max } వాయిస్ రిలేలు
core-app-join-leave-messages-go = చేరిన, వెళ్లిన మెసేజ్‌లు చాట్ ఛానెల్‌కే వెళ్లగలవు
core-app-new-members-start-public = కొత్త సభ్యులకు మొదట పబ్లిక్ టెక్స్ట్ లేదా ఫోరమ్ ఛానెల్ మాత్రమే తెరవగలం
core-app-send-uncompressed-share = { $error }. ఉన్నది ఉన్నట్లు పంపాలంటే కంప్రెస్ చేయకుండా పంపండి
core-app-invalid-nsec = nsec సరైనది కాదు: { $error }

## Files kept on this device.

core-media-file-changed-while-being = ఫైల్‌ను తీసుకుంటుండగా అది మారింది
core-media-keep-file = ఫైల్‌ను సేవ్ చేయలేకపోయాం: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = HTTP(S) URLలు మాత్రమే పనిచేస్తాయి
core-net-private-internal-ip-addresses = ప్రైవేట్/లోకల్ నెట్‌వర్క్ IP అడ్రస్‌లు వాడలేరు
core-net-local-hostnames-not-allowed = లోకల్ హోస్ట్ పేర్లు వాడలేరు
core-net-vector-open-local-proxy = Vector తన లోకల్ ప్రాక్సీని మొదలుపెట్టలేకపోయింది.
core-net-network-changed = నెట్‌వర్క్ మారింది.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = పోస్ట్, ఆర్టికల్ లేదా వీడియో లింక్ కాదు
core-embed-not-found-any-relay = ఏ రిలేలోనూ దొరకలేదు
core-embed-repost-say-what-reposted = ఈ రీపోస్ట్ దేనిదో వివరాలు లేవు
core-embed-reposted-post-wasn-found = అసలు పోస్ట్ దొరకలేదు
core-embed-unsupported-nostr-event-kind = ఈ రకం Nostr ఈవెంట్‌ను చూపలేం (కైండ్ { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = మెసేజ్ పంపారు
core-notify-sent-you-a-message = మీకు మెసేజ్ పంపారు
core-notify-new-message = కొత్త మెసేజ్
core-notify-received-message = మీకు మెసేజ్ వచ్చింది

## Pinned chats.

core-pins-pin-up-chats-unpin = { $max } చాట్‌ల వరకే పిన్ చేయగలరు. ముందు ఒకదాన్ని అన్‌పిన్ చేయండి
core-pins-chat-not-pinned = ఆ చాట్ పిన్ చేసి లేదు

## Your profile.

core-profile-relays-one-vector-read = రిలేలలోని మీ ప్రొఫైల్ Vector చదవగలిగేది కాదు, అందుకే దాన్ని అలాగే వదిలేశాం
core-profile-find-profile-relays = మీ రిలేలలో మీ ప్రొఫైల్ దొరకలేదు
core-profile-read-profile-from-relays = మీ రిలేల నుండి మీ ప్రొఫైల్‌ను చదవలేకపోయాం

## The community rail and its folders.

core-rail-arranged-newer-version-vector = ఈ పక్క బార్‌ను ఇంకా కొత్త Vector వెర్షన్‌లో అమర్చారు
core-rail-holds-most-folders = పక్క బార్‌లో { $max } ఫోల్డర్‌ల వరకే ఉండవచ్చు
core-rail-no-such-folder = అలాంటి ఫోల్డర్ లేదు
core-rail-no-such-row = అలాంటిది ఇక్కడ లేదు
core-rail-no-such-community = అలాంటి కమ్యూనిటీ లేదు

## Downloading files.

core-download-file-exceeds-maximum-download = ఫైల్ డౌన్‌లోడ్ లిమిట్ కంటే పెద్దది
core-download-cancelled = డౌన్‌లోడ్ రద్దు అయింది
core-download-failed-prepare-download = డౌన్‌లోడ్‌ను సిద్ధం చేయలేకపోయాం
core-download-failed-save-download = డౌన్‌లోడ్‌ను సేవ్ చేయలేకపోయాం

## Disappearing messages.

core-expiry-message-already-expired = ఆ మెసేజ్ గడువు ఇప్పటికే ముగిసింది

## Remote signers.

core-signer-network-changed-try-again = నెట్‌వర్క్ మారింది. మళ్లీ ప్రయత్నించండి.
core-signer-connected-yet = మీ సైనర్ ఇంకా కనెక్ట్ కాలేదు.
core-signer-invalid-bunker-url = Bunker URL సరైనది కాదు: { $error }

## Start menu pins.

core-start-pinned = దాన్ని పిన్ చేయలేరు
core-start-pins-were-arranged-newer = మీ పిన్‌లను ఇంకా కొత్త Vectorలో అమర్చారు. వాటిని మార్చాలంటే అప్‌డేట్ చేయండి
core-start-holds-up-pins = స్టార్ట్ మెనూలో { $max } పిన్‌ల వరకే ఉండవచ్చు

## Settings synced between your devices.

core-sync-archive-full-chats = ఆర్కైవ్ నిండిపోయింది ({ $max } చాట్‌లు)
core-sync-still-syncing-settings-try = మీ సెట్టింగ్‌లు ఇంకా సింక్ అవుతున్నాయి, కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-sync-list-full-would-no = ఈ లిస్ట్ నిండిపోయింది, ఇక ఏదీ జోడించలేరు

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Tor ఎగ్జిట్ ఈ సర్వర్‌కు సమయానికి కనెక్ట్ కాలేకపోయింది.
core-tor-timed-out-building-path = Tor దారి తయారు చేయడానికి చాలా సమయం పట్టింది. మళ్లీ ప్రయత్నించండి.
core-tor-server-refused-connection-from = ఈ సర్వర్ Tor నుండి కనెక్షన్‌ను ఒప్పుకోలేదు.
core-tor-no-tor-exit-allows = ఏ Tor ఎగ్జిట్ ఈ పోర్ట్‌ను అనుమతించదు.
core-tor-exit-find-server = Tor ఎగ్జిట్‌కు ఈ సర్వర్ దొరకలేదు.
core-tor-exit-reach-server = Tor ఎగ్జిట్ ఈ సర్వర్‌కు కనెక్ట్ కాలేకపోయింది.
core-tor-server-closed-connection = ఈ సర్వర్ కనెక్షన్‌ను మూసేసింది.
core-tor-relays-busy-try-again = Tor రిలేలు బిజీగా ఉన్నాయి. మళ్లీ ప్రయత్నించండి.
core-tor-onion-service-found = ఈ ఆనియన్ సర్వీస్ దొరకలేదు.
core-tor-onion-service-online-right = ఈ ఆనియన్ సర్వీస్ ప్రస్తుతం ఆన్‌లైన్‌లో లేదు.
core-tor-reach-onion-service = ఈ ఆనియన్ సర్వీస్‌కు కనెక్ట్ కాలేకపోయాం.
core-tor-onion-service-answered-incorrectly = ఈ ఆనియన్ సర్వీస్ తప్పు జవాబు ఇచ్చింది.
core-tor-onion-service-needs-key = ఈ ఆనియన్ సర్వీస్‌కు కావాల్సిన కీ Vector దగ్గర లేదు.
core-tor-onion-address-valid = ఆ ఆనియన్ అడ్రస్ సరైనది కాదు.
core-tor-reach-server = Tor ఈ సర్వర్‌కు కనెక్ట్ కాలేకపోయింది.
core-tor-needs-data-directories = Torకు దాని డేటా ఫోల్డర్‌లు కావాలి.
core-tor-timed-out-after = { $seconds } సెకన్లు ఆగినా Tor స్పందించలేదు.
core-tor-closed-connection = Tor కనెక్షన్‌ను మూసేసింది.
core-tor-program-port-tor = ఈ పోర్ట్‌లోని ప్రోగ్రామ్ Tor కాదు.
core-tor-refused-vector-connection = Tor Vector కనెక్షన్‌ను ఒప్పుకోలేదు.
core-tor-answered-incorrectly = Tor తప్పు జవాబు ఇచ్చింది.
core-tor-exit-policy-refused-connection = Tor ఎగ్జిట్ నియమాలు ఈ కనెక్షన్‌ను ఒప్పుకోలేదు.
core-tor-exit-reach-server-network = Tor ఎగ్జిట్ ఈ సర్వర్ నెట్‌వర్క్‌కు కనెక్ట్ కాలేకపోయింది.
core-tor-onion-service-descriptor-invalid = ఈ ఆనియన్ సర్వీస్ వివరాలు సరైనవి కావు.
core-tor-waiting-tor-port-open = పోర్ట్ { $port }లో Tor కోసం చూస్తోంది. Tor Browser తెరవండి లేదా torను స్టార్ట్ చేయండి.
core-tor-waiting-tor-open-tor = Tor కోసం చూస్తోంది. Tor Browser తెరవండి లేదా torను స్టార్ట్ చేయండి.
core-tor-vector-built-without-tor = ఈ Vectorలో `tor` ఫీచర్ లేదు.
core-tor-install-via-brew-install = `brew install obfs4proxy`తో ఇన్‌స్టాల్ చేయండి.
core-tor-install-via-apt-install = `apt install obfs4proxy`తో (లేదా మీ డిస్ట్రో ప్యాకేజీ మేనేజర్‌తో) ఇన్‌స్టాల్ చేయండి.
core-tor-download-obfs4proxy-exe-from = torproject.org నుండి `obfs4proxy.exe`ను డౌన్‌లోడ్ చేసి PATHకు జోడించండి.
core-tor-obfs4-supported-android-yet = Androidలో Obfs4 ఇంకా పనిచేయదు.
core-tor-install-obfs4proxy-platform-add = మీ సిస్టమ్‌కు సరిపోయే `obfs4proxy`ను ఇన్‌స్టాల్ చేసి PATHకు జోడించండి.
core-tor-obfs4-bridges-configured-but = Obfs4 బ్రిడ్జ్‌లు పెట్టారు, కానీ `obfs4proxy` (లేదా `lyrebird`) దొరకలేదు. { $hint }
core-tor-not-running = Tor రన్ అవ్వడం లేదు

## Moving your account to another device.

core-transfer-code-look-right-number = ఆ కోడ్ సరిగ్గా లేదు. అందులో ఒక నంబర్, మూడు పదాలు ఉంటాయి, ఉదా. 7-orbit-lemon-stage.
core-transfer-one-code-words-check = “{ $word }” కోడ్‌లో వాడే పదం కాదు. స్పెల్లింగ్ చూసుకోండి.
core-transfer-account-no-key-device = పంపడానికి ఈ ఖాతా కీ ఈ డివైజ్‌లో లేదు
core-transfer-newer-transfer-replaced-one = ఇంకో కొత్త ట్రాన్స్‌ఫర్ మొదలైంది, కాబట్టి ఇది ఆగిపోయింది
core-transfer-no-transfer-running = ఏ ట్రాన్స్‌ఫర్ జరగడం లేదు
core-transfer-codes-match-check-code = కోడ్‌లు కలవలేదు. కోడ్‌ను చూసుకుని మళ్లీ ప్రయత్నించండి.
core-transfer-another-device-tried-use = మరో డివైజ్ ఈ కోడ్‌ను వాడాలని చూసింది, అందుకే ట్రాన్స్‌ఫర్‌ను ఆపేశాం. కొత్త కోడ్‌తో మళ్లీ మొదలుపెట్టండి.
core-transfer-both-devices-signed-new = రెండు డివైజ్‌లూ సైన్ ఇన్ అయి ఉన్నాయి. కొత్త డివైజ్‌లో, సైన్ ఇన్ స్క్రీన్‌లో “మరో డివైజ్‌తో సైన్ ఇన్ చేయండి” ఎంచుకోండి.
core-transfer-neither-device-signed-signed = రెండు డివైజ్‌లలోనూ సైన్ ఇన్ అయి లేరు. సైన్ ఇన్ అయి ఉన్న మీ డివైజ్‌లో సెట్టింగ్‌లు తెరిచి, “మరో డివైజ్‌లో సైన్ ఇన్ చేయండి” ఎంచుకోండి.
core-transfer-other-device-running-different = మీ రెండో డివైజ్‌లో వేరే Vector వెర్షన్ ఉంది. రెండింటినీ అప్‌డేట్ చేసి మళ్లీ ప్రయత్నించండి.
core-transfer-declined-other-device = మీ రెండో డివైజ్‌లో ట్రాన్స్‌ఫర్‌ను వద్దన్నారు.
core-transfer-account-arrive-intact-nothing = ఖాతా సరిగ్గా అందలేదు, కాబట్టి ఏదీ సేవ్ చేయలేదు. మళ్లీ ప్రయత్నించండి.
core-transfer-number-entered-wrong-too = నంబర్‌ను చాలాసార్లు తప్పుగా టైప్ చేశారు. మళ్లీ మొదలుపెట్టండి.
core-transfer-something-went-wrong-between = డివైజ్‌ల మధ్య ఏదో తేడా వచ్చింది. మళ్లీ ప్రయత్నించండి.
core-transfer-both-devices-same-side = రెండు డివైజ్‌లలో ఒకే పక్కను ఎంచుకున్నారు. ఒకటి సైన్ ఇన్ అయి ఉన్నది, రెండోది కొత్తది అయి ఉండాలి.
core-transfer-the-number-was-entered-wrong-too = మీ రెండో డివైజ్‌లో నంబర్‌ను చాలాసార్లు తప్పుగా టైప్ చేశారు. మళ్లీ మొదలుపెట్టండి.
core-transfer-other-device-stopped-waiting = మీ రెండో డివైజ్ ఇక ఎదురుచూడటం లేదు. మళ్లీ మొదలుపెట్టండి.
core-transfer-cancelled-other-device = మీ రెండో డివైజ్‌లో ట్రాన్స్‌ఫర్‌ను రద్దు చేశారు.
core-transfer-lost-connection-relays-check = రిలేలతో కనెక్షన్ పోయింది. మీ ఇంటర్నెట్, డివైజ్ టైమ్ సరిగ్గా ఉన్నాయో లేదో చూడండి.
core-transfer-nothing-happened-while-transfer = కాసేపటిగా ఏమీ జరగలేదు, అందుకే ట్రాన్స్‌ఫర్‌ను ఆపేశాం. మీరు సిద్ధమయ్యాక మళ్లీ మొదలుపెట్టండి.
core-transfer-code-expired-start-again = కోడ్ గడువు ముగిసింది. కొత్త కోడ్ కోసం మళ్లీ మొదలుపెట్టండి.
core-transfer-reach-relays-check-connection = రిలేలకు కనెక్ట్ కాలేకపోయాం. మీ ఇంటర్నెట్ చూసుకుని మళ్లీ ప్రయత్నించండి.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = అది సరైన సర్వర్ అడ్రస్ కాదు.
core-network-enter-b32-i2p-address = .b32.i2p అడ్రస్ టైప్ చేయండి.
core-network-enter-onion-address = .onion అడ్రస్ టైప్ చేయండి.
core-network-addresses-supported-yet = { $kind } అడ్రస్‌లు ఇంకా పనిచేయవు.
core-network-already-running = ఇప్పటికే ఒక నెట్‌వర్క్ రన్ అవుతోంది.
core-network-add-up-8-outproxies = 8 అవుట్‌ప్రాక్సీల వరకే జోడించగలరు.
core-network-enter-name-up-32 = 32 అక్షరాలు దాటని పేరు టైప్ చేయండి.
core-network-enter-b32-i2p-i2p = .b32.i2p లేదా .i2p అడ్రస్ టైప్ చేయండి.
core-network-outproxy-already-list = ఈ అవుట్‌ప్రాక్సీ ఇప్పటికే లిస్ట్‌లో ఉంది.
core-network-keep-one-outproxy-turn = కనీసం ఒక అవుట్‌ప్రాక్సీని ఆన్‌లో ఉంచండి, లేదా “I2P మాత్రమే” ఆన్ చేయండి.
core-network-save-applies-until-vector = దీన్ని సేవ్ చేయలేకపోయాం. Vectorను మళ్లీ స్టార్ట్ చేసే వరకే ఇది పనిచేస్తుంది.
core-network-vector-still-connecting = Vector ఇంకా కనెక్ట్ అవుతోంది.
core-network-still-connecting = { $network } ఇంకా కనెక్ట్ అవుతోంది.
core-network-cant-reach-tor = 127.0.0.1:{ $port }లోని Torకు కనెక్ట్ కాలేకపోతున్నాం.
core-network-i2p-name-router-address = ఈ I2P పేరు మీ రూటర్ అడ్రస్ బుక్‌లో లేదు. దాని .b32.i2p అడ్రస్‌ను వాడండి.
core-network-i2p-address-online-right = ఈ I2P అడ్రస్ ప్రస్తుతం ఆన్‌లైన్‌లో లేదు.
core-network-outproxy-reach-server = { $name } అవుట్‌ప్రాక్సీ ఈ సర్వర్‌కు కనెక్ట్ కాలేకపోయింది.
core-network-no-outproxy-here-allows = ఇక్కడ ఏ అవుట్‌ప్రాక్సీ పోర్ట్ { $port }ను అనుమతించదు.
core-network-timed-out = సమయం అయిపోయింది.
core-network-use-wss-ws-i2p = wss:// వాడండి. .i2p లేదా .onion అడ్రస్ అయితే ws:// కూడా వాడవచ్చు.
core-network-relay-url-must-include = రిలే URLలో హోస్ట్ ఉండాలి
core-network-server-only-reachable-over = ఈ సర్వర్ { $network } ద్వారా మాత్రమే అందుబాటులో ఉంటుంది.
core-network-vector-reach-addresses-yet = Vector ఇంకా { $network } అడ్రస్‌లకు కనెక్ట్ కాలేదు.
core-network-i2p-only-server-off = “I2P మాత్రమే” ఆన్‌లో ఉంది, కాబట్టి ఈ సర్వర్ ఆఫ్‌లో ఉంది.
core-network-i2p-reach-bare-ip = I2P ద్వారా నేరుగా IP అడ్రస్‌కు కనెక్ట్ కాలేరు.
core-network-local-addresses-reachable-over = I2P ద్వారా లోకల్ అడ్రస్‌లకు కనెక్ట్ కాలేరు.
core-network-blocked = బ్లాక్ అయింది: { $detail }
core-network-inside = { $network } లోపల
core-network-through-onion-address = దాని ఆనియన్ అడ్రస్ ద్వారా
core-network-through-i2p-address = దాని I2P అడ్రస్ ద్వారా
core-network-through-tor = Tor ద్వారా
core-network-through-outproxy = { $name } అవుట్‌ప్రాక్సీ ద్వారా
core-network-through-an-outproxy = ఒక అవుట్‌ప్రాక్సీ ద్వారా
core-network-build-include = ఈ బిల్డ్‌లో { $network } లేదు.
core-network-look-up-i2p-only = “I2P మాత్రమే” మోడ్‌లో దీన్ని వెతకలేం.
core-network-relay-no-onion-address = ఈ రిలే దగ్గర ఆనియన్ అడ్రస్ లేదు.
core-network-relay-no-i2p-address = ఈ రిలే దగ్గర I2P అడ్రస్ లేదు.
core-network-relay-onion-address = ఈ రిలే దగ్గర ఆనియన్ అడ్రస్ ఉంది.
core-network-relay-i2p-address = ఈ రిలే దగ్గర I2P అడ్రస్ ఉంది.
core-network-checked-serves = తనిఖీ అయింది. ఇది { $host } అడ్రస్సే.
core-network-address-serve-vector-use = ఈ అడ్రస్ { $host }ది కాదు. Vector దీన్ని వాడదు.
core-network-connect-check-address = ఈ అడ్రస్‌ను తనిఖీ చేయడానికి { $network }కు కనెక్ట్ అవ్వండి.
core-network-server-no-onion-address = ఈ సర్వర్‌కు ఇంకా ఆనియన్ అడ్రస్ లేదు.
core-network-server-no-i2p-address = ఈ సర్వర్‌కు ఇంకా I2P అడ్రస్ లేదు.
core-network-cancelled = రద్దు అయింది.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = ఇమేజ్ చాలా పెద్దది ({ $size } MB). వాల్‌పేపర్ { $max } MB దాటకూడదు.
core-wallpaper-wallpapers-must-image-files = వాల్‌పేపర్‌గా ఇమేజ్ ఫైల్ మాత్రమే పెట్టగలరు.
core-wallpaper-svg-too-complex-use = ఆ SVG వాల్‌పేపర్‌గా వాడలేనంత క్లిష్టంగా ఉంది.
core-wallpaper-no-wallpaper-preview-publish = పంపడానికి వాల్‌పేపర్ లేదు. ముందు ఒక ఇమేజ్ ఎంచుకోండి.
core-wallpaper-upload-failed = వాల్‌పేపర్ అప్‌లోడ్ కాలేదు: { $error }
core-wallpaper-send-wallpaper-check-relays = వాల్‌పేపర్‌ను పంపలేకపోయాం. మీ ఇద్దరికీ ఉమ్మడిగా ఉన్న రిలేలు పనిచేస్తున్నాయో లేదో చూసి, మళ్లీ ప్రయత్నించండి. ({ $error })
core-wallpaper-download-failed = వాల్‌పేపర్ డౌన్‌లోడ్ కాలేదు: { $error }
core-wallpaper-remove-wallpaper-check-relays = వాల్‌పేపర్‌ను తీసేయలేకపోయాం. మీ ఇద్దరికీ ఉమ్మడిగా ఉన్న రిలేలు పనిచేస్తున్నాయో లేదో చూసి, మళ్లీ ప్రయత్నించండి. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = క్లిప్‌బోర్డ్‌ను చదవడం
core-permission-write-clipboard = క్లిప్‌బోర్డ్‌కు రాయడం
core-permission-autoplay-media = మీడియా ఆటోప్లే
core-permission-screen-capture = స్క్రీన్ క్యాప్చర్
core-permission-midi-devices = MIDI డివైజ్‌లు
core-permission-keep-screen = స్క్రీన్ ఆన్‌లో ఉంచడం
core-permission-speaker-selection = స్పీకర్ ఎంపిక
core-permission-light-sensor = లైట్ సెన్సర్
core-permission-access-microphone-voice-chat = వాయిస్ చాట్ లేదా రికార్డింగ్ కోసం మీ మైక్రోఫోన్‌ను యాక్సెస్ చేయడం
core-permission-access-camera-video-calls = వీడియో కాల్స్ లేదా ఫోటోల కోసం మీ కెమెరాను యాక్సెస్ చేయడం
core-permission-access-device-location = మీ డివైజ్ లొకేషన్‌ను యాక్సెస్ చేయడం
core-permission-read-text-from-clipboard = మీ క్లిప్‌బోర్డ్ నుండి టెక్స్ట్ చదవడం
core-permission-copy-text-clipboard = మీ క్లిప్‌బోర్డ్‌కు టెక్స్ట్ కాపీ చేయడం
core-permission-enter-fullscreen-mode = ఫుల్ స్క్రీన్‌లోకి వెళ్లడం
core-permission-automatically-play-audio-video = ఆడియో, వీడియోను ఆటోమేటిక్‌గా ప్లే చేయడం
core-permission-capture-screen-window = మీ స్క్రీన్ లేదా విండోను క్యాప్చర్ చేయడం
core-permission-connect-midi-instruments-controllers = MIDI వాయిద్యాలకు, కంట్రోలర్‌లకు కనెక్ట్ అవ్వడం
core-permission-play-video-floating-window = చిన్న విండోలో వీడియో ప్లే చేయడం
core-permission-prevent-screen-from-sleeping = మీ స్క్రీన్ ఆఫ్ అవ్వకుండా చూడటం
core-permission-choose-which-speaker-use = ఆడియో ఏ స్పీకర్‌లో రావాలో ఎంచుకోవడం
core-permission-detect-device-acceleration-movement = డివైజ్ కదలికలను గుర్తించడం
core-permission-detect-device-rotation-orientation = డివైజ్ ఎటు తిరిగిందో గుర్తించడం
core-permission-access-compass-magnetic-field = కంపాస్, మాగ్నెటిక్ ఫీల్డ్ డేటాను యాక్సెస్ చేయడం
core-permission-detect-ambient-light-levels = చుట్టూ ఎంత వెలుతురు ఉందో గుర్తించడం
core-permission-connect-bluetooth-devices = బ్లూటూత్ డివైజ్‌లకు కనెక్ట్ అవ్వడం
core-permission-camera = కెమెరా
core-permission-location = లొకేషన్
core-permission-fullscreen = ఫుల్ స్క్రీన్
core-permission-accelerometer = యాక్సిలరోమీటర్
core-permission-gyroscope = గైరోస్కోప్
core-permission-magnetometer = మాగ్నెటోమీటర్
core-permission-bluetooth = బ్లూటూత్

## Mini Apps.

core-miniapp-listing-keeps-app-id = స్టోర్‌లో పెట్టిన యాప్ IDని మార్చలేరు
core-miniapp-only-publisher-edit-listing = యాప్ పేజీని పబ్లిష్ చేసినవారే ఎడిట్ చేయగలరు
core-miniapp-realtime-unavailable = రియల్‌టైమ్ అందుబాటులో లేదు: { $error }
core-miniapp-not-community-channel = కమ్యూనిటీ ఛానెల్ కాదు
core-miniapp-invalid-mini-app = మినీ యాప్ సరైనది కాదు: { $error }
core-miniapp-invalid-manifest-too-large = మ్యానిఫెస్ట్ సరైనది కాదు: చాలా పెద్దది
core-miniapp-invalid-manifest = మ్యానిఫెస్ట్ సరైనది కాదు: { $error }
core-search-prepare-failed = వెతకడం మొదలుపెట్టలేకపోయాం: { $error }
core-search-query-failed = వెతకలేకపోయాం: { $error }
core-signer-not-answering = మీ సైనర్ స్పందించడం లేదు. అది తెరిచి ఉందా, ఆన్‌లైన్‌లో ఉందా చూడండి.
core-signer-undecided = మీ సైనర్‌కు సమయానికి సమాధానం రాలేదు. అక్కడ రిక్వెస్ట్‌ను ఒప్పుకుని, మళ్లీ ప్రయత్నించండి.
core-signer-relays-unreachable = మీ సైనర్ రిలేలలో దేన్నీ చేరుకోలేకపోయాం. మీ కనెక్షన్ చూడండి.
core-signer-declined = మీ సైనర్ దీన్ని తిరస్కరించింది.
core-signer-dismissed = సమాధానం ఇవ్వకముందే మీ సైనర్ మూసుకుపోయింది.
core-signer-needs-foreground = మీ సైనర్‌కు మీ అనుమతి కావాలి. Vectorను తెరిచి, మళ్లీ ప్రయత్నించండి.
core-signer-missing = మీ సైనర్ యాప్ ఇప్పుడు ఇన్‌స్టాల్ అయి లేదు. దాన్ని మళ్లీ ఇన్‌స్టాల్ చేసి ప్రయత్నించండి.
