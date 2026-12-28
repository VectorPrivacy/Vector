### ne: machine-drafted, awaiting review by native speakers.

day-today = आज

day-yesterday = हिजो

typing-dm = टाइप गर्दै…

typing-group = { $count ->
    [1] { $first } टाइप गर्दै…
    [2] { $first } र { $second } टाइप गर्दै…
    [3] { $first }, { $second } र { $third } टाइप गर्दै…
   *[other] धेरै जना टाइप गर्दै…
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> टाइप गर्दै हुनुहुन्छ
    [2] <b>{ $first }</b> र <b>{ $second }</b> टाइप गर्दै हुनुहुन्छ
    [3] <b>{ $first }</b>, <b>{ $second }</b> र <b>{ $third }</b> टाइप गर्दै हुनुहुन्छ
   *[other] { $count } जना टाइप गर्दै हुनुहुन्छ
}
doing-recording = <b>{ $name }</b> भ्वाइस म्यासेज रेकर्ड गर्दै हुनुहुन्छ
doing-recording-short = <b>{ $name }</b> रेकर्ड गर्दै हुनुहुन्छ
doing-sending-file = <b>{ $name }</b> फाइल पठाउँदै हुनुहुन्छ
doing-sending-image = <b>{ $name }</b> फोटो पठाउँदै हुनुहुन्छ
doing-sending-video = <b>{ $name }</b> भिडियो पठाउँदै हुनुहुन्छ
doing-sending-audio = <b>{ $name }</b> अडियो फाइल पठाउँदै हुनुहुन्छ
doing-sending-voice = <b>{ $name }</b> भ्वाइस म्यासेज पठाउँदै हुनुहुन्छ
doing-and-others = { $said }, { $count ->
    [one] अरू { $count } जना टाइप गर्दै हुनुहुन्छ
   *[other] अरू { $count } जना टाइप गर्दै हुनुहुन्छ
}
doing-as-yapping = <b>{ $name }</b> गफ चुट्दै
doing-as-scribing = <b>{ $name }</b> कलम घोट्दै
doing-as-pondering = <b>{ $name }</b> घोरिँदै
doing-as-waffling = <b>{ $name }</b> कुरा घुमाउँदै
doing-as-spilling-tea = <b>{ $name }</b> कुरा खोल्दै
doing-as-ranting = <b>{ $name }</b> भडास पोख्दै
doing-as-cooking = <b>{ $name }</b> केही पकाउँदै
doing-as-scheming = <b>{ $name }</b> जाल बुन्दै
doing-as-strongly-debating = <b>{ $name }</b> घमासान बहसमा
doing-as-daydreaming = <b>{ $name }</b> दिवास्वप्नमा
doing-as-overthinking = <b>{ $name }</b> धेरै सोच्दै
doing-as-typing-with-paws = <b>{ $name }</b> पन्जा चलाउँदै
doing-words-typing = टाइपिङ
doing-words-yapping = गफ
doing-words-scribing = कलम घोटाइ
doing-words-pondering = गहिरो सोच
doing-words-waffling = घुमाउरो कुरा
doing-words-spilling-tea = गसिप
doing-words-ranting = भडास
doing-words-cooking = केही पाक्दैछ
doing-words-scheming = जालझेल
doing-words-strongly-debating = घमासान बहस
doing-words-daydreaming = दिवास्वप्न
doing-words-overthinking = धेरै सोचाइ
doing-words-typing-with-paws = पन्जाले टाइपिङ
doing-own-hint = बदलाको योजना
doing-preview-recording = भ्वाइस म्यासेज रेकर्ड हुँदै छ…
doing-preview-file = फाइल पठाउँदै…
doing-preview-image = फोटो पठाउँदै…
doing-preview-video = भिडियो पठाउँदै…
doing-preview-audio = अडियो फाइल पठाउँदै…
doing-preview-voice = भ्वाइस म्यासेज पठाउँदै…

hidden-blocked = ब्लक गरिएको सन्देश

hidden-unauthorized = अनुमति नभएको प्रेषक

hidden-no-send = पठाउन नपाउने ठाउँमा पठाइएको

hidden-timed-out = टाइमआउटमा हुँदा पठाइएको

hidden-blocked-run = { $count ->
    [one] { $count } वटा ब्लक गरिएको सन्देश
   *[other] { $count } वटा ब्लक गरिएका सन्देश
}

hidden-hide = { $what } · लुकाउनुहोस्

system-left = <b>{ $name }</b> ले छोड्नुभयो

system-joined = <b>{ $name }</b> जोडिनुभयो

system-joined-via = <b>{ $name }</b> जोडिनुभयो, लिङ्क: { $link }

system-removed = <b>{ $name }</b> लाई हटाइयो

system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ले वालपेपर बदल्नुभयो
   *[other] <b>{ $name }</b> ले { $count } पटक वालपेपर बदल्नुभयो
}

system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ले वालपेपर हटाउनुभयो
   *[other] <b>{ $name }</b> ले { $count } पटक वालपेपर हटाउनुभयो
}

system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ले पिनहरू बदल्नुभयो
   *[other] <b>{ $name }</b> ले { $count } पटक पिनहरू बदल्नुभयो
}

system-hide-title = { $count ->
    [one] यो सिस्टम सन्देश लुकाउने?
   *[other] यी { $count } वटा सिस्टम सन्देश लुकाउने?
}

system-hide-text = { $count ->
    [one] यो सिस्टम सन्देश समुदायका सबैका लागि सधैँ लुक्नेछ। यो फिर्ता गर्न मिल्दैन।
   *[other] यी सिस्टम सन्देशहरू समुदायका सबैका लागि सधैँ लुक्नेछन्। यो फिर्ता गर्न मिल्दैन।
}

system-timer-set = <b>{ $name }</b> ले आफैँ मेटिने टाइमर { $duration } राख्नुभयो

system-timer-off = <b>{ $name }</b> ले आफैँ मेटिने टाइमर बन्द गर्नुभयो

system-via-tip = { $name } को निमन्त्रणा लिङ्क

compose-lock-blocked = सन्देश पठाउन ब्लक हटाउनुहोस्

compose-lock-dissolved = यो समुदाय विघटन गरिएको छ।

compose-lock-no-permission = यो च्यानलमा सन्देश पठाउने अनुमति छैन

compose-lock-key-pending = यहाँ सन्देश पठाउन चाहिने इन्क्रिप्सन की आउँदै छ

compose-lock-timed-out = तपाईं टाइमआउटमा हुनुहुन्छ, { $until } सम्म

chat-end-blocked = ब्लक गरिएको: उहाँका नयाँ सन्देश तपाईंलाई आउँदैनन्

chat-end-dissolved = यो समुदाय यसका मालिकले विघटन गर्नुभयो।

chat-end-dissolved-named = { $name } समुदाय यसका मालिकले विघटन गर्नुभयो।

wallpaper-remove-title = वालपेपर हटाउने?

wallpaper-remove-text = वालपेपर हटेर डिफल्ट थिम फर्कन्छ। यो परिवर्तन तपाईंको सम्पर्क र तपाईंका अरू डिभाइसमा पनि सिंक हुन्छ।

wallpaper-uploading = अपलोड हुँदै छ…

wallpaper-uploading-percent = अपलोड हुँदै छ… { $percent }%

block-user-title = प्रयोगकर्ता ब्लक गर्नुहोस्

block-user-text = यो प्रयोगकर्तालाई ब्लक गर्ने? अबदेखि उहाँका डाइरेक्ट म्यासेज तपाईंलाई आउँदैनन्।

chat-notify-failed = सूचना सेटिङ

chat-mute-failed = म्युट

unread-jump-syncing = सिंक हुँदै छ…

unread-jump-syncing-percent = सिंक हुँदै छ… { $percent }%

unread-jump-unreachable = पहिलो नपढिएको सन्देशसम्म पुग्न सकिएन।

emoji-unavailable-title = इमोजी उपलब्ध छैन

emoji-unavailable-text = यो इमोजी लोड गर्न सकिएन (होस्ट अफलाइन हुन सक्छ, वा फाइल हटाइएको हुन सक्छ)।

emoji-unavailable-why = यो इमोजी लोड गर्न सकिएन ({ $why })।

block-user-done = प्रयोगकर्ता ब्लक गरियो

unblock-user-done = प्रयोगकर्ताको ब्लक हटाइयो

unblock-user-title = ब्लक हटाउनुहोस्

unblock-user-text = { $name } को ब्लक हटाउने?

request-accept-failed = स्वीकार गर्न सकिएन

wallpaper-remove-failed = वालपेपर हटेन

wallpaper-processing = फोटो तयार हुँदै छ…

wallpaper-bad-image = त्यो फोटो प्रयोग गर्न सकिएन

wallpaper-edit-mode = सम्पादन मोड चालु छ।

wallpaper-static-title = स्थिर वालपेपर मात्र

wallpaper-static-text = Vector मा एनिमेटेड वालपेपर राख्न मिल्दैन। त्यसैले तपाईंको फोटोको पहिलो फ्रेम राखिएको छ।

wallpaper-hidden-title = ब्याकग्राउन्ड वालपेपर

wallpaper-hidden-text = वालपेपर राखियो। यसलाई देख्न <b>सेटिङ → डिस्प्ले → ब्याकग्राउन्ड वालपेपर</b> चालु गर्नुहोस्।

wallpaper-not-sent = वालपेपर पठाइएन

chat-notes = नोटहरू

chat-notes-subtitle = आफ्नै लागि इन्क्रिप्ट गरिएका नोट

chat-call = कल

chat-options = च्याटका विकल्प

chat-menu-self-destruct = आफैँ मेटिने टाइमर

chat-menu-auto-translate = स्वतः अनुवाद

chat-menu-edit-channel = च्यानल सम्पादन गर्नुहोस्

chat-menu-wallpaper-change = वालपेपर बदल्नुहोस्

chat-menu-wallpaper-remove = वालपेपर हटाउनुहोस्

self-destruct-permanent = सधैँ रहने

self-destruct-channel = च्यानलको टाइमर ({ $duration })

self-destruct-years = { $count ->
    [one] { $count } वर्ष
   *[other] { $count } वर्ष
}

self-destruct-weeks = { $count ->
    [one] { $count } हप्ता
   *[other] { $count } हप्ता
}

self-destruct-days = { $count ->
    [one] { $count } दिन
   *[other] { $count } दिन
}

self-destruct-hours = { $count ->
    [one] { $count } घण्टा
   *[other] { $count } घण्टा
}

self-destruct-minutes = { $count ->
    [one] { $count } मिनेट
   *[other] { $count } मिनेट
}

self-destruct-seconds = { $count ->
    [one] { $count } सेकेन्ड
   *[other] { $count } सेकेन्ड
}

chat-timeline = सन्देशहरू

day-divider = <b>{ $day }</b>, { $time }

history-loading = पुराना सन्देश लोड हुँदै छन्…

history-failed = पुराना सन्देश लोड गर्न सकिएन

history-retry = फेरि प्रयास गर्नुहोस्

chat-unread-divider = नयाँ

chat-start-channel-title = #{ $name } मा स्वागत छ

chat-start-channel = यो च्यानल यहीँबाट सुरु हुन्छ।

chat-start-channel-alone = यो च्यानल यहीँबाट सुरु हुन्छ, सबैलाई नमस्ते भन्नुहोस्! 👋

chat-start-limited = तपाईंले देख्न पाउने सन्देश यहीँबाट सुरु हुन्छन्।

chat-start-notes = तपाईंका नोट यहीँबाट सुरु हुन्छन्।

chat-start-dm = तपाईंहरूको कुराकानी यहीँबाट सुरु हुन्छ।

unread-jump-lots = नपढिएका सन्देश धेरै छन्, लोड गर्दै जाने?

unread-jump-count = { NUMBER($count) }+ नयाँ सन्देश

request-title = सन्देश अनुरोध

request-load-pictures = फोटो, भिडियो र प्रोफाइल हेर्न स्वीकार गर्नुहोस्

request-load = फोटो र भिडियो हेर्न स्वीकार गर्नुहोस्

request-block = ब्लक गर्नुहोस्

request-accept = स्वीकार गर्नुहोस्

emoji-why-cancelled = रद्द गरियो

emoji-why-not-found = भेटिएन

emoji-why-invalid = फोटो अमान्य छ

emoji-why-too-large = फोटो धेरै ठूलो छ

emoji-why-no-cache = क्यास फोल्डर छैन

emoji-why-bad-url = इमोजीको URL अमान्य छ

emoji-why-integrity = फोटो जाँच्दा सही भेटिएन

wallpaper-blur = ब्लर

wallpaper-brightness = उज्यालोपन

react-by-1 = रियाक्सन दिने: { $a }

react-by-2 = रियाक्सन दिने: { $a } र { $b }

react-by-3 = रियाक्सन दिने: { $a }, { $b } र { $c }

react-by-more = { $count ->
    [one] रियाक्सन दिने: { $a }, { $b }, { $c } र अरू { $count } जना
   *[other] रियाक्सन दिने: { $a }, { $b }, { $c } र अरू { $count } जना
}

react-details = विवरण हेर्न राइट क्लिक गर्नुहोस्

jump-present = पछिल्लो सन्देशमा जानुहोस्

jump-new = { $count ->
    [one] { $count } नयाँ सन्देश
   *[other] { $count } नयाँ सन्देश
}

jump-new-many = 99+ नयाँ सन्देश

share-choose-chat = कुन च्याटमा पठाउने, छान्नुहोस्

self-destruct-share-failed = आफैँ मेटिने टाइमर बदलिएन

self-destruct-unshared = { $name } को सबैभन्दा नयाँ सन्देश आफैँ मेटिँदैन। उहाँको एपले अझै टाइमर साझा गर्न नमिल्ने हुन सक्छ।
