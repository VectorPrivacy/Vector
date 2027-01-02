### hi: machine-drafted, awaiting review by native speakers.

routing-standard = स्टैंडर्ड
routing-in-use = इस्तेमाल में
routing-choose = चुनें कि Vector कैसे कनेक्ट हो।
routing-missing = इस बिल्ड में { $network } शामिल नहीं है।
routing-direct-note = रिले और सर्वर से सीधे कनेक्ट होता है।
routing-connected = कनेक्ट है।
routing-bootstrapping-at = शुरू हो रहा है: { $percent }%…
routing-bootstrapping = शुरू हो रहा है…
routing-failed = शुरू नहीं हो सका।
routing-starting = शुरू हो रहा है…
routing-connected-inside = सिर्फ़ I2P के अंदर कनेक्ट है।
routing-finding-router = आपका राउटर खोज रहे हैं…
routing-building-tunnels = टनल बन रही हैं…
routing-not-in-use = इस्तेमाल में नहीं।
routing-held-call = नेटवर्क बदलने के लिए कॉल खत्म करें।
routing-held-tor = Tor के कनेक्ट होने तक रुकें।
routing-retrying-in = { $seconds } सेकंड में फिर कोशिश होगी।
routing-retry-now = अभी फिर कोशिश करें
routing-retry = फिर कोशिश करें
routing-choose-title = नेटवर्क चुनें
routing-tor-title = ट्रैफ़िक Tor से भेजें
routing-direct-title = डायरेक्ट कनेक्शन
routing-route-through = ट्रैफ़िक { $network } से भेजें
routing-spoken-connected = { $network } कनेक्ट हो गया।
routing-spoken-failed = { $network } शुरू नहीं हो सका।
routing-spoken-connecting = { $network } कनेक्ट हो रहा है।
routing-visit-tor = torproject.org पर जाएँ
routing-use = { $network } इस्तेमाल करें

## Tor

routing-tor-external = पहले से चल रहा Tor इस्तेमाल करें
routing-save = सेव करें
routing-find = खोजें
routing-port = पोर्ट
routing-found-tor-browser = पोर्ट { $port } पर Tor Browser मिला।
routing-found-tor = पोर्ट { $port } पर Tor मिला।
routing-no-tor = Tor नहीं मिला। Tor Browser खोलें या tor शुरू करें।
routing-bridges = ब्रिज इस्तेमाल करें
routing-multi-circuit = अलग-अलग सर्किट
routing-bridges-none = कोई ब्रिज सेट नहीं है।
routing-bridges-count = { $count ->
    [one] { $count } ब्रिज सेट है
   *[other] { $count } ब्रिज सेट हैं
}
routing-obfs4-missing = obfs4 ब्रिज के लिए obfs4proxy इंस्टॉल होना ज़रूरी है। उसके बिना सेव नहीं होगा।
routing-bridges-hint = हर लाइन में एक ब्रिज लिखें। obfs4 सबसे अच्छा है (DPI से बच निकलता है)। प्राइवेट ब्रिज के लिए सादा IP:port fingerprint भी चलेगा।
routing-bridges-get = ब्रिज bridges.torproject.org से लें।
routing-apply-reconnect = लागू करके फिर कनेक्ट करें
routing-circuit-new-tip = नया सर्किट बनाएँ
routing-circuit-new = नया
routing-circuits = सर्किट
routing-circuit-active = चालू सर्किट
routing-circuits-external = सर्किट वही Tor बनाता है। “नया” दबाने पर हर सर्वर को नया सर्किट मिलता है।
routing-circuits-active = { $count ->
    [one] चालू सर्किट
   *[other] चालू सर्किट
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } होस्ट पर। हर एक का सर्किट उसकी जानकारी में दिखता है।
   *[other] { $hosts } रिले और सर्वर पर। हर एक का सर्किट उसकी जानकारी में दिखता है।
}
routing-circuit-building = सर्किट बन रहा है…
routing-circuit-failed = नहीं हो सका: { $error }
routing-circuit-none = कोई सर्किट चालू नहीं है।
routing-hop-guard = गार्ड
routing-hop-middle = मिडिल
routing-hop-exit = एग्ज़िट
routing-hop-onion = Onion
routing-hop-rendezvous = रेंडेज़वू
routing-hop-bridge = { $position } · ब्रिज

## I2P

routing-connection = कनेक्शन
routing-test = टेस्ट
routing-router = राउटर
routing-signs-in-as = { $user } के तौर पर साइन इन होता है।
routing-remove = हटाएँ
routing-sam-password = SAM पासवर्ड
routing-username = यूज़रनेम
routing-password = पासवर्ड
routing-add-sam-password = SAM पासवर्ड जोड़ें
routing-address = पता
routing-address-account = आपके रिले
routing-address-shared = दूसरे सर्वर
routing-new-address = नया पता
routing-renew = नया लें
routing-i2p-only = सिर्फ़ I2P
routing-stranded = आपका कोई भी रिले I2P पर नहीं है।
routing-open-network = पूरा इंटरनेट
routing-only-note = सिर्फ़ I2P सर्वर और आपके जोड़े I2P पते।
routing-outproxies = आउटप्रॉक्सी
routing-reset = रीसेट करें
routing-move-up = ऊपर ले जाएँ
routing-move-down = नीचे ले जाएँ
routing-stale = पिछली जानकारी। I2P अभी कनेक्ट नहीं है।
routing-on = चालू
routing-off = बंद
routing-name = नाम
routing-add-outproxy = आउटप्रॉक्सी जोड़ें
routing-outproxies-max = आप ज़्यादा से ज़्यादा { $count } आउटप्रॉक्सी जोड़ सकते हैं।
routing-foot = i2pd या Java I2P के साथ चलता है, बस उसमें SAM चालू हो।
routing-health-untried = अभी आज़माया नहीं
routing-health-resting = { $minutes } मिनट के लिए रुका है
routing-health-failing = काम नहीं कर रहा
routing-health-ok = ठीक है
routing-health-ok-except = ठीक है, पोर्ट { $ports } छोड़कर
routing-health-refuses = पोर्ट { $ports } पर कनेक्ट नहीं होने देता
routing-health-unreached = अभी तक कनेक्ट नहीं हुआ

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P राउटर से जवाब नहीं आ रहा।
routing-notice-sam-refused = इस पोर्ट पर I2P राउटर नहीं है।
routing-notice-sam-too-old = यह I2P राउटर बहुत पुराना है, Vector के साथ नहीं चलेगा।
routing-notice-sam-auth-required = I2P राउटर को पासवर्ड चाहिए।
routing-notice-sam-auth-failed = I2P राउटर ने पासवर्ड नहीं माना।
routing-notice-session-failed = I2P राउटर सेशन शुरू नहीं कर सका।
routing-notice-session-lost = I2P से फिर कनेक्ट हो रहा है।
routing-notice-tor-failed = Tor कनेक्ट नहीं हो सका।
routing-notice-not-starting = { $network } शुरू नहीं हो रहा।
routing-notice-unnamed-not-starting = नेटवर्क शुरू नहीं हो रहा।
routing-notice-stranded = “सिर्फ़ I2P” चालू है और आपका कोई भी रिले I2P पर नहीं है।
routing-notice-no-outproxy = अभी किसी आउटप्रॉक्सी से कनेक्ट नहीं हो पा रहा।

## Routing's popups, toasts and notes

routing-new-address-toast = अब नया I2P पता इस्तेमाल हो रहा है।
routing-port-auto = ऑटो
routing-i2p-only-ask = “सिर्फ़ I2P” चालू करें?
routing-i2p-only-ask-text = आपका कोई भी रिले I2P पर नहीं है। फिर भी “सिर्फ़ I2P” चालू करें?
routing-i2p-only-ask-confirm = चालू करें
routing-outproxy-remove-ask = { $name } को हटाएँ?
routing-outproxy-remove-text = Vector यह आउटप्रॉक्सी इस्तेमाल करना बंद कर देगा।
routing-outproxies-reset-ask = Vector के अपने आउटप्रॉक्सी इस्तेमाल करें?
routing-outproxies-reset-own = आपके जोड़े हुए आउटप्रॉक्सी हट जाएँगे।
routing-outproxies-reset-order = पहले वाला क्रम वापस आ जाएगा।
routing-address-copied = पता कॉपी हो गया
routing-no-router = पोर्ट { $port } पर कोई I2P राउटर नहीं मिला।
routing-switch-i2p-ask = I2P पर स्विच करें?
routing-switch-i2p-text = { $reason } फिर भी स्विच करें?
routing-switch = स्विच करें
routing-keep-realtime-ask = मिनी ऐप का सेशन चालू रखें?
routing-keep-realtime-text = यह सीधे कनेक्ट होता है, { $network } से होकर नहीं।
routing-keep-realtime-end = सब कुछ { $network } से ही भेजना हो, तो इसे खत्म करें।
routing-keep = चालू रखें
routing-end = खत्म करें
routing-bridges-add-apply = ब्रिज की लाइनें जोड़ें, फिर “लागू करके फिर कनेक्ट करें” दबाएँ।
routing-bridges-add-save = ब्रिज की लाइनें जोड़ें, फिर “सेव करें” दबाएँ।
routing-bridges-enabling = ब्रिज चालू करके फिर कनेक्ट कर रहे हैं…
routing-bridges-disabling = ब्रिज बंद करके फिर कनेक्ट कर रहे हैं…
routing-bridges-applying = लागू करके फिर कनेक्ट कर रहे हैं…
routing-bridges-saving = सेव हो रहा है…
routing-bridges-enabled = ब्रिज चालू हो गए। Tor फिर कनेक्ट हो गया।
routing-bridges-disabled = ब्रिज बंद हो गए। Tor अब सीधे कनेक्ट है।
routing-bridges-on = ब्रिज चालू हैं। Tor इन्हीं से कनेक्ट होगा।
routing-bridges-off = ब्रिज बंद हैं। Tor सीधे कनेक्ट होगा।
routing-bridges-saved = ब्रिज सेव हो गए। Tor इन्हें इस्तेमाल करेगा।
routing-bridges-applied = ब्रिज लागू हो गए। Tor फिर कनेक्ट हो गया।
routing-port-range = 1 से 65535 के बीच कोई पोर्ट डालें।

## Why a network change was refused

routing-pref-not-loaded = नेटवर्क सेटिंग अभी लोड नहीं हुई है।
routing-change-before-login = यहाँ नेटवर्क सिर्फ़ साइन इन से पहले बदला जा सकता है।
routing-finish-signer = पहले साइनर से कनेक्ट होना पूरा करें या रद्द करें।
routing-end-call = नेटवर्क बदलने के लिए कॉल खत्म करें।
routing-save-failed = आपका चुना नेटवर्क सेव नहीं हो सका। Vector रीस्टार्ट होने तक यही चलेगा।
routing-alias-needs-network = यह पता जाँचने के लिए Tor या I2P चालू करें।
routing-alias-own-relays = Vector ये पते सिर्फ़ आपके अपने रिले के लिए खोजता है।
routing-tor-before-login = यहाँ Tor सिर्फ़ साइन इन से पहले चालू या बंद किया जा सकता है।
routing-circuit-timeout = सर्किट की जानकारी 20 सेकंड में नहीं मिली
