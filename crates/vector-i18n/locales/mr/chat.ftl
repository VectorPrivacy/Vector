### mr: machine-drafted, awaiting review by native speakers.

day-today = आज
day-yesterday = काल

typing-dm = टाइप करत आहेत...

typing-group = { $count ->
    [1] { $first } टाइप करत आहेत...
    [2] { $first } आणि { $second } टाइप करत आहेत...
    [3] { $first }, { $second } आणि { $third } टाइप करत आहेत...
   *[other] अनेक जण टाइप करत आहेत...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> टाइप करत आहेत
    [2] <b>{ $first }</b> आणि <b>{ $second }</b> टाइप करत आहेत
    [3] <b>{ $first }</b>, <b>{ $second }</b> आणि <b>{ $third }</b> टाइप करत आहेत
   *[other] { $count } जण टाइप करत आहेत
}
doing-recording = <b>{ $name }</b> व्हॉइस मेसेज रेकॉर्ड करत आहेत
doing-recording-short = <b>{ $name }</b> रेकॉर्ड करत आहेत
doing-sending-file = <b>{ $name }</b> फाइल पाठवत आहेत
doing-sending-image = <b>{ $name }</b> फोटो पाठवत आहेत
doing-sending-video = <b>{ $name }</b> व्हिडिओ पाठवत आहेत
doing-sending-audio = <b>{ $name }</b> ऑडिओ फाइल पाठवत आहेत
doing-sending-voice = <b>{ $name }</b> व्हॉइस मेसेज पाठवत आहेत
doing-and-others = { $said }, { $count ->
    [one] आणखी { $count } जण टाइप करत आहे
   *[other] आणखी { $count } जण टाइप करत आहेत
}
doing-as-yapping = <b>{ $name }</b> बडबड करत आहेत
doing-as-scribing = <b>{ $name }</b> लेखणी झिजवत आहेत
doing-as-pondering = <b>{ $name }</b> विचारमग्न आहेत
doing-as-waffling = <b>{ $name }</b> पाल्हाळ लावत आहेत
doing-as-spilling-tea = <b>{ $name }</b> गॉसिप सांगत आहेत
doing-as-ranting = <b>{ $name }</b> भडास काढत आहेत
doing-as-cooking = <b>{ $name }</b> काहीतरी शिजवताहेत
doing-as-scheming = <b>{ $name }</b> डाव रचत आहेत
doing-as-strongly-debating = <b>{ $name }</b> वाद पेटवत आहेत
doing-as-daydreaming = <b>{ $name }</b> दिवास्वप्नात आहेत
doing-as-overthinking = <b>{ $name }</b> अतिविचारात आहेत
doing-as-typing-with-paws = <b>{ $name }</b> पंजे चालवत आहेत
doing-words-typing = टाइपिंग
doing-words-yapping = बडबड
doing-words-scribing = लेखणी झिजवणे
doing-words-pondering = गहन विचार
doing-words-waffling = पाल्हाळ
doing-words-spilling-tea = गॉसिप
doing-words-ranting = भडास
doing-words-cooking = काहीतरी शिजतंय
doing-words-scheming = डावपेच
doing-words-strongly-debating = जोरदार वाद
doing-words-daydreaming = दिवास्वप्न
doing-words-overthinking = अतिविचार
doing-words-typing-with-paws = पंजांनी टाइपिंग
doing-own-hint = बदल्याचा प्लॅन
doing-preview-recording = व्हॉइस मेसेज रेकॉर्ड होत आहे...
doing-preview-file = फाइल पाठवत आहेत...
doing-preview-image = फोटो पाठवत आहेत...
doing-preview-video = व्हिडिओ पाठवत आहेत...
doing-preview-audio = ऑडिओ फाइल पाठवत आहेत...
doing-preview-voice = व्हॉइस मेसेज पाठवत आहेत...

hidden-blocked = ब्लॉक केलेल्या व्यक्तीचा मेसेज
hidden-unauthorized = येथे पोस्ट करण्याची परवानगी नाही
hidden-no-send = पाठवण्याची परवानगी नसलेल्या ठिकाणी पोस्ट केलेला
hidden-timed-out = टाइमआउट असताना पाठवलेला
hidden-blocked-run = { $count ->
    [one] { $count } ब्लॉक केलेला मेसेज
   *[other] { $count } ब्लॉक केलेले मेसेज
}
hidden-hide = { $what } · लपवा

system-left = <b>{ $name }</b> बाहेर पडले
system-joined = <b>{ $name }</b> सामील झाले
system-joined-via = <b>{ $name }</b> सामील झाले, लिंक: { $link }
system-removed = <b>{ $name }</b> यांना काढून टाकले
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> यांनी वॉलपेपर बदलला
   *[other] <b>{ $name }</b> यांनी वॉलपेपर { $count } वेळा बदलला
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> यांनी वॉलपेपर काढला
   *[other] <b>{ $name }</b> यांनी वॉलपेपर { $count } वेळा काढला
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> यांनी पिन केलेले मेसेज बदलले
   *[other] <b>{ $name }</b> यांनी पिन केलेले मेसेज { $count } वेळा बदलले
}
system-hide-title = { $count ->
    [one] हा सिस्टम मेसेज लपवायचा?
   *[other] हे { $count } सिस्टम मेसेज लपवायचे?
}
system-hide-text = { $count ->
    [one] हा सिस्टम मेसेज कम्युनिटीतील सर्वांसाठी कायमचा लपवला जाईल. हे पूर्ववत करता येणार नाही.
   *[other] हे सिस्टम मेसेज कम्युनिटीतील सर्वांसाठी कायमचे लपवले जातील. हे पूर्ववत करता येणार नाही.
}
system-timer-set = <b>{ $name }</b> यांनी आपोआप हटवण्याचा टाइमर लावला: { $duration }
system-timer-off = <b>{ $name }</b> यांनी आपोआप हटवण्याचा टाइमर बंद केला
system-via-tip = { $name } यांची आमंत्रण लिंक

compose-lock-blocked = मेसेज पाठवण्यासाठी अनब्लॉक करा
compose-lock-dissolved = ही कम्युनिटी बरखास्त करण्यात आली आहे.
compose-lock-no-permission = तुम्ही या चॅनलमध्ये मेसेज पाठवू शकत नाही
compose-lock-key-pending = येथे पोस्ट करण्यासाठी लागणारी की लवकरच मिळेल
compose-lock-timed-out = तुम्हाला { $until } पर्यंत टाइमआउट आहे

chat-end-blocked = ब्लॉक केले आहे: तुम्हाला त्यांचे नवीन मेसेज मिळणार नाहीत
chat-end-dissolved = ही कम्युनिटी मालकाने बंद केली.
chat-end-dissolved-named = { $name } ही कम्युनिटी मालकाने बंद केली.

wallpaper-remove-title = वॉलपेपर काढायचा?
wallpaper-remove-text = वॉलपेपर काढला जाईल आणि डीफॉल्ट थीम परत येईल. हा बदल समोरच्या व्यक्तीला आणि तुमच्या इतर डिव्हाइसवरही दिसेल.
wallpaper-uploading = अपलोड होत आहे…
wallpaper-uploading-percent = अपलोड होत आहे… { $percent }%

block-user-title = ब्लॉक करा
block-user-text = या व्यक्तीला ब्लॉक करायचे? तुम्हाला त्यांचे डायरेक्ट मेसेज मिळणार नाहीत.

chat-notify-failed = सूचनांच्या सेटिंग्ज
chat-mute-failed = म्यूट करा

unread-jump-syncing = सिंक होत आहे…
unread-jump-syncing-percent = सिंक होत आहे… { $percent }%
unread-jump-unreachable = पहिल्या न वाचलेल्या मेसेजपर्यंत जाता आले नाही.

emoji-unavailable-title = इमोजी उपलब्ध नाही
emoji-unavailable-text = हा इमोजी लोड झाला नाही (सर्व्हर ऑफलाइन असेल किंवा फाइल काढून टाकली असेल).
emoji-unavailable-why = हा इमोजी लोड झाला नाही ({ $why }).

block-user-done = ब्लॉक केले
unblock-user-done = अनब्लॉक केले
unblock-user-title = अनब्लॉक करा
unblock-user-text = { $name } यांना अनब्लॉक करायचे?
request-accept-failed = स्वीकारता आले नाही
wallpaper-remove-failed = वॉलपेपर काढता आला नाही
self-destruct-share-failed = आपोआप हटवण्याचा टाइमर बदलला नाही
self-destruct-unshared = { $name } यांचा नवीन मेसेज आपोआप हटण्यासाठी सेट केलेला नाही. कदाचित त्यांचे अ‍ॅप अजून हा टाइमर पाठवत नसेल.
wallpaper-processing = इमेजवर प्रक्रिया सुरू आहे...
wallpaper-bad-image = ती इमेज वापरता आली नाही
wallpaper-edit-mode = एडिट मोड सुरू आहे.
wallpaper-static-title = फक्त स्थिर वॉलपेपर
wallpaper-static-text = Vector मध्ये हलणारे वॉलपेपर चालत नाहीत, म्हणून तुमच्या इमेजमधील पहिली फ्रेम वापरली आहे.
wallpaper-hidden-title = बॅकग्राउंड वॉलपेपर
wallpaper-hidden-text = तुमचा वॉलपेपर लावला आहे. तो दिसण्यासाठी <b>सेटिंग्ज → डिस्प्ले → बॅकग्राउंड वॉलपेपर</b> सुरू करा.
wallpaper-not-sent = वॉलपेपर पाठवता आला नाही

chat-notes = नोट्स
chat-notes-subtitle = फक्त स्वतःसाठी एन्क्रिप्टेड नोट्स
chat-call = कॉल
chat-options = चॅटचे पर्याय
chat-menu-self-destruct = आपोआप हटवण्याचा टाइमर
chat-menu-auto-translate = ऑटो-भाषांतर
chat-menu-edit-channel = चॅनल एडिट करा
chat-menu-wallpaper-change = वॉलपेपर बदला
chat-menu-wallpaper-remove = वॉलपेपर काढा

self-destruct-permanent = कायमचा
self-destruct-channel = चॅनलचा टाइमर ({ $duration })
self-destruct-years = { $count ->
    [one] { $count } वर्ष
   *[other] { $count } वर्षे
}
self-destruct-weeks = { $count ->
    [one] { $count } आठवडा
   *[other] { $count } आठवडे
}
self-destruct-days = { $count ->
    [one] { $count } दिवस
   *[other] { $count } दिवस
}
self-destruct-hours = { $count ->
    [one] { $count } तास
   *[other] { $count } तास
}
self-destruct-minutes = { $count ->
    [one] { $count } मिनिट
   *[other] { $count } मिनिटे
}
self-destruct-seconds = { $count ->
    [one] { $count } सेकंद
   *[other] { $count } सेकंद
}

chat-timeline = मेसेज
day-divider = <b>{ $day }</b>, { $time }
history-loading = जुने मेसेज लोड होत आहेत…
history-failed = जुने मेसेज लोड करता आले नाहीत
history-retry = पुन्हा प्रयत्न करा
chat-unread-divider = नवीन
chat-start-channel-title = #{ $name } मध्ये तुमचे स्वागत आहे
chat-start-channel = चॅनलची सुरुवात येथून होते.
chat-start-channel-alone = चॅनलची अगदी सुरुवात आहे, सर्वांना नमस्कार करा! 👋
chat-start-limited = तुमचा इतिहास येथून सुरू होतो.
chat-start-notes = तुमच्या नोट्स येथून सुरू होतात.
chat-start-dm = तुमचे बोलणे येथून सुरू होते.
unread-jump-lots = न वाचलेले मेसेज खूप आहेत: आणखी लोड करायचे?
unread-jump-count = { NUMBER($count) }+ नवीन मेसेज

request-title = मेसेज रिक्वेस्ट
request-load-pictures = मीडिया आणि प्रोफाइल पाहण्यासाठी स्वीकारा
request-load = मीडिया पाहण्यासाठी स्वीकारा
request-block = ब्लॉक करा
request-accept = स्वीकारा
emoji-why-cancelled = रद्द केले
emoji-why-not-found = सापडले नाही
emoji-why-invalid = इमेज योग्य नाही
emoji-why-too-large = इमेज खूप मोठी आहे
emoji-why-no-cache = कॅशे फोल्डर नाही
emoji-why-bad-url = इमोजीची URL चुकीची आहे
emoji-why-integrity = इमेज खराब झालेली किंवा बदललेली आहे
wallpaper-blur = ब्लर
wallpaper-brightness = ब्राइटनेस

react-by-1 = { $a } यांची रिॲक्शन
react-by-2 = { $a } आणि { $b } यांची रिॲक्शन
react-by-3 = { $a }, { $b } आणि { $c } यांची रिॲक्शन
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } आणि आणखी { $count } जणाची रिॲक्शन
   *[other] { $a }, { $b }, { $c } आणि आणखी { $count } जणांची रिॲक्शन
}
react-details = अधिक माहितीसाठी राइट-क्लिक करा

jump-present = नवीन मेसेजवर जा
jump-new = { $count ->
    [one] { $count } नवीन मेसेज
   *[other] { $count } नवीन मेसेज
}
jump-new-many = 99+ नवीन मेसेज
share-choose-chat = कोणत्या चॅटमध्ये फॉरवर्ड करायचे ते निवडा
