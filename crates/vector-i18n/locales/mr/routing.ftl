### mr: machine-drafted, awaiting review by native speakers.

routing-standard = सामान्य
routing-in-use = वापरात
routing-choose = Vector कसे जोडले जाईल ते निवडा.
routing-missing = या बिल्डमध्ये { $network } समाविष्ट नाही.
routing-direct-note = रिले आणि सर्व्हरशी थेट जोडते.
routing-connected = जोडले.
routing-bootstrapping-at = बूटस्ट्रॅप होत आहे { $percent }%…
routing-bootstrapping = बूटस्ट्रॅप होत आहे…
routing-failed = सुरू होऊ शकले नाही.
routing-starting = सुरू होत आहे…
routing-connected-inside = फक्त I2P आत जोडले.
routing-finding-router = तुमचा राउटर शोधत आहे…
routing-building-tunnels = टनेल बनवत आहे…
routing-not-in-use = वापरात नाही.
routing-held-call = नेटवर्क बदलण्यासाठी कॉल संपवा.
routing-held-tor = Tor चे कनेक्शन पूर्ण होईपर्यंत थांबा.
routing-retrying-in = { $seconds } से. मध्ये पुन्हा प्रयत्न.
routing-retry-now = आता पुन्हा प्रयत्न करा
routing-retry = पुन्हा प्रयत्न करा
routing-choose-title = नेटवर्क निवडा
routing-tor-title = रहदारी Tor मार्फत पाठवा
routing-direct-title = थेट कनेक्शन
routing-route-through = रहदारी { $network } मार्फत पाठवा
routing-spoken-connected = { $network } जोडले.
routing-spoken-failed = { $network } सुरू होऊ शकले नाही.
routing-spoken-connecting = { $network } जोडत आहे.
routing-visit-tor = torproject.org ला भेट द्या
routing-use = { $network } वापरा

## Tor

routing-tor-external = सुरू असलेले Tor वापरा
routing-save = सेव्ह करा
routing-find = शोधा
routing-port = पोर्ट
routing-found-tor-browser = पोर्ट { $port } वर Tor Browser सापडला.
routing-found-tor = पोर्ट { $port } वर Tor सापडले.
routing-no-tor = Tor सापडले नाही. Tor Browser उघडा किंवा tor सुरू करा.
routing-bridges = ब्रिज वापरा
routing-multi-circuit = मल्टी-सर्किट
routing-bridges-none = कोणतेही ब्रिज कॉन्फिगर केलेले नाहीत.
routing-bridges-count = { $count ->
    [one] { $count } ब्रिज कॉन्फिगर केला
   *[other] { $count } ब्रिज कॉन्फिगर केले
}
routing-obfs4-missing = obfs4 ब्रिजसाठी obfs4proxy इन्स्टॉल केलेले असावे लागते. ते उपलब्ध होईपर्यंत सेव्ह करणे अयशस्वी होईल.
routing-bridges-hint = प्रत्येक ओळीत एक ब्रिज. obfs4 शिफारस केलेले (DPI टाळते). खाजगी ब्रिजसाठी साधे IP:port फिंगरप्रिंटही चालते.
routing-bridges-get = ब्रिज bridges.torproject.org वरून मिळवा.
routing-apply-reconnect = लागू करा आणि पुन्हा जोडा
routing-circuit-new-tip = नवीन सर्किट बनवा
routing-circuit-new = नवीन
routing-circuits = सर्किट
routing-circuit-active = सक्रिय सर्किट
routing-circuits-external = ते Tor सर्किट बनवते. नवीन केल्यास प्रत्येक सर्व्हरला नवे मिळते.
routing-circuits-active = { $count ->
    [one] सक्रिय सर्किट
   *[other] सक्रिय सर्किट
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } होस्टवर. प्रत्येकाचे सर्किट त्याच्या माहितीत आहे.
   *[other] { $hosts } रिले आणि सर्व्हरवर. प्रत्येकाचे सर्किट त्याच्या माहितीत आहे.
}
routing-circuit-building = सर्किट बनवत आहे…
routing-circuit-failed = अयशस्वी: { $error }
routing-circuit-none = कोणतेही सक्रिय सर्किट नाही.
routing-hop-guard = गार्ड
routing-hop-middle = मिडल
routing-hop-exit = एक्झिट
routing-hop-onion = Onion
routing-hop-rendezvous = रेंडेझव्हूस
routing-hop-bridge = { $position } · ब्रिज

## I2P

routing-connection = कनेक्शन
routing-test = चाचणी
routing-router = राउटर
routing-signs-in-as = { $user } म्हणून साइन इन करते.
routing-remove = काढा
routing-sam-password = SAM पासवर्ड
routing-username = वापरकर्तानाव
routing-password = पासवर्ड
routing-add-sam-password = SAM पासवर्ड जोडा
routing-address = पत्ता
routing-address-account = तुमचे रिले
routing-address-shared = इतर सर्व्हर
routing-new-address = नवीन पत्ता
routing-renew = नवीन करा
routing-i2p-only = फक्त I2P
routing-stranded = तुमचा एकही रिले I2P वर नाही.
routing-open-network = खुले नेटवर्क
routing-only-note = फक्त I2P सर्व्हर आणि तुम्ही जोडलेले I2P पत्ते.
routing-outproxies = आउटप्रॉक्सी
routing-reset = रीसेट करा
routing-move-up = वर हलवा
routing-move-down = खाली हलवा
routing-stale = शेवटची ज्ञात स्थिती. I2P जोडलेले नाही.
routing-on = सुरू
routing-off = बंद
routing-name = नाव
routing-add-outproxy = आउटप्रॉक्सी जोडा
routing-outproxies-max = तुम्ही जास्तीत जास्त { $count } आउटप्रॉक्सी जोडू शकता.
routing-foot = SAM सुरू असलेल्या i2pd किंवा Java I2P सोबत चालते.
routing-health-untried = प्रयत्न केलेला नाही
routing-health-resting = { $minutes } मि. विश्रांती
routing-health-failing = अयशस्वी होत आहे
routing-health-ok = ठीक
routing-health-ok-except = ठीक, पोर्ट { $ports } वगळता
routing-health-refuses = पोर्ट { $ports } नाकारतो
routing-health-unreached = अजून पोहोचलेला नाही

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P राउटर उत्तर देत नाही.
routing-notice-sam-refused = तो पोर्ट I2P राउटर नाही.
routing-notice-sam-too-old = I2P राउटर Vector साठी खूप जुना आहे.
routing-notice-sam-auth-required = I2P राउटर पासवर्ड मागतो.
routing-notice-sam-auth-failed = I2P राउटरने पासवर्ड नाकारला.
routing-notice-session-failed = I2P राउटर सेशन उघडू शकला नाही.
routing-notice-session-lost = I2P शी पुन्हा जोडत आहे.
routing-notice-tor-failed = Tor जोडले जाऊ शकले नाही.
routing-notice-not-starting = { $network } सुरू होत नाही.
routing-notice-unnamed-not-starting = नेटवर्क सुरू होत नाही.
routing-notice-stranded = फक्त I2P सुरू आहे आणि तुमचा एकही रिले I2P वर नाही.
routing-notice-no-outproxy = सध्या कोणताही आउटप्रॉक्सी पोहोचण्यायोग्य नाही.

## Routing's popups, toasts and notes

routing-new-address-toast = नवीन I2P पत्ता वापरात.
routing-port-auto = ऑटो
routing-i2p-only-ask = फक्त I2P सुरू करायचे?
routing-i2p-only-ask-text = तुमचा एकही रिले I2P वर नाही. तरीही फक्त I2P सुरू करायचे?
routing-i2p-only-ask-confirm = सुरू करा
routing-outproxy-remove-ask = { $name } काढायचा?
routing-outproxy-remove-text = Vector हा आउटप्रॉक्सी वापरणे थांबवते.
routing-outproxies-reset-ask = अंगभूत आउटप्रॉक्सी वापरायचे?
routing-outproxies-reset-own = तुमचे स्वतःचे आउटप्रॉक्सी काढले जातात.
routing-outproxies-reset-order = अंगभूत क्रम परत येतो.
routing-address-copied = पत्ता कॉपी केला
routing-no-router = पोर्ट { $port } वर कोणत्याही I2P राउटरने उत्तर दिले नाही.
routing-switch-i2p-ask = I2P वर जायचे?
routing-switch-i2p-text = { $reason } तरीही बदलायचे?
routing-switch = बदला
routing-keep-realtime-ask = तुमचे मिनी अ‍ॅप सेशन ठेवायचे?
routing-keep-realtime-text = ते { $network } च्या बाहेर थेट जोडते.
routing-keep-realtime-end = सर्व काही { $network } वर ठेवण्यासाठी ते संपवा.
routing-keep = ठेवा
routing-end = संपवा
routing-bridges-add-apply = ब्रिज ओळी जोडा, मग लागू करा.
routing-bridges-add-save = ब्रिज ओळी जोडा, मग सेव्ह करा.
routing-bridges-enabling = ब्रिज सुरू करत आहे, पुन्हा जोडत आहे…
routing-bridges-disabling = ब्रिज बंद करत आहे, पुन्हा जोडत आहे…
routing-bridges-applying = लागू करत आहे आणि पुन्हा जोडत आहे…
routing-bridges-saving = सेव्ह करत आहे…
routing-bridges-enabled = ब्रिज सुरू केले. Tor पुन्हा जोडले.
routing-bridges-disabled = ब्रिज बंद केले. Tor थेट पुन्हा जोडले.
routing-bridges-on = ब्रिज सुरू. Tor त्यांच्यामार्फत जोडेल.
routing-bridges-off = ब्रिज बंद. Tor थेट जोडेल.
routing-bridges-saved = ब्रिज सेव्ह केले. Tor ते वापरेल.
routing-bridges-applied = ब्रिज लागू केले. Tor पुन्हा जोडले.
routing-port-range = 1 ते 65535 मधील पोर्ट टाका.

## Why a network change was refused

routing-pref-not-loaded = नेटवर्क पसंती लोड झालेली नाही.
routing-change-before-login = नेटवर्क येथे फक्त साइन इन करण्यापूर्वी बदलता येते.
routing-finish-signer = आधी साइनर कनेक्शन पूर्ण करा किंवा रद्द करा.
routing-end-call = नेटवर्क बदलण्यासाठी कॉल संपवा.
routing-save-failed = नेटवर्क निवड सेव्ह करता आली नाही. Vector पुन्हा सुरू होईपर्यंत ती लागू राहते.
routing-alias-needs-network = हा पत्ता तपासण्यासाठी Tor किंवा I2P वापरा.
routing-alias-own-relays = Vector हे फक्त तुमच्या स्वतःच्या रिलेंसाठी शोधते.
routing-tor-before-login = Tor येथे फक्त साइन इन करण्यापूर्वी बदलता येते.
routing-circuit-timeout = Timed out building/reading circuit (20s)
