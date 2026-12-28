### hi: machine-drafted, awaiting review by native speakers.

day-today = आज
day-yesterday = कल

typing-dm = टाइपिंग...
typing-group = { $count ->
    [1] { $first } का मैसेज टाइप हो रहा है...
    [2] { $first } और { $second } के मैसेज टाइप हो रहे हैं...
    [3] { $first }, { $second } और { $third } के मैसेज टाइप हो रहे हैं...
   *[other] कई लोग टाइप कर रहे हैं...
}
typing-strip = { $count ->
    [1] <b>{ $first }</b> का मैसेज टाइप हो रहा है
    [2] <b>{ $first }</b> और <b>{ $second }</b> के मैसेज टाइप हो रहे हैं
    [3] <b>{ $first }</b>, <b>{ $second }</b> और <b>{ $third }</b> के मैसेज टाइप हो रहे हैं
   *[other] { $count } लोगों के मैसेज टाइप हो रहे हैं
}
doing-recording = <b>{ $name }</b> का वॉइस मैसेज रिकॉर्ड हो रहा है
doing-recording-short = <b>{ $name }</b> की रिकॉर्डिंग जारी
doing-sending-file = <b>{ $name }</b> की तरफ़ से फ़ाइल आ रही है
doing-sending-image = <b>{ $name }</b> की तरफ़ से फ़ोटो आ रही है
doing-sending-video = <b>{ $name }</b> की तरफ़ से वीडियो आ रहा है
doing-sending-audio = <b>{ $name }</b> की तरफ़ से ऑडियो फ़ाइल आ रही है
doing-sending-voice = <b>{ $name }</b> की तरफ़ से वॉइस मैसेज आ रहा है
doing-and-others = { $said }, { $count ->
    [one] { $count } और जन टाइप कर रहे हैं
   *[other] { $count } और लोग टाइप कर रहे हैं
}
doing-as-yapping = <b>{ $name }</b> की बकबक चालू
doing-as-scribing = <b>{ $name }</b> की कलम चालू
doing-as-pondering = <b>{ $name }</b> गहरी सोच में
doing-as-waffling = <b>{ $name }</b> की राम कहानी
doing-as-spilling-tea = <b>{ $name }</b> की गॉसिप चालू
doing-as-ranting = <b>{ $name }</b> की भड़ास जारी
doing-as-cooking = <b>{ $name }</b> की खिचड़ी पक रही
doing-as-scheming = <b>{ $name }</b> की साज़िश जारी
doing-as-strongly-debating = <b>{ $name }</b> बहस के मूड में
doing-as-daydreaming = <b>{ $name }</b> के ख़याली पुलाव
doing-as-overthinking = <b>{ $name }</b> सोच में उलझे
doing-as-typing-with-paws = <b>{ $name }</b> के पंजे चालू
doing-words-typing = टाइपिंग
doing-words-yapping = बकबक
doing-words-scribing = कलम घिसाई
doing-words-pondering = गहरी सोच
doing-words-waffling = राम कहानी
doing-words-spilling-tea = गॉसिप
doing-words-ranting = भड़ास
doing-words-cooking = खिचड़ी पक रही
doing-words-scheming = साज़िश
doing-words-strongly-debating = ज़ोरदार बहस
doing-words-daydreaming = ख़याली पुलाव
doing-words-overthinking = ज़्यादा सोच-विचार
doing-words-typing-with-paws = पंजों से टाइपिंग
doing-own-hint = बदले की प्लानिंग
doing-preview-recording = वॉइस मैसेज रिकॉर्ड हो रहा है...
doing-preview-file = फ़ाइल आ रही है...
doing-preview-image = फ़ोटो आ रही है...
doing-preview-video = वीडियो आ रहा है...
doing-preview-audio = ऑडियो फ़ाइल आ रही है...
doing-preview-voice = वॉइस मैसेज आ रहा है...

hidden-blocked = ब्लॉक किया गया मैसेज
hidden-unauthorized = बिना अनुमति की पोस्ट
hidden-no-send = जहाँ पोस्ट करने की अनुमति नहीं थी, वहाँ पोस्ट किया गया
hidden-timed-out = टाइमआउट के दौरान भेजा गया
hidden-blocked-run = { $count ->
    [one] ब्लॉक किया गया { $count } मैसेज
   *[other] ब्लॉक किए गए { $count } मैसेज
}
hidden-hide = { $what } · छिपाएँ

system-left = <b>{ $name }</b> ने कम्युनिटी छोड़ दी
system-joined = <b>{ $name }</b> ने कम्युनिटी जॉइन की
system-joined-via = <b>{ $name }</b> ने { $link } के ज़रिए कम्युनिटी जॉइन की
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
    [one] <b>{ $name }</b> ने पिन किए गए मैसेज बदले
   *[other] <b>{ $name }</b> ने पिन किए गए मैसेज { $count } बार बदले
}
system-hide-title = { $count ->
    [one] यह सिस्टम मैसेज छिपाना है?
   *[other] ये { $count } सिस्टम मैसेज छिपाने हैं?
}
system-hide-text = { $count ->
    [one] यह सिस्टम मैसेज कम्युनिटी में सबके लिए हमेशा के लिए छिप जाएगा। इसे वापस नहीं लाया जा सकता।
   *[other] ये सिस्टम मैसेज कम्युनिटी में सबके लिए हमेशा के लिए छिप जाएँगे। इन्हें वापस नहीं लाया जा सकता।
}
system-timer-set = <b>{ $name }</b> ने सेल्फ़-डिस्ट्रक्ट टाइमर को { $duration } पर सेट किया
system-timer-off = <b>{ $name }</b> ने सेल्फ़-डिस्ट्रक्ट टाइमर बंद किया
system-via-tip = { $name } का इन्वाइट लिंक

compose-lock-blocked = मैसेज भेजने के लिए अनब्लॉक करें
compose-lock-dissolved = यह कम्युनिटी हमेशा के लिए बंद कर दी गई है।
compose-lock-no-permission = आप इस चैनल में मैसेज नहीं भेज सकते
compose-lock-key-pending = यहाँ पोस्ट करने के लिए ज़रूरी एन्क्रिप्शन की अभी आपके पास पहुँच रही है
compose-lock-timed-out = आप { $until } तक टाइमआउट पर हैं

chat-end-blocked = ब्लॉक किया हुआ है: इनके नए मैसेज आपको नहीं मिलेंगे
chat-end-dissolved = ओनर ने यह कम्युनिटी हमेशा के लिए बंद कर दी।
chat-end-dissolved-named = ओनर ने { $name } कम्युनिटी हमेशा के लिए बंद कर दी।

wallpaper-remove-title = वॉलपेपर हटाएँ?
wallpaper-remove-text = वॉलपेपर हट जाएगा और डिफ़ॉल्ट थीम वापस आ जाएगी। यह बदलाव आपके कॉन्टैक्ट और आपके बाकी डिवाइस पर भी दिखेगा।
wallpaper-uploading = अपलोड हो रहा है…
wallpaper-uploading-percent = अपलोड हो रहा है… { $percent }%

block-user-title = यूज़र को ब्लॉक करें
block-user-text = क्या आप सच में इस यूज़र को ब्लॉक करना चाहते हैं? इसके बाद आपको इनके DM नहीं मिलेंगे।

chat-notify-failed = नोटिफ़िकेशन सेटिंग्स
chat-mute-failed = म्यूट करें

unread-jump-syncing = सिंक हो रहा है…
unread-jump-syncing-percent = सिंक हो रहा है… { $percent }%
unread-jump-unreachable = पहले बिना पढ़े मैसेज तक नहीं पहुँचा जा सका।

emoji-unavailable-title = इमोजी उपलब्ध नहीं
emoji-unavailable-text = यह इमोजी लोड नहीं हो सकी (हो सकता है होस्ट ऑफ़लाइन हो, या फ़ाइल हटा दी गई हो)।
emoji-unavailable-why = यह इमोजी लोड नहीं हो सकी ({ $why })।

block-user-done = यूज़र ब्लॉक हो गया
unblock-user-done = यूज़र अनब्लॉक हो गया
unblock-user-title = यूज़र को अनब्लॉक करें
unblock-user-text = क्या आप सच में { $name } को अनब्लॉक करना चाहते हैं?
request-accept-failed = स्वीकार नहीं हो सका
wallpaper-remove-failed = वॉलपेपर नहीं हटा
self-destruct-share-failed = सेल्फ़-डिस्ट्रक्ट टाइमर नहीं बदला गया
self-destruct-unshared = { $name } का सबसे नया मैसेज गायब होने वाला नहीं है। हो सकता है उनका ऐप अभी टाइमर शेयर न करता हो।
wallpaper-processing = इमेज प्रोसेस हो रही है...
wallpaper-bad-image = यह इमेज इस्तेमाल नहीं की जा सकती
wallpaper-edit-mode = एडिट मोड चालू है।
wallpaper-static-title = सिर्फ़ बिना एनिमेशन वाले वॉलपेपर
wallpaper-static-text = Vector के वॉलपेपर में एनिमेशन नहीं चलता। इसलिए हमने आपकी इमेज का पहला फ़्रेम लगा दिया है।
wallpaper-hidden-title = बैकग्राउंड वॉलपेपर
wallpaper-hidden-text = आपका वॉलपेपर सेट हो गया है। उसे देखने के लिए <b>सेटिंग्स → डिस्प्ले → बैकग्राउंड वॉलपेपर</b> चालू करें।
wallpaper-not-sent = वॉलपेपर नहीं भेजा गया

chat-notes = नोट्स
chat-notes-subtitle = सिर्फ़ आपके लिए, एन्क्रिप्टेड नोट्स
chat-call = कॉल
chat-options = चैट के विकल्प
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
history-retry = फिर कोशिश करें
chat-unread-divider = नए
chat-start-channel-title = #{ $name } में आपका स्वागत है
chat-start-channel = चैनल यहीं से शुरू होता है।
chat-start-channel-alone = चैनल की शुरुआत यहीं से है, सबको हैलो बोलिए! 👋
chat-start-limited = आपकी चैट हिस्ट्री यहीं से शुरू होती है।
chat-start-notes = आपके नोट्स यहीं से शुरू होते हैं।
chat-start-dm = आपकी बातचीत यहीं से शुरू होती है।
unread-jump-lots = अभी बहुत सारे मैसेज पढ़े जाने बाकी हैं: लोड करते रहें?
unread-jump-count = { NUMBER($count) }+ नए मैसेज

request-title = मैसेज रिक्वेस्ट
request-load-pictures = मीडिया और प्रोफ़ाइल देखने के लिए रिक्वेस्ट स्वीकार करें
request-load = मीडिया देखने के लिए रिक्वेस्ट स्वीकार करें
request-block = ब्लॉक करें
request-accept = स्वीकार करें
emoji-why-cancelled = रद्द किया गया
emoji-why-not-found = नहीं मिला
emoji-why-invalid = यह इमेज सही नहीं है
emoji-why-too-large = इमेज बहुत बड़ी है
emoji-why-no-cache = कैश फ़ोल्डर नहीं मिला
emoji-why-bad-url = इमोजी का URL सही नहीं है
emoji-why-integrity = इमेज सही-सलामत नहीं पहुँची
wallpaper-blur = ब्लर
wallpaper-brightness = ब्राइटनेस

react-by-1 = { $a } ने रिएक्ट किया
react-by-2 = { $a } और { $b } ने रिएक्ट किया
react-by-3 = { $a }, { $b } और { $c } ने रिएक्ट किया
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } और { $count } अन्य ने रिएक्ट किया
   *[other] { $a }, { $b }, { $c } और { $count } अन्य ने रिएक्ट किया
}
react-details = जानकारी के लिए राइट-क्लिक करें

jump-present = सबसे नए मैसेज पर जाएँ
jump-new = { $count ->
    [one] { $count } नया मैसेज
   *[other] { $count } नए मैसेज
}
jump-new-many = 99+ नए मैसेज
share-choose-chat = फ़ॉरवर्ड करने के लिए चैट चुनें
