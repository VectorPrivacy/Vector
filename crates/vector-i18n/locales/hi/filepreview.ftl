### hi: machine-drafted, awaiting review by native speakers.

## Compressing

preview-compressing-percent = कंप्रेस हो रहा है... { $percent }%
preview-compressing = कंप्रेस हो रहा है...
preview-compress-saving = ~{ $size } ({ $percent }% छोटा)
preview-compress-no-savings = कोई ख़ास बचत नहीं
preview-compress-failed = यह फ़ाइल कंप्रेस नहीं हो सकी
preview-compress-image = इमेज कंप्रेस करें
preview-compress-video = वीडियो कंप्रेस करें
preview-keep-metadata = मेटाडेटा रखें
preview-keep-metadata-hint = लोकेशन, कैमरा और तारीख़ शामिल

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
preview-zip-more = ...और { $count }
preview-zip-deep = बहुत गहराई में...

## Spoilers and buttons

preview-spoiler = स्पॉइलर
preview-spoiler-remove = स्पॉइलर हटाएँ
preview-spoiler-mark = स्पॉइलर के रूप में चिह्नित करें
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
preview-zip-empty = डायरेक्टरी ख़ाली है
preview-zip-nothing = ज़िप करने के लिए कुछ नहीं
preview-zip-too-deep = डायरेक्टरी नेस्टिंग बहुत गहरी है (>128 स्तर)
preview-zip-read-dir-failed = डायरेक्टरी { $path } पढ़ने में विफल: { $error }
preview-zip-read-entry-failed = एंट्री पढ़ने में विफल: { $error }
preview-zip-create-failed = ज़िप फ़ाइल बनाने में विफल: { $error }
preview-zip-add-dir-failed = डायरेक्टरी जोड़ने में विफल: { $error }
preview-zip-start-file-failed = ज़िप में फ़ाइल शुरू करने में विफल: { $error }
preview-zip-read-file-failed = फ़ाइल { $path } पढ़ने में विफल: { $error }
preview-zip-write-failed = ज़िप में लिखने में विफल: { $error }
preview-zip-finish-failed = ज़िप पूरा करने में विफल: { $error }
