### hi: machine-drafted, awaiting review by native speakers.

server-notice-offline = Vector हाल में इस सर्वर तक नहीं पहुँच सका। जब तक यह फिर जवाब नहीं देता, अपलोड कहीं और भेजे जाते हैं।
server-notice-maxed = इस सर्वर की एक सीमा पूरी हो चुकी है। जब तक वह खाली नहीं होती, अपलोड कहीं और भेजे जाते हैं।
server-notice-no-access = यह सर्वर आपके अकाउंट से अपलोड नहीं लेगा।
server-notice-disabled = बंद — अपलोड यहाँ नहीं भेजे जाते।
server-remove = हटाएँ
server-add-failed = सर्वर जोड़ा नहीं जा सका
server-disable = बंद करें
server-enable = चालू करें
server-latency = लेटेंसी
server-upload = अपलोड
server-best = सबसे अच्छा
server-unit-ms = ms
server-unit-mbits = Mbit/s
server-mbits = { $speed } Mbit/s
server-uploads = { $count ->
    [one] { $count } अपलोड
   *[other] { $count } अपलोड
}
server-speed-of-last = { $count ->
    [one] आपके आख़िरी अपलोड की स्पीड
   *[other] आपके आख़िरी { $count } अपलोड की स्पीड
}
server-meter-of = { $size } में से
server-accepts-up-to = { $size } तक की फ़ाइलें लेता है।
server-no-access = एक्सेस नहीं
server-member = सदस्य
server-your-plan = आपका प्लान
server-per-file = प्रति फ़ाइल
server-storage = स्टोरेज
server-files = { $count ->
    [one] { $count } फ़ाइल
   *[other] { $count } फ़ाइलें
}
server-today = आज
server-resets = 00:00 UTC पर रीसेट होता है
server-caps-title = हमने क्या सीखा
server-caps-blurb = यह सर्वर नहीं बताता कि वह क्या लेता है, इसलिए Vector आपके भेजते समय सीखता है: हर प्रकार की सबसे बड़ी फ़ाइल जो उसने ली, और जिन प्रकारों को उसने मना किया। अपलोड अपने आप सबसे उपयुक्त सर्वर पर भेजे जाते हैं।
server-caps-loading = लोड हो रहा है…
server-caps-error = क्षमता का डेटा लोड नहीं हो सका।
server-caps-none = अभी क्षमता का कोई डेटा नहीं। फ़ाइलें भेजते समय Vector हर सर्वर की फ़ाइल-प्रकार और साइज़ की सीमाएँ सीखता है।
server-caps-accepts = स्वीकार करता है
server-caps-limited = साइज़ की सीमा
server-caps-rejects = अस्वीकार करता है
server-cap-encrypted = एन्क्रिप्टेड
    .tip = एन्क्रिप्टेड चैट डेटा के साथ जाँचा गया
server-cap-public = पब्लिक
    .tip = पब्लिक अपलोड (अवतार, बैनर आदि) के साथ जाँचा गया
server-cap-max = अधिकतम { $size }
server-cap-rejects-from = ≥ { $size } अस्वीकार करता है

## Why a media server couldn't be added or changed

server-exists = सर्वर पहले से मौजूद है
server-not-found = सर्वर नहीं मिला
server-is-default = डिफ़ॉल्ट सर्वर को कस्टम के रूप में नहीं जोड़ा जा सकता
