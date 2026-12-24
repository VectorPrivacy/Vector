### mr: machine-drafted, awaiting review by native speakers.

routing-standard = स्टँडर्ड
routing-in-use = सध्या वापरात
routing-choose = Vector ने कसे कनेक्ट व्हायचे ते निवडा.
routing-missing = Vector च्या या बिल्डमध्ये { $network } नाही.
routing-direct-note = रिले आणि सर्व्हरशी थेट कनेक्ट होते.
routing-connected = कनेक्ट झाले.
routing-bootstrapping-at = सुरू होत आहे… { $percent }%
routing-bootstrapping = सुरू होत आहे…
routing-failed = सुरू होऊ शकले नाही.
routing-starting = सुरू होत आहे…
routing-connected-inside = फक्त I2P च्या आत कनेक्ट झाले.
routing-finding-router = तुमचा राउटर शोधत आहे…
routing-building-tunnels = टनेल बनवत आहे…
routing-not-in-use = वापरात नाही.
routing-held-call = नेटवर्क बदलण्यासाठी कॉल संपवा.
routing-held-tor = Tor कनेक्ट होईपर्यंत थांबा.
routing-retrying-in = { $seconds } सेकंदांत पुन्हा प्रयत्न.
routing-retry-now = आता पुन्हा प्रयत्न करा
routing-retry = पुन्हा प्रयत्न करा
routing-choose-title = नेटवर्क निवडा
routing-tor-title = सर्व ट्रॅफिक Tor मधून पाठवा
routing-direct-title = थेट कनेक्शन
routing-route-through = सर्व ट्रॅफिक { $network } मधून पाठवा
routing-spoken-connected = { $network } कनेक्ट झाले.
routing-spoken-failed = { $network } सुरू होऊ शकले नाही.
routing-spoken-connecting = { $network } कनेक्ट होत आहे.
routing-visit-tor = torproject.org उघडा
routing-use = { $network } वापरा

## Tor

routing-tor-external = सुरू असलेले Tor वापरा
routing-save = सेव्ह करा
routing-find = शोधा
routing-port = पोर्ट
routing-found-tor-browser = पोर्ट { $port } वर Tor Browser सापडले.
routing-found-tor = पोर्ट { $port } वर Tor सापडले.
routing-no-tor = Tor सापडले नाही. Tor Browser उघडा किंवा tor सुरू करा.
routing-bridges = ब्रिज वापरा
routing-multi-circuit = मल्टी-सर्किट
routing-bridges-none = अजून ब्रिज सेट केलेले नाहीत.
routing-bridges-count = { $count ->
    [one] { $count } ब्रिज सेट केला आहे
   *[other] { $count } ब्रिज सेट केले आहेत
}
routing-obfs4-missing = obfs4 ब्रिजसाठी obfs4proxy इंस्टॉल असावे लागते. ते नसेल तोपर्यंत सेव्ह करता येणार नाही.
routing-bridges-hint = प्रत्येक ओळीत एक ब्रिज. obfs4 वापरणे चांगले (ते DPI चुकवते). खाजगी ब्रिजसाठी साधे IP:port fingerprint देखील चालते.
routing-bridges-get = bridges.torproject.org वर ब्रिज मिळतात.
routing-apply-reconnect = लागू करा आणि पुन्हा कनेक्ट करा
routing-circuit-new-tip = नवीन सर्किट बनवा
routing-circuit-new = नवीन
routing-circuits = सर्किट
routing-circuit-active = सुरू असलेले सर्किट
routing-circuits-external = सर्किट ते Tor च बनवते. 'नवीन' दाबल्यास प्रत्येक सर्व्हरला नवे सर्किट मिळते.
routing-circuits-active = { $count ->
    [one] सर्किट सुरू आहे
   *[other] सर्किट सुरू आहेत
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } सर्व्हरसाठी. त्याचे सर्किट त्याच्या माहितीत दिसते.
   *[other] { $hosts } रिले आणि सर्व्हरसाठी. प्रत्येकाचे सर्किट त्याच्या माहितीत दिसते.
}
routing-circuit-building = सर्किट बनवत आहे…
routing-circuit-failed = जमले नाही: { $error }
routing-circuit-none = एकही सर्किट सुरू नाही.
routing-hop-guard = गार्ड
routing-hop-middle = मिडल
routing-hop-exit = एक्झिट
routing-hop-onion = Onion
routing-hop-rendezvous = रॉन्देव्हू
routing-hop-bridge = { $position } · ब्रिज

## I2P

routing-connection = कनेक्शन
routing-test = चाचणी
routing-router = राउटर
routing-signs-in-as = { $user } या नावाने साइन इन होते.
routing-remove = काढा
routing-sam-password = SAM पासवर्ड
routing-username = युजरनेम
routing-password = पासवर्ड
routing-add-sam-password = SAM पासवर्ड जोडा
routing-address = पत्ता
routing-address-account = तुमचे रिले
routing-address-shared = इतर सर्व्हर
routing-new-address = नवीन पत्ता
routing-renew = नवीन घ्या
routing-i2p-only = फक्त I2P
routing-stranded = तुमचा एकही रिले I2P वर नाही.
routing-open-network = खुले इंटरनेट
routing-only-note = फक्त I2P सर्व्हर आणि तुम्ही जोडलेले I2P पत्ते.
routing-outproxies = आउटप्रॉक्सी
routing-reset = रीसेट करा
routing-move-up = वर हलवा
routing-move-down = खाली हलवा
routing-stale = शेवटची माहिती. I2P कनेक्ट झालेले नाही.
routing-on = सुरू
routing-off = बंद
routing-name = नाव
routing-add-outproxy = आउटप्रॉक्सी जोडा
routing-outproxies-max = जास्तीत जास्त { $count } आउटप्रॉक्सी जोडता येतात.
routing-foot = SAM सुरू असलेल्या i2pd किंवा Java I2P सोबत चालते.
routing-health-untried = अजून वापरून पाहिलेला नाही
routing-health-resting = { $minutes } मि. थांबला आहे
routing-health-failing = चालत नाही
routing-health-ok = ठीक
routing-health-ok-except = ठीक, पण पोर्ट { $ports } नाही
routing-health-refuses = पोर्ट { $ports } नाकारतो
routing-health-unreached = अजून संपर्क झालेला नाही

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P राउटर प्रतिसाद देत नाही.
routing-notice-sam-refused = त्या पोर्टवर I2P राउटर नाही.
routing-notice-sam-too-old = हा I2P राउटर Vector साठी खूप जुना आहे.
routing-notice-sam-auth-required = I2P राउटरला पासवर्ड हवा आहे.
routing-notice-sam-auth-failed = I2P राउटरने पासवर्ड नाकारला.
routing-notice-session-failed = I2P राउटरला सेशन सुरू करता आले नाही.
routing-notice-session-lost = I2P शी पुन्हा कनेक्ट होत आहे.
routing-notice-tor-failed = Tor कनेक्ट होऊ शकले नाही.
routing-notice-not-starting = { $network } सुरू होत नाही.
routing-notice-unnamed-not-starting = नेटवर्क सुरू होत नाही.
routing-notice-stranded = 'फक्त I2P' सुरू आहे आणि तुमचा एकही रिले I2P वर नाही.
routing-notice-no-outproxy = सध्या कोणत्याही आउटप्रॉक्सीशी संपर्क होत नाही.

## Routing's popups, toasts and notes

routing-new-address-toast = आता नवीन I2P पत्ता वापरात आहे.
routing-port-auto = ऑटो
routing-i2p-only-ask = 'फक्त I2P' सुरू करायचे?
routing-i2p-only-ask-text = तुमचा एकही रिले I2P वर नाही. तरीही 'फक्त I2P' सुरू करायचे?
routing-i2p-only-ask-confirm = सुरू करा
routing-outproxy-remove-ask = '{ $name }' काढायचा?
routing-outproxy-remove-text = Vector हा आउटप्रॉक्सी वापरणार नाही.
routing-outproxies-reset-ask = Vector चे मूळ आउटप्रॉक्सी वापरायचे?
routing-outproxies-reset-own = तुम्ही जोडलेले आउटप्रॉक्सी काढले जातील.
routing-outproxies-reset-order = मूळ क्रम परत येईल.
routing-address-copied = पत्ता कॉपी केला
routing-no-router = पोर्ट { $port } वर I2P राउटर सापडला नाही.
routing-switch-i2p-ask = I2P वर जायचे?
routing-switch-i2p-text = { $reason } तरीही बदलायचे?
routing-switch = बदला
routing-keep-realtime-ask = मिनी अ‍ॅपचे सेशन सुरू ठेवायचे?
routing-keep-realtime-text = ते { $network } न वापरता थेट कनेक्ट होते.
routing-keep-realtime-end = सर्व काही { $network } मधूनच जावे असे वाटत असेल तर ते संपवा.
routing-keep = सुरू ठेवा
routing-end = संपवा
routing-bridges-add-apply = ब्रिजच्या ओळी जोडा, मग लागू करा.
routing-bridges-add-save = ब्रिजच्या ओळी जोडा, मग सेव्ह करा.
routing-bridges-enabling = ब्रिज सुरू करून पुन्हा कनेक्ट होत आहे…
routing-bridges-disabling = ब्रिज बंद करून पुन्हा कनेक्ट होत आहे…
routing-bridges-applying = लागू करून पुन्हा कनेक्ट होत आहे…
routing-bridges-saving = सेव्ह करत आहे…
routing-bridges-enabled = ब्रिज सुरू केले. Tor पुन्हा कनेक्ट झाले.
routing-bridges-disabled = ब्रिज बंद केले. Tor आता थेट कनेक्ट झाले.
routing-bridges-on = ब्रिज सुरू आहेत. Tor त्यांच्यामार्फत कनेक्ट होईल.
routing-bridges-off = ब्रिज बंद आहेत. Tor थेट कनेक्ट होईल.
routing-bridges-saved = ब्रिज सेव्ह केले. Tor ते वापरेल.
routing-bridges-applied = ब्रिज लागू केले. Tor पुन्हा कनेक्ट झाले.
routing-port-range = 1 ते 65535 मधला पोर्ट टाका.

## Why a network change was refused

routing-pref-not-loaded = नेटवर्कची निवड अजून लोड झालेली नाही.
routing-change-before-login = इथे नेटवर्क फक्त साइन इन करण्याआधी बदलता येते.
routing-finish-signer = आधी साइनर कनेक्शन पूर्ण करा किंवा रद्द करा.
routing-end-call = नेटवर्क बदलण्यासाठी कॉल संपवा.
routing-save-failed = नेटवर्कची निवड सेव्ह करता आली नाही. Vector पुन्हा सुरू करेपर्यंतच ती लागू राहील.
routing-alias-needs-network = हा पत्ता तपासण्यासाठी Tor किंवा I2P वापरा.
routing-alias-own-relays = Vector हे पत्ते फक्त तुमच्या स्वतःच्या रिलेसाठी शोधते.
routing-tor-before-login = इथे Tor फक्त साइन इन करण्याआधी बदलता येते.
routing-circuit-timeout = Tor सर्किट बनवायला खूप वेळ लागला (20 से.)
