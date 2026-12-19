### mr: machine-drafted, awaiting review by native speakers.

day-today = आज
day-yesterday = काल

typing-dm = टाइप करत आहे...

typing-group = { $count ->
    [1] { $first } टाइप करत आहे...
    [2] { $first } आणि { $second } टाइप करत आहेत...
    [3] { $first }, { $second } आणि { $third } टाइप करत आहेत...
   *[other] अनेक जण टाइप करत आहेत...
}

typing-strip = { $count ->
    [1] <b>{ $first }</b> टाइप करत आहे
    [2] <b>{ $first }</b> आणि <b>{ $second }</b> टाइप करत आहेत
    [3] <b>{ $first }</b>, <b>{ $second }</b> आणि <b>{ $third }</b> टाइप करत आहेत
   *[other] अनेक जण टाइप करत आहेत
}

hidden-blocked = ब्लॉक केलेला संदेश
hidden-unauthorized = अनधिकृत पोस्टर
hidden-no-send = पाठवता येत नसलेल्या ठिकाणी पोस्ट केला
hidden-timed-out = टाइमआउट असताना पाठवला
hidden-blocked-run = { $count ->
    [one] { $count } ब्लॉक केलेला संदेश
   *[other] { $count } ब्लॉक केलेले संदेश
}
hidden-hide = { $what } · लपवा

system-left = <b>{ $name }</b> निघून गेले
system-joined = <b>{ $name }</b> सामील झाले
system-joined-via = <b>{ $name }</b> { $link } द्वारे सामील झाले
system-removed = <b>{ $name }</b> यांना काढले गेले
system-wallpaper-changed = { $count ->
    [one] <b>{ $name }</b> ने वॉलपेपर बदलला
   *[other] <b>{ $name }</b> ने वॉलपेपर { $count } वेळा बदलला
}
system-wallpaper-removed = { $count ->
    [one] <b>{ $name }</b> ने वॉलपेपर काढला
   *[other] <b>{ $name }</b> ने वॉलपेपर { $count } वेळा काढला
}
system-pins-modified = { $count ->
    [one] <b>{ $name }</b> ने पिन बदलल्या
   *[other] <b>{ $name }</b> ने पिन { $count } वेळा बदलल्या
}
system-timer-set = <b>{ $name }</b> ने स्वयं-नष्ट टाइमर { $duration } वर सेट केला
system-timer-off = <b>{ $name }</b> ने स्वयं-नष्ट टाइमर बंद केला
system-via-tip = { $name } यांची आमंत्रण लिंक

compose-lock-blocked = संदेश पाठवण्यासाठी अनब्लॉक करा
compose-lock-dissolved = ही कम्युनिटी विसर्जित केली गेली आहे.
compose-lock-no-permission = तुम्ही या चॅनेलमध्ये संदेश पाठवू शकत नाही
compose-lock-key-pending = येथे पोस्ट करण्यासाठीची तुमची कुंजी येत आहे
compose-lock-timed-out = तुम्ही { $until } पर्यंत टाइमआउटमध्ये आहात

chat-end-blocked = ब्लॉक केले: तुम्हाला त्यांच्याकडून नवीन संदेश मिळणार नाहीत
chat-end-dissolved = ही कम्युनिटी मालकाने विसर्जित केली.
chat-end-dissolved-named = { $name } मालकाने विसर्जित केली.

wallpaper-remove-title = वॉलपेपर काढायचा?
wallpaper-remove-text = यामुळे वॉलपेपर काढला जाईल आणि डीफॉल्ट थीम पुन्हा लागू होईल. हा बदल तुमच्या संपर्काशी आणि तुमच्या इतर डिव्हाइसशी सिंक होतो.
wallpaper-uploading = अपलोड होत आहे…
wallpaper-uploading-percent = अपलोड होत आहे… { $percent }%

block-user-title = वापरकर्त्याला ब्लॉक करा
block-user-text = या वापरकर्त्याला ब्लॉक करायचे आहे का? तुम्हाला त्यांच्याकडून यापुढे थेट संदेश मिळणार नाहीत.

chat-notify-failed = सूचना सेटिंग्ज
chat-mute-failed = म्यूट

unread-jump-syncing = सिंक होत आहे…
unread-jump-syncing-percent = सिंक होत आहे… { $percent }%
unread-jump-unreachable = पहिल्या न वाचलेल्या संदेशापर्यंत पोहोचता आले नाही.

emoji-unavailable-title = इमोजी उपलब्ध नाही
emoji-unavailable-text = हा इमोजी लोड करता आला नाही (होस्ट ऑफलाइन असू शकतो किंवा फाइल काढली गेली असू शकते).
emoji-unavailable-why = हा इमोजी लोड करता आला नाही ({ $why }).

block-user-done = वापरकर्ता ब्लॉक केला
unblock-user-done = वापरकर्ता अनब्लॉक केला
unblock-user-title = वापरकर्त्याला अनब्लॉक करा
unblock-user-text = { $name } यांना अनब्लॉक करायचे आहे का?
request-accept-failed = स्वीकारता आले नाही
wallpaper-remove-failed = वॉलपेपर काढला गेला नाही
wallpaper-processing = प्रतिमेवर प्रक्रिया होत आहे...
wallpaper-bad-image = ती प्रतिमा वापरता आली नाही
wallpaper-edit-mode = एडिट मोड सुरू आहे.
wallpaper-static-title = फक्त स्थिर वॉलपेपर
wallpaper-static-text = Vector वॉलपेपर अ‍ॅनिमेट होत नाहीत. त्याऐवजी तुमच्या प्रतिमेची पहिली फ्रेम वापरली आहे.
wallpaper-hidden-title = बॅकग्राउंड वॉलपेपर
wallpaper-hidden-text = तुमचा वॉलपेपर सेट आहे. तो पाहायचा असल्यास <b>सेटिंग्ज → डिस्प्ले → बॅकग्राउंड वॉलपेपर</b> सुरू करा.
wallpaper-not-sent = वॉलपेपर पाठवला गेला नाही

chat-notes = नोट्स
chat-notes-subtitle = स्वतःसाठी एन्क्रिप्टेड नोट्स
chat-call = कॉल
chat-options = चॅट पर्याय
chat-menu-self-destruct = स्वयं-नष्ट टाइमर
chat-menu-auto-translate = स्वयं-भाषांतर
chat-menu-edit-channel = चॅनेल संपादित करा
chat-menu-wallpaper-change = वॉलपेपर बदला
chat-menu-wallpaper-remove = वॉलपेपर काढा

self-destruct-permanent = कायमचे
self-destruct-channel = चॅनेल टाइमर ({ $duration })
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

chat-timeline = संदेश
day-divider = <b>{ $day }</b>, { $time }
history-loading = जुने संदेश लोड होत आहेत…
history-failed = जुने संदेश लोड करता आले नाहीत
history-retry = पुन्हा प्रयत्न करा
chat-unread-divider = नवीन
chat-start-channel-title = #{ $name } मध्ये स्वागत आहे
chat-start-channel = ही चॅनेलची सुरुवात आहे.
chat-start-channel-alone = ही चॅनेलची अगदी सुरुवात आहे, नमस्कार म्हणा! 👋
chat-start-limited = ही तुमच्या इतिहासाची सुरुवात आहे.
chat-start-notes = ही तुमच्या नोट्सची सुरुवात आहे.
chat-start-dm = ही तुमच्या संभाषणाची सुरुवात आहे.
unread-jump-lots = न वाचलेला इतिहास खूप आहे: लोड करत राहायचे?
unread-jump-count = { NUMBER($count) }+ नवीन संदेश

request-title = संदेश विनंती
request-load-pictures = मीडिया आणि प्रोफाइल लोड करण्यासाठी स्वीकारा
request-load = मीडिया लोड करण्यासाठी स्वीकारा
request-block = ब्लॉक
request-accept = स्वीकारा
emoji-why-cancelled = रद्द केले
emoji-why-not-found = सापडले नाही
emoji-why-invalid = अवैध प्रतिमा
emoji-why-too-large = प्रतिमा खूप मोठी आहे
emoji-why-no-cache = कॅशे डिरेक्टरी नाही
emoji-why-bad-url = अवैध इमोजी URL
emoji-why-integrity = प्रतिमा इंटिग्रिटी तपासणीत अयशस्वी ठरली
wallpaper-blur = ब्लर
wallpaper-brightness = ब्राइटनेस

react-by-1 = { $a } यांनी प्रतिक्रिया दिली
react-by-2 = { $a } आणि { $b } यांनी प्रतिक्रिया दिली
react-by-3 = { $a }, { $b } आणि { $c } यांनी प्रतिक्रिया दिली
react-by-more = { $count ->
    [one] { $a }, { $b }, { $c } आणि आणखी { $count } जणाने प्रतिक्रिया दिली
   *[other] { $a }, { $b }, { $c } आणि आणखी { $count } जणांनी प्रतिक्रिया दिली
}
react-details = तपशिलांसाठी राइट-क्लिक करा

jump-present = सर्वात नवीनकडे जा
jump-new = { $count ->
    [one] { $count } नवीन संदेश
   *[other] { $count } नवीन संदेश
}
jump-new-many = 99+ नवीन संदेश
share-choose-chat = फॉरवर्ड करण्यासाठी चॅट निवडा
