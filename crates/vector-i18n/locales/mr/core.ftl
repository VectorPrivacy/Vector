### mr: machine-drafted, awaiting review by native speakers.

core-upload-stalled-accepted-nothing-bytes = अपलोड अडकले: { $server } ने { $seconds } सेकंद काहीही स्वीकारले नाही ({ $total } पैकी { $sent } बाइट पाठवले)
core-upload-stalled-received-all-bytes = अपलोड अडकले: { $server } ला सर्व { $total } बाइट मिळाले पण { $seconds } सेकंदात उत्तर आले नाही
core-upload-request-failed = अपलोड विनंती अयशस्वी: { $error }
core-upload-no-upload-attempts-were = अपलोडचा कोणताही प्रयत्न झाला नाही
core-upload-accepted-upload-but-blob = { $server } ने अपलोड स्वीकारले पण ब्लॉब परत मिळवता येत नाही
core-upload-no-media-server-configured = कोणताही मीडिया सर्व्हर सेट केलेला नाही.
core-upload-accept-files = { $host } { $kind } फाइल स्वीकारत नाही.
core-upload-refused-files-before = { $host } ने यापूर्वी { $size } च्या फाइल नाकारल्या आहेत.
core-upload-today-upload-allowance-used = { $host } वरील आजची { $limit } अपलोड मर्यादा संपली आहे (आतापर्यंत { $used } अपलोड). ती मध्यरात्री UTC ला पुन्हा सुरू होते.
core-upload-today-s-upload-allowance-on-is = { $host } वरील आजची अपलोड मर्यादा संपली आहे. ती मध्यरात्री UTC ला पुन्हा सुरू होते.
core-upload-storage-full-delete-some = { $host } वरील आपली स्टोरेज भरली आहे ({ $limit } पैकी { $used }). तेथील काही फाइल हटवा किंवा दुसरा सर्व्हर वापरा.
core-upload-storage-full = { $host } वरील आपली स्टोरेज भरली आहे.
core-upload-allows-files-up-account = { $host } आपल्या खात्यासाठी { $limit } पर्यंतच्या फाइलना परवानगी देतो.
core-upload-accept-file-large = { $host } इतकी मोठी फाइल स्वीकारणार नाही.
core-upload-accept-kind-file = { $host } या प्रकारची फाइल स्वीकारत नाही.
core-upload-only-takes-uploads-from = { $host } फक्त ओळखीच्या Vector खात्यांकडून अपलोड घेतो. { $detail }
core-upload-rate-limiting-try-again = { $host } आपल्यावर दर-मर्यादा लावत आहे; { $seconds } सेकंदांनी पुन्हा प्रयत्न करा.
core-upload-is-rate-limiting-you-try-again = { $host } आपल्यावर दर-मर्यादा लावत आहे; थोड्या वेळाने पुन्हा प्रयत्न करा.
core-upload-out-space = { $host } वर जागा संपली आहे.
core-upload-blocked-file = { $host } ने ही फाइल ब्लॉक केली आहे.
core-upload-vector-checking-time-relays = Vector आपल्या रिलेंसोबत वेळ तपासत आहे; थोड्या वेळाने पुन्हा प्रयत्न करा.
core-upload-turn-decentralised-clock-settings = सेटिंग्जमध्ये विकेंद्रित घड्याळ सुरू करा, किंवा या डिव्हाइसचे घड्याळ आपोआप अपडेट होईल असे सेट करा.
core-upload-rejected-upload-signature-timestamp = { $host } ने अपलोड स्वाक्षरीचा टाइमस्टॅम्प नाकारला — या डिव्हाइसचे घड्याळ चुकीचे असू शकते.
core-upload-rejected-upload-authorization = { $host } ने अपलोड अधिकृतता नाकारली ({ $detail }).
core-upload-hit-internal-error = { $host } वर अंतर्गत त्रुटी आली.
core-upload-refused-vector-upload-signature = { $host } ने Vector ची अपलोड स्वाक्षरी नाकारली ({ $detail }).
core-upload-having-trouble-http = { $host } मध्ये अडचण आहे (HTTP { $status }).
core-upload-request-failed-short = अपलोड विनंती अयशस्वी
core-upload-cancelled = अपलोड रद्द केले
core-upload-stalled = अपलोड अडकले
core-upload-stopped-accepting-file-mid = { $host } ने फाइल मध्येच स्वीकारणे थांबवले.
core-upload-could-not-reached = { $host } शी संपर्क होऊ शकला नाही.
core-upload-altered-file-instead-storing = { $host } ने फाइल साठवण्याऐवजी बदलली.
core-upload-no-media-server-is-configured-add = कोणताही मीडिया सर्व्हर सेट केलेला नाही. सेटिंग्ज → नेटवर्कमध्ये एक जोडा.
core-upload-no-media-server-accepted = कोणत्याही मीडिया सर्व्हरने फाइल स्वीकारली नाही:
core-upload-i2p-only-media-servers = केवळ-I2P सुरू आहे, म्हणून आपले मीडिया सर्व्हर बंद आहेत.
core-upload-take-uploads-from-account = { $host } या खात्याकडून अपलोड घेणार नाही.
core-upload-allows-files-up = { $host } { $bytes } पर्यंतच्या फाइलना परवानगी देतो.
core-upload-invalid-server-url = सर्व्हर URL अवैध: { $error }
core-upload-clock-slow = { $host } म्हणतो की या डिव्हाइसचे घड्याळ सुमारे { $span } मागे आहे. { $hint }
core-upload-clock-fast = { $host } म्हणतो की या डिव्हाइसचे घड्याळ सुमारे { $span } पुढे आहे. { $hint }
core-span-seconds = { $count ->
    [one] { $count } सेकंद
   *[other] { $count } सेकंद
}
core-span-minutes = { $count ->
    [one] { $count } मिनिट
   *[other] { $count } मिनिटे
}
core-span-hours = { $count ->
    [one] { $count } तास
   *[other] { $count } तास
}
core-span-days = { $count ->
    [one] { $count } दिवस
   *[other] { $count } दिवस
}

core-media-server-url-cannot-empty = URL रिकामा असू शकत नाही
core-media-server-url-must-use-https = URL ने https:// किंवा http:// वापरले पाहिजे
core-media-server-url-must-include-host = URL मध्ये होस्ट असणे आवश्यक आहे
core-media-server-invalid-url = अवैध URL: { $error }

core-reaction-message-reached-reaction-limit = या संदेशाची प्रतिक्रिया मर्यादा संपली आहे
core-reaction-used-all-new-reactions = आपण या संदेशावरील सर्व नवीन प्रतिक्रिया वापरल्या आहेत

core-call-calls-not-available = कॉल उपलब्ध नाहीत
core-call-voice-available-platform-yet = या प्लॅटफॉर्मवर व्हॉइस अद्याप उपलब्ध नाही
core-call-not-available-platform = या प्लॅटफॉर्मवर उपलब्ध नाही
core-call-not-valid-npub = वैध npub नाही
core-call-leave-voice-channel-first = आधी व्हॉइस चॅनेल सोडा
core-call-already-call = आधीच कॉलमध्ये आहात
core-call-no-incoming-call-accept = स्वीकारण्यासाठी कोणताही येणारा कॉल नाही
core-call-no-call = कॉल नाही
core-call-they-cannot-receive-video = त्यांना व्हिडिओ मिळू शकत नाही
core-call-screen-recording-off-vector = सिस्टम सेटिंग्जमध्ये Vector साठी स्क्रीन रेकॉर्डिंग बंद आहे

core-voice-not-call = या कॉलमध्ये नाही
core-voice-unavailable = व्हॉइस उपलब्ध नाही: { $error }
core-voice-end-call-first = आधी आपला कॉल संपवा
core-voice-channel = हे व्हॉइस चॅनेल नाही
core-voice-channel-key-hasn-arrived = या चॅनेलची कुंजी अद्याप आलेली नाही
core-voice-connect-channel = आपण या चॅनेलशी कनेक्ट होऊ शकत नाही
core-voice-share-video-channel = आपण या चॅनेलमध्ये व्हिडिओ शेअर करू शकत नाही
core-voice-not-in-that-call = त्या कॉलमध्ये नाही
core-voice-moderator-muted-call = मॉडरेटरने आपल्याला या कॉलमध्ये म्यूट केले
core-voice-moderator-deafened-call = मॉडरेटरने आपल्याला या कॉलमध्ये डीफन केले
core-voice-video-ready-call-yet = या कॉलमध्ये व्हिडिओ अद्याप तयार नाही
core-voice-they-share-video-here = ते येथे व्हिडिओ शेअर करू शकत नाहीत
core-voice-no-such-channel = असे चॅनेल नाही

core-preset-one-message = एका संदेशात { $count ->
    [one] { $count } हिट
   *[other] { $count } हिट
}
core-preset-window = विंडोमध्ये { $count ->
    [one] { $count } हिट
   *[other] { $count } हिट
}
core-preset-trips = { $thresholds } वर सक्रिय होते.
core-preset-list-matched-whole-words = यादीतील { $count ->
    [one] { $count } शब्द
   *[other] { $count } शब्द
}, * मध्ये न गुंडाळल्यास पूर्ण शब्द म्हणून जुळवले जातात.
core-preset-link-domains = लिंक डोमेन
core-preset-blocked-subdomains-included = { $count ->
    [one] { $count } डोमेन
   *[other] { $count } डोमेन
} ब्लॉक केलेले, सबडोमेनसह.
core-preset-same-message-repeated = तोच संदेश पुन्हा पुन्हा
core-preset-one-account-posting-same = एकच खाते { $minutes ->
    [one] { $minutes } मिनिटात
   *[other] { $minutes } मिनिटांत
} तेच पुन्हा पुन्हा पोस्ट करत आहे. अक्षरप्रकार, विरामचिन्हे आणि अंक दुर्लक्षित केले जातात, त्यामुळे ते बदलून उपयोग होत नाही.
core-preset-one-account-posting-the-same-thing = एकच खाते तेच पुन्हा पुन्हा पोस्ट करत आहे. अक्षरप्रकार, विरामचिन्हे आणि अंक दुर्लक्षित केले जातात, त्यामुळे ते बदलून उपयोग होत नाही.
core-preset-posting-too-fast = खूप वेगाने पोस्ट करणे
core-preset-one-account-messages-counted = एका खात्याचे संदेश, ते काहीही म्हणत असले तरी, कोणत्याही { $seconds ->
    [one] { $seconds } सेकंदात
   *[other] { $seconds } सेकंदांत
} मोजले जातात.
core-preset-mass-tagging = सामूहिक टॅगिंग
core-preset-how-many-distinct-people = एका संदेशात किती वेगवेगळ्या व्यक्तींची नावे आहेत. एकाच व्यक्तीला वारंवार टॅग केल्यास एकदाच मोजले जाते.
core-preset-many-accounts-one-line = अनेक खाती, एकच ओळ
core-preset-more-separate-accounts-posting = { $count } किंवा अधिक वेगवेगळी खाती एकाच वेळी तीच ओळ पोस्ट करत आहेत. रेडचे वैशिष्ट्य.
core-preset-join-flood = सामील होण्याचा महापूर
core-preset-more-joins-within-minutes = { $minutes ->
    [one] { $minutes } मिनिटात
   *[other] { $minutes } मिनिटांत
} { $count } किंवा अधिक जणे सामील झाले.
core-preset-new-account = नवीन खाते
core-preset-joined-less-than-hours = { $hours ->
    [one] { $hours } तासापेक्षा
   *[other] { $hours } तासांपेक्षा
} कमी वेळापूर्वी सामील झाले.
core-preset-barely-posted = जवळजवळ पोस्ट नाही
core-preset-posted-most = जास्तीत जास्त { $count ->
    [one] { $count } संदेश
   *[other] { $count } संदेश
} पोस्ट केले आहेत.
core-preset-someone-posts-word-from = कोणीतरी आपल्या यादीतील शब्द पोस्ट करते.
core-preset-words-catch = पकडायचे शब्द
core-preset-one-per-line-use = प्रत्येक ओळीत एक. मोठ्या शब्दांच्या आत जुळवण्यासाठी *शब्द* वापरा.
core-preset-someone-posts-link-domain = कोणीतरी आपल्या यादीतील डोमेनची लिंक पोस्ट करते.
core-preset-domains-block = ब्लॉक करायची डोमेन
core-preset-one-per-line-matches = प्रत्येक ओळीत एक. डोमेन आणि त्याची सबडोमेन जुळतात.
core-preset-one-account-posting-same-thing-over-over = एकच खाते अर्ध्या तासात तेच पुन्हा पुन्हा पोस्ट करत आहे. अक्षरप्रकार, विरामचिन्हे आणि अंक दुर्लक्षित केले जातात, त्यामुळे ते बदलून उपयोग होत नाही.
core-preset-one-message-naming-crowd = एकाच संदेशात गर्दीची नावे. वेगळ्या व्यक्ती मोजल्या जातात, त्यामुळे एका व्यक्तीला वीस वेळा टॅग केले तरी ती एकच व्यक्ती — त्रासदायक, पण रेड नाही.
core-preset-one-account-posting-faster = एकच खाते माणूस सामान्यपणे टाइप करू शकतो त्यापेक्षा वेगाने पोस्ट करत आहे, ते काहीही म्हणत असले तरी. प्रत्येक वेळी मजकूर थोडा बदलून वेगळा दिसवणाऱ्या स्पॅमरला पकडते.
core-preset-over-how-many-seconds = किती सेकंदांत
core-preset-span-counts-within-10 = मोजणीचा कालावधी. 10 क्षणिक झपाटा पकडतो; 60 दीर्घकाळ चालणारा महापूर पकडतो.
core-preset-separate-accounts-posting-same = वेगवेगळी खाती एकाच वेळी तीच ओळ पोस्ट करत आहेत. रेडचे वैशिष्ट्य.
core-preset-vector-defaults = Vector चे डीफॉल्ट
core-preset-raid-detection-running-here = रेड शोध येथे आधीच चालू आहे. सर्व नियम वाचण्यासाठी तो उघडा किंवा आपली स्वतःची आवृत्ती सेव्ह करा.
core-preset-swarm-fresh-accounts-posting = नवीन खात्यांचा थवा एकच ओळ पोस्ट करत आहे
core-preset-built-anti-raid-policy = अंगभूत अँटी-रेड धोरण: रेड आधीच ओळखते आणि जलद कारवाईसाठी संशयितांच्या यादीसह आपल्याला सावध करते.
core-preset-what-these-rules-do = हे नियम काय करतात
core-preset-every-rule-runs-here = येथे चालणारा प्रत्येक नियम, क्रमाने.
core-preset-how-much-takes-trip = नियम सक्रिय होण्यासाठी किती लागते आणि निकाल किती खात्रीचा आहे.
core-preset-scam-links = फसव्या लिंक
core-preset-blocks-link-shorteners-redirectors = फसवणूक लपवणाऱ्या लिंक शॉर्टनर आणि रिडायरेक्टर ब्लॉक करते.
core-preset-claim-airdrop-bit-ly = आपला एअरड्रॉप bit.ly/… वर मिळवा
core-preset-only-catches-shorteners-bundled = फक्त अंगभूत यादीतील शॉर्टनर आणि आपण जोडलेली डोमेन पकडते.
core-preset-also-block-these-domains = ही डोमेनही ब्लॉक करा
core-preset-one-per-line-bundled = प्रत्येक ओळीत एक. अंगभूत शॉर्टनर यादी नेहमी समाविष्ट असते.
core-preset-never-flag-these-domains = ही डोमेन कधीही फ्लॅग करू नका
core-preset-own-links-docs-anything = आपल्या स्वतःच्या लिंक, दस्तऐवज, आपण विश्वास ठेवता ते काहीही.
core-preset-no-spam = स्पॅम नको
core-preset-same-message-over-over = तोच संदेश पुन्हा पुन्हा, एका खात्याकडून किंवा अनेकांकडून.
core-preset-same-pitch-twelve-times = तीच जाहिरात, बारा वेळा
core-preset-counts-shapes-not-words = शब्द नाही, रचना मोजते: अक्षरप्रकार, विरामचिन्हे किंवा अंक बदलून स्पॅमरला उपयोग होत नाही.
core-preset-word-filter = शब्द फिल्टर
core-preset-any-list-words-choose = आपण निवडलेली कोणतीही शब्दांची यादी, प्रत्येक चॅनेलसाठी अपवादांसह.
core-preset-spoilers-slurs-scam-phrase = स्पॉयलर, शिवीगाळ किंवा फसवे वाक्य
core-preset-whole-words-default-filtering = डीफॉल्टनुसार पूर्ण शब्द, म्हणून "art" फिल्टर केल्यास "start" ला हात लावला जात नाही.
core-preset-allowed-these-channels = या चॅनेलमध्ये परवानगी
core-preset-filter-ignores-these-channels = फिल्टर या चॅनेलकडे पूर्णपणे दुर्लक्ष करतो.
core-preset-mass-tagging-name = सामूहिक टॅगिंग
core-preset-one-message-names-crowd = एका व्यक्तीऐवजी गर्दीचा उल्लेख करणारा एक संदेश.
core-preset-post-tagging-twelve-people = एकाच वेळी बारा जणांना टॅग करणारी पोस्ट
core-preset-counts-distinct-people-per = प्रत्येक संदेशात वेगळ्या व्यक्ती मोजते: एकाच व्यक्तीला वीस वेळा पिंग केले तरी ती एकच मोजली जाते, कारण ती एकच आहे.
core-preset-announcement-channels-where-tagging = घोषणा चॅनेल जेथे सर्वांना टॅग करणे हाच उद्देश असतो.
core-preset-rate-limit = दर मर्यादा
core-preset-too-many-messages-too = एकाच खात्याकडून खूप जास्त संदेश खूप वेगाने, ते काहीही म्हणत असले तरी.
core-preset-twelve-messages-ten-seconds = दहा सेकंदांत बारा संदेश
core-preset-counts-messages-not-content = मजकूर नाही, संदेश मोजते: गप्पांनी भरलेल्या चॅनेलमधील वेगवान टायपिस्टही हे सक्रिय करू शकतो, म्हणून सुरू करण्यापूर्वी पूर्वावलोकन पहा.
core-preset-start-from-scratch = शून्यापासून सुरू करा
core-preset-empty-policy-name-add = रिकामे धोरण. त्याला नाव द्या, हवे ते नियम जोडा, काहीही चालण्यापूर्वी पूर्वावलोकन पहा.
core-preset-whatever-community-actually-needs = या कम्युनिटीला जे खरोखर हवे ते
core-preset-policy-no-rules-catches = नियम नसलेले धोरण काहीही पकडत नाही, आणि पूर्वावलोकन तसे सांगेल.
core-preset-policy-name = धोरणाचे नाव
core-preset-what-will-see-list = यादीत आपल्याला जे दिसेल.
core-preset-add-many-like-any = हवे तितके जोडा. त्यांपैकी कोणताही एक स्वतःहून दोषी ठरवू शकतो.
core-preset-these-channels-ignored-entirely = या चॅनेलकडे पूर्णपणे दुर्लक्ष केले जाते.
core-preset-new-policy = नवीन धोरण
core-preset-words = शब्द
core-preset-patterns = पॅटर्न
core-preset-rules = नियम
core-preset-expressions = प्रत्येक संदेशाशी जुळवले जाणारे { $count ->
    [one] { $count } एक्स्प्रेशन
   *[other] { $count } एक्स्प्रेशन
}.
core-preset-hits = { $count ->
    [one] { $count } हिट
   *[other] { $count } हिट
}
core-preset-then = { $first }, नंतर { $next }

core-policy-posted-same-message-other = इतर { $count ->
    [one] { $count } सदस्याप्रमाणेच
   *[other] { $count } सदस्यांप्रमाणेच
} संदेश पोस्ट केला — “{ $quoted }”
core-policy-joined-burst = { $count } जणांच्या झपाट्यात सामील झाले
core-policy-barely-posted = जवळजवळ पोस्ट केलेले नाही
core-policy-repeated-one-message-times = एकच संदेश { $count ->
    [one] एकदा
   *[other] { $count } वेळा
} पुन्हा पाठवला
core-policy-posted-flagged-link = { $count ->
    [one] { $count } फ्लॅग केलेली लिंक
   *[other] { $count } फ्लॅग केलेल्या लिंक
} पोस्ट केल्या
core-policy-posted-flagged-link-s = { $count ->
    [one] { $count } फ्लॅग केलेली लिंक
   *[other] { $count } फ्लॅग केलेल्या लिंक
} पोस्ट केल्या: { $domains }
core-policy-used-time = { $name } वापरले { $count ->
    [one] (एकदा)
   *[other] ({ $count } वेळा)
}
core-policy-matched-rule = नियम { $rule } जुळला
core-policy-long-standing-member = जुने सदस्य
core-policy-sent-messages = { $seconds } सेकंदांत { $count ->
    [one] { $count } संदेश
   *[other] { $count } संदेश
} पाठवले

core-raid-community-owner = कम्युनिटी मालक
core-raid-holds-role = रोल आहे
core-raid-posted-same-message-other = इतर { $count ->
    [one] { $count } सदस्याप्रमाणेच
   *[other] { $count } सदस्यांप्रमाणेच
} संदेश पोस्ट केला
core-raid-joined-last-24h = गेल्या 24 तासांत सामील झाले
core-raid-never-posted = कधीही पोस्ट केलेले नाही
core-raid-only-message = फक्त { $count ->
    [one] { $count } संदेश
   *[other] { $count } संदेश
}
core-raid-repeats-one-message = एकच संदेश पुन्हा पाठवते
core-raid-long-standing-active-member = जुने, सक्रिय सदस्य
core-raid-varied-conversation-history = विविध संभाषणांचा इतिहास

core-community-svg-supported-community-icons = कम्युनिटी आयकॉन किंवा बॅनरसाठी SVG समर्थित नाही
core-community-relay-stopped-answering = रिलेने उत्तर देणे थांबवले
core-community-still-connecting-wait-moment = { $network } अद्याप कनेक्ट होत आहे. थोडे थांबा आणि पुन्हा प्रयत्न करा.
core-community-none-community-relays-reachable = या कम्युनिटीचे कोणतेही रिले { $network } वर पोहोचण्याजोगे नाहीत.
core-community-no-relay-accepted-event = कोणत्याही रिलेने इव्हेंट स्वीकारला नाही
core-community-no-relay-accepted-the-event-within = { $seconds } सेकंदांत कोणत्याही रिलेने इव्हेंट स्वीकारला नाही
core-community-only-community-staff-hold = या कम्युनिटीची लेखन कुंजी फक्त कम्युनिटी स्टाफकडे असते; अ‍ॅडमिनला आपली बढती पुन्हा पाठवायला सांगा
core-community-already-invite-link-labeled = आपल्याकडे “{ $label }” लेबलची आमंत्रण लिंक आधीच आहे. वेगळे लेबल निवडा.
core-community-needs-permission = { $action } साठी { $permission } परवानगी आवश्यक आहे
core-community-category-needs-name = श्रेणीला नाव हवे
core-community-holds-most-categories = कम्युनिटीमध्ये जास्तीत जास्त { $max } श्रेणी असू शकतात
core-community-no-room-another-category = आणखी एका श्रेणीसाठी जागा नाही
core-community-no-room-between-those = त्या श्रेणींच्या दरम्यान जागा नाही
core-community-no-room-between-those-channels = त्या चॅनेलच्या दरम्यान जागा नाही
core-community-category-sets-own-permissions = ही श्रेणी स्वतःच्या परवानग्या ठरवते, म्हणून तिच्यातील चॅनेलवर त्या बदलण्यासाठी रोल व्यवस्थापित करा परवानगी लागते
core-community-duplicate-private-channel-read = आपण वाचू शकत नसलेल्या खाजगी चॅनेलची प्रत करू शकत नाही
core-community-channel-permissions-set-above = या चॅनेलच्या परवानग्या आपल्या रोलपेक्षा वरच्या स्तरावर ठरवल्या आहेत, म्हणून फक्त आपल्यापेक्षा वरचे कोणीतरीच त्याची प्रत करू शकते
core-community-channel-made-but-not = चॅनेल तयार झाले, पण त्यावर सर्व काही कॉपी झाले नाही: { $error }
core-community-no-room-order-these = हे क्रमाने लावण्यासाठी जागा नाही
core-community-making-channel-private-needs = चॅनेल खाजगी करण्यासाठी कम्युनिटी नवीन रोलवर असणे आवश्यक आहे
core-community-only-edit-private-channel = आपण फक्त वाचू शकता अशा खाजगी चॅनेलमध्येच बदल करू शकता
core-community-channel-public-every-member = चॅनेल सार्वजनिक आहे: प्रत्येक सदस्य ते आधीच वाचतो
core-community-channel-is-public-every-member-already = चॅनेल सार्वजनिक आहे — प्रत्येक सदस्य ते आधीच वाचतो
core-community-not-authorized-manage-channel = या चॅनेलचा प्रवेश व्यवस्थापित करण्यास अधिकृत नाही
core-community-channel-no-permission-less = या चॅनेलसाठी देण्याजोगा परवानगी-विरहित प्रवेश रोल नाही
core-community-channel-public-there-no = चॅनेल सार्वजनिक आहे — काढून घेण्यासाठी कोणताही प्रवेश नाही
core-community-owner-supreme-cannot-removed = मालक सर्वोच्च आहे आणि त्याला काढता येत नाही
core-community-channel-access-role-not = या चॅनेलचा प्रवेश रोल अद्याप जुळलेला नाही — कंट्रोल प्लेन सेवा देऊ लागल्यावर पुन्हा प्रयत्न करा
core-community-we-hold-no-key = या चॅनेलची कुंजी आपल्याकडे नाही, म्हणून ती बदलता येत नाही
core-community-roster-read-whole-no = सदस्य यादी पूर्ण वाचता आली नाही, म्हणून अद्याप कोणतेही चॅनेल बदलले नाही
core-community-the-roster-couldn-t-be-read = सदस्य यादी पूर्ण वाचता आली नाही, म्हणून अद्याप कोणतेही चॅनेल बदलले नाही; पुढच्या फॉलोवर पुन्हा प्रयत्न होईल
core-community-too-many-invite-links = सिंक करण्यासाठी खूप आमंत्रण लिंक आहेत: आधी काही रद्द करा किंवा त्यांची मुदत संपू द्या
core-community-private-channel-key-not = या खाजगी चॅनेलची कुंजी अद्याप आलेली नाही
core-community-copy-invite-list-read = आपल्या आमंत्रण यादीची प्रत वाचता आली नाही, म्हणून ती अधिलिखित केलेली नाही: { $error }
core-community-channel-pins-sealed-under = या चॅनेलचे पिन अशा कुंजीने सीलबंद आहेत जी आपल्याकडे नाही; पिन केल्यास ते पुसले जातील
core-community-channel-already-holds-pins = या चॅनेलमध्ये आधीच { $max } पिन आहेत; आधी एक अनपिन करा
core-community-message-not-found-device = संदेश या डिव्हाइसच्या इतिहासात सापडला नाही
core-community-message-wrap-no-longer = संदेशाचे रॅप आता या कम्युनिटीच्या रिलेंकडून दिले जात नाही
core-community-message-from-key-epoch = तो संदेश अशा कुंजी इपॉकचा आहे जो या डिव्हाइसकडे आता नाही
core-community-message-seal-form-cannot = या संदेशाचा सील प्रकार पिन करता येत नाही
core-community-message-proof-did-not = या संदेशाचा पुरावा पडताळला गेला नाही
core-community-message-from-root-epoch = तो संदेश अशा रूट इपॉकचा आहे जो या डिव्हाइसकडे आता नाही
core-community-no-invite-list-found = रद्द करण्यासाठी आमंत्रण यादी सापडली नाही
core-community-control-plane-read-whole = कंट्रोल प्लेन पूर्ण वाचता आला नाही
core-community-invite-expired = या आमंत्रणाची मुदत संपली आहे
core-community-invite-link-been-revoked = ही आमंत्रण लिंक रद्द केली आहे
core-community-invite-bundle-not-found = रिलेंवर आमंत्रण बंडल सापडले नाही
core-community-timed-out-here-until = आपल्याला येथे { $time } पर्यंत टाइमआउट दिला आहे
core-community-not-authorized-kick-member = या सदस्याला किक करण्यास अधिकृत नाही
core-community-only-time-out-members = आपण फक्त आपल्या खालच्या सदस्यांना, सदस्यांना टाइमआउट द्या परवानगीसह, टाइमआउट देऊ शकता
core-community-nickname-hold-line-breaks = टोपणनावात ओळ खंड किंवा नियंत्रण वर्ण असू शकत नाहीत
core-community-nickname-most-characters = टोपणनाव जास्तीत जास्त { $max } वर्णांचे असू शकते
core-community-change-nickname-here = आपण येथे आपले टोपणनाव बदलू शकत नाही
core-community-only-change-nicknames-members = आपण फक्त आपल्या खालच्या सदस्यांची टोपणनावे, टोपणनावे व्यवस्थापित करा परवानगीसह, बदलू शकता
core-community-do-not-outrank-member = आपण या सदस्यापेक्षा वरच्या स्तरावर नाही
core-community-rescuing-stranded-members-requires = अडकलेल्या सदस्यांना वाचवण्यासाठी कुंजी बदलण्याचा अधिकार (मालक किंवा BAN) आवश्यक आहे
core-community-rescue-requires-split-community = बचावासाठी विभाजित कम्युनिटी आवश्यक आहे (कंट्रोल pk नाही)
core-community-dissolved-accepts-no-new = ही कम्युनिटी विसर्जित झाली आहे — ती नवीन मॉडरेशन कृती स्वीकारत नाही
core-community-hide-message-channel = आपण या चॅनेलमध्ये तो संदेश लपवू शकत नाही
core-community-only-owner-dissolve-community = फक्त मालकच कम्युनिटी विसर्जित करू शकतो
core-community-been-dissolved-cannot-founded = ही कम्युनिटी विसर्जित झाली आहे; ती पुन्हा स्थापन करता येत नाही
core-community-founding-requires-ban-permission = पुनर्स्थापनेसाठी सदस्यांना बॅन करा परवानगी आणि काढलेल्या प्रत्येक सदस्यापेक्षा वरचा स्तर आवश्यक आहे
core-community-control-plane-too-deep = कम्युनिटीचा कंट्रोल प्लेन सध्या पूर्ण वाचण्यास खूपच खोल आहे; कोणताही सदस्य मागे राहू नये म्हणून पुनर्स्थापना थांबवली.
core-community-do-member = आपण या सदस्यासोबत हे करू शकत नाही
core-community-move-them-voice-channel = त्यांना व्हॉइस चॅनेलमध्ये हलवा
core-community-banned-from-community = आपल्याला या कम्युनिटीतून बॅन केले आहे
core-community-fragment-would-not-open = एक तुकडा उघडला नाही आणि तो सर्वात नवीन प्रत असू शकतो — लिहिण्यास नकार
core-community-no-relay-we-write = आपण ज्यावर लिहितो अशा कोणत्याही रिलेने वाचनाला उत्तर दिले नाही
core-community-hold-fragments-refusing-rewrite = { $total } पैकी { $count } तुकडे आहेत — पूर्ण न वाचलेला संच पुन्हा लिहिण्यास नकार
core-community-tombstone-published-but-relays = टोम्बस्टोन प्रकाशित झाला पण रिलेंवर नाही
core-community-admin-rights-synced-device = आपले अ‍ॅडमिन अधिकार या डिव्हाइसवर अद्याप सिंक झालेले नाहीत — कम्युनिटी पुन्हा उघडा आणि पुन्हा प्रयत्न करा
core-community-founded-mid-action-epoch = कृती सुरू असताना कम्युनिटी पुन्हा स्थापन झाली (इपॉक { $old } -> { $new }); पुन्हा प्रयत्न करा
core-community-hold-community-staff-write = आपल्याकडे या कम्युनिटीची स्टाफ लेखन कुंजी नाही, म्हणून आपण अद्याप स्टाफमध्ये बढती देऊ शकत नाही
core-community-held-staff-write-key = या कम्युनिटीची स्टाफ लेखन कुंजी दूषित आहे; बढती देण्यापूर्वी पुन्हा सिंक करा
core-community-only-community-owner-grant = फक्त कम्युनिटी मालकच @admin देऊ शकतो
core-community-only-community-owner-revoke = फक्त कम्युनिटी मालकच @admin काढून घेऊ शकतो
core-community-managing-roles-needs-manage = रोल व्यवस्थापित करण्यासाठी रोल व्यवस्थापित करा परवानगी आवश्यक आहे
core-community-role-current-state-could = या रोलची सध्याची स्थिती मिळवता आली नाही; रिले कंट्रोल प्लेन देऊ लागल्यावर पुन्हा प्रयत्न करा
core-community-holds-most-roles = कम्युनिटीमध्ये जास्तीत जास्त { $max } रोल असू शकतात
core-community-there-no-room-beneath = आपल्या रोलखाली नवीन रोलसाठी जागा नाही; आधी रोलचा क्रम बदला
core-community-give-role-permissions-hold = आपल्याकडे नसलेल्या परवानग्या आपण रोलला देऊ शकत नाही
core-community-only-edit-roles-beneath = आपण फक्त आपल्या रोलखालील रोल संपादित करू शकता
core-community-role-channel-changed-once = रोलचे चॅनेल तयार झाल्यानंतर बदलता येत नाही
core-community-move-permissions-hold = आपण "{ $role }" हलवू शकत नाही: त्यात आपल्याकडे नसलेल्या परवानग्या आहेत
core-community-still-uses-legacy-roster = ही कम्युनिटी अजूनही जुनी सदस्य यादी वापरते
core-community-roles-read-try-again = कम्युनिटीचे रोल वाचता आले नाहीत; पुन्हा प्रयत्न करा
core-community-no-room-left-bottom = तळाशी जागा उरली नाही; आधी रोलचा क्रम बदला
core-community-only-move-roles-beneath = आपण फक्त आपल्या रोलखालील रोल, आपल्या रोलखालील जागी हलवू शकता
core-community-no-room-between-those-roles-move = त्या रोलच्या दरम्यान जागा नाही; आधी शेजारचा रोल हलवा
core-community-moving-there-would-take = "{ $role }" तेथे हलवल्यास तो ज्या सदस्यांना आपण देऊ शकत नाही त्यांच्याकडून काढला जाईल
core-community-only-delete-roles-beneath = आपण फक्त आपल्या रोलखालील रोल हटवू शकता
core-community-give-everyone-permissions-hold = आपल्याकडे नसलेल्या परवानग्या आपण सर्वांना देऊ शकत नाही
core-community-only-channel-permissions-set = प्रत्येक चॅनेलसाठी फक्त चॅनेल परवानग्या ठरवता येतात
core-community-no-such-channel-category = असे चॅनेल किंवा श्रेणी नाही
core-community-owner-holds-every-permission = मालकाकडे सर्वत्र प्रत्येक परवानगी असते
core-community-only-set-permissions-hold = आपण फक्त आपल्याकडे असलेल्या परवानग्या, आपल्या खालच्या रोल आणि सदस्यांसाठी ठरवू शकता
core-community-syncing-swaps-permissions-set = सिंक केल्याने आपण ठरवू शकत नसलेल्या परवानग्या बदलतात; ठरवू शकणाऱ्या कोणाला तरी सांगा
core-community-change-who-see-private = हे खाजगी चॅनेल कोण पाहू शकते ते आपण बदलू शकत नाही: आपल्याकडेच त्याचा प्रवेश नाही.
core-community-device-hold-channel-key = या डिव्हाइसकडे त्या चॅनेलची कुंजी नाही
core-community-active-signer-account = सक्रिय साइनर हे खाते नाही
core-community-roster-read-whole-no-key-delivered = सदस्य यादी पूर्ण वाचता आली नाही; कोणतीही कुंजी पोहोचवली नाही
core-community-only-owner-moves-community = फक्त मालकच कम्युनिटी नवीन रोलवर हलवू शकतो
core-community-already-uses-new-roles = ही कम्युनिटी आधीच नवीन रोल वापरते
core-community-moves-new-roles-most = कम्युनिटी नवीन रोलवर जास्तीत जास्त { $max } चॅनेलसह हलवता येते
core-community-too-many-roles-carry = हस्तांतरित करण्यासाठी खूप रोल आहेत
core-community-the-control-plane-couldn-t-be = कंट्रोल प्लेन पूर्ण वाचता आला नाही; काहीही बदलले नाही
core-community-member-holds-permissions-their = या सदस्याकडे आपल्याकडे नसलेल्या परवानग्या आहेत, म्हणून त्यांचे निर्णय ठेवता येत नाहीत; त्या असलेल्या कोणाला तरी सांगा
core-community-member-decided-more-than = या सदस्याचे निर्णय एका नोंदीत मावण्यापेक्षा जास्त आहेत; काहीही बदलले नाही
core-community-member-earlier-record-being = या सदस्याची आधीची नोंद दिली जात नाही; काहीही बदलले नाही, थोड्या वेळाने पुन्हा प्रयत्न करा
core-community-only-owner-sets-owner = फक्त मालकच मालकाचे रोल ठरवू शकतो
core-community-owner-holds-roles-only = मालकाकडे रोल फक्त नवीन रोलवर असतात
core-community-only-change-roles-members = आपण फक्त आपल्या खालच्या सदस्यांचे रोल बदलू शकता
core-community-grant-beneath-own-role = आपण "{ $role }" देऊ शकत नाही: तो आपल्या रोलखाली नाही
core-community-remove-beneath-own-role = आपण "{ $role }" काढू शकत नाही: तो आपल्या रोलखाली नाही
core-community-member-holds-most-roles = सदस्याकडे जास्तीत जास्त { $max } रोल असू शकतात
core-community-give-opens-access-someone = आपण { $what } देऊ शकत नाही: त्यामुळे आपल्याला प्रवेश नसलेले { $channels } खुले होतात. प्रवेश असलेल्या कोणाला तरी द्यावे लागेल, किंवा आधी प्रवेश मिळवा.
core-community-member-current-grant-could = या सदस्याची सध्याची परवानगी मिळवता आली नाही; रिले कंट्रोल प्लेन देऊ लागल्यावर पुन्हा प्रयत्न करा
core-community-editing-banlist-needs-ban = बॅन यादी संपादित करण्यासाठी सदस्यांना बॅन करा परवानगी आवश्यक आहे
core-community-you-do-not-outrank-a-member = या बॅनने लक्ष्य केलेल्या सदस्यापेक्षा आपण वरच्या स्तरावर नाही
core-community-private-channel-details-sealed = या खाजगी चॅनेलचा तपशील अशा कुंजीने सीलबंद आहे जी या डिव्हाइसकडे नाही
core-community-history-read-full-try = या कम्युनिटीचा इतिहास पूर्ण वाचता आला नाही; थोड्या वेळाने पुन्हा प्रयत्न करा

core-move-relay-address = { $address } हा रिले पत्ता नाही
core-move-community-needs-least-one = कम्युनिटीला किमान एक रिले हवे
core-move-community-lists-most-relays = कम्युनिटी जास्तीत जास्त { $max } रिले सूचीबद्ध करू शकते
core-move-answer = { $relay } ने उत्तर दिले नाही
core-move-account-changed-during-move = हलवताना खाते बदलले
core-move-accept-which-concord-community = { $relay } { $what } स्वीकारत नाही, जे Concord कम्युनिटीला आवश्यक आहे, म्हणून काहीही बदलले नाही. त्याने सांगितले: { $error }
core-move-rate-limiting-check-relay = ते तपासणीवर दर-मर्यादा लावत होते, आणि भार असताना स्वीकारलेले सोडून देणारे रिले व्यस्त असताना या कम्युनिटीच्या पोस्ट गमावेल.
core-move-said-saved-test-but = { $relay } ने चाचणी { $what } सेव्ह केल्याचे सांगितले पण ते परत देत नाही, म्हणून काहीही बदलले नाही.{ $load }
core-move-only-reached-over-device = { $relay } फक्त { $kind } वरून पोहोचता येते, आणि हे डिव्हाइस सध्या { $kind } वापरत नाही, म्हणून तपासता आले नाही आणि काहीही बदलले नाही.
core-move-checking = { $relay } तपासत आहे
core-move-checking-relays = { $count ->
    [one] { $count } रिले
   *[other] { $count } रिले
} तपासत आहे
core-move-copying-message-history-far = संदेश इतिहास कॉपी होत आहे (आतापर्यंत { $count })
core-move-refused-some-message-history = { $relay } ने काही संदेश इतिहास नाकारला ({ $error })
core-move-catching-up-anything-posted = दरम्यान पोस्ट झालेले सर्व काही मिळवत आहे
core-move-channel-histories-read-whole = जुन्या रिलेंवरून { $count ->
    [one] { $count } चॅनेल इतिहास
   *[other] { $count } चॅनेल इतिहास
} पूर्ण वाचता आले नाहीत, म्हणून नवीन रिलेंवर काही जुन्या पोस्ट नसू शकतात
core-move-reading-community-from-relays = कम्युनिटी तिच्या रिलेंवरून वाचत आहे
core-move-none-relays-could-read = तिचे कोणतेही रिले वाचता आले नाहीत
core-move-read-end = { $relay } शेवटपर्यंत वाचता आले नाही
core-move-read-whole = ते पूर्ण वाचता आले नाही
core-move-community-rules-read-full = या कम्युनिटीचे नियम पूर्ण वाचता आले नाहीत ({ $error }), म्हणून काहीही बदलले नाही.
core-move-parts-community-history-read = कम्युनिटीच्या इतिहासाचे { $count ->
    [one] { $count } भाग
   *[other] { $count } भाग
} जुन्या रिलेंवरून पूर्ण वाचता आले नाहीत
core-move-copying-community-structure = कम्युनिटीची रचना कॉपी होत आहे
core-move-accept-all-community-events = { $relay } ने कम्युनिटीचे सर्व इव्हेंट स्वीकारले नाहीत, म्हणून काहीही बदलले नाही. त्याने सांगितले: { $error }
core-move-confirming-holds = { $relay } कडे ते आहे याची खात्री करत आहे
core-move-accepted-community-events-but = { $relay } ने कम्युनिटीचे इव्हेंट स्वीकारले पण ते सर्व परत देत नाही, म्हणून काहीही बदलले नाही.
core-move-announcing-move = स्थलांतराची घोषणा होत आहे
core-move-community-no-longer-held = ही कम्युनिटी आता आपल्याकडे नाही
core-move-community-relays-changed-while = हे स्थलांतर चालू असताना कम्युनिटीचे रिले बदलले, म्हणून काहीही जाहीर केले नाही; पुन्हा प्रयत्न करा
core-move-none-current-relays-took = सध्याच्या कोणत्याही रिलेने घोषणा स्वीकारली नाही, म्हणून सदस्यांना स्थलांतराची माहिती मिळू शकली नाही आणि काहीही बदलले नाही ({ $error })
core-move-take-announcement = { $relay } ने घोषणा स्वीकारली नाही ({ $error })
core-move-updating-community-list = आपली कम्युनिटी यादी अपडेट होत आहे

core-channel-join-calls-channel = आपण या चॅनेलमधील कॉलमध्ये सामील होऊ शकत नाही
core-channel-only-channel-writers-post = येथे फक्त या चॅनेलचे लेखकच पोस्ट करू शकतात

core-crypto-account-changed-before-write = हे लिहिण्यापूर्वी खाते बदलले; त्याची कुंजी आता अनलॉक नाही
core-crypto-decryption-failed-wrong-key = डिक्रिप्शन अयशस्वी (चुकीची कुंजी किंवा दूषित डेटा)
core-crypto-account-key-derivation-from = या खात्याची कुंजी निर्मिती Vector च्या नवीन आवृत्तीची आहे; अनलॉक करण्यासाठी अपडेट करा
core-crypto-account-key-derivation-record = या खात्याची कुंजी निर्मिती नोंद खराब झाली आहे
core-crypto-account-encryption-changed-while = अनलॉक करताना या खात्याचे एन्क्रिप्शन बदलले; आपला PIN पुन्हा टाका
core-crypto-incorrect-password = चुकीचा पासवर्ड
core-crypto-encryption-failed = एन्क्रिप्शन अयशस्वी: { $error }
core-crypto-file-too-large-encrypt = एक अटॅचमेंट म्हणून एन्क्रिप्ट करण्यासाठी फाइल खूप मोठी आहे (64 GiB पेक्षा जास्त)
core-crypto-refusing-download-name-outside = डाउनलोड फोल्डरबाहेरचे डाउनलोड नाव नाकारले
core-crypto-file-changed-while-being = फाइल पाठवली जात असताना बदलली. पाठवण्यासाठी ती पुन्हा जोडा.

core-delete-account-changed-before-deletion = हटवण्यावर स्वाक्षरी होण्यापूर्वी खाते बदलले

core-emoji-pack-not-found-any = कोणत्याही रिलेवर पॅक सापडला नाही
core-emoji-equip-most-packs-remove = आपण जास्तीत जास्त { $max } पॅक लावू शकता. दुसरा जोडण्यासाठी एक काढा.
core-emoji-pack-hold-most-emojis = एका पॅकमध्ये जास्तीत जास्त { $max } इमोजी असू शकतात.
core-emoji-cannot-delete-pack-own = आपला नसलेला पॅक हटवता येत नाही
core-emoji-account-swapped-during-reorder = क्रम बदलताना खाते बदलले — रद्द केले

core-send-too-large-send-once = पाठवण्यासाठी खूप मोठे: एन्क्रिप्ट केल्यावर { $size }, रिले जास्तीत जास्त 64 KB घेतात
core-send-read-file = फाइल वाचता आली नाही: { $error }
core-send-upload-failed = अपलोड अयशस्वी:
core-send-upload-failed-error = अपलोड अयशस्वी: { $error }
core-send-no-relay-accepted-message = कोणत्याही रिलेने संदेश स्वीकारला नाही.
core-send-failed-send-dm-after = { $max } प्रयत्नांनंतर थेट संदेश पाठवणे अयशस्वी (कोणत्याही रिलेने गिफ्ट-रॅप स्वीकारला नाही)
core-send-invalid-npub = अवैध npub: { $error }

core-i2p-service-port-i2p-sam = पोर्ट { $port } वरील सेवा I2P SAM ब्रिज नाही.
core-i2p-sam-port = पोर्ट { $port } वर SAM { $version }
core-i2p-not-answering = उत्तर देत नाही
core-i2p-building = तयार होत आहे… { $seconds }से
core-i2p-off-i2p-only = बंद (केवळ-I2P)
core-i2p-no-outproxy-answering = कोणताही आउटप्रॉक्सी उत्तर देत नाही
core-i2p-through = { $name } मार्गे
core-i2p-not-used-yet = अद्याप वापरलेले नाही
core-i2p-reach-i2p-router-127 = आपल्या I2P राउटरशी 127.0.0.1:{ $port } वर संपर्क होऊ शकत नाही.
core-i2p-router-open-session = आपल्या राउटरला सेशन उघडता आले नाही: { $error }
core-i2p-lost-i2p-session-reconnecting = I2P सेशन गमावले. पुन्हा कनेक्ट होत आहे.
core-i2p-refused-port = पोर्ट { $port } नाकारले ({ $code })
core-i2p-busy = व्यस्त ({ $code })
core-i2p-router-closed-session = राउटरने सेशन बंद केले
core-i2p-router-closed-connection = राउटरने कनेक्शन बंद केले
core-i2p-no-router-answered-port = पोर्ट { $port } वर कोणत्याही राउटरने उत्तर दिले नाही
core-i2p-found-router-sam = राउटर सापडला. SAM { $version }.
core-i2p-no-router-answered-on-this-port = या पोर्टवर कोणत्याही राउटरने उत्तर दिले नाही.
core-i2p-port-sam-bridge = हा पोर्ट SAM ब्रिज नाही.
core-i2p-router-asks-sam-username = आपला राउटर SAM यूझरनेम आणि पासवर्ड मागतो.
core-i2p-router-turned-down-sam = आपल्या राउटरने SAM यूझरनेम किंवा पासवर्ड नाकारला.
core-i2p-router-sam-too-old = आपल्या राउटरचा SAM खूप जुना आहे. Vector ला 3.2 किंवा नवीन हवा.
core-i2p-router-speaks-sam-vector = आपला राउटर SAM { $version } वापरतो. Vector ला 3.2 किंवा नवीन हवा.
core-i2p-looking = शोधत आहे…
core-i2p-tunnels = टनेल
core-i2p-ready = तयार
core-i2p-waiting = प्रतीक्षा…

core-image-svg-images-supported-use = SVG चित्रे समर्थित नाहीत; PNG, JPEG, GIF किंवा WebP वापरा
core-image-not-image-vector-read = Vector वाचू शकेल असे चित्र नाही (PNG, JPEG, GIF किंवा WebP)
core-image-read-strip-metadata = मेटाडेटा काढण्यासाठी हे { $format } वाचता आले नाही
core-image-x-too-many-pixels = हे चित्र { $width }x{ $height } आहे: पुन्हा एन्कोड करण्यासाठी खूप पिक्सेल
core-image-brought-under-kb = हे चित्र { $size } KB खाली आणता येत नाही
core-image-gif-declares-x-canvas = या GIF चा कॅनव्हास { $width }x{ $height } आहे; जास्तीत जास्त 4096x4096

core-inbox-i2p-only-their-inbox = केवळ-I2P सुरू आहे, म्हणून त्यांचे इनबॉक्स रिले बंद आहेत.
core-inbox-their-inbox-relays-only = त्यांचे इनबॉक्स रिले फक्त { $network } वरून पोहोचता येतात.
core-inbox-none-their-inbox-relays = त्यांचे कोणतेही इनबॉक्स रिले या नेटवर्कवर पोहोचण्याजोगे नाहीत.
core-inbox-i2p-only-vector-find = केवळ-I2P सुरू आहे, म्हणून Vector ला त्यांचे इनबॉक्स रिले सापडत नाहीत.
core-inbox-vector-find-their-inbox = Vector ला या नेटवर्कवर त्यांचे इनबॉक्स रिले सापडत नाहीत.

core-app-dms-no-per-message = थेट संदेशांना प्रति-संदेश मुदत नसते
core-app-only-own-author-withdraw = फक्त लेखकच आपली प्रतिक्रिया मागे घेऊ शकतो
core-app-empty-image-file = रिकामी चित्र फाइल
core-app-no-blossom-servers-configured = कोणताही Blossom सर्व्हर सेट केलेला नाही
core-app-not-vector-invite-link = Vector आमंत्रण लिंक नाही
core-app-community-been-dissolved-invite = ही कम्युनिटी विसर्जित झाली आहे — आमंत्रण काढले गेले
core-app-npub-hex-pubkey = { $bot } हा npub किंवा hex pubkey नाही
core-app-empty-file = रिकामी फाइल
core-app-community-been-dissolved = ही कम्युनिटी विसर्जित झाली आहे
core-app-reacted-message-not-found = प्रतिक्रिया दिलेला संदेश सापडला नाही
core-app-message-not-found-already = संदेश सापडला नाही (आधीच हटवला?)
core-app-no-such-channel-community = या कम्युनिटीमध्ये असे चॅनेल नाही
core-app-private-channel-no-key = या खाजगी चॅनेलची कुंजी अद्याप नाही (नवीन कुंजी येण्याची प्रतीक्षा)
core-app-moderation-tools-require-concord = मॉडरेशन साधनांसाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-policies-require-concord-v2 = धोरणांसाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-policy-exceeds-maximum-document = धोरण कमाल दस्तऐवज आकारापेक्षा मोठे आहे
core-app-none-relays-answered = आपल्या कोणत्याही रिलेने उत्तर दिले नाही
core-app-founding-requires-concord-v2 = पुनर्स्थापनेसाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-kicking-requires-concord-v2 = किक करण्यासाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-pins-only-available-concord = पिन फक्त Concord v2 कम्युनिटीमध्ये उपलब्ध आहेत
core-app-message-not-pinned = तो संदेश पिन केलेला नाही
core-app-pin-carries-no-attachment = या पिनमध्ये अटॅचमेंट नाही
core-app-roles-need-concord-v2 = रोलसाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-new-roles-channel-access = नवीन रोलवर चॅनेलचा प्रवेश चॅनेलवरच ठरवला जातो
core-app-needs-concord-v2-community = यासाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-rescuing-requires-concord-v2 = बचावासाठी Concord v2 कम्युनिटी आवश्यक आहे
core-app-community-image-url-refused = कम्युनिटी चित्र URL नाकारला: { $error }
core-app-community-image-too-large = कम्युनिटी चित्र खूप मोठे आहे
core-app-community-image-failed-integrity = कम्युनिटी चित्र अखंडता तपासणीत अयशस्वी
core-app-relay-address = { $relay } हा रिले पत्ता नाही
core-app-voice-relay-https-address = { $relay }: व्हॉइस रिले हा https:// पत्ता असतो
core-app-most-voice-relays = जास्तीत जास्त { $max } व्हॉइस रिले
core-app-join-leave-messages-go = सामील होणे आणि सोडण्याचे संदेश चॅट चॅनेलकडे जातात
core-app-new-members-start-public = नवीन सदस्य सार्वजनिक मजकूर किंवा फोरम चॅनेलमध्ये सुरू करतात
core-app-send-uncompressed-share = { $error }; जसे आहे तसे शेअर करण्यासाठी ते असंकुचित पाठवा
core-app-invalid-nsec = अवैध nsec: { $error }

core-media-file-changed-while-being = फाइल आत हलवली जात असताना बदलली
core-media-keep-file = फाइल ठेवता आली नाही: { $error }

core-net-only-http-urls-allowed = फक्त HTTP(S) URL ना परवानगी आहे
core-net-private-internal-ip-addresses = खाजगी/अंतर्गत IP पत्त्यांना परवानगी नाही
core-net-local-hostnames-not-allowed = स्थानिक होस्टनावांना परवानगी नाही
core-net-vector-open-local-proxy = Vector ला त्याचा स्थानिक प्रॉक्सी उघडता आला नाही.
core-net-network-changed = नेटवर्क बदलले.

core-embed-not-post-article-video = पोस्ट, लेख किंवा व्हिडिओचा संदर्भ नाही
core-embed-not-found-any-relay = कोणत्याही रिलेवर सापडले नाही
core-embed-repost-say-what-reposted = हा रीपोस्ट काय रीपोस्ट केले ते सांगत नाही
core-embed-reposted-post-wasn-found = रीपोस्ट केलेली पोस्ट सापडली नाही
core-embed-unsupported-nostr-event-kind = असमर्थित Nostr इव्हेंट (प्रकार { $kind })

core-notify-sent-message = संदेश पाठवला
core-notify-sent-you-a-message = आपल्याला संदेश पाठवला
core-notify-new-message = नवीन संदेश
core-notify-received-message = आपल्याला संदेश मिळाला

core-pins-pin-up-chats-unpin = आपण जास्तीत जास्त { $max } चॅट पिन करू शकता — आधी एक अनपिन करा
core-pins-chat-not-pinned = ते चॅट पिन केलेले नाही

core-profile-relays-one-vector-read = रिलेंवरील आपले प्रोफाइल Vector वाचू शकेल असे नाही, म्हणून ते जसे होते तसेच ठेवले
core-profile-find-profile-relays = आपल्या रिलेंवर आपले प्रोफाइल सापडले नाही
core-profile-read-profile-from-relays = आपल्या रिलेंवरून आपले प्रोफाइल वाचता आले नाही

core-rail-arranged-newer-version-vector = ही रेल Vector च्या नवीन आवृत्तीने लावली आहे
core-rail-holds-most-folders = रेलमध्ये जास्तीत जास्त { $max } फोल्डर असू शकतात
core-rail-no-such-folder = असा फोल्डर नाही
core-rail-no-such-row = अशी ओळ नाही
core-rail-no-such-community = अशी कम्युनिटी नाही

core-download-file-exceeds-maximum-download = फाइल कमाल डाउनलोड आकारापेक्षा मोठी आहे
core-download-cancelled = डाउनलोड रद्द केले
core-download-failed-prepare-download = डाउनलोड तयार करणे अयशस्वी
core-download-failed-save-download = डाउनलोड सेव्ह करणे अयशस्वी

core-expiry-message-already-expired = त्या संदेशाची मुदत आधीच संपली आहे

core-signer-network-changed-try-again = नेटवर्क बदलले. पुन्हा प्रयत्न करा.
core-signer-connected-yet = आपला साइनर अद्याप कनेक्ट झालेला नाही.
core-signer-invalid-bunker-url = अवैध बंकर URL: { $error }

core-start-pinned = ते पिन करता येत नाही
core-start-pins-were-arranged-newer = आपले पिन Vector च्या नवीन आवृत्तीने लावले आहेत; बदलण्यासाठी अपडेट करा
core-start-holds-up-pins = स्टार्टमध्ये जास्तीत जास्त { $max } पिन राहतात

core-sync-archive-full-chats = आर्काइव्ह भरले आहे ({ $max } चॅट)
core-sync-still-syncing-settings-try = आपल्या सेटिंग्ज अद्याप सिंक होत आहेत, थोड्या वेळाने पुन्हा प्रयत्न करा
core-sync-list-full-would-no = ही यादी भरली आहे: ती आता एका इव्हेंटमध्ये मावणार नाही

core-tor-exit-timed-out-reaching = या सर्व्हरशी संपर्क साधताना Tor एक्झिटची वेळ संपली.
core-tor-timed-out-building-path = मार्ग तयार करताना Tor ची वेळ संपली. पुन्हा प्रयत्न करा.
core-tor-server-refused-connection-from = या सर्व्हरने Tor कडून येणारे कनेक्शन नाकारले.
core-tor-no-tor-exit-allows = कोणताही Tor एक्झिट या पोर्टला परवानगी देत नाही.
core-tor-exit-find-server = Tor एक्झिटला हा सर्व्हर सापडला नाही.
core-tor-exit-reach-server = Tor एक्झिट या सर्व्हरशी संपर्क साधू शकला नाही.
core-tor-server-closed-connection = या सर्व्हरने कनेक्शन बंद केले.
core-tor-relays-busy-try-again = Tor रिले व्यस्त आहेत. पुन्हा प्रयत्न करा.
core-tor-onion-service-found = ही ओनियन सेवा सापडत नाही.
core-tor-onion-service-online-right = ही ओनियन सेवा सध्या ऑनलाइन नाही.
core-tor-reach-onion-service = या ओनियन सेवेशी संपर्क होऊ शकला नाही.
core-tor-onion-service-answered-incorrectly = या ओनियन सेवेने चुकीचे उत्तर दिले.
core-tor-onion-service-needs-key = या ओनियन सेवेला Vector कडे नसलेली कुंजी हवी आहे.
core-tor-onion-address-valid = तो ओनियन पत्ता वैध नाही.
core-tor-reach-server = Tor या सर्व्हरशी संपर्क साधू शकले नाही.
core-tor-needs-data-directories = Tor ला त्याच्या डेटा डिरेक्टरी हव्यात.
core-tor-timed-out-after = { $seconds } सेकंदांनी Tor ची वेळ संपली.
core-tor-closed-connection = Tor ने कनेक्शन बंद केले.
core-tor-program-port-tor = या पोर्टवरील प्रोग्राम Tor नाही.
core-tor-refused-vector-connection = Tor ने Vector चे कनेक्शन नाकारले.
core-tor-answered-incorrectly = Tor ने चुकीचे उत्तर दिले.
core-tor-exit-policy-refused-connection = Tor च्या एक्झिट धोरणाने हे कनेक्शन नाकारले.
core-tor-exit-reach-server-network = Tor एक्झिट या सर्व्हरच्या नेटवर्कशी संपर्क साधू शकला नाही.
core-tor-onion-service-descriptor-invalid = या ओनियन सेवेचा डिस्क्रिप्टर अवैध आहे.
core-tor-waiting-tor-port-open = पोर्ट { $port } वर Tor ची प्रतीक्षा. Tor Browser उघडा किंवा tor सुरू करा.
core-tor-waiting-tor-open-tor = Tor ची प्रतीक्षा. Tor Browser उघडा किंवा tor सुरू करा.
core-tor-vector-built-without-tor = Vector `tor` फीचरशिवाय बनवले होते.
core-tor-install-via-brew-install = `brew install obfs4proxy` ने इन्स्टॉल करा.
core-tor-install-via-apt-install = `apt install obfs4proxy` ने (किंवा आपल्या डिस्ट्रोच्या पॅकेज मॅनेजरने) इन्स्टॉल करा.
core-tor-download-obfs4proxy-exe-from = torproject.org वरून `obfs4proxy.exe` डाउनलोड करा आणि PATH मध्ये जोडा.
core-tor-obfs4-supported-android-yet = Android वर Obfs4 अद्याप समर्थित नाही.
core-tor-install-obfs4proxy-platform-add = आपल्या प्लॅटफॉर्मसाठी `obfs4proxy` इन्स्टॉल करा आणि PATH मध्ये जोडा.
core-tor-obfs4-bridges-configured-but = Obfs4 ब्रिज सेट केले आहेत पण `obfs4proxy` (किंवा `lyrebird`) सापडले नाही. { $hint }
core-tor-not-running = Tor चालू नाही

core-transfer-code-look-right-number = तो कोड बरोबर दिसत नाही. तो एक अंक आणि तीन शब्द असतो, जसे 7-orbit-lemon-stage.
core-transfer-one-code-words-check = "{ $word }" हा कोड शब्दांपैकी नाही. स्पेलिंग तपासा.
core-transfer-account-no-key-device = हलवण्यासाठी या खात्याची या डिव्हाइसवर कुंजी नाही
core-transfer-newer-transfer-replaced-one = नवीन हस्तांतरणाने हे बदलले
core-transfer-no-transfer-running = कोणतेही हस्तांतरण चालू नाही
core-transfer-codes-match-check-code = कोड जुळले नाहीत. कोड तपासा आणि पुन्हा प्रयत्न करा.
core-transfer-another-device-tried-use = दुसऱ्या डिव्हाइसने हा कोड वापरण्याचा प्रयत्न केला, म्हणून हस्तांतरण थांबले. नवीन कोडसह पुन्हा सुरू करा.
core-transfer-both-devices-signed-new = दोन्ही डिव्हाइस साइन इन आहेत. नवीन डिव्हाइसवर साइन इन स्क्रीनवर दुसऱ्या डिव्हाइसने साइन इन करा निवडा.
core-transfer-neither-device-signed-signed = कोणतेही डिव्हाइस साइन इन नाही. साइन इन असलेल्या डिव्हाइसवर सेटिंग्ज उघडा आणि दुसऱ्या डिव्हाइसवर साइन इन करा निवडा.
core-transfer-other-device-running-different = दुसरे डिव्हाइस Vector ची वेगळी आवृत्ती चालवत आहे. दोन्ही अपडेट करा आणि पुन्हा प्रयत्न करा.
core-transfer-declined-other-device = आपल्या दुसऱ्या डिव्हाइसवर हस्तांतरण नाकारले गेले.
core-transfer-account-arrive-intact-nothing = खाते अखंड पोहोचले नाही, म्हणून काहीही सेव्ह झाले नाही. पुन्हा प्रयत्न करा.
core-transfer-number-entered-wrong-too = अंक खूप वेळा चुकीचा टाकला गेला. पुन्हा सुरू करा.
core-transfer-something-went-wrong-between = डिव्हाइसमध्ये काहीतरी चुकले. पुन्हा प्रयत्न करा.
core-transfer-both-devices-same-side = दोन्ही डिव्हाइस हस्तांतरणाच्या एकाच बाजूला आहेत. एक साइन इन आणि दुसरे नवीन असले पाहिजे.
core-transfer-the-number-was-entered-wrong-too = आपल्या दुसऱ्या डिव्हाइसवर अंक खूप वेळा चुकीचा टाकला गेला. पुन्हा सुरू करा.
core-transfer-other-device-stopped-waiting = आपल्या दुसऱ्या डिव्हाइसने प्रतीक्षा थांबवली. पुन्हा सुरू करा.
core-transfer-cancelled-other-device = आपल्या दुसऱ्या डिव्हाइसवर हस्तांतरण रद्द केले गेले.
core-transfer-lost-connection-relays-check = रिलेंशी कनेक्शन तुटले. आपले कनेक्शन आणि डिव्हाइसचे घड्याळ बरोबर असल्याची खात्री करा.
core-transfer-nothing-happened-while-transfer = काही वेळ काहीच घडले नाही, म्हणून हस्तांतरण थांबले. तयार असाल तेव्हा पुन्हा सुरू करा.
core-transfer-code-expired-start-again = कोडची मुदत संपली. नवीन कोडसाठी पुन्हा सुरू करा.
core-transfer-reach-relays-check-connection = रिलेंशी संपर्क होऊ शकला नाही. आपले कनेक्शन तपासा आणि पुन्हा प्रयत्न करा.

core-network-valid-server-address = तो वैध सर्व्हर पत्ता नाही.
core-network-enter-b32-i2p-address = .b32.i2p पत्ता टाका.
core-network-enter-onion-address = .onion पत्ता टाका.
core-network-addresses-supported-yet = { $kind } पत्ते अद्याप समर्थित नाहीत.
core-network-already-running = नेटवर्क आधीच चालू आहे.
core-network-add-up-8-outproxies = आपण जास्तीत जास्त 8 आउटप्रॉक्सी जोडू शकता.
core-network-enter-name-up-32 = जास्तीत जास्त 32 वर्णांचे नाव टाका.
core-network-enter-b32-i2p-i2p = .b32.i2p किंवा .i2p पत्ता टाका.
core-network-outproxy-already-list = हा आउटप्रॉक्सी आधीच यादीत आहे.
core-network-keep-one-outproxy-turn = एक आउटप्रॉक्सी सुरू ठेवा, किंवा केवळ-I2P सुरू करा.
core-network-save-applies-until-vector = हे सेव्ह करता आले नाही. ते Vector रीस्टार्ट होईपर्यंत लागू राहते.
core-network-i2p-address = I2P पत्ता
core-network-vector-still-connecting = Vector अद्याप कनेक्ट होत आहे.
core-network-still-connecting = { $network } अद्याप कनेक्ट होत आहे.
core-network-cant-reach-tor = 127.0.0.1:{ $port } वर Tor शी संपर्क होऊ शकत नाही.
core-network-i2p-name-router-address = हे I2P नाव आपल्या राउटरच्या पत्ता पुस्तकात नाही. त्याचा .b32.i2p पत्ता वापरा.
core-network-i2p-address-online-right = हा I2P पत्ता सध्या ऑनलाइन नाही.
core-network-outproxy-reach-server = { $name } आउटप्रॉक्सी या सर्व्हरशी संपर्क साधू शकला नाही.
core-network-no-outproxy-here-allows = येथील कोणताही आउटप्रॉक्सी पोर्ट { $port } ला परवानगी देत नाही.
core-network-timed-out = वेळ संपली.
core-network-use-wss-ws-i2p = wss:// वापरा, किंवा .i2p किंवा .onion पत्त्यासाठी ws:// वापरा.
core-network-relay-url-must-include = रिले URL मध्ये होस्ट असणे आवश्यक आहे
core-network-server-only-reachable-over = हा सर्व्हर फक्त { $network } वरून पोहोचता येतो.
core-network-vector-reach-addresses-yet = Vector अद्याप { $network } पत्त्यांशी संपर्क साधू शकत नाही.
core-network-i2p-only-server-off = केवळ-I2P सुरू आहे, म्हणून हा सर्व्हर बंद आहे.
core-network-i2p-reach-bare-ip = I2P उघड्या IP पत्त्याशी संपर्क साधू शकत नाही.
core-network-local-addresses-reachable-over = स्थानिक पत्ते I2P वरून पोहोचता येत नाहीत.
core-network-blocked = ब्लॉक केले: { $detail }
core-network-inside = { $network } च्या आत
core-network-through = त्याच्या { $address } मार्गे
core-network-through-tor = Tor मार्गे
core-network-through-outproxy = { $name } आउटप्रॉक्सी मार्गे
core-network-through-an-outproxy = आउटप्रॉक्सी मार्गे
core-network-build-include = या बिल्डमध्ये { $network } नाही.
core-network-look-up-i2p-only = केवळ-I2P मोडमध्ये ते शोधता येत नाही.
core-network-relay-list = हे रिले { $noun } सूचीबद्ध करत नाही.
core-network-relay-lists = हे रिले { $noun } सूचीबद्ध करते.
core-network-checked-serves = तपासले. ते { $host } देते.
core-network-address-serve-vector-use = हा पत्ता { $host } देत नाही. Vector तो वापरणार नाही.
core-network-connect-check-address = हा पत्ता तपासण्यासाठी { $network } शी कनेक्ट करा.
core-network-server-no-yet = या सर्व्हरकडे अद्याप { $address } नाही.
core-network-cancelled = रद्द केले.

core-wallpaper-image-too-large-mb = चित्र खूप मोठे आहे ({ $size } MB). वॉलपेपर जास्तीत जास्त { $max } MB चे असू शकतात.
core-wallpaper-wallpapers-must-image-files = वॉलपेपर चित्र फाइल असले पाहिजेत.
core-wallpaper-svg-too-complex-use = तो SVG वॉलपेपर म्हणून वापरण्यासाठी खूप गुंतागुंतीचा आहे.
core-wallpaper-no-wallpaper-preview-publish = प्रकाशित करण्यासाठी वॉलपेपर पूर्वावलोकन नाही. आधी चित्र निवडा.
core-wallpaper-upload-failed = वॉलपेपर अपलोड अयशस्वी: { $error }
core-wallpaper-send-wallpaper-check-relays = वॉलपेपर पाठवता आला नाही. आपण आणि आपला संपर्क शेअर करत असलेले रिले पोहोचण्याजोगे आहेत का ते तपासा, मग पुन्हा प्रयत्न करा. ({ $error })
core-wallpaper-download-failed = वॉलपेपर डाउनलोड अयशस्वी: { $error }
core-wallpaper-remove-wallpaper-check-relays = वॉलपेपर काढता आला नाही. आपण आणि आपला संपर्क शेअर करत असलेले रिले पोहोचण्याजोगे आहेत का ते तपासा, मग पुन्हा प्रयत्न करा. ({ $error })

core-permission-read-clipboard = क्लिपबोर्ड वाचा
core-permission-write-clipboard = क्लिपबोर्डवर लिहा
core-permission-autoplay-media = मीडिया ऑटोप्ले
core-permission-screen-capture = स्क्रीन कॅप्चर
core-permission-midi-devices = MIDI डिव्हाइस
core-permission-keep-screen = स्क्रीन सुरू ठेवा
core-permission-speaker-selection = स्पीकर निवड
core-permission-light-sensor = प्रकाश सेन्सर
core-permission-access-microphone-voice-chat = व्हॉइस चॅट किंवा रेकॉर्डिंगसाठी आपला मायक्रोफोन वापरा
core-permission-access-camera-video-calls = व्हिडिओ कॉल किंवा फोटोंसाठी आपला कॅमेरा वापरा
core-permission-access-device-location = आपल्या डिव्हाइसचे स्थान वापरा
core-permission-read-text-from-clipboard = आपल्या क्लिपबोर्डवरील मजकूर वाचा
core-permission-copy-text-clipboard = आपल्या क्लिपबोर्डवर मजकूर कॉपी करा
core-permission-enter-fullscreen-mode = फुलस्क्रीन मोडमध्ये जा
core-permission-automatically-play-audio-video = ऑडिओ आणि व्हिडिओ आपोआप प्ले करा
core-permission-capture-screen-window = आपली स्क्रीन किंवा विंडो कॅप्चर करा
core-permission-connect-midi-instruments-controllers = MIDI वाद्ये आणि कंट्रोलरशी कनेक्ट करा
core-permission-play-video-floating-window = तरंगत्या विंडोत व्हिडिओ प्ले करा
core-permission-prevent-screen-from-sleeping = आपली स्क्रीन झोपण्यापासून रोखा
core-permission-choose-which-speaker-use = ऑडिओसाठी कोणता स्पीकर वापरायचा ते निवडा
core-permission-detect-device-acceleration-movement = डिव्हाइसचा वेग आणि हालचाल ओळखा
core-permission-detect-device-rotation-orientation = डिव्हाइसचे फिरणे आणि दिशा ओळखा
core-permission-access-compass-magnetic-field = होकायंत्र आणि चुंबकीय क्षेत्र डेटा वापरा
core-permission-detect-ambient-light-levels = सभोवतालच्या प्रकाशाची पातळी ओळखा
core-permission-connect-bluetooth-devices = ब्लूटूथ डिव्हाइसशी कनेक्ट करा
core-permission-camera = कॅमेरा
core-permission-location = स्थान
core-permission-fullscreen = फुलस्क्रीन
core-permission-accelerometer = एक्सेलेरोमीटर
core-permission-gyroscope = जायरोस्कोप
core-permission-magnetometer = मॅग्नेटोमीटर
core-permission-bluetooth = ब्लूटूथ

core-miniapp-listing-keeps-app-id = लिस्टिंग आपला App ID कायम ठेवते
core-miniapp-only-publisher-edit-listing = ही लिस्टिंग फक्त तिचा प्रकाशकच संपादित करू शकतो
core-miniapp-realtime-unavailable = रिअलटाइम उपलब्ध नाही: { $error }
core-miniapp-not-community-channel = कम्युनिटी चॅनेल नाही
core-miniapp-invalid-mini-app = अवैध मिनी अ‍ॅप: { $error }
core-miniapp-invalid-manifest-too-large = अवैध मॅनिफेस्ट: खूप मोठा
core-miniapp-invalid-manifest = अवैध मॅनिफेस्ट: { $error }
core-search-prepare-failed = शोध क्वेरी तयार करणे अयशस्वी: { $error }
core-search-query-failed = शोध क्वेरी चालवणे अयशस्वी: { $error }
