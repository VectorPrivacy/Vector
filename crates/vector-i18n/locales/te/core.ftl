### te: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = అప్‌లోడ్ నిలిచిపోయింది: { $server } { $seconds }సె పాటు ఏమీ స్వీకరించలేదు ({ $total } బైట్లలో { $sent } పంపబడ్డాయి)
core-upload-stalled-received-all-bytes = అప్‌లోడ్ నిలిచిపోయింది: { $server } మొత్తం { $total } బైట్లను అందుకుంది కానీ { $seconds }సెలో స్పందించలేదు
core-upload-request-failed = అప్‌లోడ్ అభ్యర్థన విఫలమైంది: { $error }
core-upload-no-upload-attempts-were = అప్‌లోడ్ ప్రయత్నాలు ఏవీ జరగలేదు
core-upload-accepted-upload-but-blob = { $server } అప్‌లోడ్‌ను స్వీకరించింది కానీ బ్లాబ్ తిరిగి పొందలేము
core-upload-no-media-server-configured = మీడియా సర్వర్ ఏదీ కాన్ఫిగర్ చేయలేదు.
core-upload-accept-files = { $host } { $kind } ఫైళ్లను స్వీకరించదు.
core-upload-refused-files-before = { $host } ఇంతకు ముందు { $size } ఫైళ్లను తిరస్కరించింది.
core-upload-today-upload-allowance-used = { $host } లో ఈరోజు { $limit } అప్‌లోడ్ పరిమితి పూర్తయింది (ఇప్పటివరకు { $used } అప్‌లోడ్ అయింది). ఇది UTC అర్ధరాత్రి రీసెట్ అవుతుంది.
core-upload-today-s-upload-allowance-on-is = { $host } లో ఈరోజు అప్‌లోడ్ పరిమితి పూర్తయింది. ఇది UTC అర్ధరాత్రి రీసెట్ అవుతుంది.
core-upload-storage-full-delete-some = { $host } లో మీ స్టోరేజ్ నిండిపోయింది ({ $limit } లో { $used }). అక్కడ కొన్ని ఫైళ్లను తొలగించండి లేదా మరో సర్వర్‌ను ఉపయోగించండి.
core-upload-storage-full = { $host } లో మీ స్టోరేజ్ నిండిపోయింది.
core-upload-allows-files-up-account = { $host } మీ ఖాతాకు { $limit } వరకు ఫైళ్లను అనుమతిస్తుంది.
core-upload-accept-file-large = { $host } ఇంత పెద్ద ఫైల్‌ను స్వీకరించదు.
core-upload-accept-kind-file = { $host } ఈ రకమైన ఫైల్‌ను స్వీకరించదు.
core-upload-only-takes-uploads-from = { $host } తనకు తెలిసిన Vector ఖాతాల నుండి మాత్రమే అప్‌లోడ్‌లను స్వీకరిస్తుంది. { $detail }
core-upload-rate-limiting-try-again = { $host } మిమ్మల్ని రేట్-లిమిట్ చేస్తోంది; { $seconds }సె తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-is-rate-limiting-you-try-again = { $host } మిమ్మల్ని రేట్-లిమిట్ చేస్తోంది; కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-out-space = { $host } లో స్థలం అయిపోయింది.
core-upload-blocked-file = { $host } ఈ ఫైల్‌ను బ్లాక్ చేసింది.
core-upload-vector-checking-time-relays = Vector మీ రిలేలతో సమయాన్ని తనిఖీ చేస్తోంది; కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి.
core-upload-turn-decentralised-clock-settings = సెట్టింగ్‌లలో వికేంద్రీకృత గడియారాన్ని ఆన్ చేయండి, లేదా ఈ పరికరం గడియారాన్ని ఆటోమేటిక్‌గా అప్‌డేట్ అయ్యేలా సెట్ చేయండి.
core-upload-rejected-upload-signature-timestamp = { $host } అప్‌లోడ్ సంతకం టైమ్‌స్టాంప్‌ను తిరస్కరించింది — ఈ పరికరం గడియారం తప్పుగా ఉండవచ్చు.
core-upload-rejected-upload-authorization = { $host } అప్‌లోడ్ అధికారాన్ని తిరస్కరించింది ({ $detail }).
core-upload-hit-internal-error = { $host } లో అంతర్గత లోపం ఏర్పడింది.
core-upload-refused-vector-upload-signature = { $host } Vector అప్‌లోడ్ సంతకాన్ని తిరస్కరించింది ({ $detail }).
core-upload-having-trouble-http = { $host } లో సమస్య ఉంది (HTTP { $status }).
core-upload-request-failed-short = అప్‌లోడ్ అభ్యర్థన విఫలమైంది
core-upload-cancelled = అప్‌లోడ్ రద్దు చేయబడింది
core-upload-stalled = అప్‌లోడ్ నిలిచిపోయింది
core-upload-stopped-accepting-file-mid = { $host } ఫైల్‌ను మధ్యలోనే స్వీకరించడం ఆపేసింది.
core-upload-could-not-reached = { $host } ను చేరుకోలేకపోయాం.
core-upload-altered-file-instead-storing = { $host } ఫైల్‌ను నిల్వ చేయకుండా మార్చేసింది.
core-upload-no-media-server-is-configured-add = మీడియా సర్వర్ ఏదీ కాన్ఫిగర్ చేయలేదు. సెట్టింగ్‌లు → నెట్‌వర్క్‌లో ఒకటి జోడించండి.
core-upload-no-media-server-accepted = ఏ మీడియా సర్వర్ ఫైల్‌ను స్వీకరించలేదు:
core-upload-i2p-only-media-servers = I2P-మాత్రమే ఆన్‌లో ఉంది, కాబట్టి మీ మీడియా సర్వర్లు ఆఫ్‌లో ఉన్నాయి.
core-upload-take-uploads-from-account = { $host } ఈ ఖాతా నుండి అప్‌లోడ్‌లను స్వీకరించదు.
core-upload-allows-files-up = { $host } { $bytes } వరకు ఫైళ్లను అనుమతిస్తుంది.
core-upload-invalid-server-url = చెల్లని సర్వర్ URL: { $error }
core-upload-clock-slow = ఈ పరికరం గడియారం సుమారు { $span } వెనుకబడి ఉందని { $host } చెబుతోంది. { $hint }
core-upload-clock-fast = ఈ పరికరం గడియారం సుమారు { $span } ముందుకు ఉందని { $host } చెబుతోంది. { $hint }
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
core-media-server-url-must-use-https = URL https:// లేదా http:// ఉపయోగించాలి
core-media-server-url-must-include-host = URLలో హోస్ట్ ఉండాలి
core-media-server-invalid-url = చెల్లని URL: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = ఈ సందేశం ప్రతిస్పందనల పరిమితికి చేరుకుంది
core-reaction-used-all-new-reactions = ఈ సందేశంపై మీ కొత్త ప్రతిస్పందనలన్నీ ఉపయోగించారు

## One-to-one calls.

core-call-calls-not-available = కాల్స్ అందుబాటులో లేవు
core-call-voice-available-platform-yet = ఈ ప్లాట్‌ఫామ్‌లో వాయిస్ ఇంకా అందుబాటులో లేదు
core-call-not-available-platform = ఈ ప్లాట్‌ఫామ్‌లో అందుబాటులో లేదు
core-call-not-valid-npub = చెల్లుబాటు అయ్యే npub కాదు
core-call-leave-voice-channel-first = ముందు వాయిస్ ఛానెల్‌ను వదిలివేయండి
core-call-already-call = ఇప్పటికే కాల్‌లో ఉన్నారు
core-call-no-incoming-call-accept = స్వీకరించడానికి ఇన్‌కమింగ్ కాల్ లేదు
core-call-no-call = కాల్ లేదు
core-call-they-cannot-receive-video = వారు వీడియో స్వీకరించలేరు
core-call-screen-recording-off-vector = సిస్టమ్ సెట్టింగ్‌లలో Vectorకు స్క్రీన్ రికార్డింగ్ ఆఫ్‌లో ఉంది

## Voice channels in a community.

core-voice-not-call = ఈ కాల్‌లో లేరు
core-voice-unavailable = వాయిస్ అందుబాటులో లేదు: { $error }
core-voice-end-call-first = ముందు మీ కాల్‌ను ముగించండి
core-voice-channel = అది వాయిస్ ఛానెల్ కాదు
core-voice-channel-key-hasn-arrived = ఈ ఛానెల్ కీ ఇంకా రాలేదు
core-voice-connect-channel = మీరు ఈ ఛానెల్‌కు కనెక్ట్ కాలేరు
core-voice-share-video-channel = మీరు ఈ ఛానెల్‌లో వీడియోను షేర్ చేయలేరు
core-voice-not-in-that-call = ఆ కాల్‌లో లేరు
core-voice-moderator-muted-call = ఈ కాల్‌లో ఒక మోడరేటర్ మిమ్మల్ని మ్యూట్ చేశారు
core-voice-moderator-deafened-call = ఈ కాల్‌లో ఒక మోడరేటర్ మిమ్మల్ని డెఫెన్ చేశారు
core-voice-video-ready-call-yet = ఈ కాల్‌లో వీడియో ఇంకా సిద్ధంగా లేదు
core-voice-they-share-video-here = వారు ఇక్కడ వీడియోను షేర్ చేయలేరు
core-voice-no-such-channel = అలాంటి ఛానెల్ లేదు

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = ఒకే సందేశంలో { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-window = విండోలో { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-trips = { $thresholds } వద్ద ట్రిప్ అవుతుంది.
core-preset-list-matched-whole-words = జాబితాలో { $count ->
    [one] { $count } పదం
   *[other] { $count } పదాలు
}, * తో చుట్టితే తప్ప పూర్తి పదాలుగా సరిపోల్చబడతాయి.
core-preset-link-domains = లింక్ డొమైన్‌లు
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } డొమైన్
   *[other] { $count } డొమైన్‌లు
} బ్లాక్ చేయబడ్డాయి, సబ్‌డొమైన్‌లతో సహా.
core-preset-same-message-repeated = ఒకే సందేశం పునరావృతం
core-preset-one-account-posting-same = ఒక ఖాతా { $minutes ->
    [one] { $minutes } నిమిషం
   *[other] { $minutes } నిమిషాల
} లోపల ఒకే విషయాన్ని మళ్లీ మళ్లీ పోస్ట్ చేస్తోంది. పెద్ద/చిన్న అక్షరాలు, విరామచిహ్నాలు, అంకెలు పరిగణించబడవు, కాబట్టి వాటిని మార్చినా ప్రయోజనం లేదు.
core-preset-one-account-posting-the-same-thing = ఒక ఖాతా ఒకే విషయాన్ని మళ్లీ మళ్లీ పోస్ట్ చేస్తోంది. పెద్ద/చిన్న అక్షరాలు, విరామచిహ్నాలు, అంకెలు పరిగణించబడవు, కాబట్టి వాటిని మార్చినా ప్రయోజనం లేదు.
core-preset-posting-too-fast = చాలా వేగంగా పోస్ట్ చేయడం
core-preset-one-account-messages-counted = ఒక ఖాతా సందేశాలు, వాటిలో ఏముందనే దానితో సంబంధం లేకుండా, ఏ { $seconds ->
    [one] { $seconds } సెకను
   *[other] { $seconds } సెకన్ల
} వ్యవధిలోనైనా లెక్కించబడతాయి.
core-preset-mass-tagging = సామూహిక ట్యాగింగ్
core-preset-how-many-distinct-people = ఒక సందేశం ఎంతమంది వేర్వేరు వ్యక్తుల పేర్లను పేర్కొంటుంది. ఒకే వ్యక్తిని పదే పదే ట్యాగ్ చేస్తే ఒక్కసారిగానే లెక్కిస్తారు.
core-preset-many-accounts-one-line = చాలా ఖాతాలు, ఒకే వాక్యం
core-preset-more-separate-accounts-posting = { $count } లేదా అంతకంటే ఎక్కువ వేర్వేరు ఖాతాలు ఒకే సమయంలో ఒకే వాక్యాన్ని పోస్ట్ చేస్తున్నాయి. ఇది రైడ్ తీరు.
core-preset-join-flood = చేరికల వరద
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } నిమిషం
   *[other] { $minutes } నిమిషాల
} లోపల { $count } లేదా అంతకంటే ఎక్కువ చేరికలు.
core-preset-new-account = కొత్త ఖాతా
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } గంట
   *[other] { $hours } గంటల
} కంటే తక్కువ క్రితం చేరారు.
core-preset-barely-posted = దాదాపు పోస్ట్ చేయలేదు
core-preset-posted-most = గరిష్టంగా { $count ->
    [one] { $count } సందేశం
   *[other] { $count } సందేశాలు
} మాత్రమే పోస్ట్ చేశారు.
core-preset-someone-posts-word-from = మీ జాబితాలోని పదాన్ని ఎవరైనా పోస్ట్ చేస్తారు.
core-preset-words-catch = పట్టుకోవాల్సిన పదాలు
core-preset-one-per-line-use = ఒక లైన్‌కు ఒకటి. పొడవైన పదాల లోపల సరిపోల్చడానికి *word* ఉపయోగించండి.
core-preset-someone-posts-link-domain = మీ జాబితాలోని డొమైన్‌కు లింక్‌ను ఎవరైనా పోస్ట్ చేస్తారు.
core-preset-domains-block = బ్లాక్ చేయాల్సిన డొమైన్‌లు
core-preset-one-per-line-matches = ఒక లైన్‌కు ఒకటి. డొమైన్‌ను, దాని సబ్‌డొమైన్‌లను సరిపోల్చుతుంది.
core-preset-one-account-posting-same-thing-over-over = ఒక ఖాతా అరగంట లోపల ఒకే విషయాన్ని మళ్లీ మళ్లీ పోస్ట్ చేస్తోంది. పెద్ద/చిన్న అక్షరాలు, విరామచిహ్నాలు, అంకెలు పరిగణించబడవు, కాబట్టి వాటిని మార్చినా ప్రయోజనం లేదు.
core-preset-one-message-naming-crowd = ఒక సందేశం గుంపును పేర్కొంటోంది. వేర్వేరు వ్యక్తులను లెక్కిస్తుంది, కాబట్టి ఒకరిని ఇరవై సార్లు పింగ్ చేసినా ఒక్కరే; చిరాకు కలిగించేదే కానీ రైడ్ కాదు.
core-preset-one-account-posting-faster = ఒక ఖాతా ఏం చెబుతున్నా సరే, ఒక వ్యక్తి సహజంగా టైప్ చేయగలిగే దానికంటే వేగంగా పోస్ట్ చేస్తోంది. ప్రతిసారీ భిన్నంగా కనిపించేలా తన టెక్స్ట్‌ను కొద్దిగా మార్చే స్పామర్‌ను పట్టుకుంటుంది.
core-preset-over-how-many-seconds = ఎన్ని సెకన్ల వ్యవధిలో
core-preset-span-counts-within-10 = లెక్కించే వ్యవధి. 10 అకస్మాత్తు ఉధృతిని పట్టుకుంటుంది; 60 నిరంతర వరదను పట్టుకుంటుంది.
core-preset-separate-accounts-posting-same = వేర్వేరు ఖాతాలు ఒకే సమయంలో ఒకే వాక్యాన్ని పోస్ట్ చేస్తున్నాయి. ఇది రైడ్ తీరు.
core-preset-vector-defaults = Vector డిఫాల్ట్‌లు
core-preset-raid-detection-running-here = రైడ్ గుర్తింపు ఇక్కడ ఇప్పటికే నడుస్తోంది. ప్రతి నియమాన్ని చదవడానికి దీన్ని తెరవండి, లేదా మీ స్వంత వెర్షన్‌ను సేవ్ చేయండి.
core-preset-swarm-fresh-accounts-posting = కొత్త ఖాతాల గుంపు ఒకే వాక్యాన్ని పోస్ట్ చేస్తోంది
core-preset-built-anti-raid-policy = అంతర్నిర్మిత యాంటీ-రైడ్ పాలసీ: రైడ్‌లను ముందుగానే గుర్తించి, త్వరగా చర్య తీసుకోవడానికి అనుమానితుల జాబితాతో మిమ్మల్ని అప్రమత్తం చేస్తుంది.
core-preset-what-these-rules-do = ఈ నియమాలు ఏం చేస్తాయి
core-preset-every-rule-runs-here = ఇక్కడ నడిచే ప్రతి నియమం, వరుస క్రమంలో.
core-preset-how-much-takes-trip = నియమం ట్రిప్ అవ్వడానికి ఎంత కావాలి, ఫలితంపై ఎంత నమ్మకం ఉంది.
core-preset-scam-links = స్కామ్ లింక్‌లు
core-preset-blocks-link-shorteners-redirectors = స్కామ్‌లు దాక్కునే లింక్ షార్టెనర్‌లను, రీడైరెక్టర్‌లను బ్లాక్ చేస్తుంది.
core-preset-claim-airdrop-bit-ly = మీ ఎయిర్‌డ్రాప్‌ను bit.ly/… లో పొందండి
core-preset-only-catches-shorteners-bundled = అంతర్నిర్మిత జాబితాలోని షార్టెనర్‌లను, మీరు జోడించిన డొమైన్‌లను మాత్రమే పట్టుకుంటుంది.
core-preset-also-block-these-domains = ఈ డొమైన్‌లను కూడా బ్లాక్ చేయండి
core-preset-one-per-line-bundled = ఒక లైన్‌కు ఒకటి. అంతర్నిర్మిత షార్టెనర్ జాబితా ఎల్లప్పుడూ ఉంటుంది.
core-preset-never-flag-these-domains = ఈ డొమైన్‌లను ఎప్పుడూ ఫ్లాగ్ చేయవద్దు
core-preset-own-links-docs-anything = మీ స్వంత లింక్‌లు, డాక్యుమెంట్‌లు, మీరు నమ్మే ఏదైనా.
core-preset-no-spam = స్పామ్ వద్దు
core-preset-same-message-over-over = ఒకే సందేశం మళ్లీ మళ్లీ, ఒక ఖాతా నుండి లేదా చాలా ఖాతాల నుండి.
core-preset-same-pitch-twelve-times = అదే ప్రచారం, పన్నెండు సార్లు
core-preset-counts-shapes-not-words = పదాలను కాదు, ఆకృతులను లెక్కిస్తుంది: పెద్ద/చిన్న అక్షరాలు, విరామచిహ్నాలు, అంకెలు మార్చినా స్పామర్‌కు ప్రయోజనం ఉండదు.
core-preset-word-filter = పద ఫిల్టర్
core-preset-any-list-words-choose = మీరు ఎంచుకునే ఏ పదాల జాబితా అయినా, ఛానెల్ వారీ మినహాయింపులతో.
core-preset-spoilers-slurs-scam-phrase = స్పాయిలర్లు, దూషణలు, లేదా స్కామ్ పదబంధం
core-preset-whole-words-default-filtering = డిఫాల్ట్‌గా పూర్తి పదాలు, కాబట్టి "art" ను ఫిల్టర్ చేస్తే "start" ను వదిలేస్తుంది.
core-preset-allowed-these-channels = ఈ ఛానెల్‌లలో అనుమతించబడింది
core-preset-filter-ignores-these-channels = ఫిల్టర్ ఈ ఛానెల్‌లను పూర్తిగా విస్మరిస్తుంది.
core-preset-mass-tagging-name = సామూహిక ట్యాగింగ్
core-preset-one-message-names-crowd = ఒక వ్యక్తిని కాకుండా గుంపును పేర్కొనే ఒక సందేశం.
core-preset-post-tagging-twelve-people = ఒకేసారి పన్నెండు మందిని ట్యాగ్ చేసే పోస్ట్
core-preset-counts-distinct-people-per = ప్రతి సందేశంలో వేర్వేరు వ్యక్తులను లెక్కిస్తుంది: ఒకరిని ఇరవై సార్లు పింగ్ చేస్తే ఒక్కరిగానే లెక్క, ఎందుకంటే అది నిజం.
core-preset-announcement-channels-where-tagging = అందరినీ ట్యాగ్ చేయడమే ఉద్దేశ్యమైన ప్రకటన ఛానెల్‌లు.
core-preset-rate-limit = రేట్ లిమిట్
core-preset-too-many-messages-too = ఒక ఖాతా నుండి, ఏం చెప్పినా సరే, చాలా సందేశాలు చాలా వేగంగా.
core-preset-twelve-messages-ten-seconds = పది సెకన్లలో పన్నెండు సందేశాలు
core-preset-counts-messages-not-content = కంటెంట్‌ను కాదు, సందేశాలను లెక్కిస్తుంది: చురుకైన ఛానెల్‌లో వేగంగా టైప్ చేసేవారు దీన్ని ట్రిప్ చేయవచ్చు, కాబట్టి ప్రారంభించే ముందు ప్రివ్యూ చూడండి.
core-preset-start-from-scratch = మొదటి నుండి ప్రారంభించండి
core-preset-empty-policy-name-add = ఖాళీ పాలసీ. దానికి పేరు పెట్టండి, మీకు కావలసిన నియమాలను జోడించండి, ఏదైనా నడవడానికి ముందు ప్రివ్యూ చూడండి.
core-preset-whatever-community-actually-needs = ఈ కమ్యూనిటీకి నిజంగా ఏది అవసరమో అది
core-preset-policy-no-rules-catches = నియమాలు లేని పాలసీ ఏదీ పట్టుకోదు, ప్రివ్యూ కూడా అదే చెబుతుంది.
core-preset-policy-name = పాలసీ పేరు
core-preset-what-will-see-list = జాబితాలో మీకు కనిపించేది.
core-preset-add-many-like-any = మీకు నచ్చినన్ని జోడించండి. వాటిలో ఏ ఒక్కటైనా స్వయంగా దోషిగా నిర్ధారించగలదు.
core-preset-these-channels-ignored-entirely = ఈ ఛానెల్‌లు పూర్తిగా విస్మరించబడతాయి.
core-preset-new-policy = కొత్త పాలసీ
core-preset-words = పదాలు
core-preset-patterns = ప్యాటర్న్‌లు
core-preset-rules = నియమాలు
core-preset-expressions = ప్రతి సందేశంతో సరిపోల్చబడిన { $count ->
    [one] { $count } ఎక్స్‌ప్రెషన్.
   *[other] { $count } ఎక్స్‌ప్రెషన్‌లు.
}
core-preset-hits = { $count ->
    [one] { $count } హిట్
   *[other] { $count } హిట్‌లు
}
core-preset-then = { $first }, ఆ తర్వాత { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = ఇతర { $count ->
    [one] { $count } సభ్యునితో
   *[other] { $count } సభ్యులతో
} ఒకే సందేశాన్ని పోస్ట్ చేశారు — “{ $quoted }”
core-policy-joined-burst = { $count } మంది ఒక్కసారిగా చేరిన వారిలో ఒకరు
core-policy-barely-posted = దాదాపు పోస్ట్ చేయలేదు
core-policy-repeated-one-message-times = ఒకే సందేశాన్ని { $count ->
    [one] ఒకసారి
   *[other] { $count } సార్లు
} పునరావృతం చేశారు
core-policy-posted-flagged-link = { $count ->
    [one] { $count } ఫ్లాగ్ చేసిన లింక్‌ను
   *[other] { $count } ఫ్లాగ్ చేసిన లింక్‌లను
} పోస్ట్ చేశారు
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } ఫ్లాగ్ చేసిన లింక్‌ను
   *[other] { $count } ఫ్లాగ్ చేసిన లింక్‌లను
} పోస్ట్ చేశారు: { $domains }
core-policy-used-time = { $name } ఉపయోగించారు { $count ->
    [one] (ఒకసారి)
   *[other] ({ $count } సార్లు)
}
core-policy-matched-rule = { $rule } నియమానికి సరిపోలింది
core-policy-long-standing-member = చాలా కాలంగా ఉన్న సభ్యుడు
core-policy-sent-messages = { $seconds }సెలో { $count ->
    [one] { $count } సందేశం
   *[other] { $count } సందేశాలు
} పంపారు

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = కమ్యూనిటీ యజమాని
core-raid-holds-role = రోల్ ఉంది
core-raid-posted-same-message-other = ఇతర { $count ->
    [one] { $count } సభ్యునితో
   *[other] { $count } సభ్యులతో
} ఒకే సందేశాన్ని పోస్ట్ చేశారు
core-raid-joined-last-24h = గత 24 గంటల్లో చేరారు
core-raid-never-posted = ఎప్పుడూ పోస్ట్ చేయలేదు
core-raid-only-message = కేవలం { $count ->
    [one] { $count } సందేశం
   *[other] { $count } సందేశాలు
}
core-raid-repeats-one-message = ఒకే సందేశాన్ని పునరావృతం చేస్తున్నారు
core-raid-long-standing-active-member = చాలా కాలంగా ఉన్న, చురుకైన సభ్యుడు
core-raid-varied-conversation-history = వైవిధ్యమైన సంభాషణ చరిత్ర

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = కమ్యూనిటీ ఐకాన్‌లు లేదా బ్యానర్‌లకు SVG మద్దతు లేదు
core-community-relay-stopped-answering = రిలే స్పందించడం ఆపేసింది
core-community-still-connecting-wait-moment = { $network } ఇంకా కనెక్ట్ అవుతోంది. కాసేపు ఆగి మళ్లీ ప్రయత్నించండి.
core-community-none-community-relays-reachable = ఈ కమ్యూనిటీ రిలేలలో ఏవీ { $network } లో చేరుకోలేవు.
core-community-no-relay-accepted-event = ఏ రిలే ఈవెంట్‌ను స్వీకరించలేదు
core-community-no-relay-accepted-the-event-within = { $seconds }సెలో ఏ రిలే ఈవెంట్‌ను స్వీకరించలేదు
core-community-only-community-staff-hold = ఈ కమ్యూనిటీ రైట్ కీ కమ్యూనిటీ సిబ్బంది వద్ద మాత్రమే ఉంటుంది; మీ ప్రమోషన్‌ను మళ్లీ పంపమని అడ్మిన్‌ను అడగండి
core-community-already-invite-link-labeled = “{ $label }” అనే లేబుల్‌తో మీకు ఇప్పటికే ఆహ్వాన లింక్ ఉంది. వేరే లేబుల్ ఎంచుకోండి.
core-community-needs-permission = { $action } కు “{ $permission }” అనుమతి అవసరం
core-community-category-needs-name = కేటగిరీకి పేరు ఉండాలి
core-community-holds-most-categories = ఒక కమ్యూనిటీలో గరిష్టంగా { $max } కేటగిరీలు ఉండవచ్చు
core-community-no-room-another-category = మరో కేటగిరీకి స్థలం లేదు
core-community-no-room-between-those = ఆ కేటగిరీల మధ్య స్థలం లేదు
core-community-no-room-between-those-channels = ఆ ఛానెల్‌ల మధ్య స్థలం లేదు
core-community-category-sets-own-permissions = ఈ కేటగిరీ తన స్వంత అనుమతులను సెట్ చేస్తుంది, కాబట్టి దానిలోని ఛానెల్‌కు వాటిపై “రోల్‌లను నిర్వహించండి” అనుమతి అవసరం
core-community-duplicate-private-channel-read = మీరు చదవలేని ప్రైవేట్ ఛానెల్‌ను డూప్లికేట్ చేయలేరు
core-community-channel-permissions-set-above = ఈ ఛానెల్‌లో మీ రోల్‌ల కంటే పైస్థాయిలో అనుమతులు సెట్ చేయబడ్డాయి, కాబట్టి మీ కంటే పైన ఉన్నవారు మాత్రమే దీన్ని డూప్లికేట్ చేయగలరు
core-community-channel-made-but-not = ఛానెల్ సృష్టించబడింది, కానీ ప్రతిదీ దానిపైకి కాపీ కాలేదు: { $error }
core-community-no-room-order-these = వీటిని క్రమంలో పెట్టడానికి స్థలం లేదు
core-community-making-channel-private-needs = ఛానెల్‌ను ప్రైవేట్ చేయడానికి కమ్యూనిటీ కొత్త రోల్‌లలో ఉండాలి
core-community-only-edit-private-channel = మీరు చదవగలిగే ప్రైవేట్ ఛానెల్‌ను మాత్రమే సవరించగలరు
core-community-channel-public-every-member = ఛానెల్ పబ్లిక్: ప్రతి సభ్యుడు ఇప్పటికే దీన్ని చదువుతారు
core-community-channel-is-public-every-member-already = ఛానెల్ పబ్లిక్ — ప్రతి సభ్యుడు ఇప్పటికే దీన్ని చదువుతారు
core-community-not-authorized-manage-channel = ఈ ఛానెల్ యాక్సెస్‌ను నిర్వహించడానికి అధికారం లేదు
core-community-channel-no-permission-less = ఈ ఛానెల్‌కు ఇవ్వడానికి అనుమతులు లేని యాక్సెస్ రోల్ లేదు
core-community-channel-public-there-no = ఛానెల్ పబ్లిక్ — ఉపసంహరించడానికి యాక్సెస్ ఏదీ లేదు
core-community-owner-supreme-cannot-removed = యజమాని సర్వోన్నతుడు, వారిని తొలగించలేరు
core-community-channel-access-role-not = ఈ ఛానెల్ యాక్సెస్ రోల్ ఇంకా అమలులోకి రాలేదు — కంట్రోల్ ప్లేన్ అందించిన తర్వాత మళ్లీ ప్రయత్నించండి
core-community-we-hold-no-key = ఈ ఛానెల్‌కు మా వద్ద కీ లేదు, కాబట్టి దాన్ని రొటేట్ చేయలేము
core-community-roster-read-whole-no = రోస్టర్‌ను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఇంకా ఏ ఛానెల్ రొటేట్ కాలేదు
core-community-the-roster-couldn-t-be-read = రోస్టర్‌ను పూర్తిగా చదవలేకపోయాం, కాబట్టి ఇంకా ఏ ఛానెల్ రొటేట్ కాలేదు; తదుపరి ఫాలోలో మళ్లీ ప్రయత్నిస్తాం
core-community-too-many-invite-links = సింక్ చేయడానికి ఆహ్వాన లింక్‌లు చాలా ఎక్కువ ఉన్నాయి: ముందు కొన్నింటిని రద్దు చేయండి, లేదా గడువు ముగియనివ్వండి
core-community-private-channel-key-not = ఈ ప్రైవేట్ ఛానెల్ కీ ఇంకా రాలేదు
core-community-copy-invite-list-read = మీ ఆహ్వాన జాబితా కాపీని చదవలేకపోయాం, కాబట్టి దానిపై తిరిగి రాయలేదు: { $error }
core-community-channel-pins-sealed-under = ఈ ఛానెల్ పిన్‌లు మీ వద్ద లేని కీతో సీల్ చేయబడ్డాయి; పిన్ చేస్తే అవి చెరిగిపోతాయి
core-community-channel-already-holds-pins = ఈ ఛానెల్‌లో ఇప్పటికే { $max } పిన్‌లు ఉన్నాయి; ముందు ఒకదాన్ని అన్‌పిన్ చేయండి
core-community-message-not-found-device = ఈ పరికరం చరిత్రలో సందేశం కనుగొనబడలేదు
core-community-message-wrap-no-longer = సందేశం ర్యాప్‌ను ఈ కమ్యూనిటీ రిలేలు ఇకపై అందించడం లేదు
core-community-message-from-key-epoch = ఆ సందేశం ఈ పరికరం వద్ద ఇకపై లేని కీ ఎపోక్‌కు చెందినది
core-community-message-seal-form-cannot = ఈ సందేశం సీల్ రూపాన్ని పిన్ చేయలేరు
core-community-message-proof-did-not = ఈ సందేశం రుజువు ధృవీకరించబడలేదు
core-community-message-from-root-epoch = ఆ సందేశం ఈ పరికరం వద్ద ఇకపై లేని రూట్ ఎపోక్‌కు చెందినది
core-community-no-invite-list-found = రద్దు చేయడానికి ఆహ్వాన జాబితా కనుగొనబడలేదు
core-community-control-plane-read-whole = కంట్రోల్ ప్లేన్‌ను పూర్తిగా చదవలేకపోయాం
core-community-invite-expired = ఈ ఆహ్వానం గడువు ముగిసింది
core-community-invite-link-been-revoked = ఈ ఆహ్వాన లింక్ రద్దు చేయబడింది
core-community-invite-bundle-not-found = రిలేలలో ఆహ్వాన బండిల్ కనుగొనబడలేదు
core-community-timed-out-here-until = మీరు { $time } వరకు ఇక్కడ టైమ్‌అవుట్‌లో ఉన్నారు
core-community-not-authorized-kick-member = ఈ సభ్యుడిని కిక్ చేయడానికి అధికారం లేదు
core-community-only-time-out-members = “సభ్యులకు టైమ్‌అవుట్ ఇవ్వండి” అనుమతితో మీ కింద ఉన్న సభ్యులను మాత్రమే టైమ్‌అవుట్ చేయగలరు
core-community-nickname-hold-line-breaks = మారుపేరులో లైన్ బ్రేక్‌లు లేదా కంట్రోల్ అక్షరాలు ఉండకూడదు
core-community-nickname-most-characters = మారుపేరు గరిష్టంగా { $max } అక్షరాలు ఉండవచ్చు
core-community-change-nickname-here = మీరు ఇక్కడ మీ మారుపేరును మార్చలేరు
core-community-only-change-nicknames-members = “మారుపేర్లను నిర్వహించండి” అనుమతితో మీ కింద ఉన్న సభ్యుల మారుపేర్లను మాత్రమే మార్చగలరు
core-community-do-not-outrank-member = మీరు ఈ సభ్యుని కంటే ఉన్నత స్థాయిలో లేరు
core-community-rescuing-stranded-members-requires = చిక్కుకుపోయిన సభ్యులను రక్షించడానికి రొటేషన్ అధికారం (యజమాని లేదా “సభ్యులను బ్యాన్ చేయండి”) అవసరం
core-community-rescue-requires-split-community = రక్షణకు స్ప్లిట్ కమ్యూనిటీ అవసరం (కంట్రోల్ pk లేదు)
core-community-dissolved-accepts-no-new = ఈ కమ్యూనిటీ రద్దు చేయబడింది — ఇది కొత్త మోడరేషన్ చర్యలను స్వీకరించదు
core-community-hide-message-channel = మీరు ఈ ఛానెల్‌లో ఆ సందేశాన్ని దాచలేరు
core-community-only-owner-dissolve-community = యజమాని మాత్రమే కమ్యూనిటీని రద్దు చేయగలరు
core-community-been-dissolved-cannot-founded = ఈ కమ్యూనిటీ రద్దు చేయబడింది; దీన్ని తిరిగి స్థాపించలేరు
core-community-founding-requires-ban-permission = తిరిగి స్థాపించడానికి “సభ్యులను బ్యాన్ చేయండి” అనుమతి అవసరం, తొలగించిన ప్రతి సభ్యుని కంటే ఉన్నత స్థాయిలో ఉండాలి
core-community-control-plane-too-deep = కమ్యూనిటీ కంట్రోల్ ప్లేన్ ప్రస్తుతం పూర్తిగా చదవడానికి చాలా లోతుగా ఉంది; ఏ సభ్యుడూ వెనుక మిగిలిపోకుండా తిరిగి స్థాపన ఆపబడింది.
core-community-do-member = మీరు ఈ సభ్యునిపై అలా చేయలేరు
core-community-move-them-voice-channel = వారిని వాయిస్ ఛానెల్‌కు తరలించండి
core-community-banned-from-community = మీరు ఈ కమ్యూనిటీ నుండి బ్యాన్ చేయబడ్డారు
core-community-fragment-would-not-open = ఒక ఫ్రాగ్మెంట్ తెరుచుకోలేదు, అది కొత్త కాపీ కావచ్చు — రాయడానికి నిరాకరిస్తోంది
core-community-no-relay-we-write = మేము రాసే ఏ రిలే కూడా చదవడానికి స్పందించలేదు
core-community-hold-fragments-refusing-rewrite = { $total } ఫ్రాగ్మెంట్లలో { $count } మాత్రమే ఉన్నాయి — పూర్తిగా చదవని సెట్‌ను తిరిగి రాయడానికి నిరాకరిస్తోంది
core-community-tombstone-published-but-relays = టాంబ్‌స్టోన్ ప్రచురించబడింది కానీ రిలేలలో లేదు
core-community-admin-rights-synced-device = మీ అడ్మిన్ హక్కులు ఈ పరికరంలో ఇంకా సింక్ కాలేదు — కమ్యూనిటీని మళ్లీ తెరిచి ప్రయత్నించండి
core-community-founded-mid-action-epoch = చర్య మధ్యలో కమ్యూనిటీ తిరిగి స్థాపించబడింది (ఎపోక్ { $old } -> { $new }); మళ్లీ ప్రయత్నించండి
core-community-hold-community-staff-write = ఈ కమ్యూనిటీ సిబ్బంది రైట్ కీ మీ వద్ద లేదు, కాబట్టి ఇంకా సిబ్బందిగా ప్రమోట్ చేయలేరు
core-community-held-staff-write-key = ఈ కమ్యూనిటీ సిబ్బంది రైట్ కీ పాడైపోయింది; ప్రమోట్ చేసే ముందు మళ్లీ సింక్ చేయండి
core-community-only-community-owner-grant = కమ్యూనిటీ యజమాని మాత్రమే @admin ఇవ్వగలరు
core-community-only-community-owner-revoke = కమ్యూనిటీ యజమాని మాత్రమే @admin ను రద్దు చేయగలరు
core-community-managing-roles-needs-manage = రోల్‌లను నిర్వహించడానికి “రోల్‌లను నిర్వహించండి” అనుమతి అవసరం
core-community-role-current-state-could = ఈ రోల్ ప్రస్తుత స్థితిని పొందలేకపోయాం; రిలేలు కంట్రోల్ ప్లేన్‌ను అందించిన తర్వాత మళ్లీ ప్రయత్నించండి
core-community-holds-most-roles = ఒక కమ్యూనిటీలో గరిష్టంగా { $max } రోల్‌లు ఉండవచ్చు
core-community-there-no-room-beneath = మీ రోల్ కింద కొత్తదానికి స్థలం లేదు; ముందు రోల్‌లను తిరిగి క్రమంలో పెట్టండి
core-community-give-role-permissions-hold = మీ వద్ద లేని అనుమతులను రోల్‌కు ఇవ్వలేరు
core-community-only-edit-roles-beneath = మీ స్వంత రోల్ కింద ఉన్న రోల్‌లను మాత్రమే సవరించగలరు
core-community-role-channel-changed-once = రోల్‌ను సృష్టించిన తర్వాత దాని ఛానెల్‌ను మార్చలేరు
core-community-move-permissions-hold = మీరు "{ $role }" ను తరలించలేరు: దానిలో మీ వద్ద లేని అనుమతులు ఉన్నాయి
core-community-still-uses-legacy-roster = ఈ కమ్యూనిటీ ఇంకా పాత రోస్టర్‌ను ఉపయోగిస్తోంది
core-community-roles-read-try-again = కమ్యూనిటీ రోల్‌లను చదవలేకపోయాం; మళ్లీ ప్రయత్నించండి
core-community-no-room-left-bottom = అడుగున స్థలం మిగలలేదు; ముందు రోల్‌లను తిరిగి క్రమంలో పెట్టండి
core-community-only-move-roles-beneath = మీ స్వంత రోల్ కింద ఉన్న రోల్‌లను, మీ స్వంత రోల్ కింది స్థానానికి మాత్రమే తరలించగలరు
core-community-no-room-between-those-roles-move = ఆ రోల్‌ల మధ్య స్థలం లేదు; ముందు పక్కనున్న దాన్ని తరలించండి
core-community-moving-there-would-take = "{ $role }" ను అక్కడికి తరలిస్తే, దాన్ని ఇవ్వలేని సభ్యుల నుండి అది తొలగిపోతుంది
core-community-only-delete-roles-beneath = మీ స్వంత రోల్ కింద ఉన్న రోల్‌లను మాత్రమే తొలగించగలరు
core-community-give-everyone-permissions-hold = మీ వద్ద లేని అనుమతులను అందరికీ ఇవ్వలేరు
core-community-only-channel-permissions-set = ప్రతి ఛానెల్‌కు ఛానెల్ అనుమతులను మాత్రమే సెట్ చేయగలరు
core-community-no-such-channel-category = అలాంటి ఛానెల్ లేదా కేటగిరీ లేదు
core-community-owner-holds-every-permission = యజమానికి ప్రతిచోటా ప్రతి అనుమతి ఉంటుంది
core-community-only-set-permissions-hold = మీ వద్ద ఉన్న అనుమతులను, మీ కింద ఉన్న రోల్‌లు, సభ్యులకు మాత్రమే సెట్ చేయగలరు
core-community-syncing-swaps-permissions-set = సింక్ చేస్తే మీరు సెట్ చేయలేని అనుమతులు మారిపోతాయి; సెట్ చేయగలవారిని అడగండి
core-community-change-who-see-private = ఈ ప్రైవేట్ ఛానెల్‌ను ఎవరు చూడగలరో మీరు మార్చలేరు: దానికి మీకే యాక్సెస్ లేదు.
core-community-device-hold-channel-key = ఈ పరికరం వద్ద ఆ ఛానెల్ కీ లేదు
core-community-active-signer-account = ప్రస్తుత సైనర్ ఈ ఖాతా కాదు
core-community-roster-read-whole-no-key-delivered = రోస్టర్‌ను పూర్తిగా చదవలేకపోయాం; ఏ కీ అందజేయబడలేదు
core-community-only-owner-moves-community = యజమాని మాత్రమే కమ్యూనిటీని కొత్త రోల్‌లకు తరలించగలరు
core-community-already-uses-new-roles = ఈ కమ్యూనిటీ ఇప్పటికే కొత్త రోల్‌లను ఉపయోగిస్తోంది
core-community-moves-new-roles-most = కమ్యూనిటీ గరిష్టంగా { $max } ఛానెల్‌లతో కొత్త రోల్‌లకు మారగలదు
core-community-too-many-roles-carry = బదిలీ చేయడానికి రోల్‌లు చాలా ఎక్కువ ఉన్నాయి
core-community-the-control-plane-couldn-t-be = కంట్రోల్ ప్లేన్‌ను పూర్తిగా చదవలేకపోయాం; ఏదీ మార్చబడలేదు
core-community-member-holds-permissions-their = ఈ సభ్యునికి మీ వద్ద లేని అనుమతులు ఉన్నాయి, కాబట్టి వారి నిర్ణయాలను ఉంచలేము; అవి ఉన్నవారిని అడగండి
core-community-member-decided-more-than = ఈ సభ్యుడు ఒక రికార్డు నిల్వ చేయగలిగిన దానికంటే ఎక్కువ నిర్ణయించారు; ఏదీ మార్చబడలేదు
core-community-member-earlier-record-being = ఈ సభ్యుని మునుపటి రికార్డు అందించబడటం లేదు; ఏదీ మార్చబడలేదు, కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-community-only-owner-sets-owner = యజమాని మాత్రమే యజమాని రోల్‌లను సెట్ చేయగలరు
core-community-owner-holds-roles-only = యజమాని కొత్త రోల్‌లలో మాత్రమే రోల్‌లు కలిగి ఉంటారు
core-community-only-change-roles-members = మీ కింద ఉన్న సభ్యుల రోల్‌లను మాత్రమే మార్చగలరు
core-community-grant-beneath-own-role = మీరు "{ $role }" ఇవ్వలేరు: ఇది మీ స్వంత రోల్ కింద లేదు
core-community-remove-beneath-own-role = మీరు "{ $role }" ను తొలగించలేరు: ఇది మీ స్వంత రోల్ కింద లేదు
core-community-member-holds-most-roles = ఒక సభ్యునికి గరిష్టంగా { $max } రోల్‌లు ఉండవచ్చు
core-community-give-opens-access-someone = మీరు { $what } ఇవ్వలేరు: ఇది మీకు యాక్సెస్ లేని { $channels } ను తెరుస్తుంది. యాక్సెస్ ఉన్నవారు ఇవ్వాలి, లేదా ముందు యాక్సెస్ పొందండి.
core-community-member-current-grant-could = ఈ సభ్యుని ప్రస్తుత గ్రాంట్‌ను పొందలేకపోయాం; రిలేలు కంట్రోల్ ప్లేన్‌ను అందించిన తర్వాత మళ్లీ ప్రయత్నించండి
core-community-editing-banlist-needs-ban = బ్యాన్ జాబితాను సవరించడానికి “సభ్యులను బ్యాన్ చేయండి” అనుమతి అవసరం
core-community-you-do-not-outrank-a-member = ఈ బ్యాన్ లక్ష్యంగా చేసుకున్న సభ్యుని కంటే మీరు ఉన్నత స్థాయిలో లేరు
core-community-private-channel-details-sealed = ఈ ప్రైవేట్ ఛానెల్ వివరాలు ఈ పరికరం వద్ద లేని కీతో సీల్ చేయబడ్డాయి
core-community-history-read-full-try = ఈ కమ్యూనిటీ చరిత్రను పూర్తిగా చదవలేకపోయాం; కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } రిలే చిరునామా కాదు
core-move-community-needs-least-one = కమ్యూనిటీకి కనీసం ఒక రిలే అవసరం
core-move-community-lists-most-relays = ఒక కమ్యూనిటీ గరిష్టంగా { $max } రిలేలను జాబితా చేయగలదు
core-move-answer = { $relay } స్పందించలేదు
core-move-account-changed-during-move = తరలింపు సమయంలో ఖాతా మారింది
core-move-accept-which-concord-community = { $relay } { $what } ను స్వీకరించదు, ఇది Concord కమ్యూనిటీకి అవసరం, కాబట్టి ఏదీ మార్చబడలేదు. అది చెప్పింది: { $error }
core-move-rate-limiting-check-relay = ఇది తనిఖీని రేట్-లిమిట్ చేస్తోంది, మరియు లోడ్‌లో తాను స్వీకరించినవి వదిలేసే రిలే బిజీగా ఉన్నప్పుడు ఈ కమ్యూనిటీ పోస్ట్‌లను కోల్పోతుంది.
core-move-said-saved-test-but = { $relay } ఒక టెస్ట్ { $what } ను సేవ్ చేశానని చెప్పింది కానీ దాన్ని తిరిగి అందించడం లేదు, కాబట్టి ఏదీ మార్చబడలేదు.{ $load }
core-move-only-reached-over-device = { $relay } ను { $kind } ద్వారా మాత్రమే చేరుకోవచ్చు, మరియు ఈ పరికరం ప్రస్తుతం { $kind } ఉపయోగించడం లేదు, కాబట్టి దాన్ని తనిఖీ చేయలేకపోయాం, ఏదీ మార్చబడలేదు.
core-move-checking = { $relay } ను తనిఖీ చేస్తోంది
core-move-checking-relays = { $count ->
    [one] { $count } రిలేను
   *[other] { $count } రిలేలను
} తనిఖీ చేస్తోంది
core-move-copying-message-history-far = సందేశ చరిత్రను కాపీ చేస్తోంది (ఇప్పటివరకు { $count })
core-move-refused-some-message-history = { $relay } కొంత సందేశ చరిత్రను తిరస్కరించింది ({ $error })
core-move-catching-up-anything-posted = ఈలోగా పోస్ట్ అయిన వాటిని అందుకుంటోంది
core-move-channel-histories-read-whole = పాత రిలేల నుండి { $count ->
    [one] { $count } ఛానెల్ చరిత్రను
   *[other] { $count } ఛానెల్ చరిత్రలను
} పూర్తిగా చదవలేకపోయాం, కాబట్టి కొత్త వాటిలో కొన్ని పాత పోస్ట్‌లు లేకపోవచ్చు
core-move-reading-community-from-relays = రిలేల నుండి కమ్యూనిటీని చదువుతోంది
core-move-none-relays-could-read = దాని రిలేలలో ఏవీ చదవలేకపోయాయి
core-move-read-end = { $relay } ను చివరి వరకు చదవలేకపోయాం
core-move-read-whole = దీన్ని పూర్తిగా చదవలేకపోయాం
core-move-community-rules-read-full = ఈ కమ్యూనిటీ నియమాలను పూర్తిగా చదవలేకపోయాం ({ $error }), కాబట్టి ఏదీ మార్చబడలేదు.
core-move-parts-community-history-read = కమ్యూనిటీ చరిత్రలోని { $count ->
    [one] { $count } భాగాన్ని
   *[other] { $count } భాగాలను
} పాత రిలేల నుండి పూర్తిగా చదవలేకపోయాం
core-move-copying-community-structure = కమ్యూనిటీ నిర్మాణాన్ని కాపీ చేస్తోంది
core-move-accept-all-community-events = { $relay } కమ్యూనిటీ ఈవెంట్‌లన్నింటినీ స్వీకరించలేదు, కాబట్టి ఏదీ మార్చబడలేదు. అది చెప్పింది: { $error }
core-move-confirming-holds = { $relay } వద్ద అది ఉందో లేదో నిర్ధారిస్తోంది
core-move-accepted-community-events-but = { $relay } కమ్యూనిటీ ఈవెంట్‌లను స్వీకరించింది కానీ వాటన్నింటినీ తిరిగి అందించడం లేదు, కాబట్టి ఏదీ మార్చబడలేదు.
core-move-announcing-move = తరలింపును ప్రకటిస్తోంది
core-move-community-no-longer-held = ఈ కమ్యూనిటీ ఇకపై ఉంచబడలేదు
core-move-community-relays-changed-while = ఈ తరలింపు నడుస్తున్నప్పుడు కమ్యూనిటీ రిలేలు మారాయి, కాబట్టి ఏదీ ప్రకటించబడలేదు; మళ్లీ ప్రయత్నించండి
core-move-none-current-relays-took = ప్రస్తుత రిలేలలో ఏవీ ప్రకటనను స్వీకరించలేదు, కాబట్టి సభ్యులకు తరలింపు గురించి తెలియదు, ఏదీ మార్చబడలేదు ({ $error })
core-move-take-announcement = { $relay } ప్రకటనను స్వీకరించలేదు ({ $error })
core-move-updating-community-list = మీ కమ్యూనిటీ జాబితాను అప్‌డేట్ చేస్తోంది

## Posting in a community channel.

core-channel-join-calls-channel = మీరు ఈ ఛానెల్‌లో కాల్స్‌లో చేరలేరు
core-channel-only-channel-writers-post = ఈ ఛానెల్‌లోని రచయితలు మాత్రమే ఇక్కడ పోస్ట్ చేయగలరు

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = ఈ రైట్‌కు ముందు ఖాతా మారింది; దాని కీ ఇకపై అన్‌లాక్ చేయబడలేదు
core-crypto-decryption-failed-wrong-key = డిక్రిప్షన్ విఫలమైంది (తప్పు కీ లేదా పాడైన డేటా)
core-crypto-account-key-derivation-from = ఈ ఖాతా కీ డెరివేషన్ కొత్త Vector నుండి వచ్చింది; అన్‌లాక్ చేయడానికి అప్‌డేట్ చేయండి
core-crypto-account-key-derivation-record = ఈ ఖాతా కీ డెరివేషన్ రికార్డు పాడైంది
core-crypto-account-encryption-changed-while = అన్‌లాక్ చేస్తున్నప్పుడు ఈ ఖాతా ఎన్‌క్రిప్షన్ మారింది; మీ PIN ను మళ్లీ నమోదు చేయండి
core-crypto-incorrect-password = తప్పు పాస్‌వర్డ్
core-crypto-encryption-failed = ఎన్‌క్రిప్షన్ విఫలమైంది: { $error }
core-crypto-file-too-large-encrypt = ఒక అటాచ్‌మెంట్‌గా ఎన్‌క్రిప్ట్ చేయడానికి ఫైల్ చాలా పెద్దది (64 GiB కంటే ఎక్కువ)
core-crypto-refusing-download-name-outside = డౌన్‌లోడ్ ఫోల్డర్ వెలుపల ఉన్న డౌన్‌లోడ్ పేరును తిరస్కరిస్తోంది
core-crypto-file-changed-while-being = ఫైల్ పంపబడుతున్నప్పుడు మారింది. పంపడానికి దాన్ని మళ్లీ అటాచ్ చేయండి.

## Deleting messages.

core-delete-account-changed-before-deletion = తొలగింపుపై సంతకం చేసే ముందు ఖాతా మారింది

## Emoji packs.

core-emoji-pack-not-found-any = ఏ రిలేలోనూ ప్యాక్ కనుగొనబడలేదు
core-emoji-equip-most-packs-remove = మీరు గరిష్టంగా { $max } ప్యాక్‌లను ధరించవచ్చు. మరొకటి జోడించడానికి ఒకదాన్ని తీసివేయండి.
core-emoji-pack-hold-most-emojis = ఒక ప్యాక్‌లో గరిష్టంగా { $max } ఎమోజీలు ఉండవచ్చు.
core-emoji-cannot-delete-pack-own = మీది కాని ప్యాక్‌ను తొలగించలేరు
core-emoji-account-swapped-during-reorder = తిరిగి క్రమం చేస్తున్నప్పుడు ఖాతా మారింది — రద్దు చేయబడింది

## Sending messages and files.

core-send-too-large-send-once = పంపడానికి చాలా పెద్దది: ఎన్‌క్రిప్ట్ చేసిన తర్వాత { $size }, రిలేలు గరిష్టంగా 64 KB మాత్రమే తీసుకుంటాయి
core-send-read-file = ఫైల్‌ను చదవలేకపోయాం: { $error }
core-send-upload-failed = అప్‌లోడ్ విఫలమైంది:
core-send-upload-failed-error = అప్‌లోడ్ విఫలమైంది: { $error }
core-send-no-relay-accepted-message = ఏ రిలే సందేశాన్ని స్వీకరించలేదు.
core-send-failed-send-dm-after = { $max } ప్రయత్నాల తర్వాత డైరెక్ట్ మెసేజ్ పంపడం విఫలమైంది (ఏ రిలే గిఫ్ట్-ర్యాప్‌ను స్వీకరించలేదు)
core-send-invalid-npub = చెల్లని npub: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = { $port } పోర్ట్‌లోని సర్వీస్ I2P SAM బ్రిడ్జ్ కాదు.
core-i2p-sam-port = పోర్ట్ { $port } పై SAM { $version }
core-i2p-not-answering = స్పందించడం లేదు
core-i2p-building = నిర్మిస్తోంది… { $seconds }సె
core-i2p-off-i2p-only = ఆఫ్ (I2P-మాత్రమే)
core-i2p-no-outproxy-answering = ఏ అవుట్‌ప్రాక్సీ స్పందించడం లేదు
core-i2p-through = { $name } ద్వారా
core-i2p-not-used-yet = ఇంకా ఉపయోగించలేదు
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } వద్ద మీ I2P రౌటర్‌ను చేరుకోలేకపోతున్నాం.
core-i2p-router-open-session = మీ రౌటర్ సెషన్‌ను తెరవలేకపోయింది: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P సెషన్ పోయింది. మళ్లీ కనెక్ట్ అవుతోంది.
core-i2p-refused-port = పోర్ట్ { $port } తిరస్కరించబడింది ({ $code })
core-i2p-busy = బిజీ ({ $code })
core-i2p-router-closed-session = రౌటర్ సెషన్‌ను మూసివేసింది
core-i2p-router-closed-connection = రౌటర్ కనెక్షన్‌ను మూసివేసింది
core-i2p-no-router-answered-port = పోర్ట్ { $port } లో ఏ రౌటర్ స్పందించలేదు
core-i2p-found-router-sam = రౌటర్ కనుగొనబడింది. SAM { $version }.
core-i2p-no-router-answered-on-this-port = ఈ పోర్ట్‌లో ఏ రౌటర్ స్పందించలేదు.
core-i2p-port-sam-bridge = ఈ పోర్ట్ SAM బ్రిడ్జ్ కాదు.
core-i2p-router-asks-sam-username = మీ రౌటర్ SAM యూజర్‌నేమ్, పాస్‌వర్డ్ అడుగుతోంది.
core-i2p-router-turned-down-sam = మీ రౌటర్ SAM యూజర్‌నేమ్ లేదా పాస్‌వర్డ్‌ను తిరస్కరించింది.
core-i2p-router-sam-too-old = మీ రౌటర్ SAM చాలా పాతది. Vectorకు 3.2 లేదా కొత్తది అవసరం.
core-i2p-router-speaks-sam-vector = మీ రౌటర్ SAM { $version } ఉపయోగిస్తోంది. Vectorకు 3.2 లేదా కొత్తది అవసరం.
core-i2p-looking = వెతుకుతోంది…
core-i2p-tunnels = టన్నెల్స్
core-i2p-ready = సిద్ధం
core-i2p-waiting = వేచి ఉంది…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG చిత్రాలకు మద్దతు లేదు; PNG, JPEG, GIF లేదా WebP ఉపయోగించండి
core-image-not-image-vector-read = Vector చదవగలిగే చిత్రం కాదు (PNG, JPEG, GIF లేదా WebP)
core-image-read-strip-metadata = మెటాడేటాను తొలగించడానికి ఈ { $format } ను చదవలేకపోయాం
core-image-x-too-many-pixels = ఈ చిత్రం { $width }x{ $height }: తిరిగి ఎన్‌కోడ్ చేయడానికి పిక్సెల్‌లు చాలా ఎక్కువ
core-image-brought-under-kb = ఈ చిత్రాన్ని { $size } KB కంటే తక్కువకు తీసుకురాలేము
core-image-gif-declares-x-canvas = ఈ GIF { $width }x{ $height } కాన్వాస్‌ను ప్రకటిస్తోంది; గరిష్టంగా 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = I2P-మాత్రమే ఆన్‌లో ఉంది, కాబట్టి వారి ఇన్‌బాక్స్ రిలేలు ఆఫ్‌లో ఉన్నాయి.
core-inbox-their-inbox-relays-only = వారి ఇన్‌బాక్స్ రిలేలను { $network } ద్వారా మాత్రమే చేరుకోవచ్చు.
core-inbox-none-their-inbox-relays = వారి ఇన్‌బాక్స్ రిలేలలో ఏవీ ఈ నెట్‌వర్క్‌లో చేరుకోలేవు.
core-inbox-i2p-only-vector-find = I2P-మాత్రమే ఆన్‌లో ఉంది, కాబట్టి Vector వారి ఇన్‌బాక్స్ రిలేలను కనుగొనలేదు.
core-inbox-vector-find-their-inbox = ఈ నెట్‌వర్క్‌లో Vector వారి ఇన్‌బాక్స్ రిలేలను కనుగొనలేదు.

## Communities, files and messages.

core-app-dms-no-per-message = డైరెక్ట్ మెసేజ్‌లకు ప్రతి సందేశానికి గడువు ఉండదు
core-app-only-own-author-withdraw = ప్రతిస్పందనను దాని స్వంత రచయిత మాత్రమే ఉపసంహరించగలరు
core-app-empty-image-file = ఖాళీ చిత్ర ఫైల్
core-app-no-blossom-servers-configured = Blossom సర్వర్లు కాన్ఫిగర్ చేయలేదు
core-app-not-vector-invite-link = ఇది Vector ఆహ్వాన లింక్ కాదు
core-app-community-been-dissolved-invite = ఈ కమ్యూనిటీ రద్దు చేయబడింది — ఆహ్వానం తొలగించబడింది
core-app-npub-hex-pubkey = { $bot } npub లేదా హెక్స్ పబ్‌కీ కాదు
core-app-empty-file = ఖాళీ ఫైల్
core-app-community-been-dissolved = ఈ కమ్యూనిటీ రద్దు చేయబడింది
core-app-reacted-message-not-found = ప్రతిస్పందించిన సందేశం కనుగొనబడలేదు
core-app-message-not-found-already = సందేశం కనుగొనబడలేదు (ఇప్పటికే తొలగించారా?)
core-app-no-such-channel-community = ఈ కమ్యూనిటీలో అలాంటి ఛానెల్ లేదు
core-app-private-channel-no-key = ఈ ప్రైవేట్ ఛానెల్‌కు ఇంకా కీ లేదు (రీకీ డెలివరీ కోసం వేచి ఉంది)
core-app-moderation-tools-require-concord = మోడరేషన్ సాధనాలకు Concord v2 కమ్యూనిటీ అవసరం
core-app-policies-require-concord-v2 = పాలసీలకు Concord v2 కమ్యూనిటీ అవసరం
core-app-policy-exceeds-maximum-document = పాలసీ గరిష్ట డాక్యుమెంట్ పరిమాణాన్ని మించిపోయింది
core-app-none-relays-answered = మీ రిలేలలో ఏవీ స్పందించలేదు
core-app-founding-requires-concord-v2 = తిరిగి స్థాపించడానికి Concord v2 కమ్యూనిటీ అవసరం
core-app-kicking-requires-concord-v2 = కిక్ చేయడానికి Concord v2 కమ్యూనిటీ అవసరం
core-app-pins-only-available-concord = పిన్‌లు Concord v2 కమ్యూనిటీలలో మాత్రమే అందుబాటులో ఉంటాయి
core-app-message-not-pinned = ఆ సందేశం పిన్ చేయబడలేదు
core-app-pin-carries-no-attachment = ఈ పిన్‌కు అటాచ్‌మెంట్ లేదు
core-app-roles-need-concord-v2 = రోల్‌లకు Concord v2 కమ్యూనిటీ అవసరం
core-app-new-roles-channel-access = కొత్త రోల్‌లలో, ఛానెల్ యాక్సెస్ ఛానెల్‌పైనే సెట్ చేయబడుతుంది
core-app-needs-concord-v2-community = దీనికి Concord v2 కమ్యూనిటీ అవసరం
core-app-rescuing-requires-concord-v2 = రక్షణకు Concord v2 కమ్యూనిటీ అవసరం
core-app-community-image-url-refused = కమ్యూనిటీ చిత్రం URL తిరస్కరించబడింది: { $error }
core-app-community-image-too-large = కమ్యూనిటీ చిత్రం చాలా పెద్దది
core-app-community-image-failed-integrity = కమ్యూనిటీ చిత్రం సమగ్రత తనిఖీలో విఫలమైంది
core-app-relay-address = { $relay } రిలే చిరునామా కాదు
core-app-voice-relay-https-address = { $relay }: వాయిస్ రిలే అనేది https:// చిరునామా
core-app-most-voice-relays = గరిష్టంగా { $max } వాయిస్ రిలేలు
core-app-join-leave-messages-go = చేరిక, నిష్క్రమణ సందేశాలు చాట్ ఛానెల్‌కు వెళ్తాయి
core-app-new-members-start-public = కొత్త సభ్యులు పబ్లిక్ టెక్స్ట్ లేదా ఫోరమ్ ఛానెల్‌లో ప్రారంభిస్తారు
core-app-send-uncompressed-share = { $error }; దాన్ని ఉన్నది ఉన్నట్లుగా షేర్ చేయడానికి కంప్రెస్ చేయకుండా పంపండి
core-app-invalid-nsec = చెల్లని nsec: { $error }

## Files kept on this device.

core-media-file-changed-while-being = ఫైల్‌ను తరలిస్తున్నప్పుడు అది మారింది
core-media-keep-file = ఫైల్‌ను ఉంచుకోలేకపోయాం: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = HTTP(S) URLలు మాత్రమే అనుమతించబడతాయి
core-net-private-internal-ip-addresses = ప్రైవేట్/అంతర్గత IP చిరునామాలు అనుమతించబడవు
core-net-local-hostnames-not-allowed = లోకల్ హోస్ట్‌నేమ్‌లు అనుమతించబడవు
core-net-vector-open-local-proxy = Vector తన లోకల్ ప్రాక్సీని తెరవలేకపోయింది.
core-net-network-changed = నెట్‌వర్క్ మారింది.

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = పోస్ట్, ఆర్టికల్ లేదా వీడియో రిఫరెన్స్ కాదు
core-embed-not-found-any-relay = ఏ రిలేలోనూ కనుగొనబడలేదు
core-embed-repost-say-what-reposted = ఈ రీపోస్ట్ దేన్ని రీపోస్ట్ చేసిందో చెప్పడం లేదు
core-embed-reposted-post-wasn-found = రీపోస్ట్ చేసిన పోస్ట్ కనుగొనబడలేదు
core-embed-unsupported-nostr-event-kind = మద్దతు లేని Nostr ఈవెంట్ (కైండ్ { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = సందేశం పంపారు
core-notify-sent-you-a-message = మీకు సందేశం పంపారు
core-notify-new-message = కొత్త సందేశం
core-notify-received-message = మీకు సందేశం వచ్చింది

## Pinned chats.

core-pins-pin-up-chats-unpin = మీరు గరిష్టంగా { $max } చాట్‌లను పిన్ చేయవచ్చు — ముందు ఒకదాన్ని అన్‌పిన్ చేయండి
core-pins-chat-not-pinned = ఆ చాట్ పిన్ చేయబడలేదు

## Your profile.

core-profile-relays-one-vector-read = రిలేలలోని మీ ప్రొఫైల్‌ను Vector చదవలేదు, కాబట్టి దాన్ని అలాగే వదిలేశాం
core-profile-find-profile-relays = మీ రిలేలలో మీ ప్రొఫైల్‌ను కనుగొనలేకపోయాం
core-profile-read-profile-from-relays = మీ రిలేల నుండి మీ ప్రొఫైల్‌ను చదవలేకపోయాం

## The community rail and its folders.

core-rail-arranged-newer-version-vector = ఈ రైల్‌ను Vector కొత్త వెర్షన్ అమర్చింది
core-rail-holds-most-folders = ఒక రైల్‌లో గరిష్టంగా { $max } ఫోల్డర్‌లు ఉండవచ్చు
core-rail-no-such-folder = అలాంటి ఫోల్డర్ లేదు
core-rail-no-such-row = అలాంటి వరుస లేదు
core-rail-no-such-community = అలాంటి కమ్యూనిటీ లేదు

## Downloading files.

core-download-file-exceeds-maximum-download = ఫైల్ గరిష్ట డౌన్‌లోడ్ పరిమాణాన్ని మించిపోయింది
core-download-cancelled = డౌన్‌లోడ్ రద్దు చేయబడింది
core-download-failed-prepare-download = డౌన్‌లోడ్‌ను సిద్ధం చేయడం విఫలమైంది
core-download-failed-save-download = డౌన్‌లోడ్‌ను సేవ్ చేయడం విఫలమైంది

## Disappearing messages.

core-expiry-message-already-expired = ఆ సందేశం ఇప్పటికే గడువు ముగిసింది

## Remote signers.

core-signer-network-changed-try-again = నెట్‌వర్క్ మారింది. మళ్లీ ప్రయత్నించండి.
core-signer-connected-yet = మీ సైనర్ ఇంకా కనెక్ట్ కాలేదు.
core-signer-invalid-bunker-url = చెల్లని బంకర్ URL: { $error }

## Start menu pins.

core-start-pinned = దాన్ని పిన్ చేయలేరు
core-start-pins-were-arranged-newer = మీ పిన్‌లను కొత్త Vector అమర్చింది; వాటిని మార్చడానికి అప్‌డేట్ చేయండి
core-start-holds-up-pins = ప్రారంభ మెనూ గరిష్టంగా { $max } పిన్‌లను ఉంచగలదు

## Settings synced between your devices.

core-sync-archive-full-chats = ఆర్కైవ్ నిండిపోయింది ({ $max } చాట్‌లు)
core-sync-still-syncing-settings-try = మీ సెట్టింగ్‌లు ఇంకా సింక్ అవుతున్నాయి, కాసేపటి తర్వాత మళ్లీ ప్రయత్నించండి
core-sync-list-full-would-no = ఈ జాబితా నిండిపోయింది: ఇకపై ఒక ఈవెంట్‌లో ఇమడదు

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = ఈ సర్వర్‌ను చేరుకునే క్రమంలో Tor ఎగ్జిట్ టైమ్‌అవుట్ అయింది.
core-tor-timed-out-building-path = మార్గాన్ని నిర్మించే క్రమంలో Tor టైమ్‌అవుట్ అయింది. మళ్లీ ప్రయత్నించండి.
core-tor-server-refused-connection-from = ఈ సర్వర్ Tor నుండి కనెక్షన్‌ను తిరస్కరించింది.
core-tor-no-tor-exit-allows = ఏ Tor ఎగ్జిట్ ఈ పోర్ట్‌ను అనుమతించదు.
core-tor-exit-find-server = Tor ఎగ్జిట్ ఈ సర్వర్‌ను కనుగొనలేకపోయింది.
core-tor-exit-reach-server = Tor ఎగ్జిట్ ఈ సర్వర్‌ను చేరుకోలేకపోయింది.
core-tor-server-closed-connection = ఈ సర్వర్ కనెక్షన్‌ను మూసివేసింది.
core-tor-relays-busy-try-again = Tor రిలేలు బిజీగా ఉన్నాయి. మళ్లీ ప్రయత్నించండి.
core-tor-onion-service-found = ఈ ఆనియన్ సర్వీస్ కనుగొనబడలేదు.
core-tor-onion-service-online-right = ఈ ఆనియన్ సర్వీస్ ప్రస్తుతం ఆన్‌లైన్‌లో లేదు.
core-tor-reach-onion-service = ఈ ఆనియన్ సర్వీస్‌ను చేరుకోలేకపోయాం.
core-tor-onion-service-answered-incorrectly = ఈ ఆనియన్ సర్వీస్ తప్పుగా స్పందించింది.
core-tor-onion-service-needs-key = ఈ ఆనియన్ సర్వీస్‌కు Vector వద్ద లేని కీ అవసరం.
core-tor-onion-address-valid = ఆ ఆనియన్ చిరునామా చెల్లదు.
core-tor-reach-server = Tor ఈ సర్వర్‌ను చేరుకోలేకపోయింది.
core-tor-needs-data-directories = Torకు దాని డేటా డైరెక్టరీలు అవసరం.
core-tor-timed-out-after = { $seconds }సె తర్వాత Tor టైమ్‌అవుట్ అయింది.
core-tor-closed-connection = Tor కనెక్షన్‌ను మూసివేసింది.
core-tor-program-port-tor = ఈ పోర్ట్‌లోని ప్రోగ్రామ్ Tor కాదు.
core-tor-refused-vector-connection = Tor Vector కనెక్షన్‌ను తిరస్కరించింది.
core-tor-answered-incorrectly = Tor తప్పుగా స్పందించింది.
core-tor-exit-policy-refused-connection = Tor ఎగ్జిట్ పాలసీ ఈ కనెక్షన్‌ను తిరస్కరించింది.
core-tor-exit-reach-server-network = Tor ఎగ్జిట్ ఈ సర్వర్ నెట్‌వర్క్‌ను చేరుకోలేకపోయింది.
core-tor-onion-service-descriptor-invalid = ఈ ఆనియన్ సర్వీస్ డిస్క్రిప్టర్ చెల్లదు.
core-tor-waiting-tor-port-open = పోర్ట్ { $port } లో Tor కోసం వేచి ఉంది. Tor Browser తెరవండి లేదా tor ప్రారంభించండి.
core-tor-waiting-tor-open-tor = Tor కోసం వేచి ఉంది. Tor Browser తెరవండి లేదా tor ప్రారంభించండి.
core-tor-vector-built-without-tor = Vector `tor` ఫీచర్ లేకుండా నిర్మించబడింది.
core-tor-install-via-brew-install = `brew install obfs4proxy` ద్వారా ఇన్‌స్టాల్ చేయండి.
core-tor-install-via-apt-install = `apt install obfs4proxy` ద్వారా (లేదా మీ డిస్ట్రో ప్యాకేజీ మేనేజర్ ద్వారా) ఇన్‌స్టాల్ చేయండి.
core-tor-download-obfs4proxy-exe-from = torproject.org నుండి `obfs4proxy.exe` ను డౌన్‌లోడ్ చేసి PATH కు జోడించండి.
core-tor-obfs4-supported-android-yet = Androidలో Obfs4 కు ఇంకా మద్దతు లేదు.
core-tor-install-obfs4proxy-platform-add = మీ ప్లాట్‌ఫామ్‌కు `obfs4proxy` ఇన్‌స్టాల్ చేసి PATH కు జోడించండి.
core-tor-obfs4-bridges-configured-but = Obfs4 బ్రిడ్జ్‌లు కాన్ఫిగర్ చేయబడ్డాయి కానీ `obfs4proxy` (లేదా `lyrebird`) కనుగొనబడలేదు. { $hint }
core-tor-not-running = Tor నడవడం లేదు

## Moving your account to another device.

core-transfer-code-look-right-number = ఆ కోడ్ సరిగ్గా లేదు. ఇది ఒక సంఖ్య, మూడు పదాలు, ఉదాహరణకు 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" కోడ్ పదాలలో ఒకటి కాదు. స్పెల్లింగ్ తనిఖీ చేయండి.
core-transfer-account-no-key-device = ఈ ఖాతాకు తరలించడానికి ఈ పరికరంలో కీ లేదు
core-transfer-newer-transfer-replaced-one = కొత్త బదిలీ దీని స్థానాన్ని తీసుకుంది
core-transfer-no-transfer-running = ఏ బదిలీ నడవడం లేదు
core-transfer-codes-match-check-code = కోడ్‌లు సరిపోలలేదు. కోడ్‌ను తనిఖీ చేసి మళ్లీ ప్రయత్నించండి.
core-transfer-another-device-tried-use = మరో పరికరం ఈ కోడ్‌ను ఉపయోగించడానికి ప్రయత్నించింది, కాబట్టి బదిలీ ఆగిపోయింది. కొత్త కోడ్‌తో మళ్లీ ప్రారంభించండి.
core-transfer-both-devices-signed-new = రెండు పరికరాలూ సైన్ ఇన్ అయి ఉన్నాయి. కొత్త పరికరంలో, సైన్ ఇన్ స్క్రీన్‌లో మరో పరికరంతో సైన్ ఇన్ చేయండి ఎంచుకోండి.
core-transfer-neither-device-signed-signed = ఏ పరికరమూ సైన్ ఇన్ అయి లేదు. సైన్ ఇన్ అయిన మీ పరికరంలో సెట్టింగ్‌లు తెరిచి మరో పరికరంలో సైన్ ఇన్ చేయండి ఎంచుకోండి.
core-transfer-other-device-running-different = మరో పరికరంలో Vector వేరే వెర్షన్ ఉంది. రెండింటినీ అప్‌డేట్ చేసి మళ్లీ ప్రయత్నించండి.
core-transfer-declined-other-device = మీ మరో పరికరంలో బదిలీ తిరస్కరించబడింది.
core-transfer-account-arrive-intact-nothing = ఖాతా చెక్కుచెదరకుండా చేరలేదు, కాబట్టి ఏదీ సేవ్ చేయబడలేదు. మళ్లీ ప్రయత్నించండి.
core-transfer-number-entered-wrong-too = సంఖ్యను చాలాసార్లు తప్పుగా నమోదు చేశారు. మళ్లీ ప్రారంభించండి.
core-transfer-something-went-wrong-between = పరికరాల మధ్య ఏదో తప్పు జరిగింది. మళ్లీ ప్రయత్నించండి.
core-transfer-both-devices-same-side = రెండు పరికరాలూ బదిలీలో ఒకే వైపు ఉన్నాయి. ఒకటి సైన్ ఇన్ అయి ఉండాలి, మరొకటి కొత్తది అయి ఉండాలి.
core-transfer-the-number-was-entered-wrong-too = మీ మరో పరికరంలో సంఖ్యను చాలాసార్లు తప్పుగా నమోదు చేశారు. మళ్లీ ప్రారంభించండి.
core-transfer-other-device-stopped-waiting = మీ మరో పరికరం వేచి ఉండటం ఆపేసింది. మళ్లీ ప్రారంభించండి.
core-transfer-cancelled-other-device = మీ మరో పరికరంలో బదిలీ రద్దు చేయబడింది.
core-transfer-lost-connection-relays-check = రిలేలతో కనెక్షన్ పోయింది. మీ కనెక్షన్‌ను, పరికరం గడియారం సరిగ్గా ఉందో లేదో తనిఖీ చేయండి.
core-transfer-nothing-happened-while-transfer = కొంతసేపు ఏమీ జరగలేదు, కాబట్టి బదిలీ ఆగిపోయింది. మీరు సిద్ధంగా ఉన్నప్పుడు మళ్లీ ప్రారంభించండి.
core-transfer-code-expired-start-again = కోడ్ గడువు ముగిసింది. కొత్తది కోసం మళ్లీ ప్రారంభించండి.
core-transfer-reach-relays-check-connection = రిలేలను చేరుకోలేకపోయాం. మీ కనెక్షన్‌ను తనిఖీ చేసి మళ్లీ ప్రయత్నించండి.

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = అది చెల్లుబాటు అయ్యే సర్వర్ చిరునామా కాదు.
core-network-enter-b32-i2p-address = .b32.i2p చిరునామాను నమోదు చేయండి.
core-network-enter-onion-address = .onion చిరునామాను నమోదు చేయండి.
core-network-addresses-supported-yet = { $kind } చిరునామాలకు ఇంకా మద్దతు లేదు.
core-network-already-running = నెట్‌వర్క్ ఇప్పటికే నడుస్తోంది.
core-network-add-up-8-outproxies = మీరు గరిష్టంగా 8 అవుట్‌ప్రాక్సీలను జోడించవచ్చు.
core-network-enter-name-up-32 = గరిష్టంగా 32 అక్షరాల పేరును నమోదు చేయండి.
core-network-enter-b32-i2p-i2p = .b32.i2p లేదా .i2p చిరునామాను నమోదు చేయండి.
core-network-outproxy-already-list = ఈ అవుట్‌ప్రాక్సీ ఇప్పటికే జాబితాలో ఉంది.
core-network-keep-one-outproxy-turn = ఒక అవుట్‌ప్రాక్సీని ఆన్‌లో ఉంచండి, లేదా I2P-మాత్రమేను ఆన్ చేయండి.
core-network-save-applies-until-vector = దీన్ని సేవ్ చేయలేకపోయాం. Vector రీస్టార్ట్ అయ్యే వరకు ఇది అమలులో ఉంటుంది.
core-network-i2p-address = I2P చిరునామా
core-network-vector-still-connecting = Vector ఇంకా కనెక్ట్ అవుతోంది.
core-network-still-connecting = { $network } ఇంకా కనెక్ట్ అవుతోంది.
core-network-cant-reach-tor = 127.0.0.1:{ $port } వద్ద Tor ను చేరుకోలేకపోతున్నాం.
core-network-i2p-name-router-address = ఈ I2P పేరు మీ రౌటర్ అడ్రస్ బుక్‌లో లేదు. దాని .b32.i2p చిరునామాను ఉపయోగించండి.
core-network-i2p-address-online-right = ఈ I2P చిరునామా ప్రస్తుతం ఆన్‌లైన్‌లో లేదు.
core-network-outproxy-reach-server = { $name } అవుట్‌ప్రాక్సీ ఈ సర్వర్‌ను చేరుకోలేకపోయింది.
core-network-no-outproxy-here-allows = ఇక్కడ ఏ అవుట్‌ప్రాక్సీ పోర్ట్ { $port } ను అనుమతించదు.
core-network-timed-out = టైమ్‌అవుట్ అయింది.
core-network-use-wss-ws-i2p = wss:// ఉపయోగించండి, లేదా .i2p లేదా .onion చిరునామాకు ws:// ఉపయోగించండి.
core-network-relay-url-must-include = రిలే URLలో హోస్ట్ ఉండాలి
core-network-server-only-reachable-over = ఈ సర్వర్‌ను { $network } ద్వారా మాత్రమే చేరుకోవచ్చు.
core-network-vector-reach-addresses-yet = Vector ఇంకా { $network } చిరునామాలను చేరుకోలేదు.
core-network-i2p-only-server-off = I2P-మాత్రమే ఆన్‌లో ఉంది, కాబట్టి ఈ సర్వర్ ఆఫ్‌లో ఉంది.
core-network-i2p-reach-bare-ip = I2P నేరుగా IP చిరునామాను చేరుకోలేదు.
core-network-local-addresses-reachable-over = లోకల్ చిరునామాలను I2P ద్వారా చేరుకోలేరు.
core-network-blocked = బ్లాక్ చేయబడింది: { $detail }
core-network-inside = { $network } లోపల
core-network-through = దాని { $address } ద్వారా
core-network-through-tor = Tor ద్వారా
core-network-through-outproxy = { $name } అవుట్‌ప్రాక్సీ ద్వారా
core-network-through-an-outproxy = ఒక అవుట్‌ప్రాక్సీ ద్వారా
core-network-build-include = ఈ బిల్డ్‌లో { $network } లేదు.
core-network-look-up-i2p-only = I2P-మాత్రమే మోడ్‌లో దీన్ని వెతకలేము.
core-network-relay-list = ఈ రిలే { $noun } ను జాబితా చేయడం లేదు.
core-network-relay-lists = ఈ రిలే { $noun } ను జాబితా చేస్తోంది.
core-network-checked-serves = తనిఖీ చేయబడింది. ఇది { $host } ను అందిస్తోంది.
core-network-address-serve-vector-use = ఈ చిరునామా { $host } ను అందించదు. Vector దీన్ని ఉపయోగించదు.
core-network-connect-check-address = ఈ చిరునామాను తనిఖీ చేయడానికి { $network } కు కనెక్ట్ అవ్వండి.
core-network-server-no-yet = ఈ సర్వర్‌కు ఇంకా { $address } లేదు.
core-network-cancelled = రద్దు చేయబడింది.

## Chat wallpapers.

core-wallpaper-image-too-large-mb = చిత్రం చాలా పెద్దది ({ $size } MB). వాల్‌పేపర్‌లు గరిష్టంగా { $max } MB వరకు ఉండవచ్చు.
core-wallpaper-wallpapers-must-image-files = వాల్‌పేపర్‌లు చిత్ర ఫైళ్లు అయి ఉండాలి.
core-wallpaper-svg-too-complex-use = ఆ SVG వాల్‌పేపర్‌గా ఉపయోగించడానికి చాలా సంక్లిష్టంగా ఉంది.
core-wallpaper-no-wallpaper-preview-publish = ప్రచురించడానికి వాల్‌పేపర్ ప్రివ్యూ లేదు. ముందు ఒక చిత్రాన్ని ఎంచుకోండి.
core-wallpaper-upload-failed = వాల్‌పేపర్ అప్‌లోడ్ విఫలమైంది: { $error }
core-wallpaper-send-wallpaper-check-relays = వాల్‌పేపర్‌ను పంపలేకపోయాం. మీరు, మీ కాంటాక్ట్ పంచుకునే రిలేలు చేరుకోగలిగేలా ఉన్నాయో తనిఖీ చేసి, మళ్లీ ప్రయత్నించండి. ({ $error })
core-wallpaper-download-failed = వాల్‌పేపర్ డౌన్‌లోడ్ విఫలమైంది: { $error }
core-wallpaper-remove-wallpaper-check-relays = వాల్‌పేపర్‌ను తీసివేయలేకపోయాం. మీరు, మీ కాంటాక్ట్ పంచుకునే రిలేలు చేరుకోగలిగేలా ఉన్నాయో తనిఖీ చేసి, మళ్లీ ప్రయత్నించండి. ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = క్లిప్‌బోర్డ్ చదవడం
core-permission-write-clipboard = క్లిప్‌బోర్డ్‌కు రాయడం
core-permission-autoplay-media = మీడియా ఆటోప్లే
core-permission-screen-capture = స్క్రీన్ క్యాప్చర్
core-permission-midi-devices = MIDI పరికరాలు
core-permission-keep-screen = స్క్రీన్ ఆన్‌లో ఉంచడం
core-permission-speaker-selection = స్పీకర్ ఎంపిక
core-permission-light-sensor = లైట్ సెన్సర్
core-permission-access-microphone-voice-chat = వాయిస్ చాట్ లేదా రికార్డింగ్ కోసం మీ మైక్రోఫోన్‌ను యాక్సెస్ చేయడం
core-permission-access-camera-video-calls = వీడియో కాల్స్ లేదా ఫోటోల కోసం మీ కెమెరాను యాక్సెస్ చేయడం
core-permission-access-device-location = మీ పరికర లొకేషన్‌ను యాక్సెస్ చేయడం
core-permission-read-text-from-clipboard = మీ క్లిప్‌బోర్డ్ నుండి టెక్స్ట్ చదవడం
core-permission-copy-text-clipboard = మీ క్లిప్‌బోర్డ్‌కు టెక్స్ట్ కాపీ చేయడం
core-permission-enter-fullscreen-mode = ఫుల్‌స్క్రీన్ మోడ్‌లోకి వెళ్లడం
core-permission-automatically-play-audio-video = ఆడియో, వీడియోను ఆటోమేటిక్‌గా ప్లే చేయడం
core-permission-capture-screen-window = మీ స్క్రీన్ లేదా విండోను క్యాప్చర్ చేయడం
core-permission-connect-midi-instruments-controllers = MIDI వాయిద్యాలకు, కంట్రోలర్‌లకు కనెక్ట్ అవ్వడం
core-permission-play-video-floating-window = ఫ్లోటింగ్ విండోలో వీడియో ప్లే చేయడం
core-permission-prevent-screen-from-sleeping = మీ స్క్రీన్ స్లీప్‌లోకి వెళ్లకుండా ఆపడం
core-permission-choose-which-speaker-use = ఆడియోకు ఏ స్పీకర్ ఉపయోగించాలో ఎంచుకోవడం
core-permission-detect-device-acceleration-movement = పరికర త్వరణం, కదలికను గుర్తించడం
core-permission-detect-device-rotation-orientation = పరికర భ్రమణం, ఓరియంటేషన్‌ను గుర్తించడం
core-permission-access-compass-magnetic-field = దిక్సూచి, అయస్కాంత క్షేత్ర డేటాను యాక్సెస్ చేయడం
core-permission-detect-ambient-light-levels = పరిసర కాంతి స్థాయిలను గుర్తించడం
core-permission-connect-bluetooth-devices = బ్లూటూత్ పరికరాలకు కనెక్ట్ అవ్వడం
core-permission-camera = కెమెరా
core-permission-location = లొకేషన్
core-permission-fullscreen = ఫుల్‌స్క్రీన్
core-permission-accelerometer = యాక్సిలరోమీటర్
core-permission-gyroscope = గైరోస్కోప్
core-permission-magnetometer = మాగ్నెటోమీటర్
core-permission-bluetooth = బ్లూటూత్

## Mini Apps.

core-miniapp-listing-keeps-app-id = లిస్టింగ్ తన App IDని కలిగి ఉంటుంది
core-miniapp-only-publisher-edit-listing = ఈ లిస్టింగ్‌ను దాని ప్రచురణకర్త మాత్రమే సవరించగలరు
core-miniapp-realtime-unavailable = రియల్‌టైమ్ అందుబాటులో లేదు: { $error }
core-miniapp-not-community-channel = కమ్యూనిటీ ఛానెల్ కాదు
core-miniapp-invalid-mini-app = చెల్లని మినీ యాప్: { $error }
core-miniapp-invalid-manifest-too-large = చెల్లని మానిఫెస్ట్: చాలా పెద్దది
core-miniapp-invalid-manifest = చెల్లని మానిఫెస్ట్: { $error }
core-search-prepare-failed = శోధన క్వెరీని సిద్ధం చేయడం విఫలమైంది: { $error }
core-search-query-failed = శోధన క్వెరీని నడపడం విఫలమైంది: { $error }
