### hi: machine-drafted, awaiting review by native speakers.

server-notice-offline = हाल में Vector इस सर्वर से कनेक्ट नहीं हो सका। जब तक यह वापस नहीं आता, अपलोड दूसरे सर्वर पर जाएँगे।
server-notice-maxed = इस सर्वर पर आपकी एक लिमिट पूरी हो चुकी है। जगह बनने तक अपलोड दूसरे सर्वर पर जाएँगे।
server-notice-no-access = यह सर्वर आपके अकाउंट से अपलोड नहीं लेता।
server-notice-disabled = बंद है, इसलिए अपलोड यहाँ नहीं जाते।
server-remove = हटाएँ
server-add-failed = सर्वर नहीं जुड़ सका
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
    [one] आपके आखिरी अपलोड की स्पीड
   *[other] आपके आखिरी { $count } अपलोड की स्पीड
}
server-meter-of = { $size } में से
server-accepts-up-to = { $size } तक की फ़ाइलें लेता है।
server-no-access = एक्सेस नहीं
server-member = सदस्य
server-your-plan = आपका प्लान
server-per-file = हर फ़ाइल
server-storage = स्टोरेज
server-files = { $count ->
    [one] { $count } फ़ाइल
   *[other] { $count } फ़ाइलें
}
server-today = आज
server-resets = 00:00 UTC पर रीसेट होता है
server-caps-title = Vector को अब तक क्या पता चला
server-caps-blurb = यह सर्वर नहीं बताता कि वह क्या-क्या लेता है, इसलिए Vector आपके भेजते-भेजते सीखता है: हर तरह की सबसे बड़ी फ़ाइल जो इसने ली, और किस तरह की फ़ाइलें इसने नहीं लीं। अपलोड अपने आप सबसे सही सर्वर पर जाते हैं।
server-caps-loading = लोड हो रहा है…
server-caps-error = सर्वर की जानकारी लोड नहीं हो सकी।
server-caps-none = अभी कोई जानकारी नहीं है। जैसे-जैसे आप फ़ाइलें भेजेंगे, Vector सीखेगा कि कौन सा सर्वर किस तरह की और कितनी बड़ी फ़ाइलें लेता है।
server-caps-accepts = लेता है
server-caps-limited = साइज़ की लिमिट है
server-caps-rejects = नहीं लेता
server-cap-encrypted = एन्क्रिप्टेड
    .tip = चैट के एन्क्रिप्टेड डेटा से जाँचा गया
server-cap-public = पब्लिक
    .tip = पब्लिक अपलोड से जाँचा गया (अवतार, बैनर वगैरह)
server-cap-max = अधिकतम { $size }
server-cap-rejects-from = { $size } या उससे बड़ी नहीं लेता

## Why a media server couldn't be added or changed

server-exists = यह सर्वर पहले से जुड़ा है
server-not-found = सर्वर नहीं मिला
server-is-default = यह डिफ़ॉल्ट सर्वर है, इसे कस्टम सर्वर की तरह नहीं जोड़ा जा सकता
