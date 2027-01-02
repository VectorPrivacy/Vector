### ne: machine-drafted, awaiting review by native speakers.

routing-standard = सामान्य

routing-in-use = प्रयोगमा

routing-choose = Vector कसरी जोडिने, छान्नुहोस्।

routing-missing = यो बिल्डमा { $network } छैन।

routing-direct-note = रिले र सर्भरमा सिधै जोडिन्छ।

routing-connected = जोडियो।

routing-bootstrapping-at = सुरु हुँदै छ { $percent }%…

routing-bootstrapping = सुरु हुँदै छ…

routing-failed = सुरु हुन सकेन।

routing-starting = सुरु हुँदै छ…

routing-connected-inside = I2P भित्र मात्र जोडिएको छ।

routing-finding-router = तपाईंको राउटर खोजिँदै छ…

routing-building-tunnels = टनेल बनाइँदै छ…

routing-not-in-use = प्रयोगमा छैन।

routing-held-call = नेटवर्क बदल्न कल अन्त्य गर्नुहोस्।

routing-held-tor = Tor जोडिन नसकुन्जेल पर्खनुहोस्।

routing-retrying-in = { $seconds } सेकेन्डमा फेरि प्रयास हुनेछ।

routing-retry-now = अहिले नै प्रयास गर्नुहोस्

routing-retry = फेरि प्रयास गर्नुहोस्

routing-choose-title = नेटवर्क छान्नुहोस्

routing-tor-title = Tor मार्फत जोडिने

routing-direct-title = सिधा जडान

routing-route-through = { $network } मार्फत जोडिने

routing-spoken-connected = { $network } जोडियो।

routing-spoken-failed = { $network } सुरु हुन सकेन।

routing-spoken-connecting = { $network } जोडिँदै छ।

routing-visit-tor = torproject.org मा जानुहोस्

routing-use = { $network } प्रयोग गर्नुहोस्

routing-tor-external = चलिरहेको Tor प्रयोग गर्नुहोस्

routing-save = सेभ गर्नुहोस्

routing-find = खोज्नुहोस्

routing-port = पोर्ट

routing-found-tor-browser = पोर्ट { $port } मा Tor Browser भेटियो।

routing-found-tor = पोर्ट { $port } मा Tor भेटियो।

routing-no-tor = Tor भेटिएन। Tor Browser खोल्नुहोस् वा tor चलाउनुहोस्।

routing-bridges = ब्रिज प्रयोग गर्नुहोस्

routing-multi-circuit = धेरै सर्किट

routing-bridges-none = कुनै ब्रिज सेट गरिएको छैन।

routing-bridges-count = { $count ->
    [one] { $count } वटा ब्रिज सेट गरिएको छ
   *[other] { $count } वटा ब्रिज सेट गरिएका छन्
}

routing-obfs4-missing = obfs4 ब्रिजका लागि obfs4proxy इन्स्टल हुनुपर्छ। त्यो नभएसम्म सेभ हुँदैन।

routing-bridges-hint = एक लाइनमा एउटा ब्रिज। obfs4 राम्रो हुन्छ (DPI छल्छ)। निजी ब्रिजका लागि सादा IP:port fingerprint पनि चल्छ।

routing-bridges-get = bridges.torproject.org बाट ब्रिज लिनुहोस्।

routing-apply-reconnect = लागू गरेर फेरि जोड्नुहोस्

routing-circuit-new-tip = नयाँ सर्किट बनाउनुहोस्

routing-circuit-new = नयाँ

routing-circuits = सर्किटहरू

routing-circuit-active = चलिरहेको सर्किट

routing-circuits-external = सर्किट त्यही Tor ले बनाउँछ। “नयाँ” थिचेपछि हरेक सर्भरले नयाँ सर्किट पाउँछ।

routing-circuits-active = { $count ->
    [one] सर्किट चालु
   *[other] सर्किट चालु
}

routing-circuits-across = { $hosts ->
    [one] { $hosts } वटा होस्टका लागि। सर्किट हेर्न त्यसको जानकारी खोल्नुहोस्।
   *[other] { $hosts } वटा रिले र सर्भरका लागि। कुनको सर्किट कस्तो छ, त्यसकै जानकारीमा हेर्न मिल्छ।
}

routing-circuit-building = सर्किट बनाइँदै छ…

routing-circuit-failed = बनाउन सकिएन: { $error }

routing-circuit-none = कुनै सर्किट चलिरहेको छैन।

routing-hop-guard = गार्ड

routing-hop-middle = बीचको

routing-hop-exit = एक्जिट

routing-hop-onion = Onion

routing-hop-rendezvous = भेट्ने ठाउँ

routing-hop-bridge = { $position } · ब्रिज

routing-connection = जडान

routing-test = जाँच्नुहोस्

routing-router = राउटर

routing-signs-in-as = { $user } नामबाट लगइन हुन्छ।

routing-remove = हटाउनुहोस्

routing-sam-password = SAM पासवर्ड

routing-username = युजरनेम

routing-password = पासवर्ड

routing-add-sam-password = SAM पासवर्ड थप्नुहोस्

routing-address = ठेगाना

routing-address-account = तपाईंका रिले

routing-address-shared = अरू सर्भर

routing-new-address = नयाँ ठेगाना

routing-renew = नयाँ बनाउनुहोस्

routing-i2p-only = I2P मात्र

routing-stranded = तपाईंको कुनै पनि रिले I2P मा छैन।

routing-open-network = नेटवर्क खोल्नुहोस्

routing-only-note = I2P सर्भर र तपाईंले थपेका I2P ठेगाना मात्र।

routing-outproxies = आउटप्रोक्सी

routing-reset = रिसेट गर्नुहोस्

routing-move-up = माथि सार्नुहोस्

routing-move-down = तल सार्नुहोस्

routing-stale = पछिल्लो पटक थाहा भएको। I2P जोडिएको छैन।

routing-on = चालु

routing-off = बन्द

routing-name = नाम

routing-add-outproxy = आउटप्रोक्सी थप्नुहोस्

routing-outproxies-max = बढीमा { $count } वटा आउटप्रोक्सी थप्न मिल्छ।

routing-foot = SAM चालु भएको i2pd वा Java I2P सँग चल्छ।

routing-health-untried = प्रयास गरिएको छैन

routing-health-resting = { $minutes } मि. रोकिएको

routing-health-failing = चलिरहेको छैन

routing-health-ok = ठिक छ

routing-health-ok-except = ठिक छ, पोर्ट { $ports } बाहेक

routing-health-refuses = यी पोर्ट लिँदैन: { $ports }

routing-health-unreached = अहिलेसम्म पुगिएको छैन

routing-notice-router-unreachable = I2P राउटरले जवाफ दिएन।

routing-notice-sam-refused = त्यो पोर्टमा I2P राउटर छैन।

routing-notice-sam-too-old = I2P राउटर धेरै पुरानो छ।

routing-notice-sam-auth-required = I2P राउटरले पासवर्ड माग्यो।

routing-notice-sam-auth-failed = I2P राउटरले पासवर्ड मानेन।

routing-notice-session-failed = I2P राउटरले सेसन खोल्न सकेन।

routing-notice-session-lost = I2P मा फेरि जोडिँदै छ।

routing-notice-tor-failed = Tor जोडिन सकेन।

routing-notice-not-starting = { $network } सुरु भइरहेको छैन।

routing-notice-unnamed-not-starting = नेटवर्क सुरु भइरहेको छैन।

routing-notice-stranded = “I2P मात्र” चालु छ, तर तपाईंको कुनै रिले I2P मा छैन।

routing-notice-no-outproxy = अहिले कुनै आउटप्रोक्सीमा पुग्न सकिएन।

routing-new-address-toast = अब नयाँ I2P ठेगाना प्रयोग हुँदै छ।

routing-port-auto = अटो

routing-i2p-only-ask = “I2P मात्र” चालु गर्ने?

routing-i2p-only-ask-text = तपाईंको कुनै पनि रिले I2P मा छैन। तैपनि “I2P मात्र” चालु गर्ने हो?

routing-i2p-only-ask-confirm = चालु गर्नुहोस्

routing-outproxy-remove-ask = { $name } हटाउने?

routing-outproxy-remove-text = Vector ले यो आउटप्रोक्सी प्रयोग गर्न छोड्नेछ।

routing-outproxies-reset-ask = Vector कै आउटप्रोक्सी प्रयोग गर्ने?

routing-outproxies-reset-own = तपाईंले थपेका आउटप्रोक्सी हट्नेछन्।

routing-outproxies-reset-order = क्रम पहिलेकै जस्तो हुनेछ।

routing-address-copied = ठेगाना कपी भयो

routing-no-router = पोर्ट { $port } मा कुनै I2P राउटरले जवाफ दिएन।

routing-switch-i2p-ask = I2P मा जाने?

routing-switch-i2p-text = { $reason } तैपनि I2P मा जाने हो?

routing-switch = जानुहोस्

routing-keep-realtime-ask = मिनी एपको सेसन चलिरहन दिने?

routing-keep-realtime-text = यो { $network } बाहिरबाट सिधै जोडिन्छ।

routing-keep-realtime-end = सबै कुरा { $network } मार्फत मात्र राख्न यसलाई अन्त्य गर्नुहोस्।

routing-keep = चलिरहन दिनुहोस्

routing-end = अन्त्य गर्नुहोस्

routing-bridges-add-apply = ब्रिजका लाइन थप्नुहोस्, अनि लागू गर्नुहोस्।

routing-bridges-add-save = ब्रिजका लाइन थप्नुहोस्, अनि सेभ गर्नुहोस्।

routing-bridges-enabling = ब्रिज चालु गरेर फेरि जोडिँदै छ…

routing-bridges-disabling = ब्रिज बन्द गरेर फेरि जोडिँदै छ…

routing-bridges-applying = लागू गरेर फेरि जोडिँदै छ…

routing-bridges-saving = सेभ हुँदै छ…

routing-bridges-enabled = ब्रिज चालु भयो। Tor फेरि जोडियो।

routing-bridges-disabled = ब्रिज बन्द भयो। Tor फेरि सिधै जोडियो।

routing-bridges-on = ब्रिज चालु छ। Tor ब्रिजमार्फत जोडिनेछ।

routing-bridges-off = ब्रिज बन्द छ। Tor सिधै जोडिनेछ।

routing-bridges-saved = ब्रिज सेभ भयो। Tor ले यिनै प्रयोग गर्नेछ।

routing-bridges-applied = ब्रिज लागू भयो। Tor फेरि जोडियो।

routing-port-range = 1 देखि 65535 सम्मको पोर्ट राख्नुहोस्।

routing-pref-not-loaded = नेटवर्कको सेटिङ लोड भएको छैन।

routing-change-before-login = यहाँबाट नेटवर्क लगइन गर्नुअघि मात्र बदल्न मिल्छ।

routing-finish-signer = पहिले साइनर जोड्ने काम पूरा वा रद्द गर्नुहोस्।

routing-end-call = नेटवर्क बदल्न कल अन्त्य गर्नुहोस्।

routing-save-failed = नेटवर्कको छनोट सेभ गर्न सकिएन। Vector फेरि नखोलेसम्म मात्र यो लागू रहन्छ।

routing-alias-needs-network = यो ठेगाना जाँच्न Tor वा I2P प्रयोग गर्नुहोस्।

routing-alias-own-relays = Vector ले यस्तो ठेगाना तपाईंका आफ्नै रिलेका लागि मात्र खोज्छ।

routing-tor-before-login = यहाँबाट Tor लगइन गर्नुअघि मात्र चालु वा बन्द गर्न मिल्छ।

routing-circuit-timeout = सर्किट बनाउन वा पढ्न धेरै समय लाग्यो (२० सेकेन्ड)
