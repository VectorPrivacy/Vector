### hi: machine-drafted, awaiting review by native speakers.

day-today = आज
day-yesterday = कल

typing-dm = टाइप कर रहे हैं...
typing-group = { $count ->
    [1] { $first } टाइप कर रहे हैं...
    [2] { $first } और { $second } टाइप कर रहे हैं...
    [3] { $first }, { $second } और { $third } टाइप कर रहे हैं...
   *[other] कई लोग टाइप कर रहे हैं...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> टाइप कर रहे हैं
    [2] <b>{ $first }</b> और <b>{ $second }</b> टाइप कर रहे हैं
    [3] <b>{ $first }</b>, <b>{ $second }</b> और <b>{ $third }</b> टाइप कर रहे हैं
   *[other] कई लोग टाइप कर रहे हैं
}

hidden-blocked = ब्लॉक किया गया मैसेज
hidden-unauthorized = अनधिकृत पोस्टर
hidden-no-send = जहाँ भेज नहीं सकते थे वहाँ पोस्ट किया
hidden-timed-out = टाइमआउट के दौरान भेजा गया
hidden-blocked-run = { $count ->
    [one] { $count } ब्लॉक किया गया मैसेज
   *[other] { $count } ब्लॉक किए गए मैसेज
}
hidden-hide = { $what } · छिपाएँ

system-left = <b>{ $name }</b> ने छोड़ दिया
system-joined = <b>{ $name }</b> ने जॉइन किया
system-joined-via = <b>{ $name }</b> ने { $link } के ज़रिए जॉइन किया
system-removed = <b>{ $name }</b> को हटा दिया गया
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ने वॉलपेपर बदला
   *[other] <b>{ $name }</b> ने वॉलपेपर { $count } बार बदला
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ने वॉलपेपर हटाया
   *[other] <b>{ $name }</b> ने वॉलपेपर { $count } बार हटाया
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ने पिन में बदलाव किया
   *[other] <b>{ $name }</b> ने पिन में { $count } बार बदलाव किया
}
system-timer-set = <b>{ $name }</b> ने सेल्फ़-डिस्ट्रक्ट टाइमर { $duration } पर सेट किया
system-timer-off = <b>{ $name }</b> ने सेल्फ़-डिस्ट्रक्ट टाइमर बंद किया
system-via-tip = { $name } का इन्वाइट लिंक

compose-lock-blocked = मैसेज भेजने के लिए अनब्लॉक करें
compose-lock-dissolved = यह कम्युनिटी भंग कर दी गई है।
compose-lock-no-permission = आप इस चैनल में मैसेज नहीं भेज सकते
compose-lock-key-pending = यहाँ पोस्ट करने की आपकी कुंजी रास्ते में है
compose-lock-timed-out = आप { $until } तक टाइमआउट में हैं

chat-end-blocked = ब्लॉक किया गया: आपको उनसे नए मैसेज नहीं मिलेंगे
chat-end-dissolved = इस कम्युनिटी को ओनर ने भंग कर दिया।
chat-end-dissolved-named = { $name } को ओनर ने भंग कर दिया।

wallpaper-remove-title = वॉलपेपर हटाएँ?
wallpaper-remove-text = इससे वॉलपेपर हट जाएगा और डिफ़ॉल्ट थीम वापस आ जाएगी। यह बदलाव आपके कॉन्टैक्ट और आपके दूसरे डिवाइस पर भी सिंक होता है।
wallpaper-uploading = अपलोड हो रहा है…
wallpaper-uploading-percent = अपलोड हो रहा है… { $percent }%

block-user-title = यूज़र को ब्लॉक करें
block-user-text = क्या आप सच में इस यूज़र को ब्लॉक करना चाहते हैं? आपको उनके DM नहीं मिलेंगे।

chat-notify-failed = नोटिफ़िकेशन सेटिंग्स
chat-mute-failed = म्यूट

unread-jump-syncing = सिंक हो रहा है…
unread-jump-syncing-percent = सिंक हो रहा है… { $percent }%
unread-jump-unreachable = पहले अपठित मैसेज तक नहीं पहुँच सके।

emoji-unavailable-title = इमोजी उपलब्ध नहीं
emoji-unavailable-text = यह इमोजी लोड नहीं हो सका (हो सकता है होस्ट ऑफ़लाइन हो, या फ़ाइल हटा दी गई हो)।
emoji-unavailable-why = यह इमोजी लोड नहीं हो सका ({ $why })।

block-user-done = यूज़र ब्लॉक हो गया
unblock-user-done = यूज़र अनब्लॉक हो गया
unblock-user-title = यूज़र को अनब्लॉक करें
unblock-user-text = क्या आप सच में { $name } को अनब्लॉक करना चाहते हैं?
request-accept-failed = स्वीकार नहीं हो सका
wallpaper-remove-failed = वॉलपेपर नहीं हटा
wallpaper-processing = इमेज प्रोसेस हो रही है...
wallpaper-bad-image = वह इमेज इस्तेमाल नहीं हो सकी
wallpaper-edit-mode = एडिट मोड चालू है।
wallpaper-static-title = सिर्फ़ स्टैटिक वॉलपेपर
wallpaper-static-text = Vector के वॉलपेपर चलते नहीं हैं। इसलिए हमने आपकी इमेज का पहला फ़्रेम ले लिया है।
wallpaper-hidden-title = बैकग्राउंड वॉलपेपर
wallpaper-hidden-text = आपका वॉलपेपर सेट हो गया है। उसे देखने के लिए <b>Settings → Display → Background Wallpaper</b> चालू करें।
wallpaper-not-sent = वॉलपेपर नहीं भेजा गया

chat-notes = नोट्स
chat-notes-subtitle = खुद के लिए एन्क्रिप्टेड नोट्स
chat-call = कॉल
chat-options = चैट विकल्प
chat-menu-self-destruct = सेल्फ़-डिस्ट्रक्ट टाइमर
chat-menu-auto-translate = ऑटो ट्रांसलेट
chat-menu-edit-channel = चैनल एडिट करें
chat-menu-wallpaper-change = वॉलपेपर बदलें
chat-menu-wallpaper-remove = वॉलपेपर हटाएँ

self-destruct-permanent = हमेशा के लिए
self-destruct-channel = चैनल टाइमर ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } साल
   *[other] { $count } साल
}
self-destruct-weeks = { $count ->
    [one] { $count } हफ़्ता
   *[other] { $count } हफ़्ते
}
self-destruct-days = { $count ->
    [one] { $count } दिन
   *[other] { $count } दिन
}
self-destruct-hours = { $count ->
    [one] { $count } घंटा
   *[other] { $count } घंटे
}
self-destruct-minutes = { $count ->
    [one] { $count } मिनट
   *[other] { $count } मिनट
}
self-destruct-seconds = { $count ->
    [one] { $count } सेकंड
   *[other] { $count } सेकंड
}

chat-timeline = मैसेज
day-divider = <b>{ $day }</b>, { $time }
history-loading = पुराने मैसेज लोड हो रहे हैं…
history-failed = पुराने मैसेज लोड नहीं हो सके
history-retry = दोबारा कोशिश करें
chat-unread-divider = नए
chat-start-channel-title = #{ $name } में आपका स्वागत है
chat-start-channel = यह चैनल की शुरुआत है।
chat-start-channel-alone = यह चैनल की बिल्कुल शुरुआत है, हैलो बोलिए! 👋
chat-start-limited = यह आपकी हिस्ट्री की शुरुआत है।
chat-start-notes = यह आपके नोट्स की शुरुआत है।
chat-start-dm = यह आपकी बातचीत की शुरुआत है।
unread-jump-lots = बहुत सारी अपठित हिस्ट्री है: लोड करते रहें?
unread-jump-count = { NUMBER($count) }+ नए मैसेज

request-title = मैसेज रिक्वेस्ट
request-load-pictures = मीडिया और प्रोफ़ाइल लोड करने के लिए स्वीकार करें
request-load = मीडिया लोड करने के लिए स्वीकार करें
request-block = ब्लॉक करें
request-accept = स्वीकार करें
emoji-why-cancelled = रद्द किया गया
emoji-why-not-found = नहीं मिला
emoji-why-invalid = इमेज मान्य नहीं है
emoji-why-too-large = इमेज बहुत बड़ी है
emoji-why-no-cache = कैश डायरेक्टरी नहीं है
emoji-why-bad-url = इमोजी URL मान्य नहीं है
emoji-why-integrity = इमेज इंटीग्रिटी जाँच में फ़ेल हो गई
wallpaper-blur = ब्लर
wallpaper-brightness = ब्राइटनेस

react-by-1 = { $a } ने रिएक्ट किया
react-by-2 = { $a } और { $b } ने रिएक्ट किया
react-by-3 = { $a }, { $b } और { $c } ने रिएक्ट किया
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } और { $count } अन्य ने रिएक्ट किया
   *[other] { $a }, { $b }, { $c } और { $count } अन्य ने रिएक्ट किया
}
react-details = ब्योरे के लिए राइट-क्लिक करें

jump-present = सबसे नए पर जाएँ
jump-new = { $count ->
    [one] { $count } नया मैसेज
   *[other] { $count } नए मैसेज
}
jump-new-many = 99+ नए मैसेज
share-choose-chat = फ़ॉरवर्ड करने के लिए चैट चुनें
