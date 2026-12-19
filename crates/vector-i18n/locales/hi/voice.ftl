### hi: machine-drafted, awaiting review by native speakers.

voice-mute-for-me = मेरे लिए म्यूट करें
voice-unmute-for-me = मेरे लिए अनम्यूट करें
voice-volume = वॉल्यूम

## A moderator's rows

voice-server-mute = सर्वर म्यूट
voice-server-unmute = सर्वर अनम्यूट
voice-server-deafen = सर्वर डीफ़न
voice-server-undeafen = सर्वर अनडीफ़न
voice-move-to = { $channel } में ले जाएँ
voice-disconnect = डिस्कनेक्ट करें

## A participant's state, as a small icon's tooltip

voice-sharing-their-screen = अपनी स्क्रीन शेयर कर रहे हैं
voice-camera-on = कैमरा चालू
voice-muted = म्यूट
voice-muted-by-mod = मॉडरेटर ने म्यूट किया
voice-deafened = डीफ़न
voice-deafened-by-mod = मॉडरेटर ने डीफ़न किया
voice-live = लाइव
voice-you = आप
voice-stage-compact = सिर्फ़ चेहरे दिखाएँ
voice-stage-minimise = एक पंक्ति में समेटें
voice-stage-expand = पूरी कॉल दिखाएँ
voice-note-elsewhere = दूसरा ऐप
voice-note-connecting = कनेक्ट हो रहा है
voice-elsewhere-tip = दूसरे ऐप से इस कॉल में हैं: आप एक-दूसरे को सुन नहीं सकते
voice-path-direct = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% लॉस, सीधा
voice-path-relay = { $ms } ms, { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% लॉस, रिले के ज़रिए
voice-path-usual-direct = { $ms } ms (आमतौर पर { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% लॉस, सीधा
voice-path-usual-relay = { $ms } ms (आमतौर पर { $usual } ms), { NUMBER($loss, minimumFractionDigits: 1, maximumFractionDigits: 1) }% लॉस, रिले के ज़रिए
voice-link-loss = { $percent }% लॉस
voice-hide-their-screen = उनकी स्क्रीन छिपाएँ
voice-show-their-screen = उनकी स्क्रीन दिखाएँ

## Your controls.

voice-mute-key = म्यूट करें ({ $key })
voice-unmute-key = अनम्यूट करें ({ $key })
voice-deafen-key = डीफ़न करें ({ $key })
voice-undeafen-key = अनडीफ़न करें ({ $key })
voice-camera-turn-off = अपना कैमरा बंद करें
voice-camera-turn-on = अपना कैमरा चालू करें
voice-screen-stop = स्क्रीन शेयर करना बंद करें
voice-screen-share = अपनी स्क्रीन शेयर करें
voice-leave = कॉल छोड़ें
voice-join = वॉइस में जुड़ें
voice-joining = जुड़ रहे हैं…

## A shared screen

voice-your-screen = आपकी स्क्रीन
voice-their-screen = { $name } की स्क्रीन
voice-smaller = छोटा
voice-bigger = बड़ा
voice-hide = छिपाएँ

## The channel's status line, and the pill while you're elsewhere

voice-nobody = अभी यहाँ कोई नहीं है
voice-in-call = { $count ->
    [one] कॉल में { $count }
   *[other] कॉल में { $count }
}
voice-sharing = आपकी स्क्रीन शेयर हो रही है
voice-sharing-watched = { $count ->
    [one] आपकी स्क्रीन शेयर हो रही है · { $count } देख रहा है
   *[other] आपकी स्क्रीन शेयर हो रही है · { $count } देख रहे हैं
}
voice-no-mic = माइक्रोफ़ोन एक्सेस नहीं है: दूसरे आपको सुन नहीं सकते
voice-unstable = आपका कनेक्शन अस्थिर है
voice-unstable-tip = आपके ज़्यादातर लिंक धीमे हैं या पैकेट खो रहे हैं
voice-no-audio = बिना ऑडियो
voice-waiting = दूसरों का इंतज़ार · { $time }
voice-in-call-time = { $count ->
    [one] कॉल में { $count } · { $time }
   *[other] कॉल में { $count } · { $time }
}
voice-fallback-name = वॉइस
voice-here-you = आप यहाँ वॉइस कॉल में हैं
voice-here-someone = कोई वॉइस कॉल में है
voice-restore = चैनल पर वापस (Esc)
