### ne: machine-drafted, awaiting review by native speakers.

server-notice-offline = हालै Vector यो सर्भरमा पुग्न सकेन। यसले फेरि जवाफ नदिएसम्म अपलोड अन्त पठाइन्छ।

server-notice-maxed = यो सर्भरमा पाइने सीमा सकियो। फेरि खाली नभएसम्म अपलोड अन्त पठाइन्छ।

server-notice-no-access = यो सर्भरले तपाईंको खाताबाट अपलोड लिँदैन।

server-notice-disabled = बन्द छ, अपलोड यहाँ पठाइँदैन।

server-remove = हटाउनुहोस्

server-add-failed = सर्भर थप्न सकिएन

server-disable = बन्द गर्नुहोस्

server-enable = चालु गर्नुहोस्

server-latency = लेटेन्सी

server-upload = अपलोड

server-best = उत्कृष्ट

server-unit-ms = ms

server-unit-mbits = Mbit/s

server-mbits = { $speed } Mbit/s

server-uploads = { $count ->
    [one] { $count } वटा अपलोड
   *[other] { $count } वटा अपलोड
}

server-speed-of-last = { $count ->
    [one] पछिल्लो अपलोडको गति
   *[other] पछिल्ला { $count } वटा अपलोडको गति
}

server-meter-of = / { $size }

server-accepts-up-to = { $size } सम्मका फाइल लिन्छ।

server-no-access = पहुँच छैन

server-member = सदस्य

server-your-plan = तपाईंको प्लान

server-per-file = प्रति फाइल

server-storage = स्टोरेज

server-files = { $count ->
    [one] { $count } वटा फाइल
   *[other] { $count } वटा फाइल
}

server-today = आज

server-resets = 00:00 UTC मा रिसेट हुन्छ

server-caps-title = अहिलेसम्म थाहा भएको

server-caps-blurb = यो सर्भरले के-के लिन्छ भनेर बताउँदैन, त्यसैले तपाईंले पठाउँदै जाँदा Vector ले सिक्दै जान्छ: हरेक प्रकारको कति ठूलोसम्म फाइल लियो, र कुन प्रकारको लिएन। अपलोड आफैँ सबैभन्दा मिल्ने सर्भरमा जान्छ।

server-caps-loading = लोड हुँदै छ…

server-caps-error = यो सर्भरले के-के लिन्छ, लोड गर्न सकिएन।

server-caps-none = यो सर्भरले के-के लिन्छ, अहिलेसम्म थाहा छैन। तपाईंले फाइल पठाउँदै जाँदा Vector ले हरेक सर्भरमा कस्तो र कति ठूलो फाइल चल्छ भनेर सिक्छ।

server-caps-accepts = लिन्छ

server-caps-limited = साइजको सीमा छ

server-caps-rejects = लिँदैन

server-cap-encrypted = इन्क्रिप्ट गरिएको
    .tip = इन्क्रिप्ट गरिएको च्याट डेटा पठाएर जाँचिएको

server-cap-public = सार्वजनिक
    .tip = सार्वजनिक अपलोड (प्रोफाइल फोटो, ब्यानर आदि) पठाएर जाँचिएको

server-cap-max = बढीमा { $size }

server-cap-rejects-from = { $size } देखि माथि लिँदैन

server-exists = यो सर्भर पहिल्यै थपिएको छ

server-not-found = सर्भर भेटिएन

server-is-default = यो Vector कै सर्भर हो, आफ्नो सर्भरका रूपमा थप्न मिल्दैन
