### hi: machine-drafted, awaiting review by native speakers.

## Compressing

preview-compressing-percent = कंप्रेस हो रहा है... { $percent }%
preview-compressing = कंप्रेस हो रहा है...
preview-compress-saving = ~{ $size } ({ $percent }% छोटा)
preview-compress-no-savings = साइज़ में खास फ़र्क नहीं
preview-compress-failed = यह फ़ाइल कंप्रेस नहीं हो सकी
preview-compress-image = इमेज कंप्रेस करें
preview-compress-video = वीडियो कंप्रेस करें
preview-keep-metadata = मेटाडेटा रहने दें
preview-keep-metadata-hint = इसमें लोकेशन, कैमरा और तारीख होती है

## A folder, zipped

preview-zip-files = { $size } ({ $files ->
    [one] { $files } फ़ाइल
   *[other] { $files } फ़ाइलें
})
preview-zip-files-folders = { $size } ({ $files ->
    [one] { $files } फ़ाइल
   *[other] { $files } फ़ाइलें
}, { $folders ->
    [one] { $folders } फ़ोल्डर
   *[other] { $folders } फ़ोल्डर
})
preview-zip-too-large = { $size } — बहुत बड़ा
preview-zip-more = ...और { $count } अन्य
preview-zip-deep = अंदर और भी फ़ोल्डर हैं...

## Spoilers and buttons

preview-spoiler = स्पॉइलर
preview-spoiler-remove = स्पॉइलर हटाएँ
preview-spoiler-mark = स्पॉइलर मार्क करें
preview-crop = क्रॉप करें
preview-publish = पब्लिश करें
preview-send = भेजें
preview-done = हो गया
preview-remove = हटाएँ
preview-too-large = बहुत बड़ा
preview-sending-when-ready = तैयार होते ही भेजा जाएगा

## A folder that couldn't be zipped

preview-zip-name = आर्काइव
preview-zip-folder = फ़ोल्डर
preview-zip-empty = फ़ोल्डर खाली है
preview-zip-nothing = ज़िप करने के लिए कुछ नहीं है
preview-zip-too-deep = फ़ोल्डर के अंदर बहुत ज़्यादा फ़ोल्डर हैं (128 से ज़्यादा स्तर)
preview-zip-read-dir-failed = फ़ोल्डर { $path } पढ़ा नहीं जा सका: { $error }
preview-zip-read-entry-failed = फ़ोल्डर की एक चीज़ पढ़ी नहीं जा सकी: { $error }
preview-zip-create-failed = ज़िप फ़ाइल नहीं बन सकी: { $error }
preview-zip-add-dir-failed = फ़ोल्डर ज़िप में नहीं जोड़ा जा सका: { $error }
preview-zip-start-file-failed = फ़ाइल ज़िप में नहीं जोड़ी जा सकी: { $error }
preview-zip-read-file-failed = फ़ाइल { $path } पढ़ी नहीं जा सकी: { $error }
preview-zip-write-failed = ज़िप फ़ाइल में लिखा नहीं जा सका: { $error }
preview-zip-finish-failed = ज़िप फ़ाइल पूरी नहीं हो सकी: { $error }
