### hi: machine-drafted, awaiting review by native speakers.

## Uploading a file to a media server.

core-upload-stalled-accepted-nothing-bytes = अपलोड अटक गया: { $server } ने { $seconds } सेकंड तक कुछ नहीं लिया ({ $total } में से { $sent } बाइट भेजे गए)
core-upload-stalled-received-all-bytes = अपलोड अटक गया: { $server } को सभी { $total } बाइट मिल गए, पर { $seconds } सेकंड में कोई जवाब नहीं आया
core-upload-request-failed = अपलोड रिक्वेस्ट नाकाम रही: { $error }
core-upload-no-upload-attempts-were = अपलोड की कोई कोशिश नहीं की गई
core-upload-accepted-upload-but-blob = { $server } ने अपलोड ले लिया, पर ब्लॉब वापस नहीं मिल पा रहा
core-upload-no-media-server-configured = कोई मीडिया सर्वर सेट नहीं है।
core-upload-accept-files = { $host } { $kind } फ़ाइलें स्वीकार नहीं करता।
core-upload-refused-files-before = { $host } पहले { $size } की फ़ाइलें मना कर चुका है।
core-upload-today-upload-allowance-used = { $host } पर आज की { $limit } अपलोड सीमा पूरी हो गई है (अब तक { $used } अपलोड हुआ)। यह आधी रात UTC को रीसेट होती है।
core-upload-today-s-upload-allowance-on-is = { $host } पर आज की अपलोड सीमा पूरी हो गई है। यह आधी रात UTC को रीसेट होती है।
core-upload-storage-full-delete-some = { $host } पर आपका स्टोरेज भर गया है ({ $limit } में से { $used })। वहाँ से कुछ फ़ाइलें डिलीट करें, या दूसरा सर्वर इस्तेमाल करें।
core-upload-storage-full = { $host } पर आपका स्टोरेज भर गया है।
core-upload-allows-files-up-account = { $host } आपके अकाउंट के लिए { $limit } तक की फ़ाइलें लेता है।
core-upload-accept-file-large = { $host } इतनी बड़ी फ़ाइल स्वीकार नहीं करेगा।
core-upload-accept-kind-file = { $host } इस तरह की फ़ाइल स्वीकार नहीं करता।
core-upload-only-takes-uploads-from = { $host } सिर्फ़ उन्हीं Vector अकाउंट से अपलोड लेता है जिन्हें वह पहचानता है। { $detail }
core-upload-rate-limiting-try-again = { $host } आपकी रेट लिमिट लगा रहा है; { $seconds } सेकंड में फिर कोशिश करें।
core-upload-is-rate-limiting-you-try-again = { $host } आपकी रेट लिमिट लगा रहा है; थोड़ी देर में फिर कोशिश करें।
core-upload-out-space = { $host } में जगह खत्म हो गई है।
core-upload-blocked-file = { $host } ने इस फ़ाइल को ब्लॉक कर दिया है।
core-upload-vector-checking-time-relays = Vector आपके रिले से समय की जाँच कर रहा है; थोड़ी देर में फिर कोशिश करें।
core-upload-turn-decentralised-clock-settings = सेटिंग्स में विकेंद्रीकृत घड़ी चालू करें, या इस डिवाइस की घड़ी को अपने-आप अपडेट होने पर सेट करें।
core-upload-rejected-upload-signature-timestamp = { $host } ने अपलोड सिग्नेचर का टाइमस्टैम्प नामंज़ूर कर दिया — इस डिवाइस की घड़ी गलत हो सकती है।
core-upload-rejected-upload-authorization = { $host } ने अपलोड ऑथराइज़ेशन नामंज़ूर कर दिया ({ $detail })।
core-upload-hit-internal-error = { $host } में आंतरिक गड़बड़ी हो गई।
core-upload-refused-vector-upload-signature = { $host } ने Vector का अपलोड सिग्नेचर नामंज़ूर कर दिया ({ $detail })।
core-upload-having-trouble-http = { $host } में दिक्कत आ रही है (HTTP { $status })।
core-upload-request-failed-short = अपलोड रिक्वेस्ट नाकाम रही
core-upload-cancelled = अपलोड रद्द किया गया
core-upload-stalled = अपलोड अटक गया
core-upload-stopped-accepting-file-mid = { $host } ने फ़ाइल बीच में ही लेना बंद कर दिया।
core-upload-could-not-reached = { $host } तक पहुँचा नहीं जा सका।
core-upload-altered-file-instead-storing = { $host } ने फ़ाइल को सेव करने के बजाय बदल दिया।
core-upload-no-media-server-is-configured-add = कोई मीडिया सर्वर सेट नहीं है। सेटिंग्स → नेटवर्क में एक जोड़ें।
core-upload-no-media-server-accepted = किसी मीडिया सर्वर ने फ़ाइल स्वीकार नहीं की:
core-upload-i2p-only-media-servers = सिर्फ़-I2P चालू है, इसलिए आपके मीडिया सर्वर बंद हैं।
core-upload-take-uploads-from-account = { $host } इस अकाउंट से अपलोड नहीं लेगा।
core-upload-allows-files-up = { $host } { $bytes } तक की फ़ाइलें लेता है।
core-upload-invalid-server-url = सर्वर URL ग़लत है: { $error }
core-upload-clock-slow = { $host } के मुताबिक इस डिवाइस की घड़ी लगभग { $span } पीछे है। { $hint }
core-upload-clock-fast = { $host } के मुताबिक इस डिवाइस की घड़ी लगभग { $span } आगे है। { $hint }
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

core-media-server-url-cannot-empty = URL खाली नहीं हो सकता
core-media-server-url-must-use-https = URL में https:// या http:// होना चाहिए
core-media-server-url-must-include-host = URL में होस्ट होना चाहिए
core-media-server-invalid-url = URL ग़लत है: { $error }

## Reacting to a message.

core-reaction-message-reached-reaction-limit = इस मैसेज पर रिएक्शन की सीमा पूरी हो चुकी है
core-reaction-used-all-new-reactions = आप इस मैसेज पर अपने सारे नए रिएक्शन इस्तेमाल कर चुके हैं

## One-to-one calls.

core-call-calls-not-available = कॉल उपलब्ध नहीं हैं
core-call-voice-available-platform-yet = इस प्लैटफ़ॉर्म पर वॉइस अभी उपलब्ध नहीं है
core-call-not-available-platform = इस प्लैटफ़ॉर्म पर उपलब्ध नहीं है
core-call-not-valid-npub = यह सही npub नहीं है
core-call-leave-voice-channel-first = पहले वॉइस चैनल छोड़ें
core-call-already-call = आप पहले से कॉल में हैं
core-call-no-incoming-call-accept = स्वीकार करने के लिए कोई इनकमिंग कॉल नहीं है
core-call-no-call = कोई कॉल नहीं है
core-call-they-cannot-receive-video = वे वीडियो नहीं पा सकते
core-call-screen-recording-off-vector = सिस्टम सेटिंग्स में Vector के लिए स्क्रीन रिकॉर्डिंग बंद है

## Voice channels in a community.

core-voice-not-call = आप इस कॉल में नहीं हैं
core-voice-unavailable = वॉइस उपलब्ध नहीं है: { $error }
core-voice-end-call-first = पहले अपनी कॉल खत्म करें
core-voice-channel = यह वॉइस चैनल नहीं है
core-voice-channel-key-hasn-arrived = इस चैनल की कुंजी अभी नहीं पहुँची है
core-voice-connect-channel = आप इस चैनल से कनेक्ट नहीं हो सकते
core-voice-share-video-channel = आप इस चैनल में वीडियो शेयर नहीं कर सकते
core-voice-not-in-that-call = आप उस कॉल में नहीं हैं
core-voice-moderator-muted-call = एक मॉडरेटर ने इस कॉल में आपको म्यूट कर दिया
core-voice-moderator-deafened-call = एक मॉडरेटर ने इस कॉल में आपकी आवाज़ सुनना बंद कर दिया
core-voice-video-ready-call-yet = इस कॉल में वीडियो अभी तैयार नहीं है
core-voice-they-share-video-here = वे यहाँ वीडियो शेयर नहीं कर सकते
core-voice-no-such-channel = ऐसा कोई चैनल नहीं है

## Moderation policies a community can start from: names, descriptions, examples and settings.

core-preset-one-message = एक मैसेज में { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-window = विंडो में { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-trips = { $thresholds } पर ट्रिगर होता है।
core-preset-list-matched-whole-words = लिस्ट में { $count ->
    [one] { $count } शब्द
   *[other] { $count } शब्द
} हैं, जो पूरे शब्द के रूप में मैच होते हैं, जब तक आप उन्हें * में न लपेटें।
core-preset-link-domains = लिंक डोमेन
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } डोमेन
   *[other] { $count } डोमेन
} ब्लॉक हैं, सबडोमेन समेत।
core-preset-same-message-repeated = वही मैसेज बार-बार
core-preset-one-account-posting-same = एक अकाउंट { $minutes ->
    [one] { $minutes } मिनट
   *[other] { $minutes } मिनट
} के अंदर वही चीज़ बार-बार भेज रहा है। अक्षर-रूप, विराम-चिह्न और अंक नज़रअंदाज़ किए जाते हैं, इसलिए इन्हें बदलने से कुछ नहीं होता।
core-preset-one-account-posting-the-same-thing = एक अकाउंट वही चीज़ बार-बार भेज रहा है। अक्षर-रूप, विराम-चिह्न और अंक नज़रअंदाज़ किए जाते हैं, इसलिए इन्हें बदलने से कुछ नहीं होता।
core-preset-posting-too-fast = बहुत तेज़ी से पोस्ट करना
core-preset-one-account-messages-counted = एक अकाउंट के मैसेज किसी भी { $seconds ->
    [one] { $seconds } सेकंड
   *[other] { $seconds } सेकंड
} में गिने जाते हैं, चाहे उनमें कुछ भी लिखा हो।
core-preset-mass-tagging = सामूहिक टैगिंग
core-preset-how-many-distinct-people = एक मैसेज में कितने अलग-अलग लोगों के नाम हैं। एक ही व्यक्ति को बार-बार टैग करना एक बार गिना जाता है।
core-preset-many-accounts-one-line = कई अकाउंट, एक ही लाइन
core-preset-more-separate-accounts-posting = { $count } या ज़्यादा अलग-अलग अकाउंट एक ही समय पर वही लाइन भेज रहे हैं। यह रेड का तरीका है।
core-preset-join-flood = जुड़ने की बाढ़
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } मिनट
   *[other] { $minutes } मिनट
} के अंदर { $count } या ज़्यादा लोग जुड़े।
core-preset-new-account = नया अकाउंट
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } घंटा
   *[other] { $hours } घंटे
} से भी कम पहले जुड़ा।
core-preset-barely-posted = लगभग कुछ पोस्ट नहीं किया
core-preset-posted-most = ज़्यादा से ज़्यादा { $count ->
    [one] { $count } मैसेज
   *[other] { $count } मैसेज
} पोस्ट किए हैं।
core-preset-someone-posts-word-from = कोई आपकी लिस्ट का कोई शब्द पोस्ट करता है।
core-preset-words-catch = पकड़ने के लिए शब्द
core-preset-one-per-line-use = हर लाइन में एक। लंबे शब्दों के अंदर मैच करने के लिए *शब्द* लिखें।
core-preset-someone-posts-link-domain = कोई आपकी लिस्ट के किसी डोमेन का लिंक पोस्ट करता है।
core-preset-domains-block = ब्लॉक करने के लिए डोमेन
core-preset-one-per-line-matches = हर लाइन में एक। यह डोमेन और उसके सबडोमेन से मैच करता है।
core-preset-one-account-posting-same-thing-over-over = एक अकाउंट आधे घंटे के अंदर वही चीज़ बार-बार भेज रहा है। अक्षर-रूप, विराम-चिह्न और अंक नज़रअंदाज़ किए जाते हैं, इसलिए इन्हें बदलने से कुछ नहीं होता।
core-preset-one-message-naming-crowd = एक मैसेज जो पूरी भीड़ का नाम लेता है। यह अलग-अलग लोगों को गिनता है, इसलिए एक व्यक्ति को बीस बार पिंग करना एक ही व्यक्ति है — परेशान करने वाला, पर रेड नहीं।
core-preset-one-account-posting-faster = एक अकाउंट इतनी तेज़ी से पोस्ट कर रहा है जितना कोई इंसान आम तौर पर टाइप नहीं करता, चाहे वह कुछ भी कह रहा हो। यह उस स्पैमर को पकड़ता है जो हर बार टेक्स्ट में बस इतना बदलाव करता है कि वह अलग दिखे।
core-preset-over-how-many-seconds = कितने सेकंड में
core-preset-span-counts-within-10 = वह अवधि जिसके अंदर गिनती होती है। 10 एक झटके में आई बाढ़ पकड़ता है; 60 लगातार चलती बाढ़ पकड़ता है।
core-preset-separate-accounts-posting-same = अलग-अलग अकाउंट एक ही समय पर वही लाइन भेज रहे हैं। यह रेड का तरीका है।
core-preset-vector-defaults = Vector के डिफ़ॉल्ट
core-preset-raid-detection-running-here = रेड की पहचान, जो यहाँ पहले से चल रही है। हर नियम पढ़ने के लिए इसे खोलें, या अपना संस्करण सेव करें।
core-preset-swarm-fresh-accounts-posting = नए अकाउंट्स का झुंड, जो एक ही लाइन पोस्ट कर रहा है
core-preset-built-anti-raid-policy = इन-बिल्ट एंटी-रेड पॉलिसी: रेड को पहले ही पहचानती है और जल्दी निपटाने के लिए संदिग्धों की लिस्ट के साथ आपको अलर्ट करती है।
core-preset-what-these-rules-do = ये नियम क्या करते हैं
core-preset-every-rule-runs-here = यहाँ चलने वाला हर नियम, क्रम से।
core-preset-how-much-takes-trip = नियम को ट्रिगर करने के लिए कितना चाहिए, और नतीजे पर कितना भरोसा है।
core-preset-scam-links = स्कैम लिंक
core-preset-blocks-link-shorteners-redirectors = उन लिंक शॉर्टनर और रीडायरेक्टर को ब्लॉक करता है जिनके पीछे स्कैम छिपते हैं।
core-preset-claim-airdrop-bit-ly = bit.ly/… पर अपना एयरड्रॉप क्लेम करें
core-preset-only-catches-shorteners-bundled = सिर्फ़ साथ दी गई लिस्ट के शॉर्टनर पकड़ता है, और वे डोमेन जो आप जोड़ें।
core-preset-also-block-these-domains = इन डोमेन को भी ब्लॉक करें
core-preset-one-per-line-bundled = हर लाइन में एक। साथ दी गई शॉर्टनर लिस्ट हमेशा शामिल रहती है।
core-preset-never-flag-these-domains = इन डोमेन को कभी फ़्लैग न करें
core-preset-own-links-docs-anything = आपके अपने लिंक, डॉक्स, कुछ भी जिस पर आप भरोसा करते हैं।
core-preset-no-spam = स्पैम नहीं
core-preset-same-message-over-over = वही मैसेज बार-बार, एक अकाउंट से या कई से।
core-preset-same-pitch-twelve-times = वही पिच, बारह बार
core-preset-counts-shapes-not-words = शब्द नहीं, बनावट गिनता है: अक्षर-रूप, विराम-चिह्न या अंक बदलने से स्पैमर को कोई फ़ायदा नहीं होता।
core-preset-word-filter = शब्द फ़िल्टर
core-preset-any-list-words-choose = आपके चुने हुए शब्दों की कोई भी लिस्ट, हर चैनल के लिए छूट के साथ।
core-preset-spoilers-slurs-scam-phrase = स्पॉइलर, गाली-गलौज, या स्कैम वाला वाक्य
core-preset-whole-words-default-filtering = डिफ़ॉल्ट रूप से पूरे शब्द, इसलिए "art" फ़िल्टर करने पर "start" को हाथ नहीं लगता।
core-preset-allowed-these-channels = इन चैनलों में अनुमति है
core-preset-filter-ignores-these-channels = फ़िल्टर इन चैनलों को पूरी तरह नज़रअंदाज़ करता है।
core-preset-mass-tagging-name = सामूहिक टैगिंग
core-preset-one-message-names-crowd = एक मैसेज जो किसी व्यक्ति के बजाय पूरी भीड़ का नाम लेता है।
core-preset-post-tagging-twelve-people = एक साथ बारह लोगों को टैग करने वाली पोस्ट
core-preset-counts-distinct-people-per = हर मैसेज में अलग-अलग लोगों को गिनता है: एक व्यक्ति को बीस बार पिंग करना एक ही गिना जाता है, क्योंकि वह एक ही है।
core-preset-announcement-channels-where-tagging = घोषणा वाले चैनल, जहाँ सबको टैग करना ही मक़सद है।
core-preset-rate-limit = रेट लिमिट
core-preset-too-many-messages-too = एक अकाउंट से बहुत जल्दी-जल्दी बहुत सारे मैसेज, चाहे उनमें कुछ भी हो।
core-preset-twelve-messages-ten-seconds = दस सेकंड में बारह मैसेज
core-preset-counts-messages-not-content = मैसेज गिनता है, कंटेंट नहीं: चहल-पहल वाले चैनल में तेज़ टाइप करने वाला भी इसे ट्रिगर कर सकता है, इसलिए चालू करने से पहले प्रीव्यू देख लें।
core-preset-start-from-scratch = शुरू से शुरू करें
core-preset-empty-policy-name-add = एक खाली पॉलिसी। इसे नाम दें, अपने मनचाहे नियम जोड़ें, और कुछ भी चलने से पहले प्रीव्यू देखें।
core-preset-whatever-community-actually-needs = जो भी इस कम्युनिटी को सच में चाहिए
core-preset-policy-no-rules-catches = बिना नियमों की पॉलिसी कुछ नहीं पकड़ती, और प्रीव्यू भी आपको यही बताएगा।
core-preset-policy-name = पॉलिसी का नाम
core-preset-what-will-see-list = लिस्ट में आपको यही दिखेगा।
core-preset-add-many-like-any = जितने चाहें जोड़ें। इनमें से कोई भी अकेले दोषी ठहरा सकता है।
core-preset-these-channels-ignored-entirely = ये चैनल पूरी तरह नज़रअंदाज़ किए जाते हैं।
core-preset-new-policy = नई पॉलिसी
core-preset-words = शब्द
core-preset-patterns = पैटर्न
core-preset-rules = नियम
core-preset-expressions = { $count ->
    [one] { $count } एक्सप्रेशन
   *[other] { $count } एक्सप्रेशन
} हर मैसेज से मैच किए जाते हैं।
core-preset-hits = { $count ->
    [one] { $count } मैच
   *[other] { $count } मैच
}
core-preset-then = { $first }, फिर { $next }

## Why a moderation policy flagged a member, in its preview.

core-policy-posted-same-message-other = { $count } दूसरे { $count ->
    [one] सदस्य
   *[other] सदस्यों
} जैसा ही मैसेज भेजा — “{ $quoted }”
core-policy-joined-burst = { $count } के झुंड में जुड़ा
core-policy-barely-posted = लगभग कुछ पोस्ट नहीं किया
core-policy-repeated-one-message-times = एक मैसेज { $count ->
    [one] एक बार
   *[other] { $count } बार
} दोहराया
core-policy-posted-flagged-link = { $count ->
    [one] { $count } फ़्लैग किया हुआ लिंक
   *[other] { $count } फ़्लैग किए हुए लिंक
} पोस्ट किए
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } फ़्लैग किया हुआ लिंक
   *[other] { $count } फ़्लैग किए हुए लिंक
} पोस्ट किए: { $domains }
core-policy-used-time = { $name } इस्तेमाल किया { $count ->
    [one] (एक बार)
   *[other] ({ $count } बार)
}
core-policy-matched-rule = नियम { $rule } से मैच हुआ
core-policy-long-standing-member = पुराना सदस्य
core-policy-sent-messages = { $seconds } सेकंड में { $count ->
    [one] { $count } मैसेज
   *[other] { $count } मैसेज
} भेजे

## Why the raid check suspects a member, or clears one.

core-raid-community-owner = कम्युनिटी का मालिक
core-raid-holds-role = कोई रोल है
core-raid-posted-same-message-other = { $count } दूसरे { $count ->
    [one] सदस्य
   *[other] सदस्यों
} जैसा ही मैसेज भेजा
core-raid-joined-last-24h = पिछले 24 घंटों में जुड़ा
core-raid-never-posted = कभी पोस्ट नहीं किया
core-raid-only-message = सिर्फ़ { $count ->
    [one] { $count } मैसेज
   *[other] { $count } मैसेज
}
core-raid-repeats-one-message = एक ही मैसेज दोहराता है
core-raid-long-standing-active-member = पुराना, सक्रिय सदस्य
core-raid-varied-conversation-history = बातचीत का इतिहास विविध है

## Communities: permissions, roles, channels, invites and moderation. Errors start with a small letter in English because the app shows them as they are written; begin them however suits your language.

core-community-svg-supported-community-icons = कम्युनिटी के आइकन या बैनर के लिए SVG सपोर्ट नहीं है
core-community-relay-stopped-answering = रिले ने जवाब देना बंद कर दिया
core-community-still-connecting-wait-moment = { $network } अभी कनेक्ट हो रहा है। थोड़ा रुककर फिर कोशिश करें।
core-community-none-community-relays-reachable = इस कम्युनिटी का कोई भी रिले { $network } पर पहुँच में नहीं है।
core-community-no-relay-accepted-event = किसी रिले ने इवेंट स्वीकार नहीं किया
core-community-no-relay-accepted-the-event-within = { $seconds } सेकंड में किसी रिले ने इवेंट स्वीकार नहीं किया
core-community-only-community-staff-hold = इस कम्युनिटी की राइट कुंजी सिर्फ़ कम्युनिटी स्टाफ़ के पास है; किसी एडमिन से अपना प्रमोशन दोबारा भेजने को कहें
core-community-already-invite-link-labeled = आपके पास “{ $label }” लेबल वाला इन्वाइट लिंक पहले से है। कोई दूसरा लेबल चुनें।
core-community-needs-permission = { $action } के लिए { $permission } अनुमति चाहिए
core-community-category-needs-name = कैटेगरी का नाम होना ज़रूरी है
core-community-holds-most-categories = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } कैटेगरी हो सकती हैं
core-community-no-room-another-category = एक और कैटेगरी के लिए जगह नहीं है
core-community-no-room-between-those = उन कैटेगरी के बीच जगह नहीं है
core-community-no-room-between-those-channels = उन चैनलों के बीच जगह नहीं है
core-community-category-sets-own-permissions = यह कैटेगरी अपनी अनुमतियाँ खुद तय करती है, इसलिए इसके चैनल पर उन्हें बदलने के लिए रोल मैनेज करने की अनुमति चाहिए
core-community-duplicate-private-channel-read = आप ऐसे प्राइवेट चैनल की कॉपी नहीं बना सकते जिसे आप पढ़ नहीं सकते
core-community-channel-permissions-set-above = इस चैनल की अनुमतियाँ आपके रोल से ऊपर सेट हैं, इसलिए सिर्फ़ आपसे ऊपर वाला कोई इसकी कॉपी बना सकता है
core-community-channel-made-but-not = चैनल बन गया, पर सब कुछ उस पर कॉपी नहीं हुआ: { $error }
core-community-no-room-order-these = इन्हें क्रम में रखने की जगह नहीं है
core-community-making-channel-private-needs = चैनल को प्राइवेट बनाने के लिए कम्युनिटी का नए रोल पर होना ज़रूरी है
core-community-only-edit-private-channel = आप सिर्फ़ वही प्राइवेट चैनल एडिट कर सकते हैं जिसे आप पढ़ सकते हैं
core-community-channel-public-every-member = चैनल पब्लिक है: हर सदस्य इसे पहले से पढ़ सकता है
core-community-channel-is-public-every-member-already = चैनल पब्लिक है — हर सदस्य इसे पहले से पढ़ सकता है
core-community-not-authorized-manage-channel = आपको इस चैनल का एक्सेस मैनेज करने की अनुमति नहीं है
core-community-channel-no-permission-less = इस चैनल में देने लायक कोई बिना-अनुमति एक्सेस रोल नहीं है
core-community-channel-public-there-no = चैनल पब्लिक है — हटाने लायक कोई एक्सेस नहीं है
core-community-owner-supreme-cannot-removed = मालिक सर्वोपरि है और उसे हटाया नहीं जा सकता
core-community-channel-access-role-not = इस चैनल का एक्सेस रोल अभी तैयार नहीं हुआ है — कंट्रोल प्लेन के सर्व करने पर फिर कोशिश करें
core-community-we-hold-no-key = हमारे पास इस चैनल की कोई कुंजी नहीं है, इसलिए हम उसे रोटेट नहीं कर सकते
core-community-roster-read-whole-no = रोस्टर पूरा नहीं पढ़ा जा सका, इसलिए अभी किसी चैनल की कुंजी रोटेट नहीं हुई
core-community-the-roster-couldn-t-be-read = रोस्टर पूरा नहीं पढ़ा जा सका, इसलिए अभी किसी चैनल की कुंजी रोटेट नहीं हुई; अगले फ़ॉलो पर फिर कोशिश होगी
core-community-too-many-invite-links = सिंक करने के लिए इन्वाइट लिंक बहुत ज़्यादा हैं: पहले कुछ रद्द करें, या उन्हें एक्सपायर होने दें
core-community-private-channel-key-not = इस प्राइवेट चैनल की कुंजी अभी नहीं पहुँची है
core-community-copy-invite-list-read = आपकी इन्वाइट लिस्ट की कॉपी नहीं पढ़ी जा सकी, इसलिए उसे ओवरराइट नहीं किया गया: { $error }
core-community-channel-pins-sealed-under = इस चैनल के पिन एक ऐसी कुंजी से सील हैं जो आपके पास नहीं है; पिन करने से वे मिट जाएँगे
core-community-channel-already-holds-pins = इस चैनल में पहले से { $max } पिन हैं; पहले कोई एक अनपिन करें
core-community-message-not-found-device = इस डिवाइस के इतिहास में मैसेज नहीं मिला
core-community-message-wrap-no-longer = इस मैसेज का रैप अब इस कम्युनिटी के रिले से नहीं मिल रहा
core-community-message-from-key-epoch = वह मैसेज ऐसे की-एपॉक का है जो अब इस डिवाइस के पास नहीं है
core-community-message-seal-form-cannot = इस मैसेज का सील रूप पिन नहीं किया जा सकता
core-community-message-proof-did-not = इस मैसेज का प्रूफ़ सत्यापित नहीं हुआ
core-community-message-from-root-epoch = वह मैसेज ऐसे रूट एपॉक का है जो अब इस डिवाइस के पास नहीं है
core-community-no-invite-list-found = रद्द करने के लिए कोई इन्वाइट लिस्ट नहीं मिली
core-community-control-plane-read-whole = कंट्रोल प्लेन पूरा नहीं पढ़ा जा सका
core-community-invite-expired = यह इन्वाइट एक्सपायर हो चुका है
core-community-invite-link-been-revoked = यह इन्वाइट लिंक रद्द कर दिया गया है
core-community-invite-bundle-not-found = रिले पर इन्वाइट बंडल नहीं मिला
core-community-timed-out-here-until = आप यहाँ { $time } तक टाइमआउट पर हैं
core-community-not-authorized-kick-member = आपको इस सदस्य को किक करने की अनुमति नहीं है
core-community-only-time-out-members = आप सिर्फ़ अपने से नीचे के सदस्यों को टाइमआउट कर सकते हैं, सदस्यों को टाइमआउट करने की अनुमति के साथ
core-community-nickname-hold-line-breaks = निकनेम में लाइन ब्रेक या कंट्रोल कैरेक्टर नहीं हो सकते
core-community-nickname-most-characters = निकनेम में ज़्यादा से ज़्यादा { $max } अक्षर हो सकते हैं
core-community-change-nickname-here = आप यहाँ अपना निकनेम नहीं बदल सकते
core-community-only-change-nicknames-members = आप सिर्फ़ अपने से नीचे के सदस्यों के निकनेम बदल सकते हैं, निकनेम मैनेज करने की अनुमति के साथ
core-community-do-not-outrank-member = आप इस सदस्य से ऊपर नहीं हैं
core-community-rescuing-stranded-members-requires = फंसे हुए सदस्यों को बचाने के लिए रोटेशन का अधिकार चाहिए (मालिक या BAN)
core-community-rescue-requires-split-community = बचाव के लिए बँटी हुई कम्युनिटी चाहिए (कोई कंट्रोल pk नहीं है)
core-community-dissolved-accepts-no-new = यह कम्युनिटी भंग हो चुकी है — इसमें कोई नई मॉडरेशन कार्रवाई नहीं हो सकती
core-community-hide-message-channel = आप इस चैनल में वह मैसेज नहीं छिपा सकते
core-community-only-owner-dissolve-community = कम्युनिटी को सिर्फ़ मालिक भंग कर सकता है
core-community-been-dissolved-cannot-founded = यह कम्युनिटी भंग हो चुकी है; इसे दोबारा स्थापित नहीं किया जा सकता
core-community-founding-requires-ban-permission = दोबारा स्थापित करने के लिए सदस्यों को बैन करने की अनुमति चाहिए, और हटाए गए हर सदस्य से ऊपर होना ज़रूरी है
core-community-control-plane-too-deep = कम्युनिटी का कंट्रोल प्लेन अभी पूरा पढ़ने के लिए बहुत गहरा है; दोबारा स्थापित करना रोक दिया गया ताकि कोई सदस्य पीछे न छूटे।
core-community-do-member = आप इस सदस्य के साथ ऐसा नहीं कर सकते
core-community-move-them-voice-channel = उन्हें किसी वॉइस चैनल में ले जाएँ
core-community-banned-from-community = आपको इस कम्युनिटी से बैन किया गया है
core-community-fragment-would-not-open = एक फ़्रैगमेंट नहीं खुला, और वह सबसे नई कॉपी हो सकती है — लिखने से इनकार किया गया
core-community-no-relay-we-write = जिन रिले पर हम लिखते हैं उनमें से किसी ने रीड का जवाब नहीं दिया
core-community-hold-fragments-refusing-rewrite = { $total } में से { $count } फ़्रैगमेंट हमारे पास हैं — जिस सेट को हमने पूरा नहीं पढ़ा उसे दोबारा लिखने से इनकार किया गया
core-community-tombstone-published-but-relays = टॉम्बस्टोन पब्लिश हुआ, पर रिले पर नहीं है
core-community-admin-rights-synced-device = आपके एडमिन अधिकार इस डिवाइस पर अभी सिंक नहीं हुए हैं — कम्युनिटी दोबारा खोलकर फिर कोशिश करें
core-community-founded-mid-action-epoch = कार्रवाई के बीच कम्युनिटी दोबारा स्थापित हो गई (एपॉक { $old } -> { $new }); फिर कोशिश करें
core-community-hold-community-staff-write = आपके पास इस कम्युनिटी की स्टाफ़ राइट कुंजी नहीं है, इसलिए आप अभी किसी को स्टाफ़ में प्रमोट नहीं कर सकते
core-community-held-staff-write-key = इस कम्युनिटी की स्टाफ़ राइट कुंजी खराब है; प्रमोट करने से पहले री-सिंक करें
core-community-only-community-owner-grant = @admin सिर्फ़ कम्युनिटी का मालिक दे सकता है
core-community-only-community-owner-revoke = @admin सिर्फ़ कम्युनिटी का मालिक वापस ले सकता है
core-community-managing-roles-needs-manage = रोल मैनेज करने के लिए रोल मैनेज करने की अनुमति चाहिए
core-community-role-current-state-could = इस रोल की मौजूदा स्थिति नहीं मिल सकी; रिले के कंट्रोल प्लेन सर्व करने पर फिर कोशिश करें
core-community-holds-most-roles = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } रोल हो सकते हैं
core-community-there-no-room-beneath = आपके रोल के नीचे नए रोल के लिए जगह नहीं है; पहले रोल का क्रम बदलें
core-community-give-role-permissions-hold = आप किसी रोल को ऐसी अनुमतियाँ नहीं दे सकते जो आपके पास नहीं हैं
core-community-only-edit-roles-beneath = आप सिर्फ़ अपने से नीचे के रोल एडिट कर सकते हैं
core-community-role-channel-changed-once = रोल बन जाने के बाद उसका चैनल नहीं बदला जा सकता
core-community-move-permissions-hold = आप "{ $role }" को नहीं हटा सकते: उसमें ऐसी अनुमतियाँ हैं जो आपके पास नहीं हैं
core-community-still-uses-legacy-roster = यह कम्युनिटी अभी भी पुराने रोस्टर का इस्तेमाल करती है
core-community-roles-read-try-again = कम्युनिटी के रोल नहीं पढ़े जा सके; फिर कोशिश करें
core-community-no-room-left-bottom = सबसे नीचे जगह नहीं बची; पहले रोल का क्रम बदलें
core-community-only-move-roles-beneath = आप सिर्फ़ अपने से नीचे के रोल को, अपने से नीचे की जगह पर ही ले जा सकते हैं
core-community-no-room-between-those-roles-move = उन रोल के बीच जगह नहीं है; पहले पास के किसी रोल को हटाएँ
core-community-moving-there-would-take = "{ $role }" को वहाँ ले जाने से वह उन सदस्यों से छिन जाएगा जिन्हें आप यह नहीं दे सकते
core-community-only-delete-roles-beneath = आप सिर्फ़ अपने से नीचे के रोल डिलीट कर सकते हैं
core-community-give-everyone-permissions-hold = आप सबको ऐसी अनुमतियाँ नहीं दे सकते जो आपके पास नहीं हैं
core-community-only-channel-permissions-set = हर चैनल के लिए सिर्फ़ चैनल अनुमतियाँ सेट हो सकती हैं
core-community-no-such-channel-category = ऐसा कोई चैनल या कैटेगरी नहीं है
core-community-owner-holds-every-permission = मालिक के पास हर जगह हर अनुमति है
core-community-only-set-permissions-hold = आप सिर्फ़ वही अनुमतियाँ सेट कर सकते हैं जो आपके पास हैं, अपने से नीचे के रोल और सदस्यों के लिए
core-community-syncing-swaps-permissions-set = सिंक करने पर वे अनुमतियाँ बदल जाती हैं जो आप सेट नहीं कर सकते; जो कर सके उससे कहें
core-community-change-who-see-private = आप यह नहीं बदल सकते कि इस प्राइवेट चैनल को कौन देख सकता है: आपके पास खुद इसका एक्सेस नहीं है।
core-community-device-hold-channel-key = इस डिवाइस के पास उस चैनल की कुंजी नहीं है
core-community-active-signer-account = मौजूदा साइनर यह अकाउंट नहीं है
core-community-roster-read-whole-no-key-delivered = रोस्टर पूरा नहीं पढ़ा जा सका; कोई कुंजी नहीं भेजी गई
core-community-only-owner-moves-community = कम्युनिटी को नए रोल पर सिर्फ़ मालिक ले जा सकता है
core-community-already-uses-new-roles = यह कम्युनिटी पहले से नए रोल इस्तेमाल करती है
core-community-moves-new-roles-most = कम्युनिटी ज़्यादा से ज़्यादा { $max } चैनलों के साथ नए रोल पर जा सकती है
core-community-too-many-roles-carry = साथ ले जाने के लिए रोल बहुत ज़्यादा हैं
core-community-the-control-plane-couldn-t-be = कंट्रोल प्लेन पूरा नहीं पढ़ा जा सका; कुछ नहीं बदला गया
core-community-member-holds-permissions-their = इस सदस्य के पास ऐसी अनुमतियाँ हैं जो आपके पास नहीं हैं, इसलिए उनके फ़ैसले बरकरार नहीं रखे जा सकते; जिसके पास वे हैं उससे कहें
core-community-member-decided-more-than = इस सदस्य ने एक रिकॉर्ड की क्षमता से ज़्यादा फ़ैसले लिए हैं; कुछ नहीं बदला गया
core-community-member-earlier-record-being = इस सदस्य का पिछला रिकॉर्ड अभी नहीं मिल रहा; कुछ नहीं बदला गया, थोड़ी देर में फिर कोशिश करें
core-community-only-owner-sets-owner = मालिक के रोल सिर्फ़ मालिक ही सेट करता है
core-community-owner-holds-roles-only = मालिक के रोल सिर्फ़ नए रोल सिस्टम में होते हैं
core-community-only-change-roles-members = आप सिर्फ़ अपने से नीचे के सदस्यों के रोल बदल सकते हैं
core-community-grant-beneath-own-role = आप "{ $role }" नहीं दे सकते: वह आपके अपने रोल से नीचे नहीं है
core-community-remove-beneath-own-role = आप "{ $role }" नहीं हटा सकते: वह आपके अपने रोल से नीचे नहीं है
core-community-member-holds-most-roles = एक सदस्य के पास ज़्यादा से ज़्यादा { $max } रोल हो सकते हैं
core-community-give-opens-access-someone = आप { $what } नहीं दे सकते: इससे { $channels } का एक्सेस खुल जाता है जो आपके पास नहीं है। जिसके पास एक्सेस है उसे देना होगा, या पहले एक्सेस लें।
core-community-member-current-grant-could = इस सदस्य का मौजूदा ग्रांट नहीं मिल सका; रिले के कंट्रोल प्लेन सर्व करने पर फिर कोशिश करें
core-community-editing-banlist-needs-ban = बैन लिस्ट एडिट करने के लिए सदस्यों को बैन करने की अनुमति चाहिए
core-community-you-do-not-outrank-a-member = आप उस सदस्य से ऊपर नहीं हैं जिसे यह बैन निशाना बनाता है
core-community-private-channel-details-sealed = इस प्राइवेट चैनल का ब्योरा ऐसी कुंजी से सील है जो इस डिवाइस के पास नहीं है
core-community-history-read-full-try = इस कम्युनिटी का इतिहास पूरा नहीं पढ़ा जा सका; थोड़ी देर में फिर कोशिश करें

## Moving a community to new relays, step by step.

core-move-relay-address = { $address } रिले का पता नहीं है
core-move-community-needs-least-one = कम्युनिटी के लिए कम से कम एक रिले चाहिए
core-move-community-lists-most-relays = एक कम्युनिटी में ज़्यादा से ज़्यादा { $max } रिले लिस्ट हो सकते हैं
core-move-answer = { $relay } ने जवाब नहीं दिया
core-move-account-changed-during-move = मूव के दौरान अकाउंट बदल गया
core-move-accept-which-concord-community = { $relay } { $what } स्वीकार नहीं करता, जो Concord कम्युनिटी के लिए ज़रूरी है, इसलिए कुछ नहीं बदला गया। उसने कहा: { $error }
core-move-rate-limiting-check-relay = वह जाँच पर रेट लिमिट लगा रहा था, और जो रिले लोड में स्वीकार किया हुआ छोड़ देता है वह व्यस्त समय में इस कम्युनिटी की पोस्ट खो देगा।
core-move-said-saved-test-but = { $relay } ने कहा कि उसने एक टेस्ट { $what } सेव किया, पर वह उसे वापस नहीं देता, इसलिए कुछ नहीं बदला गया।{ $load }
core-move-only-reached-over-device = { $relay } सिर्फ़ { $kind } पर पहुँचा जा सकता है, और यह डिवाइस अभी { $kind } इस्तेमाल नहीं कर रहा, इसलिए जाँच नहीं हो सकी और कुछ नहीं बदला गया।
core-move-checking = { $relay } की जाँच हो रही है
core-move-checking-relays = { $count ->
    [one] { $count } रिले की जाँच हो रही है
   *[other] { $count } रिले की जाँच हो रही है
}
core-move-copying-message-history-far = मैसेज इतिहास कॉपी हो रहा है (अब तक { $count })
core-move-refused-some-message-history = { $relay } ने कुछ मैसेज इतिहास लेने से मना कर दिया ({ $error })
core-move-catching-up-anything-posted = इस बीच जो कुछ पोस्ट हुआ उसे अपडेट किया जा रहा है
core-move-channel-histories-read-whole = { $count ->
    [one] { $count } चैनल का इतिहास
   *[other] { $count } चैनलों का इतिहास
} पुराने रिले से पूरा नहीं पढ़ा जा सका, इसलिए नए रिले पर कुछ पुरानी पोस्ट गायब हो सकती हैं
core-move-reading-community-from-relays = रिले से कम्युनिटी पढ़ी जा रही है
core-move-none-relays-could-read = इसका कोई भी रिले पढ़ा नहीं जा सका
core-move-read-end = { $relay } को अंत तक नहीं पढ़ा जा सका
core-move-read-whole = इसे पूरा नहीं पढ़ा जा सका
core-move-community-rules-read-full = इस कम्युनिटी के नियम पूरे नहीं पढ़े जा सके ({ $error }), इसलिए कुछ नहीं बदला गया।
core-move-parts-community-history-read = कम्युनिटी के इतिहास के { $count ->
    [one] { $count } हिस्से
   *[other] { $count } हिस्से
} को पुराने रिले से पूरा नहीं पढ़ा जा सका
core-move-copying-community-structure = कम्युनिटी का ढाँचा कॉपी हो रहा है
core-move-accept-all-community-events = { $relay } ने कम्युनिटी के सारे इवेंट स्वीकार नहीं किए, इसलिए कुछ नहीं बदला गया। उसने कहा: { $error }
core-move-confirming-holds = पुष्टि हो रही है कि { $relay } के पास यह है
core-move-accepted-community-events-but = { $relay } ने कम्युनिटी के इवेंट स्वीकार किए, पर उन्हें पूरा वापस नहीं देता, इसलिए कुछ नहीं बदला गया।
core-move-announcing-move = मूव की घोषणा हो रही है
core-move-community-no-longer-held = यह कम्युनिटी अब आपके पास नहीं है
core-move-community-relays-changed-while = इस मूव के दौरान कम्युनिटी के रिले बदल गए, इसलिए कुछ घोषित नहीं हुआ; फिर कोशिश करें
core-move-none-current-relays-took = मौजूदा रिले में से किसी ने घोषणा नहीं ली, इसलिए सदस्यों को मूव का पता नहीं चल सका और कुछ नहीं बदला गया ({ $error })
core-move-take-announcement = { $relay } ने घोषणा नहीं ली ({ $error })
core-move-updating-community-list = आपकी कम्युनिटी लिस्ट अपडेट हो रही है

## Posting in a community channel.

core-channel-join-calls-channel = आप इस चैनल की कॉल में शामिल नहीं हो सकते
core-channel-only-channel-writers-post = यहाँ सिर्फ़ इस चैनल के लेखक पोस्ट कर सकते हैं

## Unlocking and encrypting your data.

core-crypto-account-changed-before-write = लिखने से पहले अकाउंट बदल गया; उसकी कुंजी अब अनलॉक नहीं है
core-crypto-decryption-failed-wrong-key = डिक्रिप्शन नाकाम रहा (गलत कुंजी या खराब डेटा)
core-crypto-account-key-derivation-from = इस अकाउंट की कुंजी-डेरिवेशन Vector के नए वर्शन की है; अनलॉक करने के लिए अपडेट करें
core-crypto-account-key-derivation-record = इस अकाउंट का की-डेरिवेशन रिकॉर्ड खराब है
core-crypto-account-encryption-changed-while = अनलॉक करते समय इस अकाउंट का एन्क्रिप्शन बदल गया; अपना PIN फिर से डालें
core-crypto-incorrect-password = पासवर्ड गलत है
core-crypto-encryption-failed = एन्क्रिप्शन नाकाम रहा: { $error }
core-crypto-file-too-large-encrypt = फ़ाइल एक अटैचमेंट के रूप में एन्क्रिप्ट करने के लिए बहुत बड़ी है (64 GiB से ज़्यादा)
core-crypto-refusing-download-name-outside = डाउनलोड फ़ोल्डर के बाहर के डाउनलोड नाम से इनकार किया गया
core-crypto-file-changed-while-being = भेजते समय फ़ाइल बदल गई। भेजने के लिए उसे दोबारा अटैच करें।

## Deleting messages.

core-delete-account-changed-before-deletion = डिलीशन साइन होने से पहले अकाउंट बदल गया

## Emoji packs.

core-emoji-pack-not-found-any = किसी भी रिले पर पैक नहीं मिला
core-emoji-equip-most-packs-remove = आप ज़्यादा से ज़्यादा { $max } पैक लगा सकते हैं। दूसरा जोड़ने के लिए एक हटाएँ।
core-emoji-pack-hold-most-emojis = एक पैक में ज़्यादा से ज़्यादा { $max } इमोजी हो सकते हैं।
core-emoji-cannot-delete-pack-own = जो पैक आपका नहीं है उसे डिलीट नहीं कर सकते
core-emoji-account-swapped-during-reorder = क्रम बदलने के दौरान अकाउंट बदल गया — रोक दिया गया

## Sending messages and files.

core-send-too-large-send-once = भेजने के लिए बहुत बड़ा: एन्क्रिप्ट होने के बाद { $size }, रिले ज़्यादा से ज़्यादा 64 KB लेते हैं
core-send-read-file = फ़ाइल नहीं पढ़ी जा सकी: { $error }
core-send-upload-failed = अपलोड नाकाम रहा:
core-send-upload-failed-error = अपलोड नाकाम रहा: { $error }
core-send-no-relay-accepted-message = किसी रिले ने मैसेज स्वीकार नहीं किया।
core-send-failed-send-dm-after = { $max } कोशिशों के बाद DM भेजना नाकाम रहा (किसी रिले ने गिफ़्ट-रैप स्वीकार नहीं किया)
core-send-invalid-npub = npub ग़लत है: { $error }

## I2P: the router, its SAM bridge and outproxies.

core-i2p-service-port-i2p-sam = पोर्ट { $port } पर चल रही सर्विस I2P SAM ब्रिज नहीं है।
core-i2p-sam-port = पोर्ट { $port } पर SAM { $version }
core-i2p-not-answering = जवाब नहीं दे रहा
core-i2p-building = बन रहा है… { $seconds } सेकंड
core-i2p-off-i2p-only = बंद (सिर्फ़-I2P)
core-i2p-no-outproxy-answering = कोई आउटप्रॉक्सी जवाब नहीं दे रही
core-i2p-through = { $name } के ज़रिए
core-i2p-not-used-yet = अभी इस्तेमाल नहीं हुआ
core-i2p-reach-i2p-router-127 = 127.0.0.1:{ $port } पर आपका I2P राउटर नहीं मिल रहा।
core-i2p-router-open-session = आपका राउटर सेशन नहीं खोल सका: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P सेशन टूट गया। दोबारा कनेक्ट हो रहा है।
core-i2p-refused-port = पोर्ट { $port } ने मना कर दिया ({ $code })
core-i2p-busy = व्यस्त ({ $code })
core-i2p-router-closed-session = राउटर ने सेशन बंद कर दिया
core-i2p-router-closed-connection = राउटर ने कनेक्शन बंद कर दिया
core-i2p-no-router-answered-port = पोर्ट { $port } पर किसी राउटर ने जवाब नहीं दिया
core-i2p-found-router-sam = राउटर मिला। SAM { $version }।
core-i2p-no-router-answered-on-this-port = इस पोर्ट पर किसी राउटर ने जवाब नहीं दिया।
core-i2p-port-sam-bridge = यह पोर्ट SAM ब्रिज नहीं है।
core-i2p-router-asks-sam-username = आपका राउटर SAM यूज़रनेम और पासवर्ड माँगता है।
core-i2p-router-turned-down-sam = आपके राउटर ने SAM यूज़रनेम या पासवर्ड नामंज़ूर कर दिया।
core-i2p-router-sam-too-old = आपके राउटर का SAM बहुत पुराना है। Vector को 3.2 या नया चाहिए।
core-i2p-router-speaks-sam-vector = आपका राउटर SAM { $version } चलाता है। Vector को 3.2 या नया चाहिए।
core-i2p-looking = खोज रहा है…
core-i2p-tunnels = टनल
core-i2p-ready = तैयार
core-i2p-waiting = इंतज़ार में…

## Preparing an image to send.

core-image-svg-images-supported-use = SVG तस्वीरें सपोर्ट नहीं हैं; PNG, JPEG, GIF या WebP इस्तेमाल करें
core-image-not-image-vector-read = यह ऐसी तस्वीर नहीं है जिसे Vector पढ़ सके (PNG, JPEG, GIF या WebP)
core-image-read-strip-metadata = यह { $format } मेटाडेटा हटाने के लिए पढ़ी नहीं जा सकी
core-image-x-too-many-pixels = यह तस्वीर { $width }x{ $height } की है: दोबारा एन्कोड करने के लिए पिक्सल बहुत ज़्यादा हैं
core-image-brought-under-kb = इस तस्वीर को { $size } KB से कम नहीं किया जा सकता
core-image-gif-declares-x-canvas = यह GIF { $width }x{ $height } का कैनवास बताता है; ज़्यादा से ज़्यादा 4096x4096

## Finding where to deliver a direct message.

core-inbox-i2p-only-their-inbox = सिर्फ़-I2P चालू है, इसलिए उनके इनबॉक्स रिले बंद हैं।
core-inbox-their-inbox-relays-only = उनके इनबॉक्स रिले सिर्फ़ { $network } पर पहुँचे जा सकते हैं।
core-inbox-none-their-inbox-relays = उनका कोई भी इनबॉक्स रिले इस नेटवर्क पर पहुँच में नहीं है।
core-inbox-i2p-only-vector-find = सिर्फ़-I2P चालू है, इसलिए Vector उनके इनबॉक्स रिले नहीं ढूँढ सकता।
core-inbox-vector-find-their-inbox = Vector इस नेटवर्क पर उनके इनबॉक्स रिले नहीं ढूँढ सकता।

## Communities, files and messages.

core-app-dms-no-per-message = DM में हर मैसेज की एक्सपायरी नहीं होती
core-app-only-own-author-withdraw = रिएक्शन सिर्फ़ उसका अपना लेखक वापस ले सकता है
core-app-empty-image-file = खाली तस्वीर फ़ाइल
core-app-no-blossom-servers-configured = कोई Blossom सर्वर सेट नहीं है
core-app-not-vector-invite-link = यह Vector का इन्वाइट लिंक नहीं है
core-app-community-been-dissolved-invite = यह कम्युनिटी भंग हो चुकी है — इन्वाइट हटा दिया गया
core-app-npub-hex-pubkey = { $bot } न npub है न हेक्स पब्लिक कुंजी
core-app-empty-file = खाली फ़ाइल
core-app-community-been-dissolved = यह कम्युनिटी भंग हो चुकी है
core-app-reacted-message-not-found = जिस मैसेज पर रिएक्ट किया गया वह नहीं मिला
core-app-message-not-found-already = मैसेज नहीं मिला (शायद पहले ही डिलीट हो चुका है?)
core-app-no-such-channel-community = इस कम्युनिटी में ऐसा कोई चैनल नहीं है
core-app-private-channel-no-key = इस प्राइवेट चैनल की अभी कोई कुंजी नहीं है (नई कुंजी के पहुँचने का इंतज़ार)
core-app-moderation-tools-require-concord = मॉडरेशन टूल के लिए Concord v2 कम्युनिटी चाहिए
core-app-policies-require-concord-v2 = पॉलिसी के लिए Concord v2 कम्युनिटी चाहिए
core-app-policy-exceeds-maximum-document = पॉलिसी अधिकतम दस्तावेज़ आकार से बड़ी है
core-app-none-relays-answered = आपके किसी भी रिले ने जवाब नहीं दिया
core-app-founding-requires-concord-v2 = दोबारा स्थापित करने के लिए Concord v2 कम्युनिटी चाहिए
core-app-kicking-requires-concord-v2 = किक करने के लिए Concord v2 कम्युनिटी चाहिए
core-app-pins-only-available-concord = पिन सिर्फ़ Concord v2 कम्युनिटी में उपलब्ध हैं
core-app-message-not-pinned = वह मैसेज पिन नहीं है
core-app-pin-carries-no-attachment = इस पिन में कोई अटैचमेंट नहीं है
core-app-roles-need-concord-v2 = रोल के लिए Concord v2 कम्युनिटी चाहिए
core-app-new-roles-channel-access = नए रोल में चैनल का एक्सेस चैनल पर ही सेट होता है
core-app-needs-concord-v2-community = इसके लिए Concord v2 कम्युनिटी चाहिए
core-app-rescuing-requires-concord-v2 = बचाव के लिए Concord v2 कम्युनिटी चाहिए
core-app-community-image-url-refused = कम्युनिटी इमेज का URL नामंज़ूर: { $error }
core-app-community-image-too-large = कम्युनिटी की तस्वीर बहुत बड़ी है
core-app-community-image-failed-integrity = कम्युनिटी की तस्वीर इंटीग्रिटी जाँच में विफल रही
core-app-relay-address = { $relay } रिले का पता नहीं है
core-app-voice-relay-https-address = { $relay }: वॉइस रिले https:// पता होता है
core-app-most-voice-relays = ज़्यादा से ज़्यादा { $max } वॉइस रिले
core-app-join-leave-messages-go = जुड़ने और छोड़ने के मैसेज किसी चैट चैनल में जाते हैं
core-app-new-members-start-public = नए सदस्य किसी पब्लिक टेक्स्ट या फ़ोरम चैनल में शुरू करते हैं
core-app-send-uncompressed-share = { $error }; इसे जैसा है वैसा शेयर करने के लिए बिना कंप्रेस किए भेजें
core-app-invalid-nsec = nsec ग़लत है: { $error }

## Files kept on this device.

core-media-file-changed-while-being = अंदर लाते समय फ़ाइल बदल गई
core-media-keep-file = फ़ाइल रखी नहीं जा सकी: { $error }

## Web addresses Vector refuses to visit.

core-net-only-http-urls-allowed = सिर्फ़ HTTP(S) URL की अनुमति है
core-net-private-internal-ip-addresses = प्राइवेट/आंतरिक IP पते की अनुमति नहीं है
core-net-local-hostnames-not-allowed = लोकल होस्टनेम की अनुमति नहीं है
core-net-vector-open-local-proxy = Vector अपनी लोकल प्रॉक्सी नहीं खोल सका।
core-net-network-changed = नेटवर्क बदल गया।

## Previews of Nostr posts in a message.

core-embed-not-post-article-video = यह किसी पोस्ट, लेख या वीडियो का रेफ़रेंस नहीं है
core-embed-not-found-any-relay = किसी भी रिले पर नहीं मिला
core-embed-repost-say-what-reposted = यह रीपोस्ट नहीं बताता कि इसने क्या रीपोस्ट किया
core-embed-reposted-post-wasn-found = रीपोस्ट की गई पोस्ट नहीं मिली
core-embed-unsupported-nostr-event-kind = असमर्थित Nostr इवेंट (kind { $kind })

## Notifications when a message preview is hidden.

core-notify-sent-message = ने मैसेज भेजा
core-notify-sent-you-a-message = ने आपको मैसेज भेजा
core-notify-new-message = नया मैसेज
core-notify-received-message = आपको एक मैसेज मिला

## Pinned chats.

core-pins-pin-up-chats-unpin = आप ज़्यादा से ज़्यादा { $max } चैट पिन कर सकते हैं — पहले एक अनपिन करें
core-pins-chat-not-pinned = वह चैट पिन नहीं है

## Your profile.

core-profile-relays-one-vector-read = रिले पर आपकी प्रोफ़ाइल ऐसी नहीं है जिसे Vector पढ़ सके, इसलिए उसे जैसा है वैसा छोड़ दिया गया
core-profile-find-profile-relays = आपके रिले पर आपकी प्रोफ़ाइल नहीं मिली
core-profile-read-profile-from-relays = आपके रिले से आपकी प्रोफ़ाइल नहीं पढ़ी जा सकी

## The community rail and its folders.

core-rail-arranged-newer-version-vector = इस रेल को Vector के नए वर्शन ने सजाया था
core-rail-holds-most-folders = एक रेल में ज़्यादा से ज़्यादा { $max } फ़ोल्डर हो सकते हैं
core-rail-no-such-folder = ऐसा कोई फ़ोल्डर नहीं है
core-rail-no-such-row = ऐसी कोई पंक्ति नहीं है
core-rail-no-such-community = ऐसी कोई कम्युनिटी नहीं है

## Downloading files.

core-download-file-exceeds-maximum-download = फ़ाइल अधिकतम डाउनलोड आकार से बड़ी है
core-download-cancelled = डाउनलोड रद्द किया गया
core-download-failed-prepare-download = डाउनलोड तैयार नहीं हो सका
core-download-failed-save-download = डाउनलोड सेव नहीं हो सका

## Disappearing messages.

core-expiry-message-already-expired = वह मैसेज पहले ही एक्सपायर हो चुका है

## Remote signers.

core-signer-network-changed-try-again = नेटवर्क बदल गया। फिर कोशिश करें।
core-signer-connected-yet = आपका साइनर अभी कनेक्ट नहीं हुआ है।
core-signer-invalid-bunker-url = बंकर URL ग़लत है: { $error }

## Start menu pins.

core-start-pinned = इसे पिन नहीं किया जा सकता
core-start-pins-were-arranged-newer = आपके पिन Vector के नए वर्शन ने सजाए थे; बदलने के लिए अपडेट करें
core-start-holds-up-pins = स्टार्ट में ज़्यादा से ज़्यादा { $max } पिन रह सकते हैं

## Settings synced between your devices.

core-sync-archive-full-chats = आर्काइव भर गया है ({ $max } चैट)
core-sync-still-syncing-settings-try = आपकी सेटिंग्स अभी सिंक हो रही हैं, थोड़ी देर में फिर कोशिश करें
core-sync-list-full-would-no = यह लिस्ट भर गई है: अब यह एक इवेंट में नहीं समाएगी

## Tor: connecting, bridges and onion services.

core-tor-exit-timed-out-reaching = इस सर्वर तक पहुँचते समय Tor एग्ज़िट का समय खत्म हो गया।
core-tor-timed-out-building-path = रास्ता बनाते समय Tor का समय खत्म हो गया। फिर कोशिश करें।
core-tor-server-refused-connection-from = इस सर्वर ने Tor से कनेक्शन मना कर दिया।
core-tor-no-tor-exit-allows = कोई Tor एग्ज़िट इस पोर्ट की अनुमति नहीं देता।
core-tor-exit-find-server = Tor एग्ज़िट को यह सर्वर नहीं मिला।
core-tor-exit-reach-server = Tor एग्ज़िट इस सर्वर तक नहीं पहुँच सका।
core-tor-server-closed-connection = इस सर्वर ने कनेक्शन बंद कर दिया।
core-tor-relays-busy-try-again = Tor रिले व्यस्त हैं। फिर कोशिश करें।
core-tor-onion-service-found = यह ओनियन सर्विस नहीं मिल रही।
core-tor-onion-service-online-right = यह ओनियन सर्विस अभी ऑनलाइन नहीं है।
core-tor-reach-onion-service = इस ओनियन सर्विस तक नहीं पहुँचा जा सका।
core-tor-onion-service-answered-incorrectly = इस ओनियन सर्विस ने गलत जवाब दिया।
core-tor-onion-service-needs-key = इस ओनियन सर्विस को ऐसी कुंजी चाहिए जो Vector के पास नहीं है।
core-tor-onion-address-valid = वह ओनियन पता सही नहीं है।
core-tor-reach-server = Tor इस सर्वर तक नहीं पहुँच सका।
core-tor-needs-data-directories = Tor को अपनी डेटा डायरेक्टरी चाहिए।
core-tor-timed-out-after = { $seconds } सेकंड बाद Tor का समय खत्म हो गया।
core-tor-closed-connection = Tor ने कनेक्शन बंद कर दिया।
core-tor-program-port-tor = इस पोर्ट पर चल रहा प्रोग्राम Tor नहीं है।
core-tor-refused-vector-connection = Tor ने Vector का कनेक्शन मना कर दिया।
core-tor-answered-incorrectly = Tor ने गलत जवाब दिया।
core-tor-exit-policy-refused-connection = Tor की एग्ज़िट पॉलिसी ने इस कनेक्शन को मना कर दिया।
core-tor-exit-reach-server-network = Tor एग्ज़िट इस सर्वर के नेटवर्क तक नहीं पहुँच सका।
core-tor-onion-service-descriptor-invalid = इस ओनियन सर्विस का डिस्क्रिप्टर सही नहीं है।
core-tor-waiting-tor-port-open = पोर्ट { $port } पर Tor का इंतज़ार है। Tor ब्राउज़र खोलें या tor शुरू करें।
core-tor-waiting-tor-open-tor = Tor का इंतज़ार है। Tor ब्राउज़र खोलें या tor शुरू करें।
core-tor-vector-built-without-tor = Vector `tor` फ़ीचर के बिना बनाया गया था।
core-tor-install-via-brew-install = `brew install obfs4proxy` से इंस्टॉल करें।
core-tor-install-via-apt-install = `apt install obfs4proxy` से इंस्टॉल करें (या अपने डिस्ट्रो के पैकेज मैनेजर से)।
core-tor-download-obfs4proxy-exe-from = torproject.org से `obfs4proxy.exe` डाउनलोड करें और उसे PATH में जोड़ें।
core-tor-obfs4-supported-android-yet = Android पर Obfs4 अभी सपोर्ट नहीं है।
core-tor-install-obfs4proxy-platform-add = अपने प्लैटफ़ॉर्म के लिए `obfs4proxy` इंस्टॉल करें और उसे PATH में जोड़ें।
core-tor-obfs4-bridges-configured-but = Obfs4 ब्रिज सेट हैं, पर `obfs4proxy` (या `lyrebird`) नहीं मिला। { $hint }
core-tor-not-running = Tor नहीं चल रहा

## Moving your account to another device.

core-transfer-code-look-right-number = वह कोड सही नहीं लगता। यह एक नंबर और तीन शब्द होते हैं, जैसे 7-orbit-lemon-stage।
core-transfer-one-code-words-check = "{ $word }" कोड के शब्दों में से नहीं है। स्पेलिंग जाँचें।
core-transfer-account-no-key-device = इस अकाउंट की इस डिवाइस पर ले जाने लायक कोई कुंजी नहीं है
core-transfer-newer-transfer-replaced-one = एक नए ट्रांसफ़र ने इसकी जगह ले ली
core-transfer-no-transfer-running = कोई ट्रांसफ़र नहीं चल रहा
core-transfer-codes-match-check-code = कोड मेल नहीं खाए। कोड जाँचकर फिर कोशिश करें।
core-transfer-another-device-tried-use = किसी दूसरे डिवाइस ने यह कोड इस्तेमाल करने की कोशिश की, इसलिए ट्रांसफ़र रुक गया। नए कोड के साथ फिर से शुरू करें।
core-transfer-both-devices-signed-new = दोनों डिवाइस साइन इन हैं। नए डिवाइस पर साइन इन स्क्रीन में "दूसरे डिवाइस से साइन इन करें" चुनें।
core-transfer-neither-device-signed-signed = कोई भी डिवाइस साइन इन नहीं है। अपने साइन इन किए हुए डिवाइस पर सेटिंग्स खोलें और "दूसरे डिवाइस पर साइन इन करें" चुनें।
core-transfer-other-device-running-different = दूसरा डिवाइस Vector का अलग वर्शन चला रहा है। दोनों अपडेट करें और फिर कोशिश करें।
core-transfer-declined-other-device = आपके दूसरे डिवाइस पर ट्रांसफ़र अस्वीकार कर दिया गया।
core-transfer-account-arrive-intact-nothing = अकाउंट सही-सलामत नहीं पहुँचा, इसलिए कुछ सेव नहीं हुआ। फिर कोशिश करें।
core-transfer-number-entered-wrong-too = नंबर बहुत बार गलत डाला गया। फिर से शुरू करें।
core-transfer-something-went-wrong-between = डिवाइसों के बीच कुछ गड़बड़ हो गई। फिर कोशिश करें।
core-transfer-both-devices-same-side = दोनों डिवाइस ट्रांसफ़र के एक ही तरफ़ हैं। एक साइन इन होना चाहिए और दूसरा नया।
core-transfer-the-number-was-entered-wrong-too = आपके दूसरे डिवाइस पर नंबर बहुत बार गलत डाला गया। फिर से शुरू करें।
core-transfer-other-device-stopped-waiting = आपके दूसरे डिवाइस ने इंतज़ार करना बंद कर दिया। फिर से शुरू करें।
core-transfer-cancelled-other-device = आपके दूसरे डिवाइस पर ट्रांसफ़र रद्द कर दिया गया।
core-transfer-lost-connection-relays-check = रिले से कनेक्शन टूट गया। अपना कनेक्शन और डिवाइस की घड़ी सही है या नहीं, जाँचें।
core-transfer-nothing-happened-while-transfer = कुछ देर तक कुछ नहीं हुआ, इसलिए ट्रांसफ़र रुक गया। जब तैयार हों तब फिर से शुरू करें।
core-transfer-code-expired-start-again = कोड एक्सपायर हो गया। नया कोड पाने के लिए फिर से शुरू करें।
core-transfer-reach-relays-check-connection = रिले तक नहीं पहुँचा जा सका। अपना कनेक्शन जाँचकर फिर कोशिश करें।

## How Vector connects: networks, addresses and their status.

core-network-valid-server-address = यह सही सर्वर पता नहीं है।
core-network-enter-b32-i2p-address = .b32.i2p पता डालें।
core-network-enter-onion-address = .onion पता डालें।
core-network-addresses-supported-yet = { $kind } पते अभी सपोर्ट नहीं हैं।
core-network-already-running = एक नेटवर्क पहले से चल रहा है।
core-network-add-up-8-outproxies = आप ज़्यादा से ज़्यादा 8 आउटप्रॉक्सी जोड़ सकते हैं।
core-network-enter-name-up-32 = 32 अक्षर तक का नाम डालें।
core-network-enter-b32-i2p-i2p = .b32.i2p या .i2p पता डालें।
core-network-outproxy-already-list = यह आउटप्रॉक्सी लिस्ट में पहले से है।
core-network-keep-one-outproxy-turn = एक आउटप्रॉक्सी चालू रखें, या सिर्फ़-I2P चालू करें।
core-network-save-applies-until-vector = यह सेव नहीं हो सका। यह Vector के रीस्टार्ट होने तक लागू रहेगा।
core-network-i2p-address = I2P पता
core-network-vector-still-connecting = Vector अभी कनेक्ट हो रहा है।
core-network-still-connecting = { $network } अभी कनेक्ट हो रहा है।
core-network-cant-reach-tor = 127.0.0.1:{ $port } पर Tor नहीं मिल रहा।
core-network-i2p-name-router-address = यह I2P नाम आपके राउटर की एड्रेस बुक में नहीं है। इसका .b32.i2p पता इस्तेमाल करें।
core-network-i2p-address-online-right = यह I2P पता अभी ऑनलाइन नहीं है।
core-network-outproxy-reach-server = { $name } आउटप्रॉक्सी इस सर्वर तक नहीं पहुँच सकी।
core-network-no-outproxy-here-allows = यहाँ कोई आउटप्रॉक्सी पोर्ट { $port } की अनुमति नहीं देती।
core-network-timed-out = समय खत्म हो गया।
core-network-use-wss-ws-i2p = wss:// इस्तेमाल करें, या .i2p या .onion पते के लिए ws://।
core-network-relay-url-must-include = रिले URL में होस्ट होना चाहिए
core-network-server-only-reachable-over = यह सर्वर सिर्फ़ { $network } पर पहुँचा जा सकता है।
core-network-vector-reach-addresses-yet = Vector अभी { $network } पतों तक नहीं पहुँच सकता।
core-network-i2p-only-server-off = सिर्फ़-I2P चालू है, इसलिए यह सर्वर बंद है।
core-network-i2p-reach-bare-ip = I2P सीधे IP पते तक नहीं पहुँच सकता।
core-network-local-addresses-reachable-over = I2P पर लोकल पते नहीं पहुँचे जा सकते।
core-network-blocked = ब्लॉक किया गया: { $detail }
core-network-inside = { $network } के अंदर
core-network-through = इसके { $address } के ज़रिए
core-network-through-tor = Tor के ज़रिए
core-network-through-outproxy = { $name } आउटप्रॉक्सी के ज़रिए
core-network-through-an-outproxy = एक आउटप्रॉक्सी के ज़रिए
core-network-build-include = इस बिल्ड में { $network } शामिल नहीं है।
core-network-look-up-i2p-only = सिर्फ़-I2P मोड में इसे खोजा नहीं जा सकता।
core-network-relay-list = यह रिले { $noun } लिस्ट नहीं करता।
core-network-relay-lists = यह रिले { $noun } लिस्ट करता है।
core-network-checked-serves = जाँच हो गई। यह { $host } को सर्व करता है।
core-network-address-serve-vector-use = यह पता { $host } को सर्व नहीं करता। Vector इसे इस्तेमाल नहीं करेगा।
core-network-connect-check-address = इस पते की जाँच के लिए { $network } से कनेक्ट करें।
core-network-server-no-yet = इस सर्वर के पास अभी कोई { $address } नहीं है।
core-network-cancelled = रद्द किया गया।

## Chat wallpapers.

core-wallpaper-image-too-large-mb = तस्वीर बहुत बड़ी है ({ $size } MB)। वॉलपेपर ज़्यादा से ज़्यादा { $max } MB के हो सकते हैं।
core-wallpaper-wallpapers-must-image-files = वॉलपेपर तस्वीर फ़ाइलें होनी चाहिए।
core-wallpaper-svg-too-complex-use = वह SVG वॉलपेपर के रूप में इस्तेमाल करने के लिए बहुत जटिल है।
core-wallpaper-no-wallpaper-preview-publish = पब्लिश करने के लिए कोई वॉलपेपर प्रीव्यू नहीं है। पहले कोई तस्वीर चुनें।
core-wallpaper-upload-failed = वॉलपेपर अपलोड नाकाम रहा: { $error }
core-wallpaper-send-wallpaper-check-relays = वॉलपेपर भेजा नहीं जा सका। जाँचें कि आप और आपके कॉन्टैक्ट के साझा रिले पहुँच में हैं, फिर कोशिश करें। ({ $error })
core-wallpaper-download-failed = वॉलपेपर डाउनलोड नाकाम रहा: { $error }
core-wallpaper-remove-wallpaper-check-relays = वॉलपेपर हटाया नहीं जा सका। जाँचें कि आप और आपके कॉन्टैक्ट के साझा रिले पहुँच में हैं, फिर कोशिश करें। ({ $error })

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
core-permission-enter-fullscreen-mode = फ़ुलस्क्रीन मोड में जाना
core-permission-automatically-play-audio-video = ऑडियो और वीडियो अपने-आप चलाना
core-permission-capture-screen-window = आपकी स्क्रीन या विंडो कैप्चर करना
core-permission-connect-midi-instruments-controllers = MIDI वाद्यों और कंट्रोलर से कनेक्ट करना
core-permission-play-video-floating-window = वीडियो को फ़्लोटिंग विंडो में चलाना
core-permission-prevent-screen-from-sleeping = आपकी स्क्रीन को स्लीप में जाने से रोकना
core-permission-choose-which-speaker-use = ऑडियो के लिए कौन सा स्पीकर इस्तेमाल हो, यह चुनना
core-permission-detect-device-acceleration-movement = डिवाइस की गति और हलचल पहचानना
core-permission-detect-device-rotation-orientation = डिवाइस का घुमाव और ओरिएंटेशन पहचानना
core-permission-access-compass-magnetic-field = कम्पास और चुंबकीय क्षेत्र का डेटा देखना
core-permission-detect-ambient-light-levels = आसपास की रोशनी का स्तर पहचानना
core-permission-connect-bluetooth-devices = ब्लूटूथ डिवाइस से कनेक्ट करना
core-permission-camera = कैमरा
core-permission-location = लोकेशन
core-permission-fullscreen = फ़ुलस्क्रीन
core-permission-accelerometer = एक्सेलेरोमीटर
core-permission-gyroscope = जायरोस्कोप
core-permission-magnetometer = मैग्नेटोमीटर
core-permission-bluetooth = ब्लूटूथ

## Mini Apps.

core-miniapp-listing-keeps-app-id = लिस्टिंग का App ID वही रहता है
core-miniapp-only-publisher-edit-listing = इस लिस्टिंग को सिर्फ़ इसका पब्लिशर एडिट कर सकता है
core-miniapp-realtime-unavailable = रीयलटाइम उपलब्ध नहीं है: { $error }
core-miniapp-not-community-channel = यह कम्युनिटी चैनल नहीं है
core-miniapp-invalid-mini-app = मिनी ऐप ग़लत है: { $error }
core-miniapp-invalid-manifest-too-large = मैनिफ़ेस्ट ग़लत है: बहुत बड़ा है
core-miniapp-invalid-manifest = मैनिफ़ेस्ट ग़लत है: { $error }
core-search-prepare-failed = सर्च क्वेरी तैयार नहीं हो सकी: { $error }
core-search-query-failed = सर्च क्वेरी नहीं चल सकी: { $error }
