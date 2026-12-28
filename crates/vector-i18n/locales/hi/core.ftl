### hi: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = अपलोड अटक गया: { $server } ने { $seconds } सेकंड तक कुछ नहीं लिया ({ $total } में से { $sent } बाइट ही पहुँचे)
core-upload-stalled-received-all-bytes = अपलोड अटक गया: { $server } को पूरे { $total } बाइट मिल गए, पर { $seconds } सेकंड तक कोई जवाब नहीं आया
core-upload-request-failed = अपलोड नहीं हो सका: { $error }
core-upload-no-upload-attempts-were = अपलोड शुरू ही नहीं हुआ
core-upload-accepted-upload-but-blob = { $server } ने फ़ाइल ले तो ली, पर अब उसे वापस नहीं दे रहा
core-upload-no-media-server-configured = कोई मीडिया सर्वर सेट नहीं है।
core-upload-accept-files = { $host } पर { $kind } फ़ाइलें अपलोड नहीं हो सकतीं।
core-upload-refused-files-before = { $host } ने पहले भी { $size } की फ़ाइलें लेने से मना किया है।
core-upload-today-upload-allowance-used = { $host } पर आज की { $limit } की अपलोड लिमिट पूरी हो गई है (अब तक { $used } अपलोड हुआ)। यह रात 12 बजे (UTC) रीसेट होगी।
core-upload-today-s-upload-allowance-on-is = { $host } पर आज की अपलोड लिमिट पूरी हो गई है। यह रात 12 बजे (UTC) रीसेट होगी।
core-upload-storage-full-delete-some = { $host } पर आपका स्टोरेज भर गया है ({ $limit } में से { $used })। वहाँ से कुछ फ़ाइलें डिलीट करें, या दूसरा सर्वर इस्तेमाल करें।
core-upload-storage-full = { $host } पर आपका स्टोरेज भर गया है।
core-upload-allows-files-up-account = { $host } पर आपके अकाउंट से { $limit } तक की फ़ाइलें अपलोड हो सकती हैं।
core-upload-accept-file-large = इतनी बड़ी फ़ाइल { $host } पर अपलोड नहीं हो सकती।
core-upload-accept-kind-file = इस तरह की फ़ाइल { $host } पर अपलोड नहीं हो सकती।
core-upload-only-takes-uploads-from = { $host } सिर्फ़ उन Vector अकाउंट से अपलोड लेता है जिन्हें वह पहचानता है। { $detail }
core-upload-rate-limiting-try-again = { $host } पर आपने कम समय में बहुत ज़्यादा अपलोड कर दिए; { $seconds } सेकंड बाद फिर कोशिश करें।
core-upload-is-rate-limiting-you-try-again = { $host } पर आपने कम समय में बहुत ज़्यादा अपलोड कर दिए; थोड़ी देर बाद फिर कोशिश करें।
core-upload-out-space = { $host } में जगह खत्म हो गई है।
core-upload-blocked-file = { $host } ने यह फ़ाइल ब्लॉक कर रखी है।
core-upload-vector-checking-time-relays = Vector आपके रिले से सही समय पता कर रहा है; थोड़ी देर में फिर कोशिश करें।
core-upload-turn-decentralised-clock-settings = सेटिंग्स में “रिले से मिलने वाला समय” चालू करें, या इस डिवाइस का समय अपने आप सेट होने दें।
core-upload-rejected-upload-signature-timestamp = { $host } ने अपलोड नहीं लिया, क्योंकि उस पर दर्ज समय मेल नहीं खाया। हो सकता है इस डिवाइस की घड़ी गलत हो।
core-upload-rejected-upload-authorization = { $host } ने अपलोड की अनुमति नहीं दी ({ $detail })।
core-upload-hit-internal-error = { $host } में कोई अंदरूनी गड़बड़ी हो गई।
core-upload-refused-vector-upload-signature = { $host } ने Vector के अपलोड सिग्नेचर को नहीं माना ({ $detail })।
core-upload-having-trouble-http = { $host } में दिक्कत आ रही है (HTTP { $status })।
core-upload-request-failed-short = अपलोड नहीं हो सका
core-upload-cancelled = अपलोड रद्द हो गया
core-upload-stalled = अपलोड अटक गया
core-upload-stopped-accepting-file-mid = { $host } ने बीच में ही फ़ाइल लेना बंद कर दिया।
core-upload-could-not-reached = { $host } से कनेक्ट नहीं हो सका।
core-upload-altered-file-instead-storing = { $host } ने फ़ाइल को जैसी थी वैसी रखने के बजाय बदल दिया।
core-upload-no-media-server-is-configured-add = कोई मीडिया सर्वर सेट नहीं है। सेटिंग्स → नेटवर्क में जाकर एक जोड़ें।
core-upload-no-media-server-accepted = किसी भी मीडिया सर्वर ने फ़ाइल नहीं ली:
core-upload-i2p-only-media-servers = “सिर्फ़ I2P” चालू है, इसलिए आपके मीडिया सर्वर बंद हैं।
core-upload-take-uploads-from-account = { $host } इस अकाउंट से अपलोड नहीं लेता।
core-upload-allows-files-up = { $host } पर { $bytes } तक की फ़ाइलें अपलोड हो सकती हैं।
core-upload-invalid-server-url = सर्वर का URL गलत है: { $error }
core-upload-clock-slow = { $host } के मुताबिक इस डिवाइस की घड़ी करीब { $span } पीछे चल रही है। { $hint }
core-upload-clock-fast = { $host } के मुताबिक इस डिवाइस की घड़ी करीब { $span } आगे चल रही है। { $hint }
core-span-seconds = { $count ->
    [one] { $count } सेकंड
   *[other] { $count } सेकंड
}
core-span-minutes = { $count ->
    [one] { $count } मिनट
   *[other] { $count } मिनट
}
core-span-hours = { $count ->
    [one] { $count } घंटा
   *[other] { $count } घंटे
}
core-span-days = { $count ->
    [one] { $count } दिन
   *[other] { $count } दिन
}

## Adding a media server.

core-media-server-url-cannot-empty = URL खाली नहीं छोड़ सकते
core-media-server-url-must-use-https = URL की शुरुआत https:// या http:// से होनी चाहिए
core-media-server-url-must-include-host = URL में सर्वर का नाम होना चाहिए
core-media-server-invalid-url = URL गलत है: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = इस मैसेज पर रिएक्शन की लिमिट पूरी हो चुकी है
core-reaction-used-all-new-reactions = इस मैसेज पर आपके नए रिएक्शन की लिमिट पूरी हो चुकी है

## One-to-one calls.

core-call-calls-not-available = कॉल उपलब्ध नहीं हैं
core-call-voice-available-platform-yet = इस प्लैटफ़ॉर्म पर वॉइस की सुविधा अभी नहीं है
core-call-not-available-platform = यह इस प्लैटफ़ॉर्म पर उपलब्ध नहीं है
core-call-not-valid-npub = यह npub सही नहीं है
core-call-leave-voice-channel-first = पहले वॉइस चैनल छोड़ें
core-call-already-call = आप पहले से कॉल में हैं
core-call-no-incoming-call-accept = इस समय कोई इनकमिंग कॉल नहीं है
core-call-no-call = कोई कॉल नहीं चल रही
core-call-they-cannot-receive-video = उन्हें वीडियो नहीं भेजा जा सकता
core-call-their-vector-cannot-play = उनके Vector पर आपका वीडियो नहीं चल सकता। नए वर्शन पर चलेगा।
core-call-screen-recording-off-vector = सिस्टम सेटिंग्स में Vector के लिए स्क्रीन रिकॉर्डिंग की अनुमति बंद है

## Voice channels in a community.

core-voice-not-call = आप इस कॉल में नहीं हैं
core-voice-unavailable = वॉइस उपलब्ध नहीं है: { $error }
core-voice-end-call-first = पहले अपनी कॉल खत्म करें
core-voice-channel = यह वॉइस चैनल नहीं है
core-voice-channel-key-hasn-arrived = इस चैनल की एन्क्रिप्शन की अभी आप तक नहीं पहुँची है
core-voice-connect-channel = आप इस चैनल से कनेक्ट नहीं हो सकते
core-voice-share-video-channel = आप इस चैनल में वीडियो शेयर नहीं कर सकते
core-voice-not-in-that-call = आप उस कॉल में नहीं हैं
core-voice-moderator-muted-call = एक मॉडरेटर ने इस कॉल में आपको म्यूट कर दिया
core-voice-moderator-deafened-call = एक मॉडरेटर ने इस कॉल में आपका साउंड बंद कर दिया
core-voice-video-ready-call-yet = इस कॉल में वीडियो अभी चालू नहीं हुआ है
core-voice-they-share-video-here = यहाँ उन्हें वीडियो शेयर करने की अनुमति नहीं है
core-voice-no-such-channel = ऐसा कोई चैनल नहीं है

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = एक मैसेज में { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-window = तय समय के अंदर { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-trips = कब लागू होगी: { $thresholds }।
core-preset-list-matched-whole-words = लिस्ट में { $count ->
    [one] { $count } शब्द है
   *[other] { $count } शब्द हैं
}। पूरा शब्द मिलने पर ही मैच माना जाता है, जब तक आप उसे * के बीच न लिखें।
core-preset-link-domains = डोमेन वाले लिंक
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } डोमेन ब्लॉक है
   *[other] { $count } डोमेन ब्लॉक हैं
}, सबडोमेन समेत।
core-preset-same-message-repeated = एक ही मैसेज बार-बार
core-preset-one-account-posting-same = जब एक ही अकाउंट { $minutes ->
    [one] { $minutes } मिनट
   *[other] { $minutes } मिनट
} के अंदर एक ही चीज़ बार-बार पोस्ट करे। छोटे-बड़े अक्षर, विराम-चिह्न और अंक नहीं गिने जाते, इसलिए इन्हें बदलकर कोई बच नहीं सकता।
core-preset-one-account-posting-the-same-thing = जब एक ही अकाउंट एक ही चीज़ बार-बार पोस्ट करे। छोटे-बड़े अक्षर, विराम-चिह्न और अंक नहीं गिने जाते, इसलिए इन्हें बदलकर कोई बच नहीं सकता।
core-preset-posting-too-fast = बहुत तेज़ी से पोस्ट करना
core-preset-one-account-messages-counted = हर { $seconds ->
    [one] { $seconds } सेकंड
   *[other] { $seconds } सेकंड
} में एक अकाउंट के कितने मैसेज आए, चाहे उनमें कुछ भी लिखा हो।
core-preset-mass-tagging = एक साथ बहुत लोगों को टैग करना
core-preset-how-many-distinct-people = एक मैसेज में कितने अलग-अलग लोगों को टैग किया गया। एक ही व्यक्ति को बार-बार टैग करना एक ही गिना जाता है।
core-preset-many-accounts-one-line = कई अकाउंट, एक ही मैसेज
core-preset-more-separate-accounts-posting = { $count } या उससे ज़्यादा अलग-अलग अकाउंट एक ही समय पर एक ही मैसेज पोस्ट करें। रेड ऐसी ही दिखती है।
core-preset-join-flood = एक साथ बहुत लोगों का जुड़ना
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } मिनट
   *[other] { $minutes } मिनट
} के अंदर { $count } या उससे ज़्यादा लोग जुड़ें।
core-preset-new-account = नया अकाउंट
core-preset-joined-less-than-hours = जुड़े हुए { $hours ->
    [one] { $hours } घंटा
   *[other] { $hours } घंटे
} से भी कम हुआ है।
core-preset-barely-posted = न के बराबर पोस्ट
core-preset-posted-most = अब तक ज़्यादा से ज़्यादा { $count ->
    [one] { $count } मैसेज पोस्ट किया है
   *[other] { $count } मैसेज पोस्ट किए हैं
}।
core-preset-someone-posts-word-from = जब कोई आपकी लिस्ट का कोई शब्द पोस्ट करे।
core-preset-words-catch = कौन से शब्द पकड़ने हैं
core-preset-one-per-line-use = हर लाइन में एक शब्द। *शब्द* लिखने पर वह लंबे शब्दों के अंदर भी पकड़ा जाएगा।
core-preset-someone-posts-link-domain = जब कोई आपकी लिस्ट के किसी डोमेन का लिंक पोस्ट करे।
core-preset-domains-block = कौन से डोमेन ब्लॉक करने हैं
core-preset-one-per-line-matches = हर लाइन में एक। डोमेन और उसके सारे सबडोमेन पकड़े जाते हैं।
core-preset-one-account-posting-same-thing-over-over = जब एक ही अकाउंट आधे घंटे के अंदर एक ही चीज़ बार-बार पोस्ट करे। छोटे-बड़े अक्षर, विराम-चिह्न और अंक नहीं गिने जाते, इसलिए इन्हें बदलकर कोई बच नहीं सकता।
core-preset-one-message-naming-crowd = जब एक ही मैसेज में ढेर सारे लोगों को टैग किया जाए। गिनती अलग-अलग लोगों की होती है, इसलिए एक ही व्यक्ति को बीस बार पिंग करना एक ही गिना जाएगा: इससे चिढ़ हो सकती है, पर यह रेड नहीं है।
core-preset-one-account-posting-faster = जब कोई अकाउंट इतनी तेज़ी से पोस्ट करे जितनी तेज़ी से कोई इंसान टाइप नहीं करता, चाहे वह कुछ भी लिखे। इससे वे स्पैमर भी पकड़े जाते हैं जो हर बार मैसेज में थोड़ा-सा बदलाव कर देते हैं।
core-preset-over-how-many-seconds = कितने सेकंड के अंदर
core-preset-span-counts-within-10 = गिनती इतने समय के अंदर होती है। 10 रखने पर अचानक आई बाढ़ पकड़ी जाती है; 60 रखने पर लगातार आ रहे मैसेज।
core-preset-separate-accounts-posting-same = जब अलग-अलग अकाउंट एक ही समय पर एक ही मैसेज पोस्ट करें। रेड ऐसी ही दिखती है।
core-preset-vector-defaults = Vector के डिफ़ॉल्ट नियम
core-preset-raid-detection-running-here = रेड पकड़ने का यह नियम यहाँ पहले से चालू है। इसकी सारी शर्तें पढ़ने के लिए इसे खोलें, या इसमें बदलाव करके अपना नियम सेव करें।
core-preset-swarm-fresh-accounts-posting = ढेर सारे नए अकाउंट, सब एक ही मैसेज पोस्ट करते हुए
core-preset-built-anti-raid-policy = रेड रोकने का बना-बनाया नियम: रेड शुरू होते ही पहचान लेता है और संदिग्ध अकाउंट की लिस्ट के साथ आपको अलर्ट भेजता है, ताकि आप फ़ौरन कदम उठा सकें।
core-preset-what-these-rules-do = ये शर्तें क्या करती हैं
core-preset-every-rule-runs-here = यहाँ चलने वाली हर शर्त, क्रम से।
core-preset-how-much-takes-trip = शर्त कितने पर लागू होगी, और नतीजे पर कितना भरोसा किया जा सकता है।
core-preset-scam-links = स्कैम लिंक
core-preset-blocks-link-shorteners-redirectors = छोटे किए गए और रीडायरेक्ट करने वाले लिंक ब्लॉक करता है, जिनकी आड़ में स्कैम छिपाए जाते हैं।
core-preset-claim-airdrop-bit-ly = bit.ly/… पर अपना एयरड्रॉप क्लेम करें
core-preset-only-catches-shorteners-bundled = सिर्फ़ पहले से दी गई लिस्ट के शॉर्टनर और आपके जोड़े हुए डोमेन पकड़ता है।
core-preset-also-block-these-domains = इन डोमेन को भी ब्लॉक करें
core-preset-one-per-line-bundled = हर लाइन में एक। पहले से दी गई शॉर्टनर लिस्ट हमेशा लागू रहती है।
core-preset-never-flag-these-domains = इन डोमेन को कभी फ़्लैग न करें
core-preset-own-links-docs-anything = आपके अपने लिंक, दस्तावेज़ या कुछ भी जिस पर आपको भरोसा है।
core-preset-no-spam = नो स्पैम
core-preset-same-message-over-over = एक ही मैसेज बार-बार, चाहे एक अकाउंट से आए या कई से।
core-preset-same-pitch-twelve-times = एक ही प्रचार, बारह बार
core-preset-counts-shapes-not-words = शब्द नहीं, मैसेज का ढाँचा देखता है: छोटे-बड़े अक्षर, विराम-चिह्न या अंक बदलने से स्पैमर को कोई फ़ायदा नहीं होता।
core-preset-word-filter = शब्दों का फ़िल्टर
core-preset-any-list-words-choose = आपके चुने हुए शब्दों की लिस्ट। जिन चैनलों में चाहें, वहाँ छूट भी दे सकते हैं।
core-preset-spoilers-slurs-scam-phrase = स्पॉइलर, गाली-गलौज या स्कैम वाली कोई लाइन
core-preset-whole-words-default-filtering = सिर्फ़ पूरे शब्द पकड़ता है, इसलिए “art” को फ़िल्टर करने पर “start” पर कोई असर नहीं होगा।
core-preset-allowed-these-channels = इन चैनलों में छूट है
core-preset-filter-ignores-these-channels = इन चैनलों पर यह फ़िल्टर बिल्कुल लागू नहीं होता।
core-preset-mass-tagging-name = एक साथ बहुत लोगों को टैग करना
core-preset-one-message-names-crowd = ऐसा मैसेज जिसमें किसी एक को नहीं, पूरी भीड़ को टैग किया गया हो।
core-preset-post-tagging-twelve-people = एक साथ बारह लोगों को टैग करने वाली पोस्ट
core-preset-counts-distinct-people-per = हर मैसेज में अलग-अलग लोग गिने जाते हैं: एक ही व्यक्ति को बीस बार पिंग करना एक ही गिना जाएगा।
core-preset-announcement-channels-where-tagging = घोषणा वाले चैनल, जहाँ सबको टैग करना ही मकसद होता है।
core-preset-rate-limit = रेट लिमिट
core-preset-too-many-messages-too = एक ही अकाउंट से बहुत कम समय में बहुत सारे मैसेज, चाहे उनमें कुछ भी लिखा हो।
core-preset-twelve-messages-ten-seconds = दस सेकंड में बारह मैसेज
core-preset-counts-messages-not-content = यह मैसेज गिनता है, उनमें लिखी बात नहीं: चहल-पहल वाले चैनल में तेज़ टाइप करने वाले भी इसमें आ सकते हैं, इसलिए चालू करने से पहले प्रीव्यू देख लें।
core-preset-start-from-scratch = शुरू से बनाएँ
core-preset-empty-policy-name-add = एक खाली नियम। इसे नाम दें, अपनी शर्तें जोड़ें और चालू करने से पहले प्रीव्यू देख लें।
core-preset-whatever-community-actually-needs = इस कम्युनिटी को सच में जिसकी ज़रूरत हो
core-preset-policy-no-rules-catches = बिना शर्त का नियम कुछ नहीं पकड़ता, और प्रीव्यू में भी आपको यही दिखेगा।
core-preset-policy-name = नियम का नाम
core-preset-what-will-see-list = लिस्ट में यही नाम दिखेगा।
core-preset-add-many-like-any = जितनी चाहें उतनी जोड़ें। किसी को पकड़ने के लिए इनमें से एक ही काफ़ी है।
core-preset-these-channels-ignored-entirely = इन चैनलों पर यह नियम बिल्कुल लागू नहीं होता।
core-preset-new-policy = नया नियम
core-preset-words = शब्द
core-preset-patterns = पैटर्न
core-preset-rules = शर्तें
core-preset-expressions = हर मैसेज में { $count ->
    [one] { $count } पैटर्न ढूँढा जाता है
   *[other] { $count } पैटर्न ढूँढे जाते हैं
}।
core-preset-hits = { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-then = { $first }, फिर { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = वही मैसेज पोस्ट किया जो { $count ->
    [one] { $count } और सदस्य ने किया
   *[other] { $count } और सदस्यों ने किया
} — “{ $quoted }”
core-policy-joined-burst = एक साथ जुड़े { $count } लोगों में से एक
core-policy-barely-posted = अब तक न के बराबर पोस्ट किया है
core-policy-repeated-one-message-times = { $count ->
    [one] एक ही मैसेज एक बार दोहराया
   *[other] एक ही मैसेज { $count } बार दोहराया
}
core-policy-posted-flagged-link = { $count ->
    [one] फ़्लैग किया हुआ { $count } लिंक पोस्ट किया
   *[other] फ़्लैग किए हुए { $count } लिंक पोस्ट किए
}
core-policy-posted-flagged-link-s = { $count ->
    [one] फ़्लैग किया हुआ { $count } लिंक पोस्ट किया
   *[other] फ़्लैग किए हुए { $count } लिंक पोस्ट किए
}: { $domains }
core-policy-used-time = { $name } का इस्तेमाल किया { $count ->
    [one] (एक बार)
   *[other] ({ $count } बार)
}
core-policy-matched-rule = { $rule } शर्त से मैच हुआ
core-policy-long-standing-member = काफ़ी पुराने सदस्य
core-policy-sent-messages = { $seconds } सेकंड में { $count ->
    [one] { $count } मैसेज भेजा
   *[other] { $count } मैसेज भेजे
}

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = कम्युनिटी के ओनर
core-raid-holds-role = इनके पास कोई रोल है
core-raid-posted-same-message-other = वही मैसेज पोस्ट किया जो { $count ->
    [one] { $count } और सदस्य ने किया
   *[other] { $count } और सदस्यों ने किया
}
core-raid-joined-last-24h = पिछले 24 घंटों में कम्युनिटी जॉइन की
core-raid-never-posted = कभी कुछ पोस्ट नहीं किया
core-raid-only-message = सिर्फ़ { $count ->
    [one] { $count } मैसेज
   *[other] { $count } मैसेज
}
core-raid-repeats-one-message = एक ही मैसेज बार-बार भेजा
core-raid-long-standing-active-member = काफ़ी पुराने और एक्टिव सदस्य
core-raid-varied-conversation-history = अलग-अलग विषयों पर बातचीत की है

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = कम्युनिटी के आइकन और बैनर के लिए SVG फ़ाइल नहीं चलती
core-community-relay-stopped-answering = रिले ने जवाब देना बंद कर दिया
core-community-still-connecting-wait-moment = { $network } अभी कनेक्ट हो रहा है। थोड़ी देर में फिर कोशिश करें।
core-community-none-community-relays-reachable = { $network } पर इस कम्युनिटी के किसी भी रिले से कनेक्ट नहीं हो सकता।
core-community-no-relay-accepted-event = किसी भी रिले ने इसे स्वीकार नहीं किया
core-community-no-relay-accepted-the-event-within = { $seconds } सेकंड में किसी भी रिले ने इसे स्वीकार नहीं किया
core-community-only-community-staff-hold = आपके पास अभी इस कम्युनिटी के स्टाफ़ वाली एन्क्रिप्शन की नहीं है; किसी एडमिन से कहें कि आपको स्टाफ़ का रोल दोबारा दें
core-community-already-invite-link-labeled = “{ $label }” लेबल वाला इन्वाइट लिंक आपके पास पहले से है। कोई दूसरा लेबल चुनें।
core-community-needs-permission = { $action }: इसके लिए “{ $permission }” की अनुमति चाहिए
core-community-category-needs-name = कैटेगरी को कोई नाम दें
core-community-holds-most-categories = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } कैटेगरी हो सकती हैं
core-community-no-room-another-category = अब और कैटेगरी नहीं जोड़ी जा सकती
core-community-no-room-between-those = इन कैटेगरी के बीच में और जगह नहीं है
core-community-no-room-between-those-channels = इन चैनलों के बीच में और जगह नहीं है
core-community-category-sets-own-permissions = इस कैटेगरी की अनुमतियाँ अलग से सेट हैं, इसलिए इसमें चैनल रखने के लिए यहाँ “रोल मैनेज करें” की अनुमति चाहिए
core-community-duplicate-private-channel-read = जिस प्राइवेट चैनल को आप पढ़ नहीं सकते, उसकी कॉपी नहीं बना सकते
core-community-channel-permissions-set-above = इस चैनल में आपसे ऊपर के रोल की सेट की हुई अनुमतियाँ हैं, इसलिए इसकी कॉपी सिर्फ़ आपसे ऊपर वाला कोई बना सकता है
core-community-channel-made-but-not = चैनल बन गया, पर उसमें सब कुछ कॉपी नहीं हो सका: { $error }
core-community-no-room-order-these = इन्हें इस क्रम में रखने की जगह नहीं है
core-community-making-channel-private-needs = चैनल को प्राइवेट बनाने के लिए कम्युनिटी में नया रोल सिस्टम चालू होना चाहिए
core-community-only-edit-private-channel = आप सिर्फ़ वही प्राइवेट चैनल एडिट कर सकते हैं जिन्हें आप पढ़ सकते हैं
core-community-turn-view-channel-back = इस चैनल को पब्लिक करने से पहले सबके लिए “चैनल देखें” फिर से चालू करें
core-community-channel-public-every-member = यह चैनल पब्लिक है: इसे हर सदस्य पहले से पढ़ सकता है
core-community-channel-is-public-every-member-already = यह चैनल पब्लिक है — इसे हर सदस्य पहले से पढ़ सकता है
core-community-not-authorized-manage-channel = आपको यह तय करने की अनुमति नहीं है कि इस चैनल को कौन देखे
core-community-channel-no-permission-less = इस चैनल में एक्सेस देने वाला कोई अलग रोल नहीं है
core-community-channel-public-there-no = यह चैनल पब्लिक है — इसमें वापस लेने लायक कोई एक्सेस नहीं है
core-community-owner-supreme-cannot-removed = कम्युनिटी के ओनर को कोई नहीं हटा सकता
core-community-channel-access-role-not = इस चैनल का एक्सेस रोल अभी इस डिवाइस पर नहीं पहुँचा है। थोड़ी देर में फिर कोशिश करें
core-community-we-hold-no-key = इस डिवाइस पर इस चैनल की एन्क्रिप्शन की नहीं है, इसलिए उसे बदला नहीं जा सकता
core-community-roster-read-whole-no = सदस्यों और रोल की लिस्ट पूरी नहीं पढ़ी जा सकी, इसलिए अभी किसी चैनल की एन्क्रिप्शन कीज़ नहीं बदली गईं
core-community-the-roster-couldn-t-be-read = सदस्यों और रोल की लिस्ट पूरी नहीं पढ़ी जा सकी, इसलिए अभी किसी चैनल की एन्क्रिप्शन कीज़ नहीं बदली गईं; अगले सिंक पर फिर कोशिश होगी
core-community-too-many-invite-links = इन्वाइट लिंक इतने ज़्यादा हैं कि सिंक नहीं हो सकते: पहले कुछ लिंक रद्द करें या उन्हें एक्सपायर होने दें
core-community-private-channel-key-not = इस प्राइवेट चैनल की एन्क्रिप्शन की अभी आप तक नहीं पहुँची है
core-community-copy-invite-list-read = आपकी इन्वाइट लिस्ट की एक कॉपी पढ़ी नहीं जा सकी, इसलिए उसमें कोई बदलाव नहीं किया गया: { $error }
core-community-channel-pins-sealed-under = इस चैनल के पिन जिस एन्क्रिप्शन की से लॉक हैं, वह आपके पास नहीं है; कुछ पिन करने पर वे मिट जाएँगे
core-community-channel-already-holds-pins = इस चैनल में पहले से { $max } मैसेज पिन हैं; पहले किसी एक को अनपिन करें
core-dm-already-holds-pins = इस चैट में पहले से { $max } मैसेज पिन हैं। पहले किसी एक को अनपिन करें।
core-community-message-not-found-device = यह मैसेज इस डिवाइस की हिस्ट्री में नहीं मिला
core-community-message-wrap-no-longer = यह मैसेज अब इस कम्युनिटी के रिले पर नहीं है
core-community-message-from-key-epoch = वह मैसेज एक पुरानी एन्क्रिप्शन की से लॉक है, जो अब इस डिवाइस पर नहीं है
core-community-message-seal-form-cannot = यह मैसेज जिस तरह एन्क्रिप्ट हुआ है, उसे पिन नहीं किया जा सकता
core-community-message-proof-did-not = यह पक्का नहीं हो सका कि यह मैसेज असली है
core-community-message-from-root-epoch = वह मैसेज कम्युनिटी की एक पुरानी एन्क्रिप्शन की से लॉक है, जो अब इस डिवाइस पर नहीं है
core-community-no-invite-list-found = रद्द करने के लिए कोई इन्वाइट लिस्ट नहीं मिली
core-community-control-plane-read-whole = कम्युनिटी का कंट्रोल डेटा पूरा नहीं पढ़ा जा सका
core-community-invite-expired = यह इन्वाइट एक्सपायर हो चुका है
core-community-invite-link-been-revoked = यह इन्वाइट लिंक रद्द कर दिया गया है
core-community-invite-bundle-not-found = इस इन्वाइट का डेटा रिले पर नहीं मिला
core-community-timed-out-here-until = आप यहाँ { $time } तक टाइमआउट पर हैं
core-community-not-authorized-kick-member = आपको इस सदस्य को किक करने की अनुमति नहीं है
core-community-only-time-out-members = आप सिर्फ़ अपने से नीचे के सदस्यों को टाइमआउट कर सकते हैं, और इसके लिए “सदस्यों को टाइमआउट करें” की अनुमति चाहिए
core-community-nickname-hold-line-breaks = निकनेम में नई लाइन या छिपे हुए कंट्रोल कैरेक्टर नहीं हो सकते
core-community-nickname-most-characters = निकनेम में ज़्यादा से ज़्यादा { $max } अक्षर हो सकते हैं
core-community-change-nickname-here = आपको यहाँ अपना निकनेम बदलने की अनुमति नहीं है
core-community-only-change-nicknames-members = आप सिर्फ़ अपने से नीचे के सदस्यों के निकनेम बदल सकते हैं, और इसके लिए “निकनेम मैनेज करें” की अनुमति चाहिए
core-community-do-not-outrank-member = आपका रोल इस सदस्य से ऊपर नहीं है
core-community-rescuing-stranded-members-requires = छूट गए सदस्यों को वापस जोड़ने के लिए आपका ओनर होना या आपके पास “सदस्यों को बैन करें” की अनुमति होना ज़रूरी है
core-community-rescue-requires-split-community = छूट गए सदस्यों को वापस जोड़ना सिर्फ़ उसी कम्युनिटी में हो सकता है जो दो हिस्सों में बँट गई हो
core-community-dissolved-accepts-no-new = यह कम्युनिटी हमेशा के लिए बंद हो चुकी है — अब इसमें मॉडरेशन नहीं हो सकता
core-community-hide-message-channel = आपको इस चैनल में वह मैसेज छिपाने की अनुमति नहीं है
core-community-hide-system-channel = आप इस चैनल में सिस्टम मैसेज नहीं छिपा सकते
core-community-only-owner-dissolve-community = कम्युनिटी को हमेशा के लिए सिर्फ़ ओनर बंद कर सकता है
core-community-been-dissolved-cannot-founded = यह कम्युनिटी हमेशा के लिए बंद हो चुकी है; अब इसकी एन्क्रिप्शन कीज़ नहीं बदली जा सकतीं
core-community-founding-requires-ban-permission = सदस्यों को हटाकर एन्क्रिप्शन कीज़ बदलने के लिए “सदस्यों को बैन करें” की अनुमति चाहिए, और आपका रोल हटाए जा रहे हर सदस्य से ऊपर होना चाहिए
core-community-control-plane-too-deep = कम्युनिटी का कंट्रोल डेटा इतना बड़ा है कि अभी पूरा नहीं पढ़ा जा सका। एन्क्रिप्शन कीज़ नहीं बदली गईं, ताकि कोई सदस्य पीछे न छूट जाए।
core-community-do-member = आप इस सदस्य के साथ ऐसा नहीं कर सकते
core-community-move-them-voice-channel = उन्हें किसी वॉइस चैनल में ले जाएँ
core-community-banned-from-community = आपको इस कम्युनिटी से बैन किया गया है
core-community-fragment-would-not-open = डेटा का एक टुकड़ा नहीं खुला, और हो सकता है वही सबसे नया हो। इसलिए उसे बदला नहीं गया
core-community-no-relay-we-write = आपके किसी भी रिले ने जवाब नहीं दिया, इसलिए डेटा नहीं पढ़ा जा सका
core-community-hold-fragments-refusing-rewrite = { $total } में से { $count } टुकड़े ही मिले हैं। जब तक सारे न मिलें, इन्हें दोबारा नहीं लिखा जाएगा
core-community-tombstone-published-but-relays = कम्युनिटी बंद होने की सूचना भेजी गई, पर वह रिले पर नहीं दिख रही
core-community-admin-rights-synced-device = आपके एडमिन वाले अधिकार अभी इस डिवाइस पर सिंक नहीं हुए हैं। कम्युनिटी को दोबारा खोलकर फिर कोशिश करें
core-community-founded-mid-action-epoch = इसी बीच कम्युनिटी की एन्क्रिप्शन कीज़ बदल गईं (एपॉक { $old } → { $new }); फिर कोशिश करें
core-community-hold-community-staff-write = आपके पास इस कम्युनिटी के स्टाफ़ वाली एन्क्रिप्शन की नहीं है, इसलिए आप अभी किसी को स्टाफ़ नहीं बना सकते
core-community-held-staff-write-key = इस डिवाइस पर सेव कम्युनिटी के स्टाफ़ वाली एन्क्रिप्शन की खराब हो गई है; किसी को स्टाफ़ बनाने से पहले दोबारा सिंक करें
core-community-only-community-owner-grant = @admin सिर्फ़ कम्युनिटी का ओनर दे सकता है
core-community-only-community-owner-revoke = @admin सिर्फ़ कम्युनिटी का ओनर वापस ले सकता है
core-community-managing-roles-needs-manage = रोल बनाने या बदलने के लिए “रोल मैनेज करें” की अनुमति चाहिए
core-community-role-current-state-could = इस रोल की मौजूदा जानकारी रिले से नहीं मिल सकी; थोड़ी देर में फिर कोशिश करें
core-community-holds-most-roles = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } रोल हो सकते हैं
core-community-there-no-room-beneath = आपके रोल के नीचे नया रोल जोड़ने की जगह नहीं है; पहले रोल का क्रम बदलें
core-community-give-role-permissions-hold = जो अनुमति आपके पास नहीं है, वह आप किसी रोल को नहीं दे सकते
core-community-only-edit-roles-beneath = आप सिर्फ़ अपने रोल से नीचे के रोल एडिट कर सकते हैं
core-community-role-channel-changed-once = रोल बन जाने के बाद उसका चैनल नहीं बदला जा सकता
core-community-move-permissions-hold = आप “{ $role }” की जगह नहीं बदल सकते: उसमें ऐसी अनुमतियाँ हैं जो आपके पास नहीं हैं
core-community-still-uses-legacy-roster = इस कम्युनिटी में अभी पुराना रोल सिस्टम चल रहा है
core-community-roles-read-try-again = कम्युनिटी के रोल नहीं पढ़े जा सके; फिर कोशिश करें
core-community-no-room-left-bottom = सबसे नीचे और जगह नहीं बची; पहले रोल का क्रम बदलें
core-community-only-move-roles-beneath = आप सिर्फ़ अपने रोल से नीचे के रोल की जगह बदल सकते हैं, और उन्हें अपने रोल से नीचे ही रख सकते हैं
core-community-no-room-between-those-roles-move = इन रोल के बीच में जगह नहीं है; पहले पास वाले किसी रोल को खिसकाएँ
core-community-moving-there-would-take = “{ $role }” को वहाँ ले जाने पर यह ऐसे सदस्यों से हट जाएगा जिन्हें आप इसे वापस नहीं दे सकते
core-community-only-delete-roles-beneath = आप सिर्फ़ अपने रोल से नीचे के रोल डिलीट कर सकते हैं
core-community-give-everyone-permissions-hold = जो अनुमति आपके पास नहीं है, वह आप सबको नहीं दे सकते
core-community-only-channel-permissions-set = किसी एक चैनल के लिए सिर्फ़ चैनल वाली अनुमतियाँ सेट हो सकती हैं
core-community-no-such-channel-category = ऐसा कोई चैनल या कैटेगरी नहीं है
core-community-owner-holds-every-permission = ओनर के पास हर जगह सारी अनुमतियाँ होती हैं
core-community-only-set-permissions-hold = आप सिर्फ़ वही अनुमतियाँ सेट कर सकते हैं जो आपके पास हैं, और सिर्फ़ अपने से नीचे के रोल और सदस्यों के लिए
core-community-syncing-swaps-permissions-set = सिंक करने से ऐसी अनुमतियाँ बदलेंगी जिन्हें आप सेट नहीं कर सकते; जिसके पास यह अधिकार हो, उससे करवाएँ
core-community-change-who-see-private = इस प्राइवेट चैनल को कौन देखे, यह आप नहीं बदल सकते: आपके पास खुद इसका एक्सेस नहीं है।
core-community-device-hold-channel-key = इस डिवाइस पर उस चैनल की एन्क्रिप्शन की नहीं है
core-community-active-signer-account = अभी जो साइनर चालू है, वह इस अकाउंट का नहीं है
core-community-roster-read-whole-no-key-delivered = सदस्यों और रोल की लिस्ट पूरी नहीं पढ़ी जा सकी; एन्क्रिप्शन कीज़ किसी को नहीं भेजी गईं
core-community-only-owner-moves-community = कम्युनिटी में नया रोल सिस्टम सिर्फ़ ओनर चालू कर सकता है
core-community-already-uses-new-roles = इस कम्युनिटी में नया रोल सिस्टम पहले से चालू है
core-community-moves-new-roles-most = नया रोल सिस्टम चालू करने के लिए कम्युनिटी में ज़्यादा से ज़्यादा { $max } चैनल हो सकते हैं
core-community-too-many-roles-carry = रोल इतने ज़्यादा हैं कि सबको नए सिस्टम में नहीं ले जाया जा सकता
core-community-the-control-plane-couldn-t-be = कम्युनिटी का कंट्रोल डेटा पूरा नहीं पढ़ा जा सका; कुछ नहीं बदला गया
core-community-member-holds-permissions-their = इस सदस्य के पास ऐसी अनुमतियाँ हैं जो आपके पास नहीं हैं, इसलिए इनके किए बदलाव बनाए नहीं रखे जा सकते; जिसके पास वे अनुमतियाँ हों, उससे करवाएँ
core-community-member-decided-more-than = इस सदस्य के किए बदलाव इतने ज़्यादा हैं कि एक रिकॉर्ड में नहीं समा सकते; कुछ नहीं बदला गया
core-community-member-earlier-record-being = इस सदस्य का पिछला रिकॉर्ड रिले से नहीं मिल रहा; कुछ नहीं बदला गया, थोड़ी देर में फिर कोशिश करें
core-community-only-owner-sets-owner = ओनर के रोल सिर्फ़ ओनर ही बदल सकता है
core-community-owner-holds-roles-only = ओनर को रोल सिर्फ़ नए रोल सिस्टम में दिए जा सकते हैं
core-community-only-change-roles-members = आप सिर्फ़ अपने से नीचे के सदस्यों के रोल बदल सकते हैं
core-community-grant-beneath-own-role = आप “{ $role }” नहीं दे सकते: यह आपके रोल से नीचे नहीं है
core-community-remove-beneath-own-role = आप “{ $role }” नहीं हटा सकते: यह आपके रोल से नीचे नहीं है
core-community-member-holds-most-roles = एक सदस्य के पास ज़्यादा से ज़्यादा { $max } रोल हो सकते हैं
core-community-give-opens-access-someone = आप { $what } नहीं दे सकते: इससे { $channels } खुल जाते हैं जिनका एक्सेस आपके पास नहीं है। पहले खुद एक्सेस लें, या जिसके पास एक्सेस हो उससे करवाएँ।
core-community-member-current-grant-could = इस सदस्य के मौजूदा रोल रिले से नहीं मिल सके; थोड़ी देर में फिर कोशिश करें
core-community-editing-banlist-needs-ban = बैन लिस्ट बदलने के लिए “सदस्यों को बैन करें” की अनुमति चाहिए
core-community-you-do-not-outrank-a-member = जिन्हें बैन किया जा रहा है, उनमें से किसी का रोल आपके बराबर या आपसे ऊपर है
core-community-private-channel-details-sealed = इस प्राइवेट चैनल की जानकारी जिस एन्क्रिप्शन की से लॉक है, वह इस डिवाइस पर नहीं है
core-community-history-read-full-try = इस कम्युनिटी की हिस्ट्री पूरी नहीं पढ़ी जा सकी; थोड़ी देर में फिर कोशिश करें

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } किसी रिले का पता नहीं है
core-move-community-needs-least-one = कम्युनिटी में कम से कम एक रिले होना चाहिए
core-move-community-lists-most-relays = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } रिले हो सकते हैं
core-move-answer = { $relay } ने जवाब नहीं दिया
core-move-account-changed-during-move = कम्युनिटी ले जाते समय अकाउंट बदल गया
core-move-accept-which-concord-community = { $relay } पर { $what } नहीं रखे जा सकते, जबकि Concord कम्युनिटी के लिए ये ज़रूरी हैं। इसलिए कुछ नहीं बदला गया। रिले का जवाब: { $error }
core-move-rate-limiting-check-relay = यह रिले जाँच के दौरान रेट लिमिट लगा रहा था। लोड बढ़ने पर जो रिले ली हुई चीज़ें भी छोड़ दे, उस पर कम्युनिटी में हलचल होते ही पोस्ट गुम हो सकती हैं।
core-move-said-saved-test-but = { $relay } ने कहा कि टेस्ट { $what } सेव हो गया, पर माँगने पर वापस नहीं दिया। इसलिए कुछ नहीं बदला गया।{ $load }
core-move-only-reached-over-device = { $relay } तक सिर्फ़ { $kind } से पहुँचा जा सकता है, और यह डिवाइस अभी { $kind } पर नहीं है। इसलिए इसकी जाँच नहीं हो सकी और कुछ नहीं बदला गया।
core-move-checking = { $relay } की जाँच हो रही है
core-move-checking-relays = { $count ->
    [one] { $count } रिले की जाँच हो रही है
   *[other] { $count } रिले की जाँच हो रही है
}
core-move-copying-message-history-far = मैसेज हिस्ट्री कॉपी हो रही है (अब तक { $count })
core-move-refused-some-message-history = { $relay } ने कुछ मैसेज हिस्ट्री लेने से मना कर दिया ({ $error })
core-move-catching-up-anything-posted = इस बीच आई नई पोस्ट भी कॉपी हो रही हैं
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } चैनल की हिस्ट्री
   *[other] { $count } चैनलों की हिस्ट्री
} पुराने रिले से पूरी नहीं पढ़ी जा सकी, इसलिए हो सकता है कुछ पुरानी पोस्ट नए रिले पर न दिखें
core-move-reading-community-from-relays = कम्युनिटी का डेटा इसके रिले से पढ़ा जा रहा है
core-move-none-relays-could-read = इसके किसी भी रिले से डेटा नहीं पढ़ा जा सका
core-move-read-end = { $relay } का डेटा आखिर तक नहीं पढ़ा जा सका
core-move-read-whole = इसका डेटा पूरा नहीं पढ़ा जा सका
core-move-community-rules-read-full = इस कम्युनिटी की सेटिंग्स और अनुमतियाँ पूरी नहीं पढ़ी जा सकीं ({ $error }), इसलिए कुछ नहीं बदला गया।
core-move-parts-community-history-read = कम्युनिटी की हिस्ट्री { $count ->
    [one] का { $count } हिस्सा पुराने रिले से पूरा नहीं पढ़ा जा सका
   *[other] के { $count } हिस्से पुराने रिले से पूरे नहीं पढ़े जा सके
}
core-move-copying-community-structure = कम्युनिटी के चैनल, रोल और सेटिंग्स कॉपी हो रहे हैं
core-move-accept-all-community-events = { $relay } ने कम्युनिटी का पूरा डेटा नहीं लिया, इसलिए कुछ नहीं बदला गया। रिले का जवाब: { $error }
core-move-confirming-holds = पक्का किया जा रहा है कि { $relay } पर सब पहुँच गया
core-move-accepted-community-events-but = { $relay } ने कम्युनिटी का डेटा ले लिया, पर माँगने पर पूरा वापस नहीं दिया। इसलिए कुछ नहीं बदला गया।
core-move-announcing-move = सदस्यों को नए रिले की सूचना दी जा रही है
core-move-community-no-longer-held = यह कम्युनिटी अब इस डिवाइस पर नहीं है
core-move-community-relays-changed-while = इसी बीच कम्युनिटी के रिले बदल गए, इसलिए नए रिले की सूचना नहीं दी गई; फिर कोशिश करें
core-move-none-current-relays-took = मौजूदा रिले में से किसी ने भी सूचना नहीं ली, इसलिए सदस्यों को नए रिले का पता नहीं चलता। कुछ नहीं बदला गया ({ $error })
core-move-take-announcement = { $relay } ने नए रिले की सूचना नहीं ली ({ $error })
core-move-updating-community-list = आपकी कम्युनिटी की लिस्ट अपडेट हो रही है

## Posting in a community channel.

core-channel-join-calls-channel = आप इस चैनल की कॉल में नहीं जुड़ सकते
core-channel-only-channel-writers-post = यहाँ सिर्फ़ वही लोग पोस्ट कर सकते हैं जिन्हें इस चैनल में लिखने की अनुमति है

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = सेव होने से पहले अकाउंट बदल गया, इसलिए उसका डेटा अब लॉक है
core-crypto-decryption-failed-wrong-key = इसे डिक्रिप्ट नहीं किया जा सका (गलत एन्क्रिप्शन की या खराब डेटा)
core-crypto-account-key-derivation-from = इस अकाउंट को Vector के नए वर्शन ने लॉक किया है; इसे खोलने के लिए Vector अपडेट करें
core-crypto-account-key-derivation-record = इस अकाउंट को अनलॉक करने के लिए ज़रूरी रिकॉर्ड खराब हो गया है
core-crypto-account-encryption-changed-while = अनलॉक करते समय इस अकाउंट का एन्क्रिप्शन बदल गया; अपना PIN फिर से डालें
core-crypto-incorrect-password = पासवर्ड गलत है
core-crypto-encryption-failed = एन्क्रिप्ट नहीं हो सका: { $error }
core-crypto-file-too-large-encrypt = फ़ाइल इतनी बड़ी है कि एक अटैचमेंट में एन्क्रिप्ट नहीं हो सकती (64 GiB से ज़्यादा)
core-crypto-refusing-download-name-outside = इस फ़ाइल का नाम उसे डाउनलोड फ़ोल्डर से बाहर सेव करवाता है, इसलिए इसे डाउनलोड नहीं किया गया
core-crypto-file-changed-while-being = भेजते-भेजते फ़ाइल बदल गई। भेजने के लिए उसे दोबारा अटैच करें।

## Deleting messages.

core-delete-account-changed-before-deletion = डिलीट पूरा होने से पहले अकाउंट बदल गया, इसलिए कुछ डिलीट नहीं हुआ

## Emoji packs.

core-emoji-pack-not-found-any = यह पैक किसी भी रिले पर नहीं मिला
core-emoji-equip-most-packs-remove = आप ज़्यादा से ज़्यादा { $max } पैक इस्तेमाल कर सकते हैं। नया जोड़ने के लिए पहले कोई एक हटाएँ।
core-emoji-pack-hold-most-emojis = एक पैक में ज़्यादा से ज़्यादा { $max } इमोजी हो सकते हैं।
core-emoji-cannot-delete-pack-own = जो पैक आपका नहीं है, उसे आप डिलीट नहीं कर सकते
core-emoji-account-swapped-during-reorder = क्रम बदलते समय अकाउंट बदल गया, इसलिए क्रम नहीं बदला गया

## Sending messages and files.

core-send-too-large-send-once = यह भेजने के लिए बहुत बड़ा है: एन्क्रिप्ट होने पर { $size } हो जाता है, जबकि रिले ज़्यादा से ज़्यादा 64 KB लेते हैं
core-send-read-file = फ़ाइल नहीं पढ़ी जा सकी: { $error }
core-send-upload-failed = अपलोड नहीं हो सका:
core-send-upload-failed-error = अपलोड नहीं हो सका: { $error }
core-send-no-relay-accepted-message = किसी भी रिले ने मैसेज नहीं लिया।
core-send-failed-send-dm-after = { $max } बार कोशिश के बाद भी DM नहीं भेजा जा सका (किसी भी रिले ने इसे नहीं लिया)
core-send-invalid-npub = npub गलत है: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = पोर्ट { $port } पर जो सर्विस चल रही है, वह I2P का SAM ब्रिज नहीं है।
core-i2p-sam-port = पोर्ट { $port } पर SAM { $version }
core-i2p-not-answering = जवाब नहीं मिल रहा
core-i2p-building = बन रहा है… { $seconds } सेकंड
core-i2p-off-i2p-only = बंद (सिर्फ़ I2P)
core-i2p-no-outproxy-answering = किसी आउटप्रॉक्सी से जवाब नहीं मिल रहा
core-i2p-through = { $name } के ज़रिए
core-i2p-not-used-yet = अभी तक इस्तेमाल नहीं हुआ
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } पर आपके I2P राउटर से कनेक्ट नहीं हो पा रहा।
core-i2p-router-open-session = आपका राउटर सेशन नहीं खोल सका: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P सेशन टूट गया। दोबारा कनेक्ट हो रहा है…
core-i2p-refused-port = पोर्ट { $port } पर कनेक्शन नहीं मिला ({ $code })
core-i2p-busy = व्यस्त ({ $code })
core-i2p-router-closed-session = राउटर ने सेशन बंद कर दिया
core-i2p-router-closed-connection = राउटर ने कनेक्शन बंद कर दिया
core-i2p-no-router-answered-port = पोर्ट { $port } पर किसी राउटर ने जवाब नहीं दिया
core-i2p-found-router-sam = राउटर मिला। SAM { $version }।
core-i2p-no-router-answered-on-this-port = इस पोर्ट पर किसी राउटर ने जवाब नहीं दिया।
core-i2p-port-sam-bridge = यह पोर्ट SAM ब्रिज नहीं है।
core-i2p-router-asks-sam-username = आपका राउटर SAM का यूज़रनेम और पासवर्ड माँग रहा है।
core-i2p-router-turned-down-sam = आपके राउटर ने SAM का यूज़रनेम या पासवर्ड नहीं माना।
core-i2p-router-sam-too-old = आपके राउटर का SAM बहुत पुराना है। Vector के लिए 3.2 या उससे नया वर्शन चाहिए।
core-i2p-router-speaks-sam-vector = आपके राउटर में SAM { $version } है। Vector के लिए 3.2 या उससे नया वर्शन चाहिए।
core-i2p-looking = ढूँढा जा रहा है…
core-i2p-tunnels = टनल
core-i2p-ready = तैयार
core-i2p-waiting = इंतज़ार है…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG इमेज नहीं चलतीं; PNG, JPEG, GIF या WebP इस्तेमाल करें
core-image-not-image-vector-read = Vector यह इमेज नहीं पढ़ सकता (PNG, JPEG, GIF या WebP होनी चाहिए)
core-image-read-strip-metadata = इस { $format } का मेटाडेटा नहीं हटाया जा सका, क्योंकि फ़ाइल पढ़ी नहीं जा सकी
core-image-x-too-many-pixels = यह इमेज { $width }x{ $height } की है: इतने ज़्यादा पिक्सल दोबारा सेव नहीं किए जा सकते
core-image-brought-under-kb = इस इमेज को { $size } KB से छोटा नहीं किया जा सकता
core-image-gif-declares-x-canvas = यह GIF { $width }x{ $height } का है; ज़्यादा से ज़्यादा 4096x4096 चलता है

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = “सिर्फ़ I2P” चालू है, इसलिए उनके इनबॉक्स रिले बंद हैं।
core-inbox-their-inbox-relays-only = उनके इनबॉक्स रिले तक सिर्फ़ { $network } से पहुँचा जा सकता है।
core-inbox-none-their-inbox-relays = इस नेटवर्क पर उनके किसी भी इनबॉक्स रिले से कनेक्ट नहीं हो सकता।
core-inbox-i2p-only-vector-find = “सिर्फ़ I2P” चालू है, इसलिए Vector उनके इनबॉक्स रिले नहीं ढूँढ सकता।
core-inbox-vector-find-their-inbox = Vector को इस नेटवर्क पर उनके इनबॉक्स रिले नहीं मिल रहे।

## Communities, files and messages.

core-app-dms-no-per-message = DM में हर मैसेज के लिए अलग टाइमर नहीं लगता
core-app-only-own-author-withdraw = रिएक्शन सिर्फ़ वही हटा सकता है जिसने दिया हो
core-app-empty-image-file = इमेज फ़ाइल खाली है
core-app-no-blossom-servers-configured = कोई Blossom सर्वर सेट नहीं है
core-app-not-vector-invite-link = यह Vector का इन्वाइट लिंक नहीं है
core-app-community-been-dissolved-invite = यह कम्युनिटी हमेशा के लिए बंद हो चुकी है — इन्वाइट हटा दिया गया
core-app-npub-hex-pubkey = { $bot } कोई सही npub या hex पब्लिक की नहीं है
core-app-empty-file = फ़ाइल खाली है
core-app-community-been-dissolved = यह कम्युनिटी हमेशा के लिए बंद हो चुकी है
core-app-reacted-message-not-found = जिस मैसेज पर रिएक्ट किया गया था, वह नहीं मिला
core-app-message-not-found-already = मैसेज नहीं मिला (शायद पहले ही डिलीट हो चुका है)
core-app-no-such-channel-community = इस कम्युनिटी में ऐसा कोई चैनल नहीं है
core-app-private-channel-no-key = इस प्राइवेट चैनल की एन्क्रिप्शन की अभी आप तक नहीं पहुँची है (पहुँचने का इंतज़ार है)
core-app-moderation-tools-require-concord = मॉडरेशन टूल सिर्फ़ Concord v2 कम्युनिटी में चलते हैं
core-app-policies-require-concord-v2 = नियम सिर्फ़ Concord v2 कम्युनिटी में चलते हैं
core-app-policy-exceeds-maximum-document = यह नियम बहुत बड़ा है, इसलिए सेव नहीं हो सकता
core-app-none-relays-answered = आपके किसी भी रिले ने जवाब नहीं दिया
core-app-founding-requires-concord-v2 = सदस्यों को हटाकर एन्क्रिप्शन कीज़ बदलना सिर्फ़ Concord v2 कम्युनिटी में हो सकता है
core-app-kicking-requires-concord-v2 = किक सिर्फ़ Concord v2 कम्युनिटी में किया जा सकता है
core-app-pins-only-available-concord = मैसेज सिर्फ़ Concord v2 कम्युनिटी में पिन किए जा सकते हैं
core-app-message-not-pinned = वह मैसेज पिन नहीं किया हुआ है
core-app-pin-carries-no-attachment = इस पिन किए गए मैसेज में कोई अटैचमेंट नहीं है
core-app-roles-need-concord-v2 = रोल सिर्फ़ Concord v2 कम्युनिटी में चलते हैं
core-app-new-roles-channel-access = नए रोल सिस्टम में चैनल का एक्सेस उसी चैनल की सेटिंग्स से दिया जाता है
core-app-needs-concord-v2-community = यह सिर्फ़ Concord v2 कम्युनिटी में हो सकता है
core-app-rescuing-requires-concord-v2 = छूट गए सदस्यों को वापस जोड़ना सिर्फ़ Concord v2 कम्युनिटी में हो सकता है
core-app-community-image-url-refused = कम्युनिटी की इमेज का URL इस्तेमाल नहीं हो सकता: { $error }
core-app-community-image-too-large = कम्युनिटी की इमेज बहुत बड़ी है
core-app-community-image-failed-integrity = कम्युनिटी की इमेज सही-सलामत नहीं पहुँची
core-app-relay-address = { $relay } किसी रिले का पता नहीं है
core-app-voice-relay-https-address = { $relay }: वॉइस रिले का पता https:// से शुरू होता है
core-app-most-voice-relays = ज़्यादा से ज़्यादा { $max } वॉइस रिले जोड़ सकते हैं
core-app-join-leave-messages-go = जुड़ने और छोड़ने के मैसेज सिर्फ़ किसी चैट चैनल में जा सकते हैं
core-app-new-members-start-public = नए सदस्यों का पहला चैनल कोई पब्लिक टेक्स्ट या फ़ोरम चैनल ही हो सकता है
core-app-send-uncompressed-share = { $error }; जैसा है वैसा ही शेयर करने के लिए इसे बिना कंप्रेस किए भेजें
core-app-invalid-nsec = nsec गलत है: { $error }

## Files kept on this device.

core-media-file-changed-while-being = Vector में लाते समय फ़ाइल बदल गई
core-media-keep-file = फ़ाइल सेव नहीं हो सकी: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = सिर्फ़ http:// या https:// वाले URL चलते हैं
core-net-private-internal-ip-addresses = प्राइवेट या अंदरूनी नेटवर्क के IP पते नहीं चलते
core-net-local-hostnames-not-allowed = लोकल नेटवर्क के कंप्यूटर के नाम नहीं चलते
core-net-vector-open-local-proxy = Vector अपना लोकल प्रॉक्सी चालू नहीं कर सका।
core-net-network-changed = नेटवर्क बदल गया।

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = यह किसी पोस्ट, आर्टिकल या वीडियो का लिंक नहीं है
core-embed-not-found-any-relay = यह किसी भी रिले पर नहीं मिला
core-embed-repost-say-what-reposted = इस रीपोस्ट में यह नहीं बताया गया कि क्या रीपोस्ट किया गया है
core-embed-reposted-post-wasn-found = रीपोस्ट की गई पोस्ट नहीं मिली
core-embed-unsupported-nostr-event-kind = Vector इस तरह का Nostr इवेंट नहीं दिखा सकता (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = मैसेज भेजा
core-notify-sent-you-a-message = आपको मैसेज भेजा
core-notify-new-message = नया मैसेज
core-notify-received-message = आपको एक मैसेज मिला

## Pinned chats.

core-pins-pin-up-chats-unpin = आप ज़्यादा से ज़्यादा { $max } चैट पिन कर सकते हैं — पहले किसी एक को अनपिन करें
core-pins-chat-not-pinned = वह चैट पिन नहीं की हुई है

## Your profile.

core-profile-relays-one-vector-read = रिले पर मौजूद आपकी प्रोफ़ाइल Vector नहीं पढ़ सका, इसलिए उसमें कोई बदलाव नहीं किया गया
core-profile-find-profile-relays = आपकी प्रोफ़ाइल आपके रिले पर नहीं मिली
core-profile-read-profile-from-relays = आपकी प्रोफ़ाइल आपके रिले से नहीं पढ़ी जा सकी

## The community rail and its folders.

core-rail-arranged-newer-version-vector = कम्युनिटी बार का क्रम Vector के किसी नए वर्शन में बदला गया था
core-rail-holds-most-folders = कम्युनिटी बार में ज़्यादा से ज़्यादा { $max } फ़ोल्डर हो सकते हैं
core-rail-no-such-folder = ऐसा कोई फ़ोल्डर नहीं है
core-rail-no-such-row = ऐसी कोई लाइन नहीं है
core-rail-no-such-community = ऐसी कोई कम्युनिटी नहीं है

## Downloading files.

core-download-file-exceeds-maximum-download = फ़ाइल डाउनलोड की लिमिट से बड़ी है
core-download-cancelled = डाउनलोड रद्द हो गया
core-download-failed-prepare-download = डाउनलोड तैयार नहीं हो सका
core-download-failed-save-download = डाउनलोड सेव नहीं हो सका

## Disappearing messages.

core-expiry-message-already-expired = वह मैसेज पहले ही एक्सपायर हो चुका है

## Remote signers.

core-signer-network-changed-try-again = नेटवर्क बदल गया। फिर कोशिश करें।
core-signer-connected-yet = आपका साइनर अभी कनेक्ट नहीं हुआ है।
core-signer-invalid-bunker-url = बंकर URL गलत है: { $error }

## Start menu pins.

core-start-pinned = इसे पिन नहीं किया जा सकता
core-start-pins-were-arranged-newer = आपके पिन का क्रम Vector के किसी नए वर्शन में बदला गया था; इसे बदलने के लिए Vector अपडेट करें
core-start-holds-up-pins = स्टार्ट में ज़्यादा से ज़्यादा { $max } पिन हो सकते हैं

## Settings synced between your devices.

core-sync-archive-full-chats = आर्काइव भर गया है ({ $max } चैट)
core-sync-still-syncing-settings-try = आपकी सेटिंग्स अभी सिंक हो रही हैं, थोड़ी देर में फिर कोशिश करें
core-sync-list-full-would-no = यह लिस्ट भर गई है: इसमें और जोड़ने पर यह सिंक नहीं हो पाएगी

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = Tor एग्ज़िट इस सर्वर तक समय पर नहीं पहुँच सका।
core-tor-timed-out-building-path = Tor समय पर रास्ता नहीं बना सका। फिर कोशिश करें।
core-tor-server-refused-connection-from = यह सर्वर Tor से आने वाले कनेक्शन नहीं लेता।
core-tor-no-tor-exit-allows = कोई भी Tor एग्ज़िट इस पोर्ट पर कनेक्ट नहीं करने देता।
core-tor-exit-find-server = Tor एग्ज़िट को यह सर्वर नहीं मिला।
core-tor-exit-reach-server = Tor एग्ज़िट इस सर्वर तक नहीं पहुँच सका।
core-tor-server-closed-connection = इस सर्वर ने कनेक्शन बंद कर दिया।
core-tor-relays-busy-try-again = Tor रिले व्यस्त हैं। फिर कोशिश करें।
core-tor-onion-service-found = यह ओनियन सर्विस नहीं मिल रही।
core-tor-onion-service-online-right = यह ओनियन सर्विस अभी ऑनलाइन नहीं है।
core-tor-reach-onion-service = इस ओनियन सर्विस तक नहीं पहुँचा जा सका।
core-tor-onion-service-answered-incorrectly = इस ओनियन सर्विस से गलत जवाब आया।
core-tor-onion-service-needs-key = इस ओनियन सर्विस को खोलने के लिए ज़रूरी एक्सेस की Vector के पास नहीं है।
core-tor-onion-address-valid = वह ओनियन पता सही नहीं है।
core-tor-reach-server = Tor इस सर्वर तक नहीं पहुँच सका।
core-tor-needs-data-directories = Tor के लिए ज़रूरी डेटा फ़ोल्डर नहीं मिले।
core-tor-timed-out-after = Tor ने { $seconds } सेकंड तक कोई जवाब नहीं दिया।
core-tor-closed-connection = Tor ने कनेक्शन बंद कर दिया।
core-tor-program-port-tor = इस पोर्ट पर चल रहा प्रोग्राम Tor नहीं है।
core-tor-refused-vector-connection = Tor ने Vector को कनेक्ट नहीं होने दिया।
core-tor-answered-incorrectly = Tor से गलत जवाब आया।
core-tor-exit-policy-refused-connection = Tor एग्ज़िट के नियमों में यह कनेक्शन मना है।
core-tor-exit-reach-server-network = Tor एग्ज़िट इस सर्वर के नेटवर्क तक नहीं पहुँच सका।
core-tor-onion-service-descriptor-invalid = इस ओनियन सर्विस की जानकारी (डिस्क्रिप्टर) सही नहीं है।
core-tor-waiting-tor-port-open = पोर्ट { $port } पर Tor का इंतज़ार है। Tor ब्राउज़र खोलें या tor शुरू करें।
core-tor-waiting-tor-open-tor = Tor का इंतज़ार है। Tor ब्राउज़र खोलें या tor शुरू करें।
core-tor-vector-built-without-tor = Vector के इस बिल्ड में `tor` फ़ीचर शामिल नहीं है।
core-tor-install-via-brew-install = `brew install obfs4proxy` से इंस्टॉल करें।
core-tor-install-via-apt-install = `apt install obfs4proxy` से इंस्टॉल करें (या अपने डिस्ट्रो के पैकेज मैनेजर से)।
core-tor-download-obfs4proxy-exe-from = torproject.org से `obfs4proxy.exe` डाउनलोड करें और उसे PATH में जोड़ें।
core-tor-obfs4-supported-android-yet = Obfs4 अभी Android पर नहीं चलता।
core-tor-install-obfs4proxy-platform-add = अपने प्लैटफ़ॉर्म के लिए `obfs4proxy` इंस्टॉल करें और उसे PATH में जोड़ें।
core-tor-obfs4-bridges-configured-but = Obfs4 ब्रिज सेट हैं, पर `obfs4proxy` (या `lyrebird`) नहीं मिला। { $hint }
core-tor-not-running = Tor नहीं चल रहा

## Moving your account to another device.

core-transfer-code-look-right-number = यह कोड सही नहीं लग रहा। कोड में एक नंबर और तीन शब्द होते हैं, जैसे 7-orbit-lemon-stage।
core-transfer-one-code-words-check = “{ $word }” कोड के शब्दों में नहीं आता। स्पेलिंग देख लें।
core-transfer-account-no-key-device = इस डिवाइस पर इस अकाउंट की ऐसी कोई प्राइवेट की नहीं है जिसे ट्रांसफ़र किया जा सके
core-transfer-newer-transfer-replaced-one = इसकी जगह एक नया ट्रांसफ़र शुरू हो गया
core-transfer-no-transfer-running = कोई ट्रांसफ़र नहीं चल रहा
core-transfer-codes-match-check-code = कोड मेल नहीं खाया। कोड देखकर फिर कोशिश करें।
core-transfer-another-device-tried-use = किसी और डिवाइस ने यह कोड इस्तेमाल करने की कोशिश की, इसलिए ट्रांसफ़र रोक दिया गया। नए कोड के साथ फिर से शुरू करें।
core-transfer-both-devices-signed-new = दोनों डिवाइस पर पहले से साइन इन है। नए डिवाइस की साइन इन स्क्रीन पर “दूसरे डिवाइस से साइन इन करें” चुनें।
core-transfer-neither-device-signed-signed = किसी भी डिवाइस पर साइन इन नहीं है। जिस डिवाइस पर आपका अकाउंट है, उस पर सेटिंग्स खोलें और “दूसरे डिवाइस पर साइन इन करें” चुनें।
core-transfer-other-device-running-different = दूसरे डिवाइस पर Vector का कोई और वर्शन है। दोनों को अपडेट करें और फिर कोशिश करें।
core-transfer-declined-other-device = आपके दूसरे डिवाइस पर ट्रांसफ़र को मना कर दिया गया।
core-transfer-account-arrive-intact-nothing = अकाउंट सही-सलामत नहीं पहुँचा, इसलिए कुछ सेव नहीं किया गया। फिर कोशिश करें।
core-transfer-number-entered-wrong-too = नंबर कई बार गलत डाला गया। फिर से शुरू करें।
core-transfer-something-went-wrong-between = दोनों डिवाइस के बीच कुछ गड़बड़ हो गई। फिर कोशिश करें।
core-transfer-both-devices-same-side = दोनों डिवाइस एक जैसी स्थिति में हैं। एक पर साइन इन होना चाहिए और दूसरा नया होना चाहिए।
core-transfer-the-number-was-entered-wrong-too = आपके दूसरे डिवाइस पर नंबर कई बार गलत डाला गया। फिर से शुरू करें।
core-transfer-other-device-stopped-waiting = आपके दूसरे डिवाइस ने इंतज़ार बंद कर दिया। फिर से शुरू करें।
core-transfer-cancelled-other-device = आपके दूसरे डिवाइस पर ट्रांसफ़र रद्द कर दिया गया।
core-transfer-lost-connection-relays-check = रिले से कनेक्शन टूट गया। अपना इंटरनेट देखें और यह भी कि डिवाइस की घड़ी सही है।
core-transfer-nothing-happened-while-transfer = काफ़ी देर तक कुछ नहीं हुआ, इसलिए ट्रांसफ़र रुक गया। जब तैयार हों, फिर से शुरू करें।
core-transfer-code-expired-start-again = कोड एक्सपायर हो गया। नए कोड के लिए फिर से शुरू करें।
core-transfer-reach-relays-check-connection = रिले से कनेक्ट नहीं हो सका। अपना इंटरनेट देखकर फिर कोशिश करें।

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = यह सर्वर का पता सही नहीं है।
core-network-enter-b32-i2p-address = .b32.i2p पता डालें।
core-network-enter-onion-address = .onion पता डालें।
core-network-addresses-supported-yet = { $kind } पते अभी यहाँ नहीं चलते।
core-network-already-running = एक नेटवर्क पहले से चल रहा है।
core-network-add-up-8-outproxies = आप ज़्यादा से ज़्यादा 8 आउटप्रॉक्सी जोड़ सकते हैं।
core-network-enter-name-up-32 = 32 अक्षर तक का नाम डालें।
core-network-enter-b32-i2p-i2p = .b32.i2p या .i2p पता डालें।
core-network-outproxy-already-list = यह आउटप्रॉक्सी लिस्ट में पहले से है।
core-network-keep-one-outproxy-turn = कम से कम एक आउटप्रॉक्सी चालू रखें, या “सिर्फ़ I2P” चालू करें।
core-network-save-applies-until-vector = यह सेव नहीं हो सका। Vector के रीस्टार्ट होने तक ही लागू रहेगा।
core-network-vector-still-connecting = Vector अभी कनेक्ट हो रहा है।
core-network-still-connecting = { $network } अभी कनेक्ट हो रहा है।
core-network-cant-reach-tor = 127.0.0.1:{ $port } पर Tor से कनेक्ट नहीं हो पा रहा।
core-network-i2p-name-router-address = यह I2P नाम आपके राउटर की एड्रेस बुक में नहीं है। इसका .b32.i2p पता इस्तेमाल करें।
core-network-i2p-address-online-right = यह I2P पता अभी ऑनलाइन नहीं है।
core-network-outproxy-reach-server = { $name } आउटप्रॉक्सी इस सर्वर तक नहीं पहुँच सका।
core-network-no-outproxy-here-allows = यहाँ कोई भी आउटप्रॉक्सी पोर्ट { $port } पर कनेक्ट नहीं करने देता।
core-network-timed-out = समय पर जवाब नहीं मिला।
core-network-use-wss-ws-i2p = wss:// लगाएँ। .i2p या .onion पते के लिए ws:// चलेगा।
core-network-relay-url-must-include = रिले के URL में सर्वर का नाम होना चाहिए
core-network-server-only-reachable-over = इस सर्वर तक सिर्फ़ { $network } से पहुँचा जा सकता है।
core-network-vector-reach-addresses-yet = Vector अभी { $network } पतों से कनेक्ट नहीं हो सकता।
core-network-i2p-only-server-off = “सिर्फ़ I2P” चालू है, इसलिए यह सर्वर बंद है।
core-network-i2p-reach-bare-ip = I2P से सीधे IP पते पर कनेक्ट नहीं हो सकता।
core-network-local-addresses-reachable-over = I2P से लोकल पतों पर कनेक्ट नहीं हो सकता।
core-network-blocked = ब्लॉक किया गया: { $detail }
core-network-inside = { $network } के अंदर
core-network-through-onion-address = इसके ओनियन पते के ज़रिए
core-network-through-i2p-address = इसके I2P पते के ज़रिए
core-network-through-tor = Tor के ज़रिए
core-network-through-outproxy = { $name } आउटप्रॉक्सी के ज़रिए
core-network-through-an-outproxy = किसी आउटप्रॉक्सी के ज़रिए
core-network-build-include = इस बिल्ड में { $network } शामिल नहीं है।
core-network-look-up-i2p-only = “सिर्फ़ I2P” मोड में इसे ढूँढा नहीं जा सकता।
core-network-relay-no-onion-address = इस रिले ने अपना कोई ओनियन पता नहीं दिया है।
core-network-relay-no-i2p-address = इस रिले ने अपना कोई I2P पता नहीं दिया है।
core-network-relay-onion-address = इस रिले ने अपना ओनियन पता दिया है।
core-network-relay-i2p-address = इस रिले ने अपना I2P पता दिया है।
core-network-checked-serves = जाँच हो गई। यह { $host } का ही पता है।
core-network-address-serve-vector-use = यह { $host } का पता नहीं है। Vector इसका इस्तेमाल नहीं करेगा।
core-network-connect-check-address = इस पते की जाँच करने के लिए { $network } से कनेक्ट करें।
core-network-server-no-onion-address = इस सर्वर का अभी कोई ओनियन पता नहीं है।
core-network-server-no-i2p-address = इस सर्वर का अभी कोई I2P पता नहीं है।
core-network-cancelled = रद्द किया गया।

## Chat wallpapers.

core-wallpaper-image-too-large-mb = इमेज बहुत बड़ी है ({ $size } MB)। वॉलपेपर ज़्यादा से ज़्यादा { $max } MB का हो सकता है।
core-wallpaper-wallpapers-must-image-files = वॉलपेपर के लिए इमेज फ़ाइल ही चुनें।
core-wallpaper-svg-too-complex-use = वह SVG इतनी जटिल है कि वॉलपेपर नहीं बन सकती।
core-wallpaper-no-wallpaper-preview-publish = भेजने के लिए कोई वॉलपेपर नहीं है। पहले एक इमेज चुनें।
core-wallpaper-upload-failed = वॉलपेपर अपलोड नहीं हो सका: { $error }
core-wallpaper-send-wallpaper-check-relays = वॉलपेपर नहीं भेजा जा सका। देखें कि जो रिले आप और आपके कॉन्टैक्ट दोनों इस्तेमाल करते हैं, उनसे कनेक्ट हो पा रहा है, फिर कोशिश करें। ({ $error })
core-wallpaper-download-failed = वॉलपेपर डाउनलोड नहीं हो सका: { $error }
core-wallpaper-remove-wallpaper-check-relays = वॉलपेपर नहीं हटाया जा सका। देखें कि जो रिले आप और आपके कॉन्टैक्ट दोनों इस्तेमाल करते हैं, उनसे कनेक्ट हो पा रहा है, फिर कोशिश करें। ({ $error })

## What a Mini App may ask for.

core-permission-read-clipboard = क्लिपबोर्ड पढ़ना
core-permission-write-clipboard = क्लिपबोर्ड में लिखना
core-permission-autoplay-media = मीडिया ऑटोप्ले
core-permission-screen-capture = स्क्रीन कैप्चर
core-permission-midi-devices = MIDI डिवाइस
core-permission-keep-screen = स्क्रीन चालू रखना
core-permission-speaker-selection = स्पीकर चुनना
core-permission-light-sensor = लाइट सेंसर
core-permission-access-microphone-voice-chat = वॉइस चैट या रिकॉर्डिंग के लिए आपका माइक्रोफ़ोन इस्तेमाल करना
core-permission-access-camera-video-calls = वीडियो कॉल या फ़ोटो के लिए आपका कैमरा इस्तेमाल करना
core-permission-access-device-location = आपके डिवाइस की लोकेशन देखना
core-permission-read-text-from-clipboard = आपके क्लिपबोर्ड से टेक्स्ट पढ़ना
core-permission-copy-text-clipboard = आपके क्लिपबोर्ड पर टेक्स्ट कॉपी करना
core-permission-enter-fullscreen-mode = फ़ुल स्क्रीन मोड में जाना
core-permission-automatically-play-audio-video = ऑडियो और वीडियो अपने आप चलाना
core-permission-capture-screen-window = आपकी स्क्रीन या विंडो कैप्चर करना
core-permission-connect-midi-instruments-controllers = MIDI इंस्ट्रूमेंट और कंट्रोलर से कनेक्ट करना
core-permission-play-video-floating-window = वीडियो को फ़्लोटिंग विंडो में चलाना
core-permission-prevent-screen-from-sleeping = आपकी स्क्रीन को बंद होने से रोकना
core-permission-choose-which-speaker-use = आवाज़ किस स्पीकर से आए, यह चुनना
core-permission-detect-device-acceleration-movement = डिवाइस की रफ़्तार और हलचल का पता लगाना
core-permission-detect-device-rotation-orientation = डिवाइस घूमने और उसकी दिशा का पता लगाना
core-permission-access-compass-magnetic-field = कम्पास और मैग्नेटिक फ़ील्ड का डेटा देखना
core-permission-detect-ambient-light-levels = आसपास कितनी रोशनी है, इसका पता लगाना
core-permission-connect-bluetooth-devices = ब्लूटूथ डिवाइस से कनेक्ट करना
core-permission-camera = कैमरा
core-permission-location = लोकेशन
core-permission-fullscreen = फ़ुल स्क्रीन
core-permission-accelerometer = एक्सेलेरोमीटर
core-permission-gyroscope = जायरोस्कोप
core-permission-magnetometer = मैग्नेटोमीटर
core-permission-bluetooth = ब्लूटूथ

## Mini Apps.

core-miniapp-listing-keeps-app-id = लिस्टिंग की ऐप ID नहीं बदली जा सकती
core-miniapp-only-publisher-edit-listing = इस लिस्टिंग को सिर्फ़ इसका पब्लिशर एडिट कर सकता है
core-miniapp-realtime-unavailable = रीयल-टाइम कनेक्शन उपलब्ध नहीं है: { $error }
core-miniapp-not-community-channel = यह कम्युनिटी चैनल नहीं है
core-miniapp-invalid-mini-app = मिनी ऐप सही नहीं है: { $error }
core-miniapp-invalid-manifest-too-large = मैनिफ़ेस्ट सही नहीं है: बहुत बड़ा है
core-miniapp-invalid-manifest = मैनिफ़ेस्ट सही नहीं है: { $error }
core-search-prepare-failed = सर्च नहीं हो सका: { $error }
core-search-query-failed = सर्च पूरा नहीं हो सका: { $error }
core-signer-not-answering = आपका साइनर जवाब नहीं दे रहा। देख लें कि वह खुला है और ऑनलाइन है।
core-signer-undecided = आपके साइनर को समय पर जवाब नहीं मिला। वहाँ जाकर अनुरोध मंज़ूर करें, फिर दोबारा कोशिश करें।
core-signer-relays-unreachable = आपके साइनर के किसी भी रिले से कनेक्ट नहीं हो सका। अपना कनेक्शन जाँचें।
core-signer-declined = आपके साइनर ने इसे नामंज़ूर कर दिया।
core-signer-dismissed = जवाब देने से पहले ही साइनर बंद हो गया।
core-signer-needs-foreground = आपके साइनर को आपकी मंज़ूरी चाहिए। Vector खोलें और दोबारा कोशिश करें।
core-signer-missing = आपका साइनर ऐप अब इंस्टॉल नहीं है। उसे दोबारा इंस्टॉल करें, फिर कोशिश करें।
