### hi: machine-drafted, awaiting review by native speakers.

routing-standard = स्टैंडर्ड
routing-in-use = इस्तेमाल में
routing-choose = चुनें कि Vector कैसे कनेक्ट हो।
routing-missing = इस बिल्ड में { $network } शामिल नहीं है।
routing-direct-note = रिले और सर्वर से सीधे कनेक्ट होता है।
routing-connected = कनेक्टेड।
routing-bootstrapping-at = बूटस्ट्रैप हो रहा है { $percent }%…
routing-bootstrapping = बूटस्ट्रैप हो रहा है…
routing-failed = शुरू नहीं हो सका।
routing-starting = शुरू हो रहा है…
routing-connected-inside = सिर्फ़ I2P के अंदर कनेक्टेड।
routing-finding-router = आपका राउटर खोजा जा रहा है…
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
routing-spoken-connected = { $network } कनेक्टेड।
routing-spoken-failed = { $network } शुरू नहीं हो सका।
routing-spoken-connecting = { $network } कनेक्ट हो रहा है।
routing-visit-tor = torproject.org पर जाएँ
routing-use = { $network } इस्तेमाल करें

## Tor

routing-tor-external = चालू Tor इस्तेमाल करें
routing-save = सेव करें
routing-find = खोजें
routing-port = पोर्ट
routing-found-tor-browser = पोर्ट { $port } पर Tor Browser मिला।
routing-found-tor = पोर्ट { $port } पर Tor मिला।
routing-no-tor = कोई Tor नहीं मिला। Tor Browser खोलें या tor शुरू करें।
routing-bridges = ब्रिज इस्तेमाल करें
routing-multi-circuit = मल्टी-सर्किट
routing-bridges-none = कोई ब्रिज कॉन्फ़िगर नहीं है।
routing-bridges-count = { $count ->
    [one] { $count } ब्रिज कॉन्फ़िगर है
   *[other] { $count } ब्रिज कॉन्फ़िगर हैं
}
routing-obfs4-missing = obfs4 ब्रिज के लिए obfs4proxy इंस्टॉल होना चाहिए। उपलब्ध होने तक सेव करना विफल रहेगा।
routing-bridges-hint = हर लाइन में एक ब्रिज। obfs4 की सलाह दी जाती है (DPI को पार करता है)। निजी ब्रिज के लिए सादा IP:port फ़िंगरप्रिंट भी चलता है।
routing-bridges-get = ब्रिज bridges.torproject.org से लें।
routing-apply-reconnect = लागू करें और फिर कनेक्ट करें
routing-circuit-new-tip = नया सर्किट बनाएँ
routing-circuit-new = नया
routing-circuits = सर्किट
routing-circuit-active = सक्रिय सर्किट
routing-circuits-external = वह Tor सर्किट बनाता है। नया दबाने पर हर सर्वर को नया सर्किट मिलता है।
routing-circuits-active = { $count ->
    [one] सक्रिय सर्किट
   *[other] सक्रिय सर्किट
}
routing-circuits-across = { $hosts ->
    [one] { $hosts } होस्ट पर। हर एक का सर्किट उसकी जानकारी में है।
   *[other] { $hosts } रिले और सर्वर पर। हर एक का सर्किट उसकी जानकारी में है।
}
routing-circuit-building = सर्किट बन रहा है…
routing-circuit-failed = विफल: { $error }
routing-circuit-none = कोई सक्रिय सर्किट नहीं।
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
routing-signs-in-as = { $user } के रूप में साइन इन करता है।
routing-remove = हटाएँ
routing-sam-password = SAM पासवर्ड
routing-username = यूज़रनेम
routing-password = पासवर्ड
routing-add-sam-password = SAM पासवर्ड जोड़ें
routing-address = पता
routing-address-account = आपके रिले
routing-address-shared = दूसरे सर्वर
routing-new-address = नया पता
routing-renew = नया करें
routing-i2p-only = सिर्फ़ I2P
routing-stranded = आपका कोई भी रिले I2P पर नहीं है।
routing-open-network = खुला नेटवर्क
routing-only-note = सिर्फ़ I2P सर्वर और आपके जोड़े I2P पते।
routing-outproxies = आउटप्रॉक्सी
routing-reset = रीसेट
routing-move-up = ऊपर ले जाएँ
routing-move-down = नीचे ले जाएँ
routing-stale = आख़िरी ज्ञात स्थिति। I2P कनेक्टेड नहीं है।
routing-on = चालू
routing-off = बंद
routing-name = नाम
routing-add-outproxy = आउटप्रॉक्सी जोड़ें
routing-outproxies-max = आप { $count } तक आउटप्रॉक्सी जोड़ सकते हैं।
routing-foot = SAM चालू करके i2pd या Java I2P के साथ काम करता है।
routing-health-untried = आज़माया नहीं गया
routing-health-resting = { $minutes } मिनट आराम
routing-health-failing = विफल हो रहा है
routing-health-ok = ठीक
routing-health-ok-except = ठीक, पोर्ट { $ports } को छोड़कर
routing-health-refuses = पोर्ट { $ports } मना करता है
routing-health-unreached = अभी तक पहुँचा नहीं गया

## The line over the chat list while the network holds traffic back

routing-notice-router-unreachable = I2P राउटर जवाब नहीं दे रहा।
routing-notice-sam-refused = यह पोर्ट I2P राउटर नहीं है।
routing-notice-sam-too-old = I2P राउटर Vector के लिए बहुत पुराना है।
routing-notice-sam-auth-required = I2P राउटर पासवर्ड माँग रहा है।
routing-notice-sam-auth-failed = I2P राउटर ने पासवर्ड नहीं माना।
routing-notice-session-failed = I2P राउटर सेशन नहीं खोल सका।
routing-notice-session-lost = I2P से फिर कनेक्ट हो रहा है।
routing-notice-tor-failed = Tor कनेक्ट नहीं हो सका।
routing-notice-not-starting = { $network } शुरू नहीं हो रहा।
routing-notice-unnamed-not-starting = नेटवर्क शुरू नहीं हो रहा।
routing-notice-stranded = सिर्फ़-I2P चालू है और आपका कोई रिले I2P पर नहीं है।
routing-notice-no-outproxy = अभी कोई आउटप्रॉक्सी पहुँच में नहीं है।

## Routing's popups, toasts and notes

routing-new-address-toast = नया I2P पता इस्तेमाल में है।
routing-port-auto = ऑटो
routing-i2p-only-ask = सिर्फ़-I2P चालू करें?
routing-i2p-only-ask-text = आपका कोई भी रिले I2P पर नहीं है। फिर भी सिर्फ़-I2P चालू करें?
routing-i2p-only-ask-confirm = चालू करें
routing-outproxy-remove-ask = { $name } हटाएँ?
routing-outproxy-remove-text = Vector इस आउटप्रॉक्सी का इस्तेमाल बंद कर देगा।
routing-outproxies-reset-ask = बिल्ट-इन आउटप्रॉक्सी इस्तेमाल करें?
routing-outproxies-reset-own = आपके अपने आउटप्रॉक्सी हटा दिए जाते हैं।
routing-outproxies-reset-order = बिल्ट-इन क्रम वापस आ जाता है।
routing-address-copied = पता कॉपी हो गया
routing-no-router = पोर्ट { $port } पर किसी I2P राउटर ने जवाब नहीं दिया।
routing-switch-i2p-ask = I2P पर स्विच करें?
routing-switch-i2p-text = { $reason } फिर भी स्विच करें?
routing-switch = स्विच करें
routing-keep-realtime-ask = अपना मिनी ऐप सेशन रखें?
routing-keep-realtime-text = यह { $network } के बाहर सीधे कनेक्ट होता है।
routing-keep-realtime-end = सब कुछ { $network } पर रखने के लिए इसे खत्म करें।
routing-keep = रखें
routing-end = खत्म करें
routing-bridges-add-apply = ब्रिज लाइनें जोड़ें, फिर लागू करें।
routing-bridges-add-save = ब्रिज लाइनें जोड़ें, फिर सेव करें।
routing-bridges-enabling = ब्रिज चालू हो रहे हैं, फिर कनेक्ट हो रहा है…
routing-bridges-disabling = ब्रिज बंद हो रहे हैं, फिर कनेक्ट हो रहा है…
routing-bridges-applying = लागू हो रहा है और फिर कनेक्ट हो रहा है…
routing-bridges-saving = सेव हो रहा है…
routing-bridges-enabled = ब्रिज चालू हुए। Tor फिर कनेक्ट हो गया।
routing-bridges-disabled = ब्रिज बंद हुए। Tor सीधे फिर कनेक्ट हो गया।
routing-bridges-on = ब्रिज चालू। Tor उनसे होकर कनेक्ट होगा।
routing-bridges-off = ब्रिज बंद। Tor सीधे कनेक्ट होगा।
routing-bridges-saved = ब्रिज सेव हुए। Tor उनका इस्तेमाल करेगा।
routing-bridges-applied = ब्रिज लागू हुए। Tor फिर कनेक्ट हो गया।
routing-port-range = 1 से 65535 के बीच का पोर्ट डालें।

## Why a network change was refused

routing-pref-not-loaded = नेटवर्क की पसंद लोड नहीं हुई है।
routing-change-before-login = नेटवर्क यहाँ सिर्फ़ साइन इन से पहले बदला जा सकता है।
routing-finish-signer = पहले साइनर कनेक्शन पूरा करें या रद्द करें।
routing-end-call = नेटवर्क बदलने के लिए कॉल खत्म करें।
routing-save-failed = नेटवर्क का चुनाव सेव नहीं हो सका। यह Vector के रीस्टार्ट होने तक लागू रहेगा।
routing-alias-needs-network = इस पते को जाँचने के लिए Tor या I2P इस्तेमाल करें।
routing-alias-own-relays = Vector इन्हें सिर्फ़ आपके अपने रिले के लिए देखता है।
routing-tor-before-login = Tor यहाँ सिर्फ़ साइन इन से पहले चालू किया जा सकता है।
routing-circuit-timeout = सर्किट बनाने/पढ़ने में समय खत्म हो गया (20s)
